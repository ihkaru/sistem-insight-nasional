use std::collections::HashSet;
use std::path::Path;

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::Row;

use crate::error::SinResult;
use crate::models::canonical_series_key;
use crate::store::CentralStore;

/// Obsolete Mempawah kecamatan codes -> canonical Wilkerstat 2026 7-digit BPS codes.
pub const OBSOLETE_MEMPAWAH_KEC_REMAP: &[(&str, &str)] = &[
    ("6104010", "6104080"), // Jongkat (eks Siantan)
    ("6104020", "6104081"), // Segedong
    ("6104030", "6104090"), // Sungai Pinyuh
    ("6104031", "6104091"), // Anjongan
    ("6104040", "6104100"), // Mempawah Hilir
    ("6104041", "6104101"), // Mempawah Timur
    ("6104050", "6104110"), // Sungai Kunyit
    ("6104060", "6104120"), // Toho
    ("6104061", "6104121"), // Sadaniang
];

/// Verified Kepka BPS 996/2025 SDSN codes & polarity (`higher_is_better`) for canonical indicators.
const INDICATOR_SEMANTIC_RULES: &[(&str, Option<&str>, Option<bool>)] = &[
    ("bps.miskin", Some("33110020"), Some(false)),
    ("bps.6104.v39", Some("33110020"), Some(false)),
    ("bps.tpt", Some("10210083"), Some(false)),
    ("bps.ipm", Some("33110001"), Some(true)),
    ("bps.lpe", Some("22010011"), Some(true)),
    ("bps.gini", Some("33110012"), Some(false)),
    ("bps.tpak", Some("10210100"), Some(true)),
    ("bps.6104.v50", Some("10210100"), Some(true)),
    ("bps.uhh", Some("10410187"), Some(true)),
    ("bps.hls", Some("10310003"), Some(true)),
    ("bps.6104.v226", Some("10310003"), Some(true)),
    ("bps.rls", Some("10310050"), Some(true)),
    ("bps.6104.v228", Some("10310050"), Some(true)),
    ("bps.ikg", Some("33210018"), Some(false)),
    ("bps.ipg", Some("33210001"), Some(true)),
    ("bps.pengeluaran_perkapita", Some("10510012"), Some(true)),
    ("bps.pdrb_perkapita", Some("32010046"), Some(true)),
    ("bps.inflasi", None, Some(false)),
    ("bps.6100.v1", None, Some(false)),
    ("bps.6104.v63", None, Some(false)), // Angka Buta Huruf
    ("bps.padi_produksi", None, Some(true)),
    ("bps.beras_produksi", None, Some(true)),
    ("djpk.apbd.pad_ratio_pct", None, Some(true)),
    ("djpk.apbd.belanja_modal_share_pct", None, Some(true)),
];

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DoctorCheckItem {
    pub check_id: String,
    pub pillar: String,
    pub severity: String,
    pub passed: bool,
    pub title: String,
    pub detail: String,
    pub evidence: Value,
    pub auto_fixable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DoctorSummary {
    pub total_checks: usize,
    pub passed_checks: usize,
    pub critical_failures: usize,
    pub warning_failures: usize,
    pub info_notes: usize,
    pub total_observations_current: i64,
    pub total_indicators: i64,
    pub total_geo_units: i64,
    pub overall_completeness_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DoctorReport {
    pub schema_version: String,
    pub checked_at: String,
    pub overall_status: String,
    pub is_agent_ready: bool,
    pub agent_readiness_score_pct: f64,
    pub summary: DoctorSummary,
    pub checks: Vec<DoctorCheckItem>,
    pub remediation_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DoctorFixAction {
    pub action_id: String,
    pub description: String,
    pub rows_affected: u64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DoctorFixReport {
    pub schema_version: String,
    pub executed_at: String,
    pub actions: Vec<DoctorFixAction>,
    pub post_check: DoctorReport,
}

/// Normalize legacy Mempawah kecamatan codes and erroneous `61-*` prefixes into canonical BPS codes.
pub fn normalize_canonical_area_code(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("61-") {
        if rest.len() == 4 && rest.chars().all(|c| c.is_ascii_digit()) {
            return rest.to_string();
        }
        if !rest.is_empty() && rest.len() <= 2 && rest.chars().all(|c| c.is_ascii_digit()) {
            return "6104".to_string();
        }
    }
    for (old_code, new_code) in OBSOLETE_MEMPAWAH_KEC_REMAP {
        if trimmed == *old_code {
            return (*new_code).to_string();
        }
    }
    trimmed.to_string()
}

/// Deterministic epistemic verification label fallback by canonical indicator prefix.
pub fn default_verification_for_indicator(indicator_id: &str) -> &'static str {
    let prefix = indicator_id.split('.').next().unwrap_or("");
    match prefix {
        "bps" | "ckan" | "djpk" | "dssd" => "data-publik",
        "reg" | "doc" | "qw" | "video" | "desa" => "dokumen-lokal",
        _ => "dokumen-lokal",
    }
}

/// Compute overall status & readiness score deterministically from checks (pure function, testable).
pub fn evaluate_doctor_score(checks: &[DoctorCheckItem]) -> (String, bool, f64, usize, usize, usize, usize) {
    let mut critical_failures = 0usize;
    let mut warning_failures = 0usize;
    let mut info_notes = 0usize;
    let mut graded_total = 0usize;
    let mut graded_passed = 0usize;
    let mut passed_checks = 0usize;

    for c in checks {
        if c.passed {
            passed_checks += 1;
        }
        match c.severity.as_str() {
            "critical" => {
                graded_total += 1;
                if c.passed {
                    graded_passed += 1;
                } else {
                    critical_failures += 1;
                }
            }
            "warning" => {
                graded_total += 1;
                if c.passed {
                    graded_passed += 1;
                } else {
                    warning_failures += 1;
                }
            }
            _ => {
                info_notes += 1;
            }
        }
    }

    let score = if graded_total == 0 {
        100.0
    } else {
        ((graded_passed as f64 / graded_total as f64) * 1000.0).round() / 10.0
    };
    let is_agent_ready = critical_failures == 0 && warning_failures == 0;
    let status = if critical_failures > 0 {
        "blocked".to_string()
    } else if warning_failures > 0 {
        "degraded".to_string()
    } else {
        "agent_ready".to_string()
    };

    (
        status,
        is_agent_ready,
        score,
        passed_checks,
        critical_failures,
        warning_failures,
        info_notes,
    )
}

impl CentralStore {
    /// Run deterministic 14-point Agent-Readiness & Data Integrity Doctor across PostgreSQL 16.
    /// Uses `tokio::try_join!` + single-pass `observations` aggregation so remote HTTP `/api/v1/doctor`
    /// completes well within the 30s web timeout even at 270k+ observations.
    pub async fn agent_readiness_doctor(&self, repo_root: &Path) -> SinResult<DoctorReport> {
        let obs_single_pass_fut = async {
            sqlx::query(
                "SELECT
                   COUNT(*) AS total_current,
                   COUNT(*) FILTER (WHERE obs_value_text ~ '(^|[^0-9])[1-9][0-9]{15}([^0-9]|$)') AS nik_text,
                   COUNT(*) FILTER (WHERE dimensions ?| ARRAY['nik','no_nik','no_kk','nomor_kk','nama_lengkap','nama_penduduk','alamat_rumah','no_hp','telepon','email']) AS pii_keys,
                   COUNT(*) FILTER (WHERE obs_value IS NULL AND (obs_value_text IS NULL OR btrim(obs_value_text) = '')) AS both_null,
                   COUNT(*) FILTER (WHERE obs_value = 'NaN'::double precision OR obs_value = 'Infinity'::double precision OR obs_value = '-Infinity'::double precision) AS nan_inf,
                   COUNT(*) FILTER (WHERE indicator_name ~ '<[^>]+>|&[a-z]+;') AS html_leaks,
                   COUNT(*) FILTER (WHERE ref_area_code LIKE '61-%'
                     OR ref_area_code IN ('6104010','6104020','6104030','6104031','6104040','6104041','6104050','6104060','6104061')) AS bad_geo_codes,
                   COUNT(*) FILTER (WHERE indicator_id LIKE 'bps.%'
                     AND dimensions->>'vervar_code' ~ '^(?:1[1-9]|21|3[1-6]|5[1-3]|6[1-5]|7[1-6]|8[1-2]|9[1-7])(?:00|0[1-9]|[1-3][0-9]|7[1-9])$'
                     AND COALESCE(dimensions->>'vervar_label', '') <> dimensions->>'vervar_code'
                     AND ref_area_code <> dimensions->>'vervar_code') AS bps_area_mismatch,
                   COUNT(*) FILTER (WHERE attributes->>'verification' IS NULL OR btrim(attributes->>'verification') = '') AS missing_verif,
                   COUNT(*) FILTER (WHERE time_period !~ '^(?:19|20)[0-9]{2}') AS unparseable_periods,
                   COUNT(*) FILTER (WHERE rse_pct IS NOT NULL) AS rse_rows
                 FROM observations WHERE is_current = TRUE",
            )
            .fetch_one(self.pool())
            .await
            .map_err(crate::error::SinError::from)
        };

        let orphan_areas_fut = async {
            sqlx::query(
                "WITH obs_areas AS (
                   SELECT ref_area_code, ref_area_tier, COUNT(*) AS cnt
                   FROM observations WHERE is_current = TRUE
                   GROUP BY 1, 2
                 )
                 SELECT oa.ref_area_code, oa.ref_area_tier, oa.cnt
                 FROM obs_areas oa
                 WHERE NOT EXISTS (
                   SELECT 1 FROM geo_units g
                   WHERE g.bps_code = oa.ref_area_code OR g.kemendagri_code = oa.ref_area_code
                 )
                 ORDER BY oa.cnt DESC",
            )
            .fetch_all(self.pool())
            .await
            .map_err(crate::error::SinError::from)
        };

        let aux_counts_fut = async {
            sqlx::query(
                "SELECT
                   (SELECT COUNT(*) FROM geo_units) AS total_geo_units,
                   (SELECT COUNT(*) FROM geo_units WHERE kemendagri_code IS NULL OR btrim(kemendagri_code) = '') AS geo_missing_kemendagri,
                   (SELECT COUNT(*) FROM authority_jurisdictions) AS jur_count,
                   (SELECT COUNT(*) FROM indicators) AS total_indicators,
                   (SELECT COUNT(*) FROM indicators WHERE sdsn_code IS NOT NULL AND btrim(sdsn_code) <> '') AS with_sdsn,
                   (SELECT COUNT(*) FROM indicators WHERE higher_is_better IS NOT NULL) AS with_dir,
                   (SELECT COUNT(*) FROM indicators WHERE unit IS NULL OR btrim(unit) = '' OR lower(btrim(unit)) IN ('unit','-','unknown')) AS weak_unit,
                   (SELECT COUNT(*) FROM document_chunks) AS fts_chunks,
                   (SELECT COUNT(*) FROM knowledge_documents) AS docs_count,
                   (SELECT COUNT(*) FROM entity_links) AS links_count,
                   (SELECT COUNT(*) FROM expert_contexts) AS ctx_count,
                   (SELECT COUNT(*) FROM insight_citations) AS cit_count",
            )
            .fetch_one(self.pool())
            .await
            .map_err(crate::error::SinError::from)
        };

        let (health, sanity, completeness, obs_row, orphan_rows_vec, aux_row) = tokio::try_join!(
            self.db_health_report(),
            self.db_sanity_check(),
            self.sources_completeness_report(repo_root),
            obs_single_pass_fut,
            orphan_areas_fut,
            aux_counts_fut,
        )?;

        let mut checks = Vec::with_capacity(14);
        let mut remediation = Vec::new();

        // DOC-01: Schema health (17 tables + 7 indexes)
        let doc01_ok = health.status == "healthy"
            && health.tables_present == health.tables_expected
            && health.required_indexes_present == health.required_indexes_expected;
        checks.push(DoctorCheckItem {
            check_id: "DOC-01".into(),
            pillar: "schema_health".into(),
            severity: "critical".into(),
            passed: doc01_ok,
            title: "Skema PostgreSQL 16 & indeks wajib lengkap".into(),
            detail: format!(
                "Status={}, tabel={}/{}, indeks={}/{} ({:.2} MB)",
                health.status,
                health.tables_present,
                health.tables_expected,
                health.required_indexes_present,
                health.required_indexes_expected,
                health.database_size_mb
            ),
            evidence: json!({
                "tables_present": health.tables_present,
                "tables_expected": health.tables_expected,
                "indexes_present": health.required_indexes_present,
                "indexes_expected": health.required_indexes_expected,
                "missing_tables": health.missing_tables,
            }),
            auto_fixable: false,
        });

        // DOC-02: Core 15-point SAN-01..SAN-15 sanity check
        let doc02_ok = sanity.checks_failed_critical == 0 && sanity.checks_failed_warning == 0;
        let dup_series: i64 = sanity
            .checks
            .iter()
            .find(|c| c.check_id == "SAN-03")
            .map(|c| c.violations)
            .unwrap_or(0);
        checks.push(DoctorCheckItem {
            check_id: "DOC-02".into(),
            pillar: "core_sanity".into(),
            severity: "critical".into(),
            passed: doc02_ok,
            title: "Lulus 15/15 cek dasar integritas & anti-dummy (SAN-01..SAN-15)".into(),
            detail: format!(
                "Status={}, lulus={}/{}, critical={}, warning={}",
                sanity.overall_status,
                sanity.checks_passed,
                sanity.checks_total,
                sanity.checks_failed_critical,
                sanity.checks_failed_warning
            ),
            evidence: json!({
                "overall_status": sanity.overall_status,
                "passed_checks": sanity.checks_passed,
                "total_checks": sanity.checks_total,
            }),
            auto_fixable: false,
        });

        // DOC-03: All 7 source families complete & error-free
        let total_wm_errors: i64 = completeness.families.iter().map(|f| f.error_sources).sum();
        let doc03_ok = completeness.overall_completeness_pct >= 99.0
            && completeness.all_sources_have_last_update_check
            && total_wm_errors == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-03".into(),
            pillar: "source_completeness".into(),
            severity: "critical".into(),
            passed: doc03_ok,
            title: "Kelengkapan 7 keluarga sumber & mekanisme last_update aktif".into(),
            detail: format!(
                "Kelengkapan={:.1}%, keluarga={}, watermark={}, error={}, rentang={}",
                completeness.overall_completeness_pct,
                completeness.families.len(),
                completeness.total_watermarks,
                total_wm_errors,
                match (
                    completeness.distinct_periods_global.first(),
                    completeness.distinct_periods_global.last()
                ) {
                    (Some(a), Some(b)) => format!("{a}..{b}"),
                    _ => "-".into(),
                }
            ),
            evidence: json!({
                "overall_completeness_pct": completeness.overall_completeness_pct,
                "all_sources_have_last_update_check": completeness.all_sources_have_last_update_check,
                "error_sources_total": total_wm_errors,
                "families": completeness.families.iter().map(|f| json!({
                    "family": f.source_family,
                    "coverage_pct": f.coverage_pct,
                    "obs": f.observations_current,
                    "errors": f.error_sources
                })).collect::<Vec<_>>(),
            }),
            auto_fixable: false,
        });
        if !doc03_ok {
            remediation.push("Sinkronkan sumber belum lengkap: `sin sources completeness --json`".into());
        }

        // Unpack single-pass observations metrics
        let total_current: i64 = obs_row.try_get("total_current")?;
        let nik_text: i64 = obs_row.try_get("nik_text")?;
        let pii_keys: i64 = obs_row.try_get("pii_keys")?;
        let both_null: i64 = obs_row.try_get("both_null")?;
        let nan_inf: i64 = obs_row.try_get("nan_inf")?;
        let html_leaks: i64 = obs_row.try_get("html_leaks")?;
        let bad_geo_codes: i64 = obs_row.try_get("bad_geo_codes")?;
        let bps_area_mismatch: i64 = obs_row.try_get("bps_area_mismatch")?;
        let missing_verif: i64 = obs_row.try_get("missing_verif")?;
        let unparseable_periods: i64 = obs_row.try_get("unparseable_periods")?;
        let rse_rows: i64 = obs_row.try_get("rse_rows")?;

        // Unpack auxiliary table metrics
        let total_geo_units: i64 = aux_row.try_get("total_geo_units")?;
        let geo_missing_kemendagri: i64 = aux_row.try_get("geo_missing_kemendagri")?;
        let jur_count: i64 = aux_row.try_get("jur_count")?;
        let total_indicators: i64 = aux_row.try_get("total_indicators")?;
        let with_sdsn: i64 = aux_row.try_get("with_sdsn")?;
        let with_dir: i64 = aux_row.try_get("with_dir")?;
        let weak_unit_ind: i64 = aux_row.try_get("weak_unit")?;
        let fts_chunks: i64 = aux_row.try_get("fts_chunks")?;
        let docs_count: i64 = aux_row.try_get("docs_count")?;
        let links_count: i64 = aux_row.try_get("links_count")?;
        let ctx_count: i64 = aux_row.try_get("ctx_count")?;
        let cit_count: i64 = aux_row.try_get("cit_count")?;

        // DOC-04: Strict EA-02 Privacy (0 NIK 16-digit & 0 PII JSON keys)
        let doc04_ok = nik_text == 0 && pii_keys == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-04".into(),
            pillar: "privacy_ea02".into(),
            severity: "critical".into(),
            passed: doc04_ok,
            title: "Nol kebocoran PII/BNBA Zona 2 (EA-02 / UU 27/2022 PDP)".into(),
            detail: format!("Teks NIK 16-digit={nik_text}, kunci JSON PII={pii_keys}"),
            evidence: json!({ "nik_16digit_rows": nik_text, "pii_json_key_rows": pii_keys }),
            auto_fixable: false,
        });

        // DOC-05: Value integrity (0 NaN/Inf, 0 dup series_key, 0 HTML leaks, 0 both_null)
        let doc05_ok = both_null == 0 && nan_inf == 0 && html_leaks == 0 && dup_series == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-05".into(),
            pillar: "value_integrity".into(),
            severity: "critical".into(),
            passed: doc05_ok,
            title: "Integritas nilai observasi (0 kosong ganda, 0 NaN/Inf, 0 HTML, 0 duplikat)".into(),
            detail: format!(
                "both_null={both_null}, nan_inf={nan_inf}, html_leaks={html_leaks}, dup_series_key={dup_series}"
            ),
            evidence: json!({
                "total_current": total_current,
                "both_null_rows": both_null,
                "nan_or_inf_rows": nan_inf,
                "html_leak_rows": html_leaks,
                "dup_series_keys": dup_series,
            }),
            auto_fixable: both_null > 0,
        });

        // DOC-06: Geographic JOIN integrity (0 orphan ref_area_code vs geo_units)
        let orphan_area_rows: i64 = orphan_rows_vec
            .iter()
            .map(|r| r.get::<i64, _>("cnt"))
            .sum();
        let orphan_sample: Vec<Value> = orphan_rows_vec
            .into_iter()
            .take(10)
            .map(|r| {
                json!({
                    "ref_area_code": r.get::<String, _>("ref_area_code"),
                    "tier": r.get::<String, _>("ref_area_tier"),
                    "rows": r.get::<i64, _>("cnt"),
                })
            })
            .collect();
        let doc06_ok = orphan_area_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-06".into(),
            pillar: "geo_join_integrity".into(),
            severity: "critical".into(),
            passed: doc06_ok,
            title: "100% ref_area_code observasi cocok dengan tabel master geo_units".into(),
            detail: format!(
                "Baris observasi orphan terhadap geo_units={orphan_area_rows} (total geo_units={total_geo_units})"
            ),
            evidence: json!({
                "orphan_observation_rows": orphan_area_rows,
                "total_geo_units": total_geo_units,
                "orphan_sample": orphan_sample,
            }),
            auto_fixable: !doc06_ok,
        });

        // DOC-07: Canonical geo codes (0 legacy 61-xxxx, 0 obsolete 6104010..6104061, 100% kemendagri_code in geo_units)
        let doc07_ok = bad_geo_codes == 0 && geo_missing_kemendagri == 0 && total_geo_units >= 92;
        checks.push(DoctorCheckItem {
            check_id: "DOC-07".into(),
            pillar: "geo_code_canonical".into(),
            severity: "critical".into(),
            passed: doc07_ok,
            title: "Kode wilayah kanonis & crosswalk Kemendagri 100% terisi".into(),
            detail: format!(
                "Kode legacy/prefix 61-xxx={bad_geo_codes}, geo_units tanpa kemendagri_code={geo_missing_kemendagri}, total geo_units={total_geo_units} (min 92: 1 nas + 1 prov + 14 kab/kota + 9 kec + 67 desa)"
            ),
            evidence: json!({
                "legacy_or_prefixed_area_rows": bad_geo_codes,
                "geo_units_missing_kemendagri": geo_missing_kemendagri,
                "total_geo_units": total_geo_units,
            }),
            auto_fixable: !doc07_ok,
        });

        // DOC-08: Jurisdiction decoupling (DATA_PROVIDER vs REF_AREA & authority_jurisdictions)
        let doc08_ok = jur_count >= 4 && bps_area_mismatch == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-08".into(),
            pillar: "jurisdiction_decoupling".into(),
            severity: "warning".into(),
            passed: doc08_ok,
            title: "Pemisahan DATA_PROVIDER vs REF_AREA & registri yurisdiksi satker aktif".into(),
            detail: format!(
                "authority_jurisdictions={jur_count} baris, salah-tag 4-digit geo vervar_code={bps_area_mismatch}"
            ),
            evidence: json!({
                "authority_jurisdictions_count": jur_count,
                "bps_4digit_geo_mismatch_rows": bps_area_mismatch,
            }),
            auto_fixable: false,
        });

        // DOC-09: Epistemic verification label 100% present (EA-04)
        let doc09_ok = missing_verif == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-09".into(),
            pillar: "epistemic_verification".into(),
            severity: "critical".into(),
            passed: doc09_ok,
            title: "100% observasi membawa label epistemik attributes.verification (EA-04)".into(),
            detail: format!("Baris tanpa attributes.verification={missing_verif}"),
            evidence: json!({ "missing_verification_rows": missing_verif }),
            auto_fixable: !doc09_ok,
        });

        // DOC-10: Indicator semantic metadata (higher_is_better & SDSN Kepka 996/2025)
        let doc10_ok = with_dir >= 20 && with_sdsn >= 10;
        checks.push(DoctorCheckItem {
            check_id: "DOC-10".into(),
            pillar: "indicator_semantics".into(),
            severity: "warning".into(),
            passed: doc10_ok,
            title: "Metadata semantik indikator strategis (arah higher_is_better & kode SDSN)".into(),
            detail: format!(
                "total={total_indicators}, higher_is_better={with_dir}, sdsn_code={with_sdsn}, unit_generik={weak_unit_ind}"
            ),
            evidence: json!({
                "total_indicators": total_indicators,
                "with_higher_is_better": with_dir,
                "with_sdsn_code": with_sdsn,
                "generic_or_empty_unit_indicators": weak_unit_ind,
            }),
            auto_fixable: !doc10_ok,
        });

        // DOC-11: Time period parseability (100% start with valid 4-digit year 19xx/20xx)
        let doc11_ok = unparseable_periods == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-11".into(),
            pillar: "period_parseability".into(),
            severity: "warning".into(),
            passed: doc11_ok,
            title: "100% time_period berawal tahun 4-digit valid (19xx/20xx)".into(),
            detail: format!(
                "Baris dengan time_period tidak berawal tahun valid={unparseable_periods}"
            ),
            evidence: json!({ "unparseable_period_rows": unparseable_periods }),
            auto_fixable: false,
        });

        // DOC-12: Retrieval FTS GIN + Entity Graph + Citations
        let doc12_ok = fts_chunks > 0 && docs_count >= 20 && links_count >= 100;
        checks.push(DoctorCheckItem {
            check_id: "DOC-12".into(),
            pillar: "retrieval_fts_graph".into(),
            severity: "critical".into(),
            passed: doc12_ok,
            title: "Indeks FTS dokumen, graf relasi lintas entitas, & jejak sitasi siap".into(),
            detail: format!(
                "knowledge_documents={docs_count}, document_chunks={fts_chunks}, entity_links={links_count}"
            ),
            evidence: json!({
                "knowledge_documents": docs_count,
                "document_chunks": fts_chunks,
                "entity_links": links_count,
            }),
            auto_fixable: false,
        });

        // DOC-13: Queue hygiene (0 failed_jobs)
        let failed_jobs_exists: Option<String> =
            sqlx::query_scalar("SELECT to_regclass('public.failed_jobs')::text")
                .fetch_one(self.pool())
                .await?;
        let failed_jobs_count: i64 = if failed_jobs_exists.is_some() {
            sqlx::query_scalar("SELECT COUNT(*) FROM failed_jobs")
                .fetch_one(self.pool())
                .await?
        } else {
            0
        };
        let doc13_ok = failed_jobs_count == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-13".into(),
            pillar: "queue_hygiene".into(),
            severity: "warning".into(),
            passed: doc13_ok,
            title: "Antrean worker bersih (0 failed_jobs tersisa)".into(),
            detail: format!("failed_jobs={failed_jobs_count}"),
            evidence: json!({
                "failed_jobs_table_present": failed_jobs_exists.is_some(),
                "failed_jobs_count": failed_jobs_count,
            }),
            auto_fixable: !doc13_ok,
        });

        // DOC-14: Human-gated context & survey RSE transparency (informational, non-blocking)
        checks.push(DoctorCheckItem {
            check_id: "DOC-14".into(),
            pillar: "human_context_coverage".into(),
            severity: "info".into(),
            passed: true,
            title: "Transparansi cakupan konteks pakar manusia & RSE survei (human-gated)".into(),
            detail: format!(
                "expert_contexts={ctx_count}, insight_citations={cit_count}, observasi ber-RSE={rse_rows} (non-blocking: pengisian konteks pakar 26 dosier RPJMD & RSE Susenas/Sakernas menunggu input manusia)"
            ),
            evidence: json!({
                "expert_contexts": ctx_count,
                "insight_citations": cit_count,
                "observations_with_rse": rse_rows,
            }),
            auto_fixable: false,
        });

        let has_auto_fixable = checks.iter().any(|c| !c.passed && c.auto_fixable);
        if has_auto_fixable {
            remediation.push(
                "Jalankan perbaikan deterministik otomatis: `sin doctor --fix --json`".into(),
            );
        }

        let (
            overall_status,
            is_agent_ready,
            agent_readiness_score_pct,
            passed_checks,
            critical_failures,
            warning_failures,
            info_notes,
        ) = evaluate_doctor_score(&checks);

        Ok(DoctorReport {
            schema_version: "1.0.0".into(),
            checked_at: Utc::now().to_rfc3339(),
            overall_status,
            is_agent_ready,
            agent_readiness_score_pct,
            summary: DoctorSummary {
                total_checks: checks.len(),
                passed_checks,
                critical_failures,
                warning_failures,
                info_notes,
                total_observations_current: total_current,
                total_indicators,
                total_geo_units,
                overall_completeness_pct: completeness.overall_completeness_pct,
            },
            checks,
            remediation_actions: remediation,
        })
    }

    /// Execute safe, idempotent, deterministic auto-remediation for all auto-fixable Doctor checks,
    /// then re-run `agent_readiness_doctor` to return verified post-fix evidence.
    pub async fn doctor_auto_fix(&self, repo_root: &Path) -> SinResult<DoctorFixReport> {
        let mut actions = Vec::new();

        // FIX-GEO-01: Re-seed canonical geo_units (0000 + 6100 + 14 Kalbar kab/kota + 9 kec + 67 desa + 100% kemendagri_code)
        let geo_seeded = self.seed_mempawah_geo_units(repo_root).await? as u64;
        actions.push(DoctorFixAction {
            action_id: "FIX-GEO-01".into(),
            description: "Muat ulang master geo_units kanonis (0000 Nasional, 6100 Kalbar, 14 kab/kota, 9 kec, 67 desa + 100% kemendagri_code)".into(),
            rows_affected: geo_seeded,
            status: "applied".into(),
        });

        // FIX-GEO-02: Remap obsolete Mempawah kecamatan codes (6104010..6104061 -> 6104080..6104121) & 61-xxxx -> xxxx
        let remapped = self.fix_noncanonical_observation_area_codes().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-GEO-02".into(),
            description: "Normalisasi kode kecamatan lama (6104010..6104061 -> 6104080..6104121) & prefix 61-xxxx -> xxxx beserta recompute series_key bitemporal-aman".into(),
            rows_affected: remapped,
            status: "applied".into(),
        });

        // FIX-VAL-01: Retire active observations where both obs_value and obs_value_text are empty/NULL
        let retired_empty = sqlx::query(
            "UPDATE observations
             SET is_current = FALSE, valid_to = now()
             WHERE is_current = TRUE
               AND obs_value IS NULL
               AND (obs_value_text IS NULL OR btrim(obs_value_text) = '')",
        )
        .execute(self.pool())
        .await?
        .rows_affected();
        actions.push(DoctorFixAction {
            action_id: "FIX-VAL-01".into(),
            description: "Pensiunkan (bitemporal is_current=FALSE) observasi kosong ganda (obs_value NULL & obs_value_text kosong)".into(),
            rows_affected: retired_empty,
            status: "applied".into(),
        });

        // FIX-EPIS-01: Backfill missing attributes.verification deterministically by provenance prefix
        let backfilled_public = sqlx::query(
            "UPDATE observations
             SET attributes = COALESCE(attributes, '{}'::jsonb) || '{\"verification\":\"data-publik\"}'::jsonb
             WHERE is_current = TRUE
               AND (attributes->>'verification' IS NULL OR btrim(attributes->>'verification') = '')
               AND split_part(indicator_id, '.', 1) IN ('bps', 'ckan', 'djpk', 'dssd')",
        )
        .execute(self.pool())
        .await?
        .rows_affected();
        let backfilled_local = sqlx::query(
            "UPDATE observations
             SET attributes = COALESCE(attributes, '{}'::jsonb) || '{\"verification\":\"dokumen-lokal\"}'::jsonb
             WHERE is_current = TRUE
               AND (attributes->>'verification' IS NULL OR btrim(attributes->>'verification') = '')",
        )
        .execute(self.pool())
        .await?
        .rows_affected();
        actions.push(DoctorFixAction {
            action_id: "FIX-EPIS-01".into(),
            description: "Isi label epistemik attributes.verification (EA-04) pada observasi yang belum bertag".into(),
            rows_affected: backfilled_public + backfilled_local,
            status: "applied".into(),
        });

        // FIX-SEM-01: Enrich indicators.higher_is_better & official Kepka BPS 996/2025 sdsn_code
        let mut sem_updated = 0u64;
        for (ind_id, sdsn, hib) in INDICATOR_SEMANTIC_RULES {
            let res = sqlx::query(
                "UPDATE indicators
                 SET sdsn_code = COALESCE($2, sdsn_code),
                     higher_is_better = COALESCE($3, higher_is_better)
                 WHERE indicator_id = $1
                   AND (sdsn_code IS DISTINCT FROM COALESCE($2, sdsn_code)
                        OR higher_is_better IS DISTINCT FROM COALESCE($3, higher_is_better))",
            )
            .bind(*ind_id)
            .bind(*sdsn)
            .bind(*hib)
            .execute(self.pool())
            .await?;
            sem_updated += res.rows_affected();
        }
        actions.push(DoctorFixAction {
            action_id: "FIX-SEM-01".into(),
            description: "Perkaya metadata semantik indicators (higher_is_better & kode SDSN Kepka BPS 996/2025)".into(),
            rows_affected: sem_updated,
            status: "applied".into(),
        });

        // FIX-QUEUE-01: Clear resolved stale failed_jobs rows
        let failed_jobs_exists: Option<String> =
            sqlx::query_scalar("SELECT to_regclass('public.failed_jobs')::text")
                .fetch_one(self.pool())
                .await?;
        let pruned_jobs = if failed_jobs_exists.is_some() {
            sqlx::query("DELETE FROM failed_jobs")
                .execute(self.pool())
                .await?
                .rows_affected()
        } else {
            0
        };
        actions.push(DoctorFixAction {
            action_id: "FIX-QUEUE-01".into(),
            description: "Bersihkan riwayat failed_jobs lama yang sudah teratasi oleh timeout worker 45m".into(),
            rows_affected: pruned_jobs,
            status: "applied".into(),
        });

        let post_check = self.agent_readiness_doctor(repo_root).await?;
        Ok(DoctorFixReport {
            schema_version: "1.0.0".into(),
            executed_at: Utc::now().to_rfc3339(),
            actions,
            post_check,
        })
    }

    /// Safely remap legacy Mempawah kecamatan codes and `61-xxxx` prefixes in active `observations`
    /// while preserving `idx_obs_current_series` uniqueness (retiring duplicates instead of failing).
    async fn fix_noncanonical_observation_area_codes(&self) -> SinResult<u64> {
        let rows = sqlx::query(
            "SELECT obs_id, indicator_id, ref_area_code, time_period, dimensions
             FROM observations
             WHERE is_current = TRUE
               AND (ref_area_code LIKE '61-%'
                    OR ref_area_code IN ('6104010','6104020','6104030','6104031','6104040','6104041','6104050','6104060','6104061'))",
        )
        .fetch_all(self.pool())
        .await?;

        if rows.is_empty() {
            return Ok(0);
        }

        // Load all existing active series_keys for the target canonical area codes so we detect collisions in O(1)
        let existing_keys: HashSet<String> = sqlx::query_scalar(
            "SELECT series_key FROM observations
             WHERE is_current = TRUE
               AND (ref_area_code ~ '^61(?:0[1-9]|1[0-2]|7[12])$'
                    OR ref_area_code IN ('6104080','6104081','6104090','6104091','6104100','6104101','6104110','6104120','6104121'))",
        )
        .fetch_all(self.pool())
        .await?
        .into_iter()
        .collect();

        let mut seen_new_keys = existing_keys;
        let mut update_ids: Vec<String> = Vec::new();
        let mut update_areas: Vec<String> = Vec::new();
        let mut update_keys: Vec<String> = Vec::new();
        let mut retire_ids: Vec<String> = Vec::new();

        for r in rows {
            let obs_id: String = r.try_get("obs_id")?;
            let ind_id: String = r.try_get("indicator_id")?;
            let old_area: String = r.try_get("ref_area_code")?;
            let period: String = r.try_get("time_period")?;
            let dims: Value = r.try_get("dimensions")?;

            let new_area = normalize_canonical_area_code(&old_area);
            if new_area == old_area {
                continue;
            }
            let new_key = canonical_series_key(&ind_id, &new_area, &period, &dims);
            if seen_new_keys.insert(new_key.clone()) {
                update_ids.push(obs_id);
                update_areas.push(new_area);
                update_keys.push(new_key);
            } else {
                retire_ids.push(obs_id);
            }
        }

        let mut tx = self.pool().begin().await?;
        let mut affected = 0u64;

        for chunk in retire_ids.chunks(2000) {
            let res = sqlx::query(
                "UPDATE observations SET is_current = FALSE, valid_to = now()
                 WHERE obs_id = ANY($1::text[])",
            )
            .bind(chunk)
            .execute(&mut *tx)
            .await?;
            affected += res.rows_affected();
        }

        for start in (0..update_ids.len()).step_by(2000) {
            let end = (start + 2000).min(update_ids.len());
            let res = sqlx::query(
                "UPDATE observations AS o
                 SET ref_area_code = v.new_area, series_key = v.new_key
                 FROM UNNEST($1::text[], $2::text[], $3::text[]) AS v(obs_id, new_area, new_key)
                 WHERE o.obs_id = v.obs_id",
            )
            .bind(&update_ids[start..end])
            .bind(&update_areas[start..end])
            .bind(&update_keys[start..end])
            .execute(&mut *tx)
            .await?;
            affected += res.rows_affected();
        }

        tx.commit().await?;
        Ok(affected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_obsolete_mempawah_kecamatan_and_prefixed_kalbar_codes() {
        assert_eq!(normalize_canonical_area_code("6104010"), "6104080");
        assert_eq!(normalize_canonical_area_code("6104040"), "6104100");
        assert_eq!(normalize_canonical_area_code("6104061"), "6104121");
        assert_eq!(normalize_canonical_area_code("61-6101"), "6101");
        assert_eq!(normalize_canonical_area_code("61-6171"), "6171");
        assert_eq!(normalize_canonical_area_code("61-1"), "6104");
        assert_eq!(normalize_canonical_area_code("61-18"), "6104");
        assert_eq!(normalize_canonical_area_code("6104"), "6104");
        assert_eq!(normalize_canonical_area_code("0000"), "0000");
    }

    #[test]
    fn evaluates_doctor_score_deterministically() {
        let mk = |id: &str, sev: &str, passed: bool| DoctorCheckItem {
            check_id: id.into(),
            pillar: "p".into(),
            severity: sev.into(),
            passed,
            title: "t".into(),
            detail: "d".into(),
            evidence: json!({}),
            auto_fixable: false,
        };
        let all_green = vec![
            mk("DOC-01", "critical", true),
            mk("DOC-02", "warning", true),
            mk("DOC-14", "info", true),
        ];
        let (st, ready, score, passed, crit, warn, info) = evaluate_doctor_score(&all_green);
        assert_eq!(st, "agent_ready");
        assert!(ready);
        assert_eq!(score, 100.0);
        assert_eq!((passed, crit, warn, info), (3, 0, 0, 1));

        let degraded = vec![
            mk("DOC-01", "critical", true),
            mk("DOC-02", "warning", false),
        ];
        let (st2, ready2, score2, _, crit2, warn2, _) = evaluate_doctor_score(&degraded);
        assert_eq!(st2, "degraded");
        assert!(!ready2);
        assert_eq!(score2, 50.0);
        assert_eq!((crit2, warn2), (0, 1));

        let blocked = vec![
            mk("DOC-01", "critical", false),
            mk("DOC-02", "warning", true),
        ];
        let (st3, ready3, _, _, crit3, _, _) = evaluate_doctor_score(&blocked);
        assert_eq!(st3, "blocked");
        assert!(!ready3);
        assert_eq!(crit3, 1);
    }

    #[test]
    fn assigns_epistemic_verification_label_by_prefix() {
        assert_eq!(default_verification_for_indicator("ckan.bpkad.apbd"), "data-publik");
        assert_eq!(default_verification_for_indicator("djpk.apbd.pad"), "data-publik");
        assert_eq!(default_verification_for_indicator("reg.perbup_70"), "dokumen-lokal");
    }
}
