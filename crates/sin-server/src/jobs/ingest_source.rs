use laravel::container::Inject;
use laravel::queue::{Queueable, job};
use serde::{Deserialize, Serialize};
use sin_core::ingest::{ingest_api, ingest_file, ingest_mempawah_snapshot};
use sin_core::{ApiIngestRequest, FileIngestRequest, GovernanceTier, IngestReport, SourceFormat};

use crate::services::SinRuntime;
use crate::services::sin_runtime::map_sin_error;

pub const DEFAULT_MEMPAWAH_SNAPSHOT_REL: &str =
    "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/snapshot-makro-sektoral.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IngestKind {
    Snapshot,
    File,
    Api,
}

/// Queueable background ingestion job executed by `sin-server queue:work --queue=ingest,default`.
/// Supports village-to-national files (PDF/Excel/CSV/JSON), live APIs, and Mempawah snapshots.
#[derive(Debug, Clone, Queueable)]
pub struct IngestSourceJob {
    pub kind: IngestKind,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub format: Option<SourceFormat>,
    #[serde(default = "default_activity_id")]
    pub activity_id: String,
    #[serde(default = "default_activity_name")]
    pub activity_name: String,
    #[serde(default = "default_collector")]
    pub collector_entity_id: String,
    #[serde(default = "default_tier")]
    pub tier: GovernanceTier,
    #[serde(default = "default_area")]
    pub ref_area_code: String,
    #[serde(default = "default_indicator")]
    pub indicator_id: String,
    #[serde(default = "default_indicator_name")]
    pub indicator_name: String,
    #[serde(default = "default_unit")]
    pub unit: String,
    #[serde(default = "default_executor_mode")]
    pub executor_mode: String,
    #[serde(default)]
    pub dry_run: bool,
}

fn default_activity_id() -> String {
    "act-mempawah-ingest".to_string()
}

fn default_activity_name() -> String {
    "Ingest Terjadwal Sistem Insight Nasional".to_string()
}

fn default_collector() -> String {
    "kab-6102-bps".to_string()
}

fn default_tier() -> GovernanceTier {
    GovernanceTier::Kabkot
}

fn default_area() -> String {
    "6104".to_string()
}

fn default_indicator() -> String {
    "sin.indikator".to_string()
}

fn default_indicator_name() -> String {
    "Indikator Statistik Daerah".to_string()
}

fn default_unit() -> String {
    "unit".to_string()
}

fn default_executor_mode() -> String {
    "agent_worker".to_string()
}

impl IngestSourceJob {
    pub fn snapshot() -> Self {
        Self {
            kind: IngestKind::Snapshot,
            source: DEFAULT_MEMPAWAH_SNAPSHOT_REL.to_string(),
            format: Some(SourceFormat::Snapshot),
            activity_id: "act-mempawah-deck-snapshot".to_string(),
            activity_name: "Sinkronisasi Snapshot Indikator Strategis Mempawah".to_string(),
            collector_entity_id: "kab-6102-bps".to_string(),
            tier: GovernanceTier::Kabkot,
            ref_area_code: "6104".to_string(),
            indicator_id: "bps.makro".to_string(),
            indicator_name: "Indikator Strategis Kabupaten Mempawah".to_string(),
            unit: "persen".to_string(),
            executor_mode: "agent_worker".to_string(),
            dry_run: false,
        }
    }

    pub async fn execute(&self, runtime: &SinRuntime) -> laravel::Result<IngestReport> {
        let store = if self.dry_run {
            None
        } else {
            Some(runtime.store().await.map_err(map_sin_error)?)
        };
        match self.kind {
            IngestKind::Snapshot => {
                let rel = if self.source.trim().is_empty() {
                    DEFAULT_MEMPAWAH_SNAPSHOT_REL
                } else {
                    self.source.as_str()
                };
                ingest_mempawah_snapshot(store, &runtime.repo_root, rel, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::File => {
                let req = FileIngestRequest {
                    path: self.source.clone(),
                    format: self.format,
                    activity_id: self.activity_id.clone(),
                    activity_name: self.activity_name.clone(),
                    collector_entity_id: self.collector_entity_id.clone(),
                    tier: self.tier,
                    ref_area_code: self.ref_area_code.clone(),
                    indicator_prefix: self.indicator_id.clone(),
                    default_unit: self.unit.clone(),
                    executor_mode: self.executor_mode.clone(),
                    dry_run: self.dry_run,
                };
                ingest_file(store, &req).await.map_err(map_sin_error)
            }
            IngestKind::Api => {
                let req = ApiIngestRequest {
                    url: self.source.clone(),
                    activity_id: self.activity_id.clone(),
                    activity_name: self.activity_name.clone(),
                    collector_entity_id: self.collector_entity_id.clone(),
                    tier: self.tier,
                    ref_area_code: self.ref_area_code.clone(),
                    indicator_id: self.indicator_id.clone(),
                    indicator_name: self.indicator_name.clone(),
                    unit: self.unit.clone(),
                    executor_mode: self.executor_mode.clone(),
                    dry_run: self.dry_run,
                };
                ingest_api(store, &req).await.map_err(map_sin_error)
            }
        }
    }
}

#[job(queue = "ingest")]
impl IngestSourceJob {
    async fn handle(self, runtime: Inject<SinRuntime>) -> laravel::Result<()> {
        let report = self.execute(&runtime).await?;
        tracing::info!(
            format = %report.source_format,
            collector = %report.collector_entity_id,
            tier = %report.tier,
            observations = report.observations_parsed,
            rejected = report.observations_rejected,
            sha256 = %report.sha256,
            "IngestSourceJob completed"
        );
        Ok(())
    }
}
