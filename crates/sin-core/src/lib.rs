pub mod error;
pub mod ingest;
pub mod models;
pub mod roadmap;
pub mod store;

pub use error::{
    EXIT_DRIFT_OR_NOT_FOUND, EXIT_EXTERNAL_OR_IO, EXIT_OK, EXIT_POLICY_OR_GATE_BLOCKED,
    EXIT_USAGE_OR_VALIDATION, SinError, SinResult,
};
pub use ingest::{ApiIngestRequest, FileIngestRequest, IngestReport};
pub use models::{
    ActorRecord, DataClassification, DeckReactionInput, DeckReactionRecord, EpssQualitySummary,
    ExpertContextInput, ExpertContextRecord, GovernanceTier, IngestionRunRecord, ObservationInput,
    ObservationRecord, ProvenanceTrace, QualityReport, QueryFilter, QueryResult, RawArtifactRecord,
    SourceFormat, StatisticalActivityInput, ValidationCheckInput, ValidationCheckRecord,
    assert_no_bnba_or_secret,
};
pub use roadmap::{
    EnrichedTodoItem, ExecutorFilter, ExecutorKind, RoadmapDocument, RoadmapItem, TodoQuery,
    TodoReport, load_roadmap, mask_items, query_todos,
};
pub use store::CentralStore;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use serde_json::json;

    #[test]
    fn privacy_guard_blocks_bnba_and_secrets() {
        let pii = json!({ "nik": "6102010101010001", "desa": "Sejegi" });
        let err = assert_no_bnba_or_secret(&pii, "test").unwrap_err();
        assert_eq!(err.exit_code(), EXIT_POLICY_OR_GATE_BLOCKED);

        let token = json!({ "note": "ghp_abcdefghijklmnopqrstuvwxyz123456" });
        let err2 = assert_no_bnba_or_secret(&token, "test").unwrap_err();
        assert_eq!(err2.exit_code(), EXIT_POLICY_OR_GATE_BLOCKED);

        let safe = json!({ "iddesa": "6104020001", "kbli": "47", "usaha": 42 });
        assert!(assert_no_bnba_or_secret(&safe, "test").is_ok());
    }

    #[tokio::test]
    async fn csv_ingest_query_trace_and_quality_end_to_end() {
        let store = CentralStore::connect("sqlite::memory:").await.unwrap();
        store
            .upsert_actor(&ActorRecord {
                entity_id: "desa-6102-pemdes".into(),
                display_name: "Pemerintah Desa Sejegi".into(),
                tier: "desa".into(),
                role: "produsen_data_desa".into(),
            })
            .await
            .unwrap();

        let tmp = std::env::temp_dir().join(format!("sin_test_{}.csv", uuid::Uuid::new_v4()));
        std::fs::write(
            &tmp,
            "tahun;iddesa;komoditas;produksi_ton\n2025;6104020001;Padi;124,5\n2026;6104020001;Padi;138,2\n",
        )
        .unwrap();

        let dry = ingest::ingest_file(
            &store,
            &FileIngestRequest {
                path: tmp.to_string_lossy().to_string(),
                format: None,
                activity_id: "act-desa-padi".into(),
                activity_name: "Pendataan Produksi Padi Desa Cantik".into(),
                collector_entity_id: "desa-6102-pemdes".into(),
                tier: GovernanceTier::Desa,
                ref_area_code: "6104020001".into(),
                indicator_prefix: "desa.padi".into(),
                default_unit: "ton".into(),
                executor_mode: "hybrid".into(),
                dry_run: true,
            },
        )
        .await
        .unwrap();
        assert!(dry.dry_run);
        assert_eq!(dry.observations_parsed, 2);
        assert!(dry.run_id.is_none());

        let live = ingest::ingest_file(
            &store,
            &FileIngestRequest {
                path: tmp.to_string_lossy().to_string(),
                format: None,
                activity_id: "act-desa-padi".into(),
                activity_name: "Pendataan Produksi Padi Desa Cantik".into(),
                collector_entity_id: "desa-6102-pemdes".into(),
                tier: GovernanceTier::Desa,
                ref_area_code: "6104020001".into(),
                indicator_prefix: "desa.padi".into(),
                default_unit: "ton".into(),
                executor_mode: "hybrid".into(),
                dry_run: false,
            },
        )
        .await
        .unwrap();
        let _ = std::fs::remove_file(&tmp);

        assert!(!live.dry_run);
        assert_eq!(live.observations_parsed, 2);
        let first_obs = live.sample_obs_ids[0].clone();

        let q = store
            .query_observations(&QueryFilter {
                ref_area_tier: Some(GovernanceTier::Desa),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(q.count, 2);
        assert_eq!(q.observations[0].collector_entity_id, "desa-6102-pemdes");

        let trace = store.trace_observation(&first_obs).await.unwrap();
        assert_eq!(trace.collector_entity_id, "desa-6102-pemdes");
        assert_eq!(trace.collector_display_name, "Pemerintah Desa Sejegi");
        assert_eq!(trace.raw_artifact.sha256, live.sha256);
        assert!(!trace.validation_checks.is_empty());

        let qr = store
            .quality_report(Some("desa-6102-pemdes"), None)
            .await
            .unwrap();
        assert_eq!(qr.total_checks, 1);
        assert_eq!(qr.passed_checks, 1);
    }

    #[test]
    fn roadmap_splits_human_agent_and_hybrid_cleanly() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let human = query_todos(
            repo_root,
            &TodoQuery {
                executor: ExecutorFilter::HumanOnly,
                ready_only: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(human.matched_count > 0);
        assert!(human
            .items
            .iter()
            .all(|i| i.executor == ExecutorKind::HumanOnly && i.is_ready));

        let agent = query_todos(
            repo_root,
            &TodoQuery {
                executor: ExecutorFilter::AgentOnly,
                ready_only: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(agent.matched_count > 0);
        assert!(agent
            .items
            .iter()
            .all(|i| i.executor == ExecutorKind::AgentOnly && i.is_ready));
    }
}
