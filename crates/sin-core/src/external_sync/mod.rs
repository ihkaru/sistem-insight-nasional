pub mod climate;
pub mod commodities;
pub mod dtsen;
pub mod fx_monetary;
pub mod welfare_pressure;
pub mod worldbank_asean;

use std::path::Path;

use chrono::Utc;
use reqwest::Client;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::error::{SinError, SinResult};
use crate::ingest::IngestReport;
use crate::models::{
    ActorRecord, DataClassification, GovernanceTier, ObservationInput, SourceFormat,
    SourceWatermarkInput, StatisticalActivityInput, ValidationCheckInput,
};
use crate::store::CentralStore;

pub use climate::{CLIMATE_ACTIVITY_ID, sync_climate_live};
pub use commodities::{COMMODITY_ACTIVITY_ID, sync_commodities_live};
pub use dtsen::{
    DTSEN_ACTIVITY_ID, DTSEN_BASE_URL, DTSEN_WATERMARK_KEY, DtsenConvergenceTier,
    DtsenKalbarRankRow, DtsenKecamatanRow, DtsenMempawahLive, DtsenMetricHighlight,
    DtsenPriorityVillageRow, query_dtsen_mempawah_live, sync_dtsen_live,
};
pub use fx_monetary::{FX_MONETARY_ACTIVITY_ID, sync_fx_monetary_live};
pub use welfare_pressure::{
    BmkgKecamatanForecastRow, WelfareExternalPressureLive, WelfarePressureCard,
    query_welfare_external_pressure_live,
};
pub use worldbank_asean::{WB_ASEAN_ACTIVITY_ID, sync_worldbank_asean_live};

pub(crate) fn build_external_client(user_agent: &str, timeout_secs: u64) -> SinResult<Client> {
    Client::builder()
        .user_agent(user_agent)
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| SinError::Http(format!("gagal inisialisasi HTTP client eksternal: {e}")))
}

pub(crate) fn sha256_hex_digest(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

pub(crate) struct ExternalPersistSpec<'a> {
    pub activity_id: &'a str,
    pub activity_name: &'a str,
    pub arc_schedule: &'a str,
    pub actor: ActorRecord,
    pub tier: GovernanceTier,
    pub source_format: SourceFormat,
    pub source_uri: &'a str,
    pub sha256: &'a str,
    pub byte_size: i64,
    pub ingestor_name: &'a str,
    pub artifact_metadata: Value,
    pub watermark_key: &'a str,
    pub watermark_family: &'a str,
    pub watermark_name: &'a str,
    pub check_method: &'a str,
    pub lifecycle_class: &'a str,
    pub max_stale_days: i32,
    pub next_action: &'a str,
}

/// Shared DRY persistence pipeline for external macro/commodity/climate/peer connectors:
/// handles actor registration, activity registration, immutable Bronze artifact dedup,
/// bitemporal SDMX+ observation upsert, GSBPM validation check recording, and watermark update.
pub(crate) async fn persist_external_observations(
    store: Option<&CentralStore>,
    repo_root: &Path,
    spec: &ExternalPersistSpec<'_>,
    observations: Vec<ObservationInput>,
    checks: Vec<ValidationCheckInput>,
    dry_run: bool,
) -> SinResult<IngestReport> {
    if dry_run || store.is_none() {
        return Ok(IngestReport {
            dry_run: true,
            source_uri: spec.source_uri.to_string(),
            source_format: spec.source_format.as_str().to_string(),
            sha256: spec.sha256.to_string(),
            byte_size: spec.byte_size,
            tier: spec.tier.as_str().to_string(),
            collector_entity_id: spec.actor.entity_id.clone(),
            artifact_id: None,
            run_id: None,
            observations_parsed: observations.len(),
            observations_inserted: 0,
            observations_revised: 0,
            observations_unchanged: 0,
            observations_rejected: 0,
            documents_stored: 0,
            chunks_stored: 0,
            validation_checks: checks,
            sample_obs_ids: Vec::new(),
            next_actions: vec![format!("Jalankan tanpa dry_run: {}", spec.next_action)],
        });
    }

    let st = store.expect("checked above");
    let _ = st.seed_actors_from_registry(repo_root).await;
    st.upsert_actor(&spec.actor).await?;
    st.upsert_activity(&StatisticalActivityInput {
        activity_id: spec.activity_id.to_string(),
        name: spec.activity_name.to_string(),
        collector_entity_id: spec.actor.entity_id.clone(),
        tier: spec.tier,
        romantik_code: None,
        arc_schedule: Some(spec.arc_schedule.to_string()),
        gsbpm_scope: "4.3-5.3".into(),
    })
    .await?;

    let art = st
        .register_raw_artifact(
            spec.activity_id,
            &spec.actor.entity_id,
            spec.tier,
            spec.source_format,
            spec.source_uri,
            spec.sha256,
            spec.byte_size.max(1),
            &Utc::now().to_rfc3339(),
            DataClassification::Terbuka,
            &spec.artifact_metadata,
        )
        .await?;

    let run = st
        .start_ingestion_run(
            &art.artifact_id,
            "agent_worker",
            spec.ingestor_name,
            None,
            None,
        )
        .await?;

    let stats = st
        .upsert_observations_bitemporal(&run.run_id, &observations)
        .await?;
    for c in &checks {
        let _ = st.record_validation_check(&run.run_id, c).await?;
    }
    st.finish_ingestion_run(
        &run.run_id,
        "completed",
        (stats.inserted + stats.revised) as i64,
        0,
    )
    .await?;

    let latest_period = observations.iter().map(|o| o.time_period.clone()).max();
    let changed = stats.inserted > 0 || stats.revised > 0;
    let _ = st
        .upsert_source_watermark(&SourceWatermarkInput {
            source_key: spec.watermark_key.to_string(),
            source_family: spec.watermark_family.to_string(),
            source_name: spec.watermark_name.to_string(),
            source_uri: spec.source_uri.to_string(),
            collector_entity_id: spec.actor.entity_id.clone(),
            tier: spec.tier,
            check_method: spec.check_method.to_string(),
            upstream_last_modified: latest_period.clone(),
            upstream_etag: None,
            content_sha256: Some(spec.sha256.to_string()),
            latest_data_period: latest_period,
            records_count: observations.len() as i64,
            check_status: if changed { "updated" } else { "unchanged" }.into(),
            changed,
            ingested: true,
            last_error: None,
            metadata: json!({
                "lifecycle_class": spec.lifecycle_class,
                "max_stale_days": spec.max_stale_days,
                "inserted": stats.inserted,
                "revised": stats.revised,
                "unchanged": stats.unchanged,
            }),
        })
        .await?;

    Ok(IngestReport {
        dry_run: false,
        source_uri: spec.source_uri.to_string(),
        source_format: spec.source_format.as_str().to_string(),
        sha256: spec.sha256.to_string(),
        byte_size: spec.byte_size,
        tier: spec.tier.as_str().to_string(),
        collector_entity_id: spec.actor.entity_id.clone(),
        artifact_id: Some(art.artifact_id),
        run_id: Some(run.run_id),
        observations_parsed: observations.len(),
        observations_inserted: stats.inserted,
        observations_revised: stats.revised,
        observations_unchanged: stats.unchanged,
        observations_rejected: 0,
        documents_stored: 0,
        chunks_stored: 0,
        validation_checks: checks,
        sample_obs_ids: stats.obs_ids.into_iter().take(5).collect(),
        next_actions: vec![spec.next_action.to_string()],
    })
}

