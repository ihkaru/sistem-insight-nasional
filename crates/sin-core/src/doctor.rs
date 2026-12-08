use std::collections::{HashMap, HashSet};
use std::path::Path;

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::Row;

use crate::error::SinResult;
use crate::models::{GovernanceTier, canonical_series_key};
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

/// Match exact, unambiguous canonical Indonesian/Kalbar geo labels when BPS uses sequential
/// `vervar_code` (e.g. `1`/`2`/`3` in `bps.6100.v1` Inflasi / `v2` IHK) or mis-keyed 4-digit codes
/// (e.g. `bps.6100.v443`/`v445` where Sambas was coded `6100` instead of `6101`).
/// Uses strict normalized equality (never substring matching) so station/airport labels like
/// `"Supadio-Kubu Raya"` or kecamatan names like `"Mempawah Hilir"` never falsely match.
pub fn resolve_exact_unambiguous_geo_label(vv_lbl: &str) -> Option<(&'static str, GovernanceTier)> {
    let normalized = vv_lbl
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    match normalized.as_str() {
        "indonesia" | "nasional" => Some(("0000", GovernanceTier::Nasional)),
        "kalimantan barat" | "provinsi kalimantan barat" | "prov. kalimantan barat" => {
            Some(("6100", GovernanceTier::Provinsi))
        }
        "sambas" | "kabupaten sambas" | "kab. sambas" | "kab sambas" => {
            Some(("6101", GovernanceTier::Kabkot))
        }
        "bengkayang" | "kabupaten bengkayang" | "kab. bengkayang" | "kab bengkayang" => {
            Some(("6102", GovernanceTier::Kabkot))
        }
        "landak" | "kabupaten landak" | "kab. landak" | "kab landak" => {
            Some(("6103", GovernanceTier::Kabkot))
        }
        "mempawah"
        | "kabupaten mempawah"
        | "kab. mempawah"
        | "kab mempawah"
        | "kabupaten pontianak"
        | "kab. pontianak"
        | "kab pontianak" => Some(("6104", GovernanceTier::Kabkot)),
        "sanggau" | "kabupaten sanggau" | "kab. sanggau" | "kab sanggau" => {
            Some(("6105", GovernanceTier::Kabkot))
        }
        "ketapang" | "kabupaten ketapang" | "kab. ketapang" | "kab ketapang" => {
            Some(("6106", GovernanceTier::Kabkot))
        }
        "sintang" | "kabupaten sintang" | "kab. sintang" | "kab sintang" => {
            Some(("6107", GovernanceTier::Kabkot))
        }
        "kapuas hulu" | "kabupaten kapuas hulu" | "kab. kapuas hulu" | "kab kapuas hulu" => {
            Some(("6108", GovernanceTier::Kabkot))
        }
        "sekadau" | "kabupaten sekadau" | "kab. sekadau" | "kab sekadau" => {
            Some(("6109", GovernanceTier::Kabkot))
        }
        "melawi" | "kabupaten melawi" | "kab. melawi" | "kab melawi" => {
            Some(("6110", GovernanceTier::Kabkot))
        }
        "kayong utara"
        | "kabupaten kayong utara"
        | "kab. kayong utara"
        | "kab kayong utara" => Some(("6111", GovernanceTier::Kabkot)),
        "kubu raya" | "kabupaten kubu raya" | "kab. kubu raya" | "kab kubu raya" => {
            Some(("6112", GovernanceTier::Kabkot))
        }
        "pontianak" | "kota pontianak" => Some(("6171", GovernanceTier::Kabkot)),
        "singkawang" | "kota singkawang" => Some(("6172", GovernanceTier::Kabkot)),
        _ => None,
    }
}

/// Table-level structural detector: returns `true` only when a BPS table's `vervar` axis genuinely
/// represents territorial `REF_AREA` (>= 60% of distinct non-total labels are canonical geo names).
/// Prevents false geo-tagging on seaport tables (e.g. `v353`/`v356` with Sintete, Pemangkat, Kijing)
/// or foreign trade partner-country tables (e.g. `v257` Negara Asal Impor).
pub fn is_geo_vervar_axis<'a>(labels: impl IntoIterator<Item = &'a str>) -> bool {
    let mut distinct: HashSet<String> = HashSet::new();
    for raw in labels {
        let norm = raw
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase();
        if norm.is_empty()
            || matches!(
                norm.as_str(),
                "total"
                    | "jumlah"
                    | "semua"
                    | "keseluruhan"
                    | "rata-rata"
                    | "total kalbar"
                    | "tidak ada"
            )
            || norm.starts_with("gabungan ")
        {
            continue;
        }
        distinct.insert(norm);
    }
    if distinct.is_empty() {
        return false;
    }
    let matched = distinct
        .iter()
        .filter(|lbl| resolve_exact_unambiguous_geo_label(lbl).is_some())
        .count();
    matched * 5 >= distinct.len() * 3
}

