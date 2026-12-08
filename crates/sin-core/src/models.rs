use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::error::{SinError, SinResult};

/// Administrative / institutional governance tier from village to national level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GovernanceTier {
    Desa,
    Kecamatan,
    Opd,
    Kabkot,
    Provinsi,
    Nasional,
}

impl GovernanceTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Desa => "desa",
            Self::Kecamatan => "kecamatan",
            Self::Opd => "opd",
            Self::Kabkot => "kabkot",
            Self::Provinsi => "provinsi",
            Self::Nasional => "nasional",
        }
    }

    pub fn parse(raw: &str) -> SinResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "desa" | "kelurahan" | "desa-kelurahan" => Ok(Self::Desa),
            "kecamatan" | "kec" => Ok(Self::Kecamatan),
            "opd" | "dinas" | "skpd" => Ok(Self::Opd),
            "kabkot" | "kabupaten" | "kota" | "kabupaten-kota" => Ok(Self::Kabkot),
            "provinsi" | "prov" => Ok(Self::Provinsi),
            "nasional" | "pusat" => Ok(Self::Nasional),
            other => Err(SinError::Validation(format!(
                "tier tidak dikenal `{other}` (pilih: desa, kecamatan, opd, kabkot, provinsi, nasional)"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SourceFormat {
    Csv,
    Excel,
    Pdf,
    ApiJson,
    Sdmx,
    GeoJson,
    TextDoc,
    Snapshot,
}

impl SourceFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Excel => "excel",
            Self::Pdf => "pdf",
            Self::ApiJson => "api_json",
            Self::Sdmx => "sdmx",
            Self::GeoJson => "geojson",
            Self::TextDoc => "text_doc",
            Self::Snapshot => "snapshot",
        }
    }

    pub fn detect_from_path(path: &str) -> SinResult<Self> {
        let lower = path.to_ascii_lowercase();
        if lower.ends_with(".csv") || lower.ends_with(".tsv") {
            Ok(Self::Csv)
        } else if lower.ends_with(".xlsx")
            || lower.ends_with(".xls")
            || lower.ends_with(".ods")
            || lower.ends_with(".xlsb")
        {
            Ok(Self::Excel)
        } else if lower.ends_with(".pdf") {
            Ok(Self::Pdf)
        } else if lower.ends_with(".md") || lower.ends_with(".txt") {
            Ok(Self::TextDoc)
        } else if lower.ends_with(".geojson") {
            Ok(Self::GeoJson)
        } else if lower.ends_with(".json") {
            Ok(Self::ApiJson)
        } else {
            Err(SinError::Validation(format!(
                "tidak dapat mendeteksi format berkas dari `{path}`; tentukan --format (csv, excel, pdf, md/txt, api_json, sdmx, geojson)"
            )))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DataClassification {
    Terbuka,
    Terbatas,
    Tertutup,
}

impl DataClassification {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Terbuka => "TERBUKA",
            Self::Terbatas => "TERBATAS",
            Self::Tertutup => "TERTUTUP",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ActorRecord {
    pub entity_id: String,
    pub display_name: String,
    pub tier: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GeoUnitInput {
    pub geo_id: String,
    pub kemendagri_code: Option<String>,
    pub bps_code: String,
    pub name: String,
    pub tier: GovernanceTier,
    pub parent_geo_id: Option<String>,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub replaced_by: Option<String>,
    pub aliases: Value,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GeoUnitRecord {
    pub geo_id: String,
    pub kemendagri_code: Option<String>,
    pub bps_code: String,
    pub name: String,
    pub tier: String,
    pub parent_geo_id: Option<String>,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub replaced_by: Option<String>,
    pub aliases: Value,
    pub metadata: Value,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StatisticalActivityInput {
    pub activity_id: String,
    pub name: String,
    pub collector_entity_id: String,
    pub tier: GovernanceTier,
    pub romantik_code: Option<String>,
    pub arc_schedule: Option<String>,
    pub gsbpm_scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RawArtifactRecord {
    pub artifact_id: String,
    pub activity_id: String,
    pub collector_entity_id: String,
    pub tier: String,
    pub source_format: String,
    pub source_uri: String,
    pub sha256: String,
    pub byte_size: i64,
    pub collected_at: String,
    pub fetched_at: String,
    pub classification: String,
    pub metadata_json: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IngestionRunRecord {
    pub run_id: String,
    pub artifact_id: String,
    pub executor_mode: String,
    pub ingestor_name: String,
    pub skill_version: Option<String>,
    pub git_commit: Option<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub status: String,
    pub rows_ingested: i64,
    pub rows_rejected: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ObservationInput {
    pub indicator_id: String,
    pub indicator_name: String,
    pub ref_area_code: String,
    pub ref_area_tier: GovernanceTier,
    pub time_period: String,
    pub obs_value: Option<f64>,
    pub obs_value_text: Option<String>,
    pub unit: String,
    #[serde(default)]
    pub obs_status: Option<String>,
    #[serde(default)]
    pub rse_pct: Option<f64>,
    #[serde(default)]
    pub ci_lower: Option<f64>,
    #[serde(default)]
    pub ci_upper: Option<f64>,
    #[serde(default)]
    pub sample_n: Option<i64>,
    #[serde(default)]
    pub reliability_grade: Option<String>,
    pub dimensions: Value,
    pub attributes: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ObservationRecord {
    pub obs_id: String,
    pub series_key: String,
    pub ingestion_run_id: String,
    pub indicator_id: String,
    pub indicator_name: String,
    pub ref_area_code: String,
    pub ref_area_tier: String,
    pub time_period: String,
    pub obs_value: Option<f64>,
    pub obs_value_text: Option<String>,
    pub unit: String,
    pub obs_status: String,
    pub rse_pct: Option<f64>,
    pub ci_lower: Option<f64>,
    pub ci_upper: Option<f64>,
    pub sample_n: Option<i64>,
    pub reliability_grade: Option<String>,
    pub revision_no: i32,
    pub is_current: bool,
    pub superseded_by: Option<String>,
    pub valid_from: String,
    pub valid_to: Option<String>,
    pub dimensions: Value,
    pub attributes: Value,
    pub collector_entity_id: String,
    pub source_format: String,
    pub source_uri: String,
    pub artifact_sha256: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct BatchUpsertStats {
    pub inserted: usize,
    pub revised: usize,
    pub unchanged: usize,
    pub obs_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ValidationCheckInput {
    pub gsbpm_phase: String,
    pub epss_indicator_code: Option<String>,
    pub rule_name: String,
    pub passed: bool,
    pub rows_checked: i64,
    pub rows_failed: i64,
    pub detail: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ValidationCheckRecord {
    pub check_id: String,
    pub run_id: String,
    pub gsbpm_phase: String,
    pub epss_indicator_code: Option<String>,
    pub rule_name: String,
    pub passed: bool,
    pub rows_checked: i64,
    pub rows_failed: i64,
    pub error_rate: f64,
    pub detail: Value,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ExpertContextInput {
    pub indicator_id: Option<String>,
    pub ref_area_code: Option<String>,
    pub time_period: Option<String>,
    pub evidence_label: String,
    pub author_role: String,
    pub summary: String,
    pub source_ref: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ExpertContextRecord {
    pub context_id: String,
    pub indicator_id: Option<String>,
    pub ref_area_code: Option<String>,
    pub time_period: Option<String>,
    pub evidence_label: String,
    pub author_role: String,
    pub summary: String,
    pub source_ref: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeDocumentInput {
    pub artifact_id: String,
    pub collector_entity_id: String,
    pub title: String,
    pub doc_type: String,
    pub tier: GovernanceTier,
    pub ref_area_code: Option<String>,
    pub published_date: Option<String>,
    pub classification: DataClassification,
    pub source_uri: String,
    pub sha256: String,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DocumentChunkInput {
    pub chunk_index: i32,
    pub page_number: Option<i32>,
    pub section_heading: Option<String>,
    pub content: String,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KnowledgeDocumentRecord {
    pub doc_id: String,
    pub artifact_id: String,
    pub collector_entity_id: String,
    pub title: String,
    pub doc_type: String,
    pub tier: String,
    pub ref_area_code: Option<String>,
    pub published_date: Option<String>,
    pub classification: String,
    pub source_uri: String,
    pub sha256: String,
    pub chunks_stored: usize,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchHit {
    pub hit_type: String,
    pub id: String,
    pub title: String,
    pub snippet: String,
    pub rank: f64,
    pub collector_entity_id: Option<String>,
    pub ref_area_code: Option<String>,
    pub page_number: Option<i32>,
    pub source_ref: String,
    pub evidence_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchResult {
    pub query: String,
    pub count: usize,
    pub hits: Vec<SearchHit>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EntityLinkInput {
    pub source_type: String,
    pub source_id: String,
    pub relation_type: String,
    pub target_type: String,
    pub target_id: String,
    #[serde(default)]
    pub weight: Option<f64>,
    #[serde(default)]
    pub valid_from: Option<String>,
    #[serde(default)]
    pub valid_to: Option<String>,
    #[serde(default = "default_evidence_label")]
    pub evidence_label: String,
    #[serde(default)]
    pub source_ref: Option<String>,
    #[serde(default)]
    pub metadata: Value,
}

fn default_evidence_label() -> String {
    "data-publik".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EntityLinkRecord {
    pub link_id: String,
    pub source_type: String,
    pub source_id: String,
    pub relation_type: String,
    pub target_type: String,
    pub target_id: String,
    pub weight: Option<f64>,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub evidence_label: String,
    pub source_ref: Option<String>,
    pub metadata: Value,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GraphQueryResult {
    pub node_filter: Option<String>,
    pub relation_filter: Option<String>,
    pub count: usize,
    pub links: Vec<EntityLinkRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct QueryFilter {
    pub indicator_id: Option<String>,
    /// Optional prefix filter on `indicator_id` (e.g. `sp2kp.`, `nat.`, `bps.6104.`).
    #[serde(default)]
    pub indicator_prefix: Option<String>,
    /// Optional case-insensitive free-text filter matching `indicator_id`, `indicator_name`, or `obs_value_text`.
    #[serde(default)]
    pub search_q: Option<String>,
    pub ref_area_code: Option<String>,
    pub ref_area_tier: Option<GovernanceTier>,
    pub time_period: Option<String>,
    /// Optional inclusive lower bound on `time_period` (e.g. `2024-01-01` or `2020`).
    #[serde(default)]
    pub period_from: Option<String>,
    /// Optional inclusive upper bound on `time_period` (e.g. `2026-12-31` or `2026`).
    #[serde(default)]
    pub period_to: Option<String>,
    pub collector_entity_id: Option<String>,
    /// Optional filter by `raw_artifacts.activity_id`.
    #[serde(default)]
    pub activity_id: Option<String>,
    /// Optional filter by `observations.ingestion_run_id`.
    #[serde(default)]
    pub run_id: Option<String>,
    /// Optional filter by `observations.obs_status` (e.g. `final`, `provisional`, `unavailable_zero`).
    #[serde(default)]
    pub obs_status: Option<String>,
    /// Flexible PostgreSQL JSONB containment filter (`dimensions @> $filter::jsonb`).
    pub dimension_filter: Option<Value>,
    /// Flexible PostgreSQL JSONB containment filter (`attributes @> $attr::jsonb`).
    #[serde(default)]
    pub attribute_filter: Option<Value>,
    /// Canonical SDMX 3.0 semantic facet filter (`attributes->'facets' @> $facet::jsonb`),
    /// e.g. `{"price_basis":"ADHK","frequency":"quarterly"}`.
    #[serde(default)]
    pub facet_filter: Option<Value>,
    /// Optional bitemporal timestamp (RFC3339) to query historical values AS OF a specific moment.
    pub as_of: Option<String>,
    /// Set true to return all historical revisions instead of only `is_current = TRUE`.
    pub include_history: bool,
    /// Set true to exclude rows carrying any `attributes.data_quality_flags` warning.
    #[serde(default)]
    pub exclude_flagged: bool,
    /// Optional filter to return only rows carrying a specific `attributes.data_quality_flags` tag.
    #[serde(default)]
    pub quality_flag: Option<String>,
    /// Opaque base64url keyset cursor returned by a previous page (`next_cursor`).
    #[serde(default)]
    pub cursor: Option<String>,
    pub limit: i64,
    pub with_context: bool,
    pub with_quality: bool,
}

impl Default for QueryFilter {
    fn default() -> Self {
        Self {
            indicator_id: None,
            indicator_prefix: None,
            search_q: None,
            ref_area_code: None,
            ref_area_tier: None,
            time_period: None,
            period_from: None,
            period_to: None,
            collector_entity_id: None,
            activity_id: None,
            run_id: None,
            obs_status: None,
            dimension_filter: None,
            attribute_filter: None,
            facet_filter: None,
            as_of: None,
            include_history: false,
            exclude_flagged: false,
            quality_flag: None,
            cursor: None,
            limit: 100,
            with_context: true,
            with_quality: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct QueryResult {
    pub count: usize,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub next_page: Option<String>,
    pub observations: Vec<ObservationRecord>,
    pub expert_contexts: Vec<ExpertContextRecord>,
    pub validation_checks: Vec<ValidationCheckRecord>,
    pub next_actions: Vec<String>,
}

/// Complete W3C PROV-O end-to-end lineage chain from observation back to data collector.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ProvenanceTrace {
    pub observation: ObservationRecord,
    pub ingestion_run: IngestionRunRecord,
    pub raw_artifact: RawArtifactRecord,
    pub activity_name: String,
    pub collector_entity_id: String,
    pub collector_display_name: String,
    pub collector_tier: String,
    pub validation_checks: Vec<ValidationCheckRecord>,
    pub expert_contexts: Vec<ExpertContextRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EpssQualitySummary {
    pub epss_indicator_code: String,
    pub checks_total: i64,
    pub checks_passed: i64,
    pub pass_rate: f64,
    pub rows_checked: i64,
    pub rows_failed: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct QualityReport {
    pub total_runs: i64,
    pub total_observations: i64,
    pub total_checks: i64,
    pub passed_checks: i64,
    pub overall_pass_rate: f64,
    pub by_epss_indicator: Vec<EpssQualitySummary>,
    pub recent_failures: Vec<ValidationCheckRecord>,
    pub next_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DeckReactionInput {
    pub role: String,
    pub forum: String,
    pub makes_sense: String,
    pub useful: String,
    pub requested_addition: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DeckReactionRecord {
    pub reaction_id: String,
    pub role: String,
    pub forum: String,
    pub makes_sense: String,
    pub useful: String,
    pub requested_addition: Option<String>,
    pub created_at: String,
}

/// Per-source last_update watermark input used by incremental change detection across BPS, CKAN, DSSD, DJPK, YouTube, and repo docs.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourceWatermarkInput {
    pub source_key: String,
    pub source_family: String,
    pub source_name: String,
    pub source_uri: String,
    pub collector_entity_id: String,
    pub tier: GovernanceTier,
    pub check_method: String,
    pub upstream_last_modified: Option<String>,
    pub upstream_etag: Option<String>,
    pub content_sha256: Option<String>,
    pub latest_data_period: Option<String>,
    pub records_count: i64,
    pub check_status: String,
    pub changed: bool,
    pub ingested: bool,
    pub last_error: Option<String>,
    pub metadata: Value,
}

/// Persisted per-source watermark & freshness state (`source_watermarks` table #16).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourceWatermarkRecord {
    pub source_key: String,
    pub source_family: String,
    pub source_name: String,
    pub source_uri: String,
    pub collector_entity_id: String,
    pub tier: String,
    pub check_method: String,
    pub upstream_last_modified: Option<String>,
    pub upstream_etag: Option<String>,
    pub content_sha256: Option<String>,
    pub latest_data_period: Option<String>,
    pub records_count: i64,
    pub check_status: String,
    pub last_checked_at: String,
    pub last_changed_at: Option<String>,
    pub last_ingested_at: Option<String>,
    pub last_error: Option<String>,
    pub metadata: Value,
    #[serde(default = "default_lifecycle_class")]
    pub lifecycle_class: String,
    #[serde(default)]
    pub max_stale_days: Option<i32>,
}

fn default_lifecycle_class() -> String {
    "live_periodic".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourceFamilySummary {
    pub source_family: String,
    pub total_sources: i64,
    pub updated_count: i64,
    pub unchanged_count: i64,
    pub error_count: i64,
    pub skipped_pii_count: i64,
    pub total_records: i64,
    pub max_upstream_last_modified: Option<String>,
    pub latest_checked_at: Option<String>,
    pub latest_ingested_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourcesFreshnessReport {
    pub schema_version: String,
    pub total_sources: i64,
    pub families: Vec<SourceFamilySummary>,
    pub sources: Vec<SourceWatermarkRecord>,
    pub next_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourceCheckItem {
    pub source_family: String,
    pub source_key: String,
    pub check_method: String,
    pub status: String,
    pub upstream_last_modified: Option<String>,
    pub stored_last_modified: Option<String>,
    pub needs_ingest: bool,
    pub items_checked: usize,
    pub items_needing_update: usize,
    pub detail: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourcesCheckReport {
    pub schema_version: String,
    pub checked_at: String,
    pub total_families_checked: usize,
    pub families_needing_update: usize,
    pub checks: Vec<SourceCheckItem>,
    pub next_actions: Vec<String>,
}

/// Per-source-family completeness & last_update mechanism audit row (`sin sources completeness`).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourceCompletenessFamilyRow {
    pub source_family: String,
    pub display_name: String,
    pub expected_sources: i64,
    pub tracked_sources: i64,
    pub complete_sources: i64,
    pub error_sources: i64,
    pub pii_blocked_sources: i64,
    pub coverage_pct: f64,
    pub all_years_policy: String,
    pub min_period: Option<String>,
    pub max_period: Option<String>,
    pub distinct_periods_count: i64,
    pub periods_covered: Vec<String>,
    pub observations_current: i64,
    pub has_last_update_mechanism: bool,
    pub last_update_mechanism: String,
    pub sources_with_upstream_timestamp: i64,
    pub latest_upstream_last_modified: Option<String>,
    pub latest_checked_at: Option<String>,
    pub latest_ingested_at: Option<String>,
    pub missing_or_error_sample: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourcesCompletenessReport {
    pub schema_version: String,
    pub generated_at: String,
    pub overall_completeness_pct: f64,
    pub all_sources_have_last_update_check: bool,
    pub total_observations_current: i64,
    pub total_watermarks: i64,
    pub distinct_periods_global: Vec<String>,
    pub families: Vec<SourceCompletenessFamilyRow>,
    pub next_actions: Vec<String>,
}

/// Deterministically normalize a JSON value with recursively sorted object keys
/// so identical dimension sets always produce the exact same `series_key` hash.
fn canonicalize_json(val: &Value) -> Value {
    match val {
        Value::Object(map) => {
            let sorted: BTreeMap<&String, Value> = map
                .iter()
                .map(|(k, v)| (k, canonicalize_json(v)))
                .collect();
            let mut out = serde_json::Map::new();
            for (k, v) in sorted {
                out.insert(k.clone(), v);
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(canonicalize_json).collect()),
        other => other.clone(),
    }
}

/// Compute a stable SHA-256 natural key for an SDMX+ observation series
/// (`indicator_id | ref_area_code | time_period | canonical_dimensions_json`)
/// enabling idempotent re-ingestion and bitemporal revision tracking.
pub fn canonical_series_key(
    indicator_id: &str,
    ref_area_code: &str,
    time_period: &str,
    dimensions: &Value,
) -> String {
    let canonical_dims = serde_json::to_string(&canonicalize_json(dimensions))
        .unwrap_or_else(|_| "{}".to_string());
    let mut hasher = Sha256::new();
    hasher.update(indicator_id.trim().as_bytes());
    hasher.update(b"|");
    hasher.update(ref_area_code.trim().as_bytes());
    hasher.update(b"|");
    hasher.update(time_period.trim().as_bytes());
    hasher.update(b"|");
    hasher.update(canonical_dims.as_bytes());
    hex::encode(hasher.finalize())
}

const FORBIDDEN_PII_KEYS: &[&str] = &[
    "nik",
    "no_ktp",
    "no_kk",
    "nokk",
    "nama_kk",
    "nama_lengkap",
    "nama_penduduk",
    "nama_kepala_keluarga",
    "nama_usaha_bang",
    "alamat_rinci",
    "alamat_lengkap",
    "no_hp",
    "no_telepon",
    "created_by_user",
    "verifikasi_by_user",
];

const FORBIDDEN_SECRET_TOKENS: &[&str] = &[
    "ghp_",
    "gho_",
    "ghu_",
    "github_pat_",
    "-----BEGIN ",
];

/// Hard privacy & secret guardrail (`EA-02` / `RISK-05` / `RISK-09`):
/// blocks BNBA/PII fields or raw credentials from ever entering Zona 2 central DB.
pub fn assert_no_bnba_or_secret(value: &Value, context_label: &str) -> SinResult<()> {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let lower = k.to_ascii_lowercase();
                if FORBIDDEN_PII_KEYS
                    .iter()
                    .any(|bad| lower == *bad || lower.ends_with("_by_user"))
                {
                    return Err(SinError::PolicyBlocked(format!(
                        "kolom PII/BNBA terlarang `{k}` terdeteksi pada {context_label}; data mikro individu wajib tetap di Enklave Zona 1 (EA-02)"
                    )));
                }
                assert_no_bnba_or_secret(v, context_label)?;
            }
        }
        Value::Array(arr) => {
            for item in arr {
                assert_no_bnba_or_secret(item, context_label)?;
            }
        }
        Value::String(s) => {
            for token in FORBIDDEN_SECRET_TOKENS {
                if s.contains(token) {
                    return Err(SinError::PolicyBlocked(format!(
                        "pola kredensial sensitif (`{token}`) terdeteksi pada {context_label} (RISK-09)"
                    )));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// Canonical placeholder tokens that MUST NOT satisfy provenance source requirements.
pub const FORBIDDEN_SOURCE_PLACEHOLDERS: &[&str] = &[
    "-",
    "unknown",
    "n/a",
    "na",
    "null",
    "none",
    "tbd",
    "placeholder",
    "dummy",
    "unset",
];

/// Hard provenance & portability guardrail (`SAN-09` + `SAN-16`):
/// requires every persisted artifact, document, expert context, graph link, watermark,
/// and jurisdiction basis to carry a non-empty, non-placeholder, portable source reference.
pub fn validate_required_source<'a>(field_label: &str, raw: &'a str) -> SinResult<&'a str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(SinError::Validation(format!(
            "`{field_label}` wajib diisi dan tidak boleh kosong (invarian provenans 100%)"
        )));
    }
    let lower = trimmed.to_ascii_lowercase();
    if FORBIDDEN_SOURCE_PLACEHOLDERS.contains(&lower.as_str()) {
        return Err(SinError::Validation(format!(
            "`{field_label}` tidak boleh bernilai placeholder `{trimmed}` (wajib tulis URL resmi, kode dokumen repo, atau dasar hukum nyata)"
        )));
    }
    if lower.starts_with("file://")
        || lower.starts_with("/home/")
        || lower.starts_with("/users/")
        || lower.starts_with("/root/")
        || lower.starts_with("c:\\")
        || lower.starts_with("d:\\")
        || lower.starts_with("\\\\")
    {
        return Err(SinError::Validation(format!(
            "`{field_label}` tidak boleh memakai path mesin lokal (`{trimmed}`); gunakan URL HTTPS/API kanonik atau path relatif repo `docs/...` (SAN-09)"
        )));
    }
    Ok(trimmed)
}

#[cfg(test)]
mod tests {
    use super::validate_required_source;
    use crate::error::SinError;

    #[test]
    fn validate_required_source_accepts_institutional_and_repo_uris() {
        assert_eq!(
            validate_required_source(
                "raw_artifact.source_uri",
                "  https://webapi.bps.go.id/v1/api/list/model/data/domain/6104/var/42/key/REDACTED  "
            )
            .unwrap(),
            "https://webapi.bps.go.id/v1/api/list/model/data/domain/6104/var/42/key/REDACTED"
        );
        assert_eq!(
            validate_required_source(
                "expert_context.source_ref",
                "docs/references/03-kabupaten-kota/61.02-mempawah/rpjmd.pdf"
            )
            .unwrap(),
            "docs/references/03-kabupaten-kota/61.02-mempawah/rpjmd.pdf"
        );
        assert_eq!(
            validate_required_source("raw_artifact.source_uri", "webapi://6104/var/101").unwrap(),
            "webapi://6104/var/101"
        );
    }

    #[test]
    fn validate_required_source_rejects_empty_placeholder_and_local_paths() {
        for bad in [
            "",
            "   \t\n ",
            "-",
            "unknown",
            "UNKNOWN",
            "N/A",
            "null",
            "none",
            "TBD",
            "placeholder",
            "dummy",
            "file:///tmp/data.csv",
            "/home/user/secret.csv",
            "/Users/dev/file.xlsx",
            "/root/downloads/raw.json",
            "C:\\Users\\bps\\data.csv",
        ] {
            let err = validate_required_source("test.source_uri", bad).unwrap_err();
            assert!(
                matches!(err, SinError::Validation(_)),
                "expected Validation error for `{bad}`, got {err:?}"
            );
        }
    }
}
