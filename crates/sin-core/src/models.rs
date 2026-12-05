use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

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
        } else if lower.ends_with(".geojson") {
            Ok(Self::GeoJson)
        } else if lower.ends_with(".json") {
            Ok(Self::ApiJson)
        } else {
            Err(SinError::Validation(format!(
                "tidak dapat mendeteksi format berkas dari `{path}`; tentukan --format (csv, excel, pdf, api_json, sdmx, geojson)"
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
    pub dimensions: Value,
    pub attributes: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ObservationRecord {
    pub obs_id: String,
    pub ingestion_run_id: String,
    pub indicator_id: String,
    pub indicator_name: String,
    pub ref_area_code: String,
    pub ref_area_tier: String,
    pub time_period: String,
    pub obs_value: Option<f64>,
    pub obs_value_text: Option<String>,
    pub unit: String,
    pub dimensions: Value,
    pub attributes: Value,
    pub collector_entity_id: String,
    pub source_format: String,
    pub artifact_sha256: String,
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
pub struct QueryFilter {
    pub indicator_id: Option<String>,
    pub ref_area_code: Option<String>,
    pub ref_area_tier: Option<GovernanceTier>,
    pub time_period: Option<String>,
    pub collector_entity_id: Option<String>,
    /// Flexible PostgreSQL JSONB containment filter (`dimensions @> $filter::jsonb`).
    pub dimension_filter: Option<Value>,
    pub limit: i64,
    pub with_context: bool,
    pub with_quality: bool,
}

impl Default for QueryFilter {
    fn default() -> Self {
        Self {
            indicator_id: None,
            ref_area_code: None,
            ref_area_tier: None,
            time_period: None,
            collector_entity_id: None,
            dimension_filter: None,
            limit: 100,
            with_context: true,
            with_quality: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct QueryResult {
    pub count: usize,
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

const FORBIDDEN_PII_KEYS: &[&str] = &[
    "nik",
    "no_kk",
    "nama_kk",
    "nama_lengkap",
    "nama_usaha_bang",
    "alamat_rinci",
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
                if FORBIDDEN_PII_KEYS.iter().any(|bad| lower == *bad || lower.ends_with("_by_user")) {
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