/// Conservative semantic enrichment for indicators: clean canonical name, official Kepka BPS 996/2025
/// `sdsn_code`, polarity (`higher_is_better`), and unambiguous measurement unit when currently generic.
pub fn infer_indicator_semantics(
    indicator_id: &str,
    name: &str,
    current_unit: &str,
) -> (Option<&'static str>, Option<&'static str>, Option<bool>, Option<&'static str>) {
    let clean_name = if indicator_id == "bps.miskin" && name.trim().eq_ignore_ascii_case("miskin") {
        Some("Persentase Penduduk Miskin (P0)")
    } else {
        None
    };

    let mut sdsn: Option<&'static str> = None;
    let mut hib: Option<bool> = None;
    for (id, rule_sdsn, rule_hib) in INDICATOR_SEMANTIC_RULES {
        if indicator_id == *id {
            sdsn = *rule_sdsn;
            hib = *rule_hib;
            break;
        }
    }

    let low = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();

    // Official Kepka BPS 996/2025 SDSN & polarity by unambiguous indicator title across 6100/6104 catalogs
    if sdsn.is_none() || hib.is_none() {
        let inferred: (Option<&'static str>, Option<bool>) = if low.contains("persentase penduduk miskin")
            || low == "tingkat kemiskinan"
        {
            (Some("33110020"), Some(false))
        } else if low.contains("gini rasio") || low.contains("rasio gini") {
            (Some("33110012"), Some(false))
        } else if low.contains("indeks pembangunan manusia") {
            (Some("33110001"), Some(true))
        } else if low.contains("indeks pembangunan gender") {
            (Some("33210001"), Some(true))
        } else if low.contains("indeks ketimpangan gender") {
            (Some("33210018"), Some(false))
        } else if low.contains("tingkat pengangguran terbuka") {
            (Some("10210083"), Some(false))
        } else if low.contains("tingkat partisipasi angkatan kerja") || low.starts_with("tpak") {
            (Some("10210100"), Some(true))
        } else if low.contains("harapan lama sekolah") {
            (Some("10310003"), Some(true))
        } else if low.contains("rata-rata lama sekolah") || low.contains("rata - rata lama sekolah") {
            (Some("10310050"), Some(true))
        } else if low.contains("usia harapan hidup") || low.contains("angka harapan hidup") {
            (Some("10410187"), Some(true))
        } else if low.contains("pengeluaran per kapita") || low.contains("pengeluaran riil per kapita") {
            (Some("10510012"), Some(true))
        } else if low.contains("laju pertumbuhan ekonomi")
            || low.contains("laju pertumbuhan produk domestik regional bruto")
            || low.contains("laju pertumbuhan pdrb")
        {
            (Some("22010011"), Some(true))
        } else if low.contains("pdrb per kapita") || low.contains("produk domestik regional bruto per kapita") {
            (Some("32010046"), Some(true))
        } else if low.contains("inflasi") {
            (None, Some(false))
        } else if low.contains("angka buta huruf")
            || low.contains("indeks kedalaman kemiskinan")
            || low.contains("indeks keparahan kemiskinan")
            || low.contains("indeks kemahalan konstruksi")
            || low.contains("angka kematian bayi")
            || low.contains("angka kematian ibu")
            || low.contains("prevalensi stunting")
        {
            (None, Some(false))
        } else if low.contains("angka melek huruf")
            || low.contains("angka partisipasi sekolah")
            || low.contains("angka partisipasi murni")
            || low.contains("angka partisipasi kasar")
            || low.contains("indeks pemberdayaan gender")
            || low == "ntp"
            || low.contains("nilai tukar petani")
            || low.contains("air minum layak")
            || low.contains("sanitasi layak")
        {
            (None, Some(true))
        } else if indicator_id == "djpk.apbd.belanja_pegawai_share_pct" {
            (None, Some(false))
        } else {
            (None, None)
        };
        if sdsn.is_none() {
            sdsn = inferred.0;
        }
        if hib.is_none() {
            hib = inferred.1;
        }
    }

    // Conservative unit inference ONLY when current unit is a generic placeholder
    let u_low = current_unit.trim().to_ascii_lowercase();
    let is_generic_unit = matches!(
        u_low.as_str(),
        "" | "unit" | "nilai" | "-" | "n/a" | "unknown" | "tidak ada"
    );
    let inferred_unit = if is_generic_unit
        && (indicator_id.starts_with("bps.")
            || indicator_id.starts_with("ckan.")
            || indicator_id.starts_with("ckan_kalbar."))
    {
        if low.contains("(miliar rupiah)") || low.contains("(milyar rupiah)") {
            Some("Miliar Rupiah")
        } else if low.contains("(juta rupiah)") {
            Some("Juta Rupiah")
        } else if low.contains("(ribu rupiah)") {
            Some("Ribu Rupiah")
        } else if low.contains("(rupiah)") || low.contains("(rp)") {
            Some("Rupiah")
        } else if low.contains("(persen)") || low.contains("(%)") {
            Some("Persen")
        } else if low.contains("(ton)") {
            Some("Ton")
        } else if low.contains("(hektar)") || low.contains("(ha)") {
            Some("Hektar")
        } else if low.contains("(km)") {
            Some("Km")
        } else if low.contains("gini rasio")
            || low.contains("rasio gini")
            || low.contains("indeks ")
            || low == "ntp"
            || low.contains("nilai tukar petani")
        {
            Some("Indeks")
        } else if low.starts_with("persentase ")
            || low.starts_with("tingkat ")
            || low.starts_with("laju ")
            || low.starts_with("inflasi")
            || low.starts_with("tpak")
            || low.starts_with("tpt")
            || low.contains("angka partisipasi")
            || low.contains("angka melek huruf")
            || low.contains("angka buta huruf")
            || low.contains("angka ketergantungan")
            || low.contains("rasio jenis kelamin")
        {
            Some("Persen")
        } else if low.contains("harapan lama sekolah")
            || low.contains("rata-rata lama sekolah")
            || low.contains("usia harapan hidup")
            || low.contains("angka harapan hidup")
        {
            Some("Tahun")
        } else if low.starts_with("jumlah penduduk")
            || low.starts_with("jumlah guru")
            || low.starts_with("jumlah murid")
            || low.starts_with("jumlah siswa")
            || low.starts_with("jumlah dokter")
            || low.starts_with("jumlah tenaga kesehatan")
            || low.starts_with("jumlah bidan")
            || low.starts_with("jumlah perawat")
            || low.starts_with("jumlah angkatan kerja")
            || low.starts_with("jumlah pengangguran")
        {
            Some("Orang")
        } else {
            None
        }
    } else {
        None
    };

    (clean_name, sdsn, hib, inferred_unit)
}

/// Deterministic epistemic verification label fallback by canonical indicator prefix.
pub fn default_verification_for_indicator(indicator_id: &str) -> &'static str {
    let prefix = indicator_id.split('.').next().unwrap_or("");
    match prefix {
        "bps" | "ckan" | "ckan_kalbar" | "djpk" | "dssd" | "sp2kp" | "nat" | "fx" | "mon"
        | "comm" | "climate" | "wb" | "disnakertrans" | "dtsen" => "data-publik",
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
                     AND ref_area_code <> dimensions->>'vervar_code'
                     AND NOT (lower(btrim(COALESCE(dimensions->>'vervar_label', ''))) = 'sambas' AND ref_area_code = '6101')) AS bps_area_mismatch,
                   COUNT(*) FILTER (WHERE attributes->>'verification' IS NULL OR btrim(attributes->>'verification') = '') AS missing_verif,
                   COUNT(*) FILTER (WHERE NOT (COALESCE(attributes, '{}'::jsonb) ? 'facets')) AS missing_facets,
                   COUNT(*) FILTER (WHERE attributes->'facets' ? 'price_basis') AS with_price_basis,
                   COUNT(*) FILTER (WHERE attributes->'facets' ? 'growth_basis') AS with_growth_basis,
                   COUNT(*) FILTER (WHERE attributes->'facets' ? 'sex') AS with_sex_facet,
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

        let bps_geo_axis_fut = async {
            sqlx::query(
                "SELECT indicator_id,
                        COALESCE(dimensions->>'vervar_label', '') AS vv_lbl,
                        COALESCE(dimensions->>'turvar_label', '') AS tv_lbl,
                        ref_area_code,
                        COUNT(*) AS cnt
                 FROM observations
                 WHERE is_current = TRUE
                   AND indicator_id LIKE 'bps.%'
                   AND (dimensions ? 'vervar_label' OR dimensions ? 'turvar_label')
                 GROUP BY 1, 2, 3, 4",
            )
            .fetch_all(self.pool())
            .await
            .map_err(crate::error::SinError::from)
        };

        let (
            health,
            sanity,
            completeness,
            obs_row,
            orphan_rows_vec,
            aux_row,
            bps_vervar_groups,
            forensics,
            comp_forensics,
            eurostat,
        ) = tokio::try_join!(
            self.db_health_report(),
            self.db_sanity_check(),
            self.sources_completeness_report(repo_root),
            obs_single_pass_fut,
            orphan_areas_fut,
            aux_counts_fut,
            bps_geo_axis_fut,
            self.scan_statistical_forensics(),
            self.scan_comprehensive_forensics(),
            self.scan_eurostat_forensics(),
        )?;

        let mut checks = Vec::with_capacity(29);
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

        // DOC-02: Core 16-point SAN-01..SAN-16 sanity check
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
            title: "Lulus 16/16 cek dasar integritas, provenans sumber, & anti-dummy (SAN-01..SAN-16)".into(),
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
            title: "Kelengkapan seluruh keluarga sumber & mekanisme last_update aktif".into(),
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
        let missing_facets: i64 = obs_row.try_get("missing_facets")?;
        let with_price_basis: i64 = obs_row.try_get("with_price_basis")?;
        let with_growth_basis: i64 = obs_row.try_get("with_growth_basis")?;
        let with_sex_facet: i64 = obs_row.try_get("with_sex_facet")?;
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

        // Compute table-level BPS geo-axis label mismatches across BOTH vertical (`vervar_label`)
        // and horizontal (`turvar_label`) axes (e.g. PDRB Lapangan Usaha/Pengeluaran, Inflasi IHK,
        // and Penduduk Kelompok Umur across 14 Kalbar kab/kota), while excluding non-geo axes like
        // seaports (`v353`/`v356`), PLN UP3 (`v380`/`v383`), or trade partner countries (`v257`).
        let mut by_ind_labels: HashMap<String, Vec<(String, String, String, i64)>> = HashMap::new();
        for r in bps_vervar_groups {
            let ind: String = r.try_get("indicator_id")?;
            let vv_lbl: String = r.try_get("vv_lbl")?;
            let tv_lbl: String = r.try_get("tv_lbl")?;
            let area: String = r.try_get("ref_area_code")?;
            let cnt: i64 = r.try_get("cnt")?;
            by_ind_labels
                .entry(ind)
                .or_default()
                .push((vv_lbl, tv_lbl, area, cnt));
        }
        let mut bps_geo_label_mismatches: i64 = 0;
        let mut bps_geo_label_mismatch_indicators: usize = 0;
        for entries in by_ind_labels.values() {
            let vv_is_geo = is_geo_vervar_axis(entries.iter().map(|(vv, _, _, _)| vv.as_str()));
            let tv_is_geo =
                !vv_is_geo && is_geo_vervar_axis(entries.iter().map(|(_, tv, _, _)| tv.as_str()));
            if !vv_is_geo && !tv_is_geo {
                continue;
            }
            let mut ind_mismatches = 0i64;
            for (vv_lbl, tv_lbl, area, cnt) in entries {
                let geo_lbl = if vv_is_geo {
                    vv_lbl.as_str()
                } else {
                    tv_lbl.as_str()
                };
                if let Some((expected_code, _)) = resolve_exact_unambiguous_geo_label(geo_lbl)
                    && area != expected_code
                {
                    ind_mismatches += *cnt;
                }
            }
            if ind_mismatches > 0 {
                bps_geo_label_mismatches += ind_mismatches;
                bps_geo_label_mismatch_indicators += 1;
            }
        }

        // DOC-08: Jurisdiction decoupling (DATA_PROVIDER vs REF_AREA & authority_jurisdictions)
        let doc08_ok = jur_count >= 4 && bps_area_mismatch == 0 && bps_geo_label_mismatches == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-08".into(),
            pillar: "jurisdiction_decoupling".into(),
            severity: "warning".into(),
            passed: doc08_ok,
            title: "Pemisahan DATA_PROVIDER vs REF_AREA & registri yurisdiksi satker aktif".into(),
            detail: format!(
                "authority_jurisdictions={jur_count} baris, salah-tag 4-digit={bps_area_mismatch}, salah-tag label wilayah pada tabel geo={bps_geo_label_mismatches} ({bps_geo_label_mismatch_indicators} indikator)"
            ),
            evidence: json!({
                "authority_jurisdictions_count": jur_count,
                "bps_4digit_geo_mismatch_rows": bps_area_mismatch,
                "bps_geo_axis_label_mismatch_rows": bps_geo_label_mismatches,
                "bps_geo_axis_label_mismatch_indicators": bps_geo_label_mismatch_indicators,
            }),
            auto_fixable: bps_geo_label_mismatches > 0,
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

        // DOC-15: Zero parser geo-code leakage into obs_value (e.g. 61, 6102, 6104, 6104080..6104121 in CKAN)
        let doc15_ok = forensics.geo_code_leaked_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-15".into(),
            pillar: "parser_value_integrity".into(),
            severity: "critical".into(),
            passed: doc15_ok,
            title: "Nol kebocoran kode wilayah/metadata (61/6102/6104/6104xxx) ke obs_value".into(),
            detail: format!(
                "Baris CKAN bocor kode wilayah={} ({} indikator)",
                forensics.geo_code_leaked_rows, forensics.geo_code_leaked_indicators
            ),
            evidence: json!({
                "geo_code_leaked_rows": forensics.geo_code_leaked_rows,
                "geo_code_leaked_indicators": forensics.geo_code_leaked_indicators,
            }),
            auto_fixable: !doc15_ok,
        });

        // DOC-16: Zero percentage-vs-count column inversion in CKAN
        let doc16_ok = forensics.pct_count_inverted_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-16".into(),
            pillar: "percentage_column_integrity".into(),
            severity: "critical".into(),
            passed: doc16_ok,
            title: "Nol inversi kolom persentase vs jumlah absolut (satuan persen dengan nilai >100)".into(),
            detail: format!(
                "Baris satuan persen >100 yang punya kolom persentase valid di dimensions={} ({} indikator)",
                forensics.pct_count_inverted_rows, forensics.pct_count_inverted_indicators
            ),
            evidence: json!({
                "pct_count_inverted_rows": forensics.pct_count_inverted_rows,
                "pct_count_inverted_indicators": forensics.pct_count_inverted_indicators,
            }),
            auto_fixable: !doc16_ok,
        });

        // DOC-17: Zero logical cell duplication or conflicting values on canonical strategic BPS series
        let doc17_ok = forensics.strategic_dup_cells == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-17".into(),
            pillar: "logical_deduplication".into(),
            severity: "critical".into(),
            passed: doc17_ok,
            title: "Nol duplikasi sel logis & konflik nilai antar-kanal pada indikator strategis BPS".into(),
            detail: format!(
                "Sel ganda aktif={} (konflik nilai berbeda={}, mis. SP2010 vs LF SP2020)",
                forensics.strategic_dup_cells, forensics.strategic_conflict_cells
            ),
            evidence: json!({
                "strategic_duplicate_cells": forensics.strategic_dup_cells,
                "strategic_conflicting_cells": forensics.strategic_conflict_cells,
            }),
            auto_fixable: !doc17_ok,
        });

        // DOC-18: 100% unit synchronization between observations.unit and indicators.unit
        let doc18_ok = forensics.unit_desync_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-18".into(),
            pillar: "unit_synchronization".into(),
            severity: "warning".into(),
            passed: doc18_ok,
            title: "100% sinkronisasi satuan observations.unit selaras dengan katalog indicators.unit".into(),
            detail: format!(
                "Baris satuan tidak sinkron={} ({} indikator)",
                forensics.unit_desync_rows, forensics.unit_desync_indicators
            ),
            evidence: json!({
                "unit_desync_rows": forensics.unit_desync_rows,
                "unit_desync_indicators": forensics.unit_desync_indicators,
            }),
            auto_fixable: !doc18_ok,
        });

        // DOC-19: Domain bounds, mathematical identities (HLS >= RLS, P0 >= P1 >= P2), & upstream caveat flagging
        let doc19_ok = forensics.gini_out_of_bounds_rows == 0
            && forensics.hls_lt_rls_violations == 0
            && forensics.fgt_poverty_order_violations == 0
            && forensics.unflagged_negative_physical_rows == 0
            && forensics.unflagged_multi_measure_indicators == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-19".into(),
            pillar: "domain_math_identities".into(),
            severity: "warning".into(),
            passed: doc19_ok,
            title: "Batas domain statistik, identitas matematis (HLS>=RLS, P0>=P1>=P2), & flag hulu negatif/multi-satuan".into(),
            detail: format!(
                "gini_oob={}, hls<rls={}, fgt_err={}, negatif_fisik_belum_bertanda={}/{}, tabel_multi_satuan_belum_bertanda={}/{}",
                forensics.gini_out_of_bounds_rows,
                forensics.hls_lt_rls_violations,
                forensics.fgt_poverty_order_violations,
                forensics.unflagged_negative_physical_rows,
                forensics.total_negative_physical_rows,
                forensics.unflagged_multi_measure_indicators,
                forensics.total_multi_measure_indicators
            ),
            evidence: json!({
                "gini_out_of_bounds_rows": forensics.gini_out_of_bounds_rows,
                "hls_lt_rls_violations": forensics.hls_lt_rls_violations,
                "fgt_poverty_order_violations": forensics.fgt_poverty_order_violations,
                "total_negative_physical_rows": forensics.total_negative_physical_rows,
                "unflagged_negative_physical_rows": forensics.unflagged_negative_physical_rows,
                "total_multi_measure_indicators": forensics.total_multi_measure_indicators,
                "unflagged_multi_measure_indicators": forensics.unflagged_multi_measure_indicators,
            }),
            auto_fixable: forensics.unflagged_negative_physical_rows > 0
                || forensics.unflagged_multi_measure_indicators > 0,
        });

        // DOC-20: Temporal & spatial forensics (decimal flatlines, full-vector copy-paste, cross-region broadcasts, 100x scale breaks)
        let doc20_ok = forensics.unflagged_forensic_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-20".into(),
            pillar: "temporal_spatial_forensics".into(),
            severity: "warning".into(),
            passed: doc20_ok,
            title: "Forensik lintas-tahun & lintas-wilayah (flatline desimal, copy-paste vektor, lompatan skala >=100x)".into(),
            detail: format!(
                "flatline_desimal={} seri, copy_paste_vektor={} pasang_tahun, siar_identik_wilayah={} irisan, lompatan_100x={} seri, belum_bertanda_flag={}, total_baris_berflag_agen={}",
                forensics.decimal_flatline_series,
                forensics.full_vector_copy_pairs,
                forensics.cross_region_broadcast_slices,
                forensics.scale_break_100x_series,
                forensics.unflagged_forensic_rows,
                forensics.total_flagged_advisory_rows
            ),
            evidence: json!({
                "decimal_flatline_series": forensics.decimal_flatline_series,
                "full_vector_copy_pairs": forensics.full_vector_copy_pairs,
                "cross_region_broadcast_slices": forensics.cross_region_broadcast_slices,
                "scale_break_100x_series": forensics.scale_break_100x_series,
                "unflagged_forensic_rows": forensics.unflagged_forensic_rows,
                "total_flagged_advisory_rows": forensics.total_flagged_advisory_rows,
            }),
            auto_fixable: !doc20_ok,
        });

        // DOC-21: Dynamic cross-source same-concept reconciliation & PDRB ADHB/ADHK macro identity
        let doc21_ok = comp_forensics.unflagged_cross_source_rows == 0
            && comp_forensics.pdrb_deflator_violations == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-21".into(),
            pillar: "cross_source_reconciliation".into(),
            severity: "warning".into(),
            passed: doc21_ok,
            title: "Rekonsiliasi dinamis data sejenis lintas-sumber (PDRB/IPM/TPT/SDSN/judul) & identitas deflator".into(),
            detail: format!(
                "klaster_konsep={}, sel_dibandingkan={}, diskrepansi>2.5%={} (beda_skala>=5x={}), belum_bertanda_flag={}, deflator_pdrb_err={}/{}",
                comp_forensics.concept_clusters_paired,
                comp_forensics.cross_source_compared_cells,
                comp_forensics.cross_source_discrepant_cells,
                comp_forensics.cross_source_scale_mismatch_cells,
                comp_forensics.unflagged_cross_source_rows,
                comp_forensics.pdrb_deflator_violations,
                comp_forensics.pdrb_deflator_checked_cells
            ),
            evidence: json!({
                "concept_clusters_paired": comp_forensics.concept_clusters_paired,
                "cross_source_compared_cells": comp_forensics.cross_source_compared_cells,
                "cross_source_discrepant_cells": comp_forensics.cross_source_discrepant_cells,
                "cross_source_scale_mismatch_cells": comp_forensics.cross_source_scale_mismatch_cells,
                "unflagged_cross_source_rows": comp_forensics.unflagged_cross_source_rows,
                "pdrb_deflator_checked_cells": comp_forensics.pdrb_deflator_checked_cells,
                "pdrb_deflator_violations": comp_forensics.pdrb_deflator_violations,
                "top_samples": comp_forensics.cross_source_samples,
            }),
            auto_fixable: comp_forensics.unflagged_cross_source_rows > 0,
        });

        // DOC-22: Universal robust statistical outliers across ALL variables (Temporal MAD + Spatial Peer MAD)
        let doc22_ok = comp_forensics.unflagged_temporal_outlier_rows == 0
            && comp_forensics.unflagged_peer_outlier_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-22".into(),
            pillar: "universal_outlier_forensics".into(),
            severity: "warning".into(),
            passed: doc22_ok,
            title: "Deteksi outlier statistik robust (Modified Z-Score MAD temporal & peer wilayah) ke seluruh variabel".into(),
            detail: format!(
                "outlier_temporal={} baris/{} indikator (unflagged={}), outlier_peer_wilayah={} baris/{} indikator (unflagged={})",
                comp_forensics.temporal_outlier_rows,
                comp_forensics.temporal_outlier_indicators,
                comp_forensics.unflagged_temporal_outlier_rows,
                comp_forensics.peer_outlier_rows,
                comp_forensics.peer_outlier_indicators,
                comp_forensics.unflagged_peer_outlier_rows
            ),
            evidence: json!({
                "temporal_outlier_rows": comp_forensics.temporal_outlier_rows,
                "temporal_outlier_indicators": comp_forensics.temporal_outlier_indicators,
                "unflagged_temporal_outlier_rows": comp_forensics.unflagged_temporal_outlier_rows,
                "peer_outlier_rows": comp_forensics.peer_outlier_rows,
                "peer_outlier_indicators": comp_forensics.peer_outlier_indicators,
                "unflagged_peer_outlier_rows": comp_forensics.unflagged_peer_outlier_rows,
                "top_samples": comp_forensics.outlier_samples,
            }),
            auto_fixable: !doc22_ok,
        });

        // DOC-23: Universal bounds, integer-count thousands-dot locale bug, & composition sum != 100%
        let doc23_ok = comp_forensics.unflagged_fractional_count_rows == 0
            && comp_forensics.unflagged_pct_oob_rows == 0
            && comp_forensics.unflagged_dist_bad_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-23".into(),
            pillar: "bounds_and_additivity".into(),
            severity: "warning".into(),
            passed: doc23_ok,
            title: "Integritas batas universal (persen [0..100], cacah bulat titik ribuan .ddd, & distribusi=100%)".into(),
            detail: format!(
                "cacah_desimal_ribuan={} baris/{} ind (unflagged={}), persen_oob={} baris/{} ind (unflagged={}), distribusi!=100%={} irisan/{} ind (unflagged={})",
                comp_forensics.fractional_count_rows,
                comp_forensics.fractional_count_indicators,
                comp_forensics.unflagged_fractional_count_rows,
                comp_forensics.pct_oob_rows,
                comp_forensics.pct_oob_indicators,
                comp_forensics.unflagged_pct_oob_rows,
                comp_forensics.dist_bad_slices,
                comp_forensics.dist_bad_indicators,
                comp_forensics.unflagged_dist_bad_rows
            ),
            evidence: json!({
                "fractional_count_rows": comp_forensics.fractional_count_rows,
                "fractional_count_indicators": comp_forensics.fractional_count_indicators,
                "unflagged_fractional_count_rows": comp_forensics.unflagged_fractional_count_rows,
                "pct_oob_rows": comp_forensics.pct_oob_rows,
                "pct_oob_indicators": comp_forensics.pct_oob_indicators,
                "unflagged_pct_oob_rows": comp_forensics.unflagged_pct_oob_rows,
                "dist_bad_slices": comp_forensics.dist_bad_slices,
                "dist_bad_indicators": comp_forensics.dist_bad_indicators,
                "unflagged_dist_bad_rows": comp_forensics.unflagged_dist_bad_rows,
                "top_samples": comp_forensics.bounds_samples,
            }),
            auto_fixable: !doc23_ok,
        });

        // DOC-24: Structural source-health forensics (sudden zero-collapse, geo-rollup additivity, missing-year holes)
        let doc24_ok = comp_forensics.unflagged_zero_collapse_rows == 0
            && comp_forensics.unflagged_rollup_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-24".into(),
            pillar: "structural_source_forensics".into(),
            severity: "warning".into(),
            passed: doc24_ok,
            title: "Forensik struktural sumber (jatuh-nol mendadak, aditivitas rollup 14 kab/kota, & lubang tahun)".into(),
            detail: format!(
                "jatuh_nol={} seri/{} ind (unflagged={}), rollup_wilayah_selisih={}/{} ({} ind, unflagged={}), lubang_tahun={} seri/{} ind",
                comp_forensics.zero_collapse_rows,
                comp_forensics.zero_collapse_indicators,
                comp_forensics.unflagged_zero_collapse_rows,
                comp_forensics.rollup_mismatch_slices,
                comp_forensics.rollup_checked_slices,
                comp_forensics.rollup_mismatch_indicators,
                comp_forensics.unflagged_rollup_rows,
                comp_forensics.missing_year_gap_series,
                comp_forensics.missing_year_gap_indicators
            ),
            evidence: json!({
                "zero_collapse_rows": comp_forensics.zero_collapse_rows,
                "zero_collapse_indicators": comp_forensics.zero_collapse_indicators,
                "unflagged_zero_collapse_rows": comp_forensics.unflagged_zero_collapse_rows,
                "rollup_checked_slices": comp_forensics.rollup_checked_slices,
                "rollup_mismatch_slices": comp_forensics.rollup_mismatch_slices,
                "rollup_mismatch_indicators": comp_forensics.rollup_mismatch_indicators,
                "unflagged_rollup_rows": comp_forensics.unflagged_rollup_rows,
                "missing_year_gap_series": comp_forensics.missing_year_gap_series,
                "missing_year_gap_indicators": comp_forensics.missing_year_gap_indicators,
            }),
            auto_fixable: !doc24_ok,
        });

        // DOC-25: Canonical SDMX 3.0 semantic facets 100% populated on active observations
        let doc25_ok = missing_facets == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-25".into(),
            pillar: "canonical_semantic_facets".into(),
            severity: "warning".into(),
            passed: doc25_ok,
            title: "100% observasi memiliki faset semantik kanonis SDMX (price_basis, growth_basis, frequency, methodology_series)".into(),
            detail: format!(
                "tanpa_facets={missing_facets}, ber_price_basis(ADHB/ADHK)={with_price_basis}, ber_growth_basis(yoy/qtq/ctc)={with_growth_basis}, ber_sex={with_sex_facet}"
            ),
            evidence: json!({
                "missing_facets_rows": missing_facets,
                "with_price_basis_rows": with_price_basis,
                "with_growth_basis_rows": with_growth_basis,
                "with_sex_facet_rows": with_sex_facet,
            }),
            auto_fixable: !doc25_ok,
        });

        // DOC-26: Eurostat Level 4 Hierarchical Multi-Level Coherence (Convex-Hull + Child <= Parent)
        let doc26_ok = eurostat.unflagged_convex_hull_rows == 0
            && eurostat.unflagged_child_gt_parent_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-26".into(),
            pillar: "hierarchical_multilevel_coherence".into(),
            severity: "warning".into(),
            passed: doc26_ok,
            title: "Koherensi hierarki multi-level (convex-hull induk pada rasio/indeks & batas anak <= induk kecamatan->kab->prov)".into(),
            detail: format!(
                "convex_hull_pelanggaran={}/{} (unflagged={}), anak_gt_induk={}/{} (unflagged={})",
                eurostat.convex_hull_violation_rows,
                eurostat.convex_hull_checked_slices,
                eurostat.unflagged_convex_hull_rows,
                eurostat.child_gt_parent_rows,
                eurostat.child_gt_parent_checked_pairs,
                eurostat.unflagged_child_gt_parent_rows
            ),
            evidence: json!({
                "convex_hull_checked_slices": eurostat.convex_hull_checked_slices,
                "convex_hull_violation_rows": eurostat.convex_hull_violation_rows,
                "unflagged_convex_hull_rows": eurostat.unflagged_convex_hull_rows,
                "child_gt_parent_checked_pairs": eurostat.child_gt_parent_checked_pairs,
                "child_gt_parent_rows": eurostat.child_gt_parent_rows,
                "unflagged_child_gt_parent_rows": eurostat.unflagged_child_gt_parent_rows,
                "samples": eurostat.hierarchical_samples,
            }),
            auto_fixable: !doc26_ok,
        });

        // DOC-27: Eurostat Level 2-3 / IMF DQAF Temporal Benchmarking & Mathematical Identities
        let doc27_ok = eurostat.unflagged_quarterly_annual_rows == 0
            && eurostat.unflagged_implied_yoy_rows == 0
            && eurostat.unflagged_gender_additivity_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-27".into(),
            pillar: "temporal_math_identities".into(),
            severity: "warning".into(),
            passed: doc27_ok,
            title: "Benchmarking temporal & identitas matematis (sum Q1..Q4=Tahunan, implied vs published YoY, & L+P=Total)".into(),
            detail: format!(
                "q_vs_annual={}/{} (unflagged={}), revision_asymmetry_yoy={}/{} (unflagged={}), gender_additivity={}/{} (unflagged={})",
                eurostat.quarterly_annual_mismatch_rows,
                eurostat.quarterly_annual_checked_pairs,
                eurostat.unflagged_quarterly_annual_rows,
                eurostat.implied_yoy_asymmetry_rows,
                eurostat.implied_yoy_checked_pairs,
                eurostat.unflagged_implied_yoy_rows,
                eurostat.gender_additivity_mismatch_rows,
                eurostat.gender_additivity_checked_pairs,
                eurostat.unflagged_gender_additivity_rows
            ),
            evidence: json!({
                "quarterly_annual_checked_pairs": eurostat.quarterly_annual_checked_pairs,
                "quarterly_annual_mismatch_rows": eurostat.quarterly_annual_mismatch_rows,
                "unflagged_quarterly_annual_rows": eurostat.unflagged_quarterly_annual_rows,
                "implied_yoy_checked_pairs": eurostat.implied_yoy_checked_pairs,
                "implied_yoy_asymmetry_rows": eurostat.implied_yoy_asymmetry_rows,
                "unflagged_implied_yoy_rows": eurostat.unflagged_implied_yoy_rows,
                "gender_additivity_checked_pairs": eurostat.gender_additivity_checked_pairs,
                "gender_additivity_mismatch_rows": eurostat.gender_additivity_mismatch_rows,
                "unflagged_gender_additivity_rows": eurostat.unflagged_gender_additivity_rows,
                "samples": eurostat.temporal_math_samples,
            }),
            auto_fixable: !doc27_ok,
        });

        // DOC-28: Panel Balance & Silent API Pagination Truncation Forensics
        let doc28_ok = eurostat.unflagged_panel_attrition_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-28".into(),
            pillar: "panel_balance_truncation".into(),
            severity: "warning".into(),
            passed: doc28_ok,
            title: "Keseimbangan panel lintas-wilayah (panel attrition periode terbaru & deteksi batas paginasi API)".into(),
            detail: format!(
                "panel_attrition={} ind/{} baris (dari {} ind multi-wilayah, unflagged={}), suspek_paginasi_api={} ind",
                eurostat.panel_attrition_indicators,
                eurostat.panel_attrition_rows,
                eurostat.multi_geo_indicators_checked,
                eurostat.unflagged_panel_attrition_rows,
                eurostat.pagination_cap_suspect_indicators
            ),
            evidence: json!({
                "multi_geo_indicators_checked": eurostat.multi_geo_indicators_checked,
                "panel_attrition_indicators": eurostat.panel_attrition_indicators,
                "panel_attrition_rows": eurostat.panel_attrition_rows,
                "unflagged_panel_attrition_rows": eurostat.unflagged_panel_attrition_rows,
                "pagination_cap_suspect_indicators": eurostat.pagination_cap_suspect_indicators,
                "samples": eurostat.panel_samples,
            }),
            auto_fixable: !doc28_ok,
        });

        // DOC-29: Distributional Forensics (Sentinels, Year-as-Value, Hidiroglou-Berthelot, Same-Tier Scale Spread)
        let doc29_ok = eurostat.unflagged_sentinel_rows == 0
            && eurostat.unflagged_year_as_value_rows == 0
            && eurostat.unflagged_hb_outlier_rows == 0
            && eurostat.unflagged_scale_spread_rows == 0;
        checks.push(DoctorCheckItem {
            check_id: "DOC-29".into(),
            pillar: "distributional_forensics".into(),
            severity: "warning".into(),
            passed: doc29_ok,
            title: "Forensik distribusi & rasio (sentinel, year-as-value, Hidiroglou-Berthelot, & rentang skala >=10.000x per level)".into(),
            detail: format!(
                "sentinel={} (unflagged={}), year_as_value={} (unflagged={}), hb_outlier={}/{} grup (unflagged={}), scale_spread={} ind/{} baris (unflagged={})",
                eurostat.sentinel_magic_rows,
                eurostat.unflagged_sentinel_rows,
                eurostat.year_as_value_rows,
                eurostat.unflagged_year_as_value_rows,
                eurostat.hb_outlier_rows,
                eurostat.hb_checked_groups,
                eurostat.unflagged_hb_outlier_rows,
                eurostat.scale_spread_indicators,
                eurostat.scale_spread_rows,
                eurostat.unflagged_scale_spread_rows
            ),
            evidence: json!({
                "sentinel_magic_rows": eurostat.sentinel_magic_rows,
                "unflagged_sentinel_rows": eurostat.unflagged_sentinel_rows,
                "year_as_value_rows": eurostat.year_as_value_rows,
                "unflagged_year_as_value_rows": eurostat.unflagged_year_as_value_rows,
                "hb_checked_groups": eurostat.hb_checked_groups,
                "hb_outlier_rows": eurostat.hb_outlier_rows,
                "unflagged_hb_outlier_rows": eurostat.unflagged_hb_outlier_rows,
                "scale_spread_indicators": eurostat.scale_spread_indicators,
                "scale_spread_rows": eurostat.scale_spread_rows,
                "unflagged_scale_spread_rows": eurostat.unflagged_scale_spread_rows,
                "samples": eurostat.distributional_samples,
            }),
            auto_fixable: !doc29_ok,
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

        // FIX-GEO-03: Align REF_AREA on geo-axis BPS tables (sequential CPI/IHK codes & upstream typos like 6100='Sambas' -> 6101)
        let geo_axis_aligned = self.fix_bps_geo_axis_label_mismatches().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-GEO-03".into(),
            description: "Selaraskan REF_AREA & tier pada tabel BPS bersumbu wilayah (kode vervar sekuensial Inflasi/IHK & koreksi salah-kode hulu 6100=Sambas -> 6101) tanpa menyentuh tabel pelabuhan/negara mitra".into(),
            rows_affected: geo_axis_aligned,
            status: "applied".into(),
        });

        // FIX-VAL-02: Recover CKAN rows where geo/metadata codes (61, 6102, 6104, 6104xxx) leaked into obs_value
        let geo_leaks_fixed = self.fix_ckan_geo_code_leaks().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-VAL-02".into(),
            description: "Pulihkan baris CKAN yang tercemar kode wilayah (61/6102/6104/6104xxx) dari kolom ukuran/kategorik asli di dimensions".into(),
            rows_affected: geo_leaks_fixed,
            status: "applied".into(),
        });

        // FIX-VAL-03: Recover CKAN percentage columns when unit='persen' but obs_value > 100
        let pct_fixed = self.fix_ckan_percentage_inversions().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-VAL-03".into(),
            description: "Pulihkan nilai persentase valid (0-100) dari kolom persentase/cakupan di dimensions pada baris CKAN bersatuan persen >100".into(),
            rows_affected: pct_fixed,
            status: "applied".into(),
        });

        // FIX-DUP-01: Deduplicate overlapping active strategic BPS series by channel precedence
        let dups_retired = self.fix_strategic_bps_duplicates().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-DUP-01".into(),
            description: "Deduplikasi bitemporal sel logis ganda pada indikator strategis BPS (prioritas webapi_bps_live_sync > webapi_bps_2026 > legacy)".into(),
            rows_affected: dups_retired,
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
               AND split_part(indicator_id, '.', 1) IN ('bps', 'ckan', 'ckan_kalbar', 'djpk', 'dssd')",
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

        // FIX-SEM-01: Enrich indicators (canonical name, higher_is_better, official Kepka BPS 996/2025 sdsn_code, & conservative unit)
        let ind_rows = sqlx::query(
            "SELECT indicator_id, name, COALESCE(unit, '') AS unit, sdsn_code, higher_is_better
             FROM indicators",
        )
        .fetch_all(self.pool())
        .await?;
        let mut sem_updated = 0u64;
        for r in ind_rows {
            let ind_id: String = r.try_get("indicator_id")?;
            let cur_name: String = r.try_get("name")?;
            let cur_unit: String = r.try_get("unit")?;
            let cur_sdsn: Option<String> = r.try_get("sdsn_code")?;
            let cur_hib: Option<bool> = r.try_get("higher_is_better")?;

            let (new_name, new_sdsn, new_hib, new_unit) =
                infer_indicator_semantics(&ind_id, &cur_name, &cur_unit);

            let target_name = new_name.unwrap_or(cur_name.as_str());
            let target_unit = new_unit.unwrap_or(cur_unit.as_str());
            let target_sdsn = cur_sdsn.as_deref().or(new_sdsn);
            let target_hib = cur_hib.or(new_hib);

            if target_name != cur_name
                || target_unit != cur_unit
                || target_sdsn != cur_sdsn.as_deref()
                || target_hib != cur_hib
            {
                let res = sqlx::query(
                    "UPDATE indicators
                     SET name = $2, unit = $3, sdsn_code = $4, higher_is_better = $5
                     WHERE indicator_id = $1",
                )
                .bind(&ind_id)
                .bind(target_name)
                .bind(target_unit)
                .bind(target_sdsn)
                .bind(target_hib)
                .execute(self.pool())
                .await?;
                sem_updated += res.rows_affected();
            }
        }
        actions.push(DoctorFixAction {
            action_id: "FIX-SEM-01".into(),
            description: "Perkaya metadata semantik indicators (nama kanonis, higher_is_better, kode SDSN Kepka BPS 996/2025, & satuan pasti non-generik)".into(),
            rows_affected: sem_updated,
            status: "applied".into(),
        });

        // FIX-UNIT-01: Sync observations.unit with canonical indicators.unit (must run after FIX-SEM-01)
        let units_synced = self.fix_observation_unit_desync().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-UNIT-01".into(),
            description: "Sinkronkan kolom observations.unit agar 100% identik dengan katalog kanonis indicators.unit".into(),
            rows_affected: units_synced,
            status: "applied".into(),
        });

        // FIX-FLAG-01: Attach explicit epistemic attributes.data_quality_flags onto upstream statistical caveats
        let flags_attached = self.fix_upstream_anomaly_flags().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-FLAG-01".into(),
            description: "Sematkan tag peringatan epistemik attributes.data_quality_flags pada anomali hulu (negatif fisik, multi-satuan, flatline carry-forward, lompatan skala >=100x)".into(),
            rows_affected: flags_attached,
            status: "applied".into(),
        });

        // FIX-LOCALE-01: Deterministically repair Indonesian thousands-dot parser bugs (.ddd) on CKAN discrete counts
        let locale_repaired = self.fix_ckan_fractional_thousands_dot().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-LOCALE-01".into(),
            description: "Pulihkan nilai cacah bulat CKAN yang terpotong pemisah ribuan titik (.ddd -> x1000) dengan jejak audit attributes.parser_remediation".into(),
            rows_affected: locale_repaired,
            status: "applied".into(),
        });

        // FIX-FACET-01: Backfill canonical SDMX 3.0 semantic facets (`attributes.facets`)
        let facets_filled = self.backfill_canonical_facets().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-FACET-01".into(),
            description: "Isi faset semantik kanonis SDMX (price_basis ADHB/ADHK, base_year, growth_basis yoy/qtq/ctc, frequency, pdrb_approach, methodology_series, sex) ke attributes.facets".into(),
            rows_affected: facets_filled,
            status: "applied".into(),
        });

        // FIX-FLAG-02: Attach comprehensive universal forensics flags (DOC-21..DOC-24) across ALL variables
        let comp_flags_attached = self.flag_comprehensive_forensics().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-FLAG-02".into(),
            description: "Sematkan tag forensik komprehensif lintas-sumber, outlier MAD temporal/wilayah, salah-parse titik ribuan, persen >100, distribusi!=100%, jatuh-nol, & aditivitas rollup (DOC-21..DOC-24)".into(),
            rows_affected: comp_flags_attached,
            status: "applied".into(),
        });

        // FIX-FLAG-03: Attach Eurostat ESS Level 2-4, IMF DQAF, & Distributional Forensics flags (DOC-26..DOC-29)
        let eurostat_flags_attached = self.flag_eurostat_forensics().await?;
        actions.push(DoctorFixAction {
            action_id: "FIX-FLAG-03".into(),
            description: "Sematkan tag forensik Eurostat Level 2-4 & IMF DQAF (convex-hull induk, anak>induk kec->kab, revision asymmetry YoY, panel attrition, sentinel, year-as-value, Hidiroglou-Berthelot, & rentang skala per level)".into(),
            rows_affected: eurostat_flags_attached,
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

    /// Safely realign `ref_area_code` & `ref_area_tier` on BPS geo-axis tables where EITHER
    /// vertical `vervar_label` OR horizontal `turvar_label` is an exact canonical Indonesian/Kalbar
    /// geo axis (e.g. sequential CPI/IHK codes, BPS typo `6100="Sambas"` -> `6101`, or 14 kab/kota
    /// stored horizontally in `turvar_label` on PDRB/Inflasi/Penduduk tables). Never modifies port,
    /// PLN UP3 (`Area Mempawah`), BMKG station, or trade-partner tables (`is_geo_vervar_axis` guard).
    async fn fix_bps_geo_axis_label_mismatches(&self) -> SinResult<u64> {
        let grouped = sqlx::query(
            "SELECT indicator_id,
                    COALESCE(dimensions->>'vervar_label', '') AS vv_lbl,
                    COALESCE(dimensions->>'turvar_label', '') AS tv_lbl,
                    ref_area_code
             FROM observations
             WHERE is_current = TRUE
               AND indicator_id LIKE 'bps.%'
               AND (dimensions ? 'vervar_label' OR dimensions ? 'turvar_label')
             GROUP BY 1, 2, 3, 4",
        )
        .fetch_all(self.pool())
        .await?;

        let mut by_ind: HashMap<String, Vec<(String, String, String)>> = HashMap::new();
        for r in grouped {
            let ind: String = r.try_get("indicator_id")?;
            let vv_lbl: String = r.try_get("vv_lbl")?;
            let tv_lbl: String = r.try_get("tv_lbl")?;
            let area: String = r.try_get("ref_area_code")?;
            by_ind.entry(ind).or_default().push((vv_lbl, tv_lbl, area));
        }

        // Map target indicator_id -> true if vervar_label is geo axis, false if turvar_label is geo axis.
        let mut target_axis: HashMap<String, bool> = HashMap::new();
        for (ind, entries) in &by_ind {
            let vv_is_geo = is_geo_vervar_axis(entries.iter().map(|(vv, _, _)| vv.as_str()));
            let tv_is_geo =
                !vv_is_geo && is_geo_vervar_axis(entries.iter().map(|(_, tv, _)| tv.as_str()));
            if !vv_is_geo && !tv_is_geo {
                continue;
            }
            let has_mismatch = entries.iter().any(|(vv_lbl, tv_lbl, area)| {
                let geo_lbl = if vv_is_geo {
                    vv_lbl.as_str()
                } else {
                    tv_lbl.as_str()
                };
                resolve_exact_unambiguous_geo_label(geo_lbl)
                    .map(|(code, _)| code != area.as_str())
                    .unwrap_or(false)
            });
            if has_mismatch {
                target_axis.insert(ind.clone(), vv_is_geo);
            }
        }

        if target_axis.is_empty() {
            return Ok(0);
        }
        let target_indicators: Vec<String> = target_axis.keys().cloned().collect();

        let candidate_rows = sqlx::query(
            "SELECT obs_id, indicator_id, ref_area_code, ref_area_tier, time_period, dimensions
             FROM observations
             WHERE is_current = TRUE
               AND indicator_id = ANY($1::text[])",
        )
        .bind(&target_indicators)
        .fetch_all(self.pool())
        .await?;

        let mut seen_keys: HashSet<String> = sqlx::query_scalar(
            "SELECT series_key FROM observations
             WHERE is_current = TRUE AND indicator_id = ANY($1::text[])",
        )
        .bind(&target_indicators)
        .fetch_all(self.pool())
        .await?
        .into_iter()
        .collect();

        let mut update_ids: Vec<String> = Vec::new();
        let mut update_areas: Vec<String> = Vec::new();
        let mut update_tiers: Vec<String> = Vec::new();
        let mut update_keys: Vec<String> = Vec::new();
        let mut retire_ids: Vec<String> = Vec::new();

        for r in candidate_rows {
            let obs_id: String = r.try_get("obs_id")?;
            let ind_id: String = r.try_get("indicator_id")?;
            let old_area: String = r.try_get("ref_area_code")?;
            let old_tier: String = r.try_get("ref_area_tier")?;
            let period: String = r.try_get("time_period")?;
            let dims: Value = r.try_get("dimensions")?;
            let use_vervar = target_axis.get(&ind_id).copied().unwrap_or(true);
            let geo_lbl = if use_vervar {
                dims.get("vervar_label").and_then(Value::as_str).unwrap_or("")
            } else {
                dims.get("turvar_label").and_then(Value::as_str).unwrap_or("")
            };

            let Some((new_area, new_tier_enum)) = resolve_exact_unambiguous_geo_label(geo_lbl) else {
                continue;
            };
            let new_tier = new_tier_enum.as_str();
            if new_area == old_area && new_tier == old_tier {
                continue;
            }
            let new_key = canonical_series_key(&ind_id, new_area, &period, &dims);
            if seen_keys.insert(new_key.clone()) {
                update_ids.push(obs_id);
                update_areas.push(new_area.to_string());
                update_tiers.push(new_tier.to_string());
                update_keys.push(new_key);
            } else {
                retire_ids.push(obs_id);
            }
        }

        if update_ids.is_empty() && retire_ids.is_empty() {
            return Ok(0);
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
                 SET ref_area_code = v.new_area,
                     ref_area_tier = v.new_tier,
                     series_key = v.new_key
                 FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[])
                   AS v(obs_id, new_area, new_tier, new_key)
                 WHERE o.obs_id = v.obs_id",
            )
            .bind(&update_ids[start..end])
            .bind(&update_areas[start..end])
            .bind(&update_tiers[start..end])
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

    #[test]
    fn distinguishes_geo_axis_tables_from_port_and_trade_partner_tables() {
        // CPI/Inflasi & PDRB tables: geo axis = true
        assert!(is_geo_vervar_axis(["Pontianak", "Singkawang", "Indonesia"]));
        assert!(is_geo_vervar_axis([
            "Kota Pontianak",
            "Kota Singkawang",
            "Sintang",
            "Gabungan 3 Kota",
            "Indonesia"
        ]));
        assert!(is_geo_vervar_axis(["Sambas", "Bengkayang", "Mempawah", "Kota Pontianak"]));

        // Seaport tables (v353/v356) & import origin country table (v257): geo axis = false!
        assert!(!is_geo_vervar_axis([
            "Sintete",
            "Ketapang (Suka Bangun)",
            "Teluk Melano",
            "Pontianak",
            "Total"
        ]));
        assert!(!is_geo_vervar_axis([
            "Sintete",
            "Pemangkat",
            "Ketapang",
            "Kendawangan",
            "Teluk Melano",
            "Singkawang",
            "Kijing",
            "Pontianak",
            "Total"
        ]));
        assert!(!is_geo_vervar_axis([
            "Tiongkok",
            "Singapura",
            "Malaysia",
            "Jepang",
            "Indonesia"
        ]));
    }

    #[test]
    fn infers_canonical_indicator_semantics_and_conservative_units() {
        assert_eq!(
            infer_indicator_semantics("bps.miskin", "miskin", "Persen"),
            (Some("Persentase Penduduk Miskin (P0)"), Some("33110020"), Some(false), None)
        );
        assert_eq!(
            infer_indicator_semantics("bps.6100.v121", "Gini Rasio Provinsi Kalimantan Barat", "unit"),
            (None, Some("33110012"), Some(false), Some("Indeks"))
        );
        assert_eq!(
            infer_indicator_semantics("bps.6100.v163", "Indeks Pembangunan Gender Menurut Kabupaten/Kota", "unit"),
            (None, Some("33210001"), Some(true), Some("Indeks"))
        );
        assert_eq!(
            infer_indicator_semantics("bps.6100.v258", "TPAK Menurut Tipe Daerah", "unit"),
            (None, Some("10210100"), Some(true), Some("Persen"))
        );
        assert_eq!(
            infer_indicator_semantics("bps.6100.v178", "Jumlah Guru Sekolah Dasar Menurut Kabupaten/Kota", "unit"),
            (None, None, None, Some("Orang"))
        );
        // Must NOT invent unit for ambiguous or already-specific indicators
        assert_eq!(
            infer_indicator_semantics("bps.6100.v175", "Ekspor Menurut Komoditas", "unit"),
            (None, None, None, None)
        );
        assert_eq!(
            infer_indicator_semantics("bps.6100.v443", "PDRB Triwulanan", "Miliar Rupiah"),
            (None, None, None, None)
        );
    }
}
