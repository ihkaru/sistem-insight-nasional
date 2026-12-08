use chrono::Datelike;
use laravel::container::Inject;
use laravel::queue::{Queueable, job};
use serde::{Deserialize, Serialize};
use sin_core::ingest::{
    ingest_api, ingest_core_documents, ingest_dssd_catalog, ingest_file, ingest_mempawah_snapshot,
};
use sin_core::sync::{
    BpsSyncScope, CkanSyncMode, DEFAULT_YT_GATEWAY_URL, YoutubeIngestRequest,
    ingest_youtube_transcript, sync_bps_with_options, sync_ckan_with_options, sync_djpk_all_years,
    sync_djpk_live,
};
use sin_core::{
    ApiIngestRequest, DEFAULT_SP2KP_PASAR_ID, FileIngestRequest, GovernanceTier, IngestReport,
    KalbarCkanSyncOptions, SourceFormat, sync_bps_national_live, sync_ckan_kalbar,
    sync_climate_live, sync_commodities_live, sync_dtsen_live, sync_external_all_live,
    sync_fx_monetary_live, sync_sp2kp_live, sync_worldbank_asean_live, watch_external_releases,
};

use crate::services::SinRuntime;
use crate::services::sin_runtime::map_sin_error;

pub const DEFAULT_MEMPAWAH_SNAPSHOT_REL: &str =
    "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/snapshot-makro-sektoral.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IngestKind {
    Snapshot,
    Docs,
    Dssd,
    BpsSync,
    BpsNationalSync,
    DjpkSync,
    CkanSync,
    CkanKalbarSync,
    Sp2kpSync,
    FxMonetarySync,
    CommoditySync,
    ClimateSync,
    WorldBankAseanSync,
    DtsenSync,
    ExternalAllSync,
    ReleaseWatch,
    YoutubeTranscript,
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

    pub fn docs() -> Self {
        Self {
            kind: IngestKind::Docs,
            source: "manifest://core-documents".to_string(),
            format: Some(SourceFormat::TextDoc),
            activity_id: "act-core-documents-fts".to_string(),
            activity_name: "Indeksasi Full-Text Search Dokumen Regulasi & EPSS".to_string(),
            ..Self::snapshot()
        }
    }

    pub fn dssd() -> Self {
        Self {
            kind: IngestKind::Dssd,
            source: "all".to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: "act-dssd-sipd-6102-bulk".to_string(),
            activity_name: "Bulk Ingest DSSD SIPD e-Walidata Mempawah (6102)".to_string(),
            collector_entity_id: "kab-6102-walidata".to_string(),
            tier: GovernanceTier::Kabkot,
            ..Self::snapshot()
        }
    }

    pub fn ckan_sync() -> Self {
        Self::ckan_sync_mode("metadata")
    }

    pub fn ckan_sync_mode(mode: &str) -> Self {
        Self {
            kind: IngestKind::CkanSync,
            source: mode.to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: "act-sync-ckan-live".to_string(),
            activity_name: format!("Sinkronisasi Terjadwal Bank Oneda CKAN 23 OPD ({mode})"),
            collector_entity_id: "kab-6102-walidata".to_string(),
            tier: GovernanceTier::Opd,
            ..Self::snapshot()
        }
    }

    pub fn ckan_kalbar_sync(spec: &str) -> Self {
        Self {
            kind: IngestKind::CkanKalbarSync,
            source: spec.to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: "act-sync-ckan-kalbar".to_string(),
            activity_name: "Sinkronisasi Terjadwal Portal Satu Data Prov. Kalbar (14 Kab/Kota)"
                .to_string(),
            collector_entity_id: "prov-61-walidata".to_string(),
            tier: GovernanceTier::Provinsi,
            ref_area_code: "6100".to_string(),
            ..Self::snapshot()
        }
    }

    pub fn djpk_sync(year: i32) -> Self {
        Self {
            kind: IngestKind::DjpkSync,
            source: year.to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: format!("act-sync-djpk-{year}"),
            activity_name: format!("Sinkronisasi Terjadwal SIKD DJPK TA {year}"),
            collector_entity_id: "nat-fiscal-authority".to_string(),
            tier: GovernanceTier::Kabkot,
            ..Self::snapshot()
        }
    }

    pub fn djpk_sync_all() -> Self {
        Self {
            kind: IngestKind::DjpkSync,
            source: "all".to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: "act-sync-djpk-all-years".to_string(),
            activity_name: "Sinkronisasi Terjadwal SIKD DJPK Semua Tahun (2020-terkini)".to_string(),
            collector_entity_id: "nat-fiscal-authority".to_string(),
            tier: GovernanceTier::Kabkot,
            ..Self::snapshot()
        }
    }

    pub fn bps_sync() -> Self {
        Self::bps_sync_scope("strategic:all")
    }

    pub fn bps_sync_scope(spec: &str) -> Self {
        Self {
            kind: IngestKind::BpsSync,
            source: spec.to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: "act-sync-bps-live".to_string(),
            activity_name: format!("Sinkronisasi Terjadwal WebAPI BPS ({spec})"),
            collector_entity_id: "kab-6102-bps".to_string(),
            tier: GovernanceTier::Kabkot,
            ..Self::snapshot()
        }
    }

    pub fn bps_national_sync() -> Self {
        Self {
            kind: IngestKind::BpsNationalSync,
            source: "2020:latest".to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: "act-bps-ri-nasional-makro-live".to_string(),
            activity_name: "Auto-Sync Indikator Makro & Kesejahteraan Nasional BPS RI (0000)".to_string(),
            collector_entity_id: "nat-bps-ri".to_string(),
            tier: GovernanceTier::Nasional,
            ref_area_code: "0000".to_string(),
            ..Self::snapshot()
        }
    }

    pub fn sp2kp_sync(pasar_id: u32, lookback_days: i64) -> Self {
        Self {
            kind: IngestKind::Sp2kpSync,
            source: format!("{pasar_id}:{lookback_days}"),
            format: Some(SourceFormat::ApiJson),
            activity_id: format!("act-sync-sp2kp-pasar-{pasar_id}"),
            activity_name: format!("Auto-Sync Harian SP2KP Pasar {pasar_id} (H-{lookback_days})"),
            collector_entity_id: "kab-6102-disperindagnaker".to_string(),
            tier: GovernanceTier::Kabkot,
            ..Self::snapshot()
        }
    }

    pub fn release_watch() -> Self {
        Self {
            kind: IngestKind::ReleaseWatch,
            source: "all".to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: "act-watch-external-releases".to_string(),
            activity_name: "Sensor Rilis Berkala (UMK Disnakertrans & BRS/Publikasi BPS)".to_string(),
            collector_entity_id: "kab-6102-bps".to_string(),
            tier: GovernanceTier::Kabkot,
            ..Self::snapshot()
        }
    }

    pub fn fx_monetary_sync(from_year: i32) -> Self {
        Self {
            kind: IngestKind::FxMonetarySync,
            source: from_year.to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: sin_core::FX_MONETARY_ACTIVITY_ID.to_string(),
            activity_name: "Auto-Sync Kurs USD/IDR & SGD/IDR (ECB) + BI-Rate & REER (BIS SDMX)".to_string(),
            collector_entity_id: "nat-central-bank".to_string(),
            tier: GovernanceTier::Nasional,
            ref_area_code: "0000".to_string(),
            ..Self::snapshot()
        }
    }

    pub fn commodity_sync(from_year: i32) -> Self {
        Self {
            kind: IngestKind::CommoditySync,
            source: from_year.to_string(),
            format: Some(SourceFormat::Excel),
            activity_id: sin_core::COMMODITY_ACTIVITY_ID.to_string(),
            activity_name: "Auto-Sync Harga Komoditas Global (World Bank Pink Sheet)".to_string(),
            collector_entity_id: "int-worldbank".to_string(),
            tier: GovernanceTier::Nasional,
            ref_area_code: "0000".to_string(),
            ..Self::snapshot()
        }
    }

    pub fn climate_sync(from_year: i32) -> Self {
        Self {
            kind: IngestKind::ClimateSync,
            source: from_year.to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: sin_core::CLIMATE_ACTIVITY_ID.to_string(),
            activity_name: "Auto-Sync Iklim ENSO (NOAA), Hujan Mempawah (Open-Meteo), & BMKG 9 Kecamatan".to_string(),
            collector_entity_id: "nat-bmkg".to_string(),
            tier: GovernanceTier::Kabkot,
            ref_area_code: "6104".to_string(),
            ..Self::snapshot()
        }
    }

    pub fn worldbank_asean_sync(from_year: i32) -> Self {
        Self {
            kind: IngestKind::WorldBankAseanSync,
            source: from_year.to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: sin_core::WB_ASEAN_ACTIVITY_ID.to_string(),
            activity_name: "Auto-Sync Pembanding Makro ASEAN-5 (World Bank WDI v2)".to_string(),
            collector_entity_id: "int-worldbank".to_string(),
            tier: GovernanceTier::Nasional,
            ref_area_code: "0000".to_string(),
            ..Self::snapshot()
        }
    }

    pub fn dtsen_sync(force: bool) -> Self {
        Self {
            kind: IngestKind::DtsenSync,
            source: if force { "force" } else { "inc" }.to_string(),
            format: Some(SourceFormat::Excel),
            activity_id: sin_core::DTSEN_ACTIVITY_ID.to_string(),
            activity_name: "Auto-Sync Dashboard DTSEN Desil 1 Kemenko PM (67 Desa Mempawah + Kalbar + Nasional)".to_string(),
            collector_entity_id: "nat-kemenko-pm".to_string(),
            tier: GovernanceTier::Nasional,
            ref_area_code: "6104".to_string(),
            ..Self::snapshot()
        }
    }

    pub fn external_all_sync() -> Self {
        Self {
            kind: IngestKind::ExternalAllSync,
            source: "all".to_string(),
            format: Some(SourceFormat::ApiJson),
            activity_id: "act-external-all-sync".to_string(),
            activity_name: "Auto-Sync Semua Sumber Eksternal (FX/BI-Rate, Komoditas, Iklim, ASEAN-5)".to_string(),
            collector_entity_id: "nat-central-bank".to_string(),
            tier: GovernanceTier::Nasional,
            ref_area_code: "0000".to_string(),
            ..Self::snapshot()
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
            IngestKind::Docs => ingest_core_documents(store, &runtime.repo_root, self.dry_run)
                .await
                .map_err(map_sin_error),
            IngestKind::Dssd => {
                let include_zeros = !self.source.eq_ignore_ascii_case("non_zero_only");
                ingest_dssd_catalog(store, &runtime.repo_root, include_zeros, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::BpsSync => {
                let api_key = std::env::var("BPS_WEBAPI_KEY").unwrap_or_default();
                let current_yr = chrono::Utc::now().year();
                // Supports `6104:all`, `all:all`, `strategic:all`, `2024:2026`, or `scope:from:to`
                let parts: Vec<&str> = self.source.split(':').collect();
                let (scope, first_yr, last_yr, all_years) = if parts.len() >= 3 {
                    let is_all = parts.get(3).map(|s| *s == "all").unwrap_or(false);
                    (
                        BpsSyncScope::parse(parts[0]).unwrap_or(BpsSyncScope::Strategic),
                        parts[1].parse::<i32>().unwrap_or(2015),
                        parts[2].parse::<i32>().unwrap_or(current_yr),
                        is_all,
                    )
                } else if parts.len() == 2 {
                    if parts[1].eq_ignore_ascii_case("all") {
                        (
                            BpsSyncScope::parse(parts[0]).unwrap_or(BpsSyncScope::Strategic),
                            2010,
                            current_yr,
                            true,
                        )
                    } else if let (Ok(a), Ok(b)) = (parts[0].parse::<i32>(), parts[1].parse::<i32>()) {
                        (BpsSyncScope::Strategic, a, b, false)
                    } else {
                        (
                            BpsSyncScope::parse(parts[0]).unwrap_or(BpsSyncScope::Strategic),
                            2015,
                            current_yr,
                            true,
                        )
                    }
                } else if !self.source.trim().is_empty() {
                    (
                        BpsSyncScope::parse(&self.source).unwrap_or(BpsSyncScope::Strategic),
                        2010,
                        current_yr,
                        true,
                    )
                } else {
                    (BpsSyncScope::Strategic, 2015, current_yr, true)
                };
                sync_bps_with_options(
                    store,
                    &runtime.repo_root,
                    &api_key,
                    scope,
                    first_yr,
                    last_yr,
                    all_years,
                    false,
                    None,
                    self.dry_run,
                )
                .await
                .map_err(map_sin_error)
            }
            IngestKind::BpsNationalSync => {
                let api_key = std::env::var("BPS_WEBAPI_KEY").unwrap_or_default();
                let current_yr = chrono::Utc::now().year();
                let parts: Vec<&str> = self.source.split(':').collect();
                let first_yr = parts
                    .first()
                    .and_then(|s| s.parse::<i32>().ok())
                    .unwrap_or(2020);
                let last_yr = parts
                    .get(1)
                    .and_then(|s| s.parse::<i32>().ok())
                    .unwrap_or(current_yr);
                sync_bps_national_live(store, &runtime.repo_root, &api_key, first_yr, last_yr, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::DjpkSync => {
                let cur_yr = chrono::Utc::now().year();
                if self.source.trim().eq_ignore_ascii_case("all") {
                    sync_djpk_all_years(store, &runtime.repo_root, 2020, cur_yr, false, self.dry_run)
                        .await
                        .map_err(map_sin_error)
                } else {
                    let year = self
                        .source
                        .trim()
                        .parse::<i32>()
                        .unwrap_or(cur_yr);
                    sync_djpk_live(store, &runtime.repo_root, year, self.dry_run)
                        .await
                        .map_err(map_sin_error)
                }
            }
            IngestKind::CkanSync => {
                let mode = if self.source.starts_with("ckan://") || self.source.trim().is_empty() {
                    CkanSyncMode::Metadata
                } else {
                    CkanSyncMode::parse(&self.source).unwrap_or(CkanSyncMode::Latest)
                };
                sync_ckan_with_options(store, &runtime.repo_root, mode, false, None, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::CkanKalbarSync => {
                // Spec format: `<limit>|<force|inc>|<optional_query>` or plain `<limit>` / empty
                let parts: Vec<&str> = self.source.splitn(3, '|').collect();
                let limit = parts
                    .first()
                    .and_then(|s| s.trim().parse::<usize>().ok())
                    .filter(|n| *n > 0)
                    .unwrap_or(25);
                let force = parts
                    .get(1)
                    .map(|s| s.trim().eq_ignore_ascii_case("force"))
                    .unwrap_or(false);
                let query = parts
                    .get(2)
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned);
                sync_ckan_kalbar(
                    store,
                    &KalbarCkanSyncOptions {
                        query,
                        limit,
                        force,
                        dry_run: self.dry_run,
                    },
                )
                .await
                .map_err(map_sin_error)
            }
            IngestKind::Sp2kpSync => {
                let parts: Vec<&str> = self.source.split(':').collect();
                let pasar_id = parts
                    .first()
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(DEFAULT_SP2KP_PASAR_ID);
                let lookback_days = parts
                    .get(1)
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(7);
                sync_sp2kp_live(store, pasar_id, lookback_days, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::ReleaseWatch => watch_external_releases(store, self.dry_run)
                .await
                .map_err(map_sin_error),
            IngestKind::FxMonetarySync => {
                let from_yr = self.source.trim().parse::<i32>().unwrap_or(2020);
                sync_fx_monetary_live(store, &runtime.repo_root, from_yr, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::CommoditySync => {
                let from_yr = self.source.trim().parse::<i32>().unwrap_or(2015);
                sync_commodities_live(store, &runtime.repo_root, from_yr, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::ClimateSync => {
                let from_yr = self.source.trim().parse::<i32>().unwrap_or(2018);
                sync_climate_live(store, &runtime.repo_root, from_yr, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::WorldBankAseanSync => {
                let from_yr = self.source.trim().parse::<i32>().unwrap_or(2015);
                sync_worldbank_asean_live(store, &runtime.repo_root, from_yr, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::DtsenSync => {
                let force = self.source.trim().eq_ignore_ascii_case("force");
                sync_dtsen_live(store, &runtime.repo_root, force, self.dry_run)
                    .await
                    .map_err(map_sin_error)
            }
            IngestKind::ExternalAllSync => sync_external_all_live(store, &runtime.repo_root, self.dry_run)
                .await
                .map_err(map_sin_error),
            IngestKind::YoutubeTranscript => {
                let gw_url = std::env::var("YT_GATEWAY_URL")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| DEFAULT_YT_GATEWAY_URL.to_string());
                let gw_key = std::env::var("YT_GATEWAY_API_KEY")
                    .ok()
                    .filter(|s| !s.trim().is_empty());
                let req = YoutubeIngestRequest {
                    video_url_or_id: self.source.clone(),
                    gateway_url: gw_url,
                    gateway_api_key: gw_key,
                    languages: "id".to_string(),
                    collector_entity_id: self.collector_entity_id.clone(),
                    tier: self.tier,
                    ref_area_code: self.ref_area_code.clone(),
                    executor_mode: self.executor_mode.clone(),
                    dry_run: self.dry_run,
                };
                ingest_youtube_transcript(store, &runtime.repo_root, &req)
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

#[job(queue = "ingest", timeout = 45.minutes(), tries = 2, backoff = 30.seconds())]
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