/// Orchestrate all 4 authoritative external macro/commodity/climate/ASEAN connectors in one call.
/// Never fails silently: surfaces partial failures in `validation_checks` and aggregates total counts.
pub async fn sync_external_all_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let mut parsed = 0usize;
    let mut inserted = 0usize;
    let mut revised = 0usize;
    let mut unchanged = 0usize;
    let mut total_bytes = 0i64;
    let mut checks = Vec::new();
    let mut sample_ids = Vec::new();
    let mut hasher = Sha256::new();

    let jobs: [(&str, SinResult<IngestReport>); 5] = [
        ("fx_monetary", sync_fx_monetary_live(store, repo_root, 2020, dry_run).await),
        ("commodities", sync_commodities_live(store, repo_root, 2015, dry_run).await),
        ("climate", sync_climate_live(store, repo_root, 2018, dry_run).await),
        ("worldbank_asean", sync_worldbank_asean_live(store, repo_root, 2015, dry_run).await),
        ("dtsen_desil1", sync_dtsen_live(store, repo_root, false, dry_run).await),
    ];

    for (name, res) in jobs {
        match res {
            Ok(rep) => {
                parsed += rep.observations_parsed;
                inserted += rep.observations_inserted;
                revised += rep.observations_revised;
                unchanged += rep.observations_unchanged;
                total_bytes += rep.byte_size;
                hasher.update(rep.sha256.as_bytes());
                sample_ids.extend(rep.sample_obs_ids.into_iter().take(2));
                checks.push(ValidationCheckInput {
                    gsbpm_phase: "5.3 Review and Validate".into(),
                    epss_indicator_code: Some("20201".into()),
                    rule_name: format!("external_sync_{name}"),
                    passed: rep.observations_parsed > 0,
                    rows_checked: rep.observations_parsed as i64,
                    rows_failed: 0,
                    detail: json!({
                        "connector": name,
                        "inserted": rep.observations_inserted,
                        "revised": rep.observations_revised,
                        "unchanged": rep.observations_unchanged,
                        "run_id": rep.run_id,
                    }),
                });
            }
            Err(e) => {
                checks.push(ValidationCheckInput {
                    gsbpm_phase: "5.3 Review and Validate".into(),
                    epss_indicator_code: Some("20201".into()),
                    rule_name: format!("external_sync_{name}"),
                    passed: false,
                    rows_checked: 0,
                    rows_failed: 1,
                    detail: json!({
                        "connector": name,
                        "error": e.to_string(),
                    }),
                });
            }
        }
    }

    if parsed == 0 {
        return Err(SinError::Http(
            "semua konektor eksternal gagal menarik observasi baru".into(),
        ));
    }

    Ok(IngestReport {
        dry_run,
        source_uri: "external://frankfurter+bis+worldbank+bmkg+openmeteo+noaa".into(),
        source_format: SourceFormat::ApiJson.as_str().to_string(),
        sha256: format!("{:x}", hasher.finalize()),
        byte_size: total_bytes,
        tier: GovernanceTier::Nasional.as_str().to_string(),
        collector_entity_id: "nat-central-bank".into(),
        artifact_id: None,
        run_id: None,
        observations_parsed: parsed,
        observations_inserted: inserted,
        observations_revised: revised,
        observations_unchanged: unchanged,
        observations_rejected: 0,
        documents_stored: 0,
        chunks_stored: 0,
        validation_checks: checks,
        sample_obs_ids: sample_ids,
        next_actions: vec![
            "Verifikasi /api/v1/growth-quality dan /kualitas-pertumbuhan dengan sinyal eksternal live".into(),
        ],
    })
}
