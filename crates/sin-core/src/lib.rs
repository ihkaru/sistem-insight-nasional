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
    async fn dry_run_csv_and_snapshot_ingestors_work_without_database() {
        let tmp = std::env::temp_dir().join(format!("sin_dry_{}.csv", uuid::Uuid::new_v4()));
        std::fs::write(
            &tmp,
            "tahun;iddesa;komoditas;produksi_ton\n2025;6104020001;Padi;124,5\n2026;6104020001;Padi;138,2\n",
        )
        .unwrap();

        let dry = ingest::ingest_file(
            None,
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
        let _ = std::fs::remove_file(&tmp);
        assert!(dry.dry_run);
        assert_eq!(dry.observations_parsed, 2);
        assert!(dry.run_id.is_none());

        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let snap = ingest::ingest_mempawah_snapshot(
            None,
            repo_root,
            "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/snapshot-makro-sektoral.json",
            true,
        )
        .await
        .unwrap();
        assert!(snap.dry_run);
        assert!(snap.observations_parsed >= 900);
        assert_eq!(snap.collector_entity_id, "kab-6102-bps");
    }

    #[tokio::test]
    async fn postgres_ingest_query_jsonb_trace_and_quality_end_to_end() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL").or_else(|_| std::env::var("DATABASE_URL"))
        else {
            eprintln!(
                "SKIP postgres_ingest_query_jsonb_trace_and_quality_end_to_end: set TEST_DATABASE_URL or DATABASE_URL (postgres://...) to run live PostgreSQL tests"
            );
            return;
        };
        if !(url.starts_with("postgres://") || url.starts_with("postgresql://")) {
            return;
        }

        let store = CentralStore::connect(&url).await.unwrap();
        let unique_prefix = format!("desa.padi.{}", uuid::Uuid::new_v4().simple());
        store
            .upsert_actor(&ActorRecord {
                entity_id: "desa-6102-pemdes".into(),
                display_name: "Pemerintah Desa Sejegi".into(),
                tier: "desa".into(),
                role: "produsen_data_desa".into(),
            })
            .await
            .unwrap();

        let tmp = std::env::temp_dir().join(format!("sin_pg_{}.csv", uuid::Uuid::new_v4()));
        std::fs::write(
            &tmp,
            "tahun;iddesa;komoditas;produksi_ton\n2025;6104020001;Padi;124,5\n2026;6104020001;Jagung;88,0\n",
        )
        .unwrap();

        let live = ingest::ingest_file(
            Some(&store),
            &FileIngestRequest {
                path: tmp.to_string_lossy().to_string(),
                format: None,
                activity_id: "act-desa-padi".into(),
                activity_name: "Pendataan Produksi Padi Desa Cantik".into(),
                collector_entity_id: "desa-6102-pemdes".into(),
                tier: GovernanceTier::Desa,
                ref_area_code: "6104020001".into(),
                indicator_prefix: unique_prefix.clone(),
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

        // Test native PostgreSQL JSONB containment (@>) + GIN index slicing!
        let q = store
            .query_observations(&QueryFilter {
                indicator_id: Some(format!("{unique_prefix}.row")),
                ref_area_tier: Some(GovernanceTier::Desa),
                dimension_filter: Some(json!({ "komoditas": "Padi" })),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(q.count, 1);
        assert_eq!(q.observations[0].collector_entity_id, "desa-6102-pemdes");
        assert_eq!(q.observations[0].dimensions["komoditas"], "Padi");

        let trace = store.trace_observation(&first_obs).await.unwrap();
        assert_eq!(trace.collector_entity_id, "desa-6102-pemdes");
        assert_eq!(trace.collector_display_name, "Pemerintah Desa Sejegi");
        assert_eq!(trace.raw_artifact.sha256, live.sha256);
        assert!(!trace.validation_checks.is_empty());

        let qr = store
            .quality_report(Some("desa-6102-pemdes"), None)
            .await
            .unwrap();
        assert!(qr.total_checks >= 1);
        assert!(qr.passed_checks >= 1);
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
        assert!(
            human
                .items
                .iter()
                .all(|i| i.executor == ExecutorKind::HumanOnly && i.is_ready)
        );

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
        assert!(
            agent
                .items
                .iter()
                .all(|i| i.executor == ExecutorKind::AgentOnly && i.is_ready)
        );
    }
}
