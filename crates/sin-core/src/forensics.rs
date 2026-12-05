use std::collections::{BTreeSet, HashMap};

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::Row;

use crate::error::SinResult;
use crate::store::CentralStore;

/// Per-flag summary row returned by `sin anomalies` / `GET /api/v1/anomalies`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct FlagCountRow {
    pub flag: String,
    pub rows: i64,
    pub indicators: i64,
}

/// Actionable source-quality anomaly row for Walidata / AI agent triage.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AnomalyTriageRow {
    pub obs_id: String,
    pub indicator_id: String,
    pub indicator_name: String,
    pub ref_area_code: String,
    pub time_period: String,
    pub obs_value: Option<f64>,
    pub unit: String,
    pub flags: Vec<String>,
    pub source_system: String,
}

/// Structured anomaly triage report across all `4,427+` variables (`sin anomalies`).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AnomalyTriageReport {
    pub schema_version: String,
    pub generated_at: String,
    pub total_flagged_rows: i64,
    pub total_flagged_indicators: i64,
    pub filter_flag: Option<String>,
    pub filter_area: Option<String>,
    pub filter_indicator_prefix: Option<String>,
    pub by_flag: Vec<FlagCountRow>,
    pub rows: Vec<AnomalyTriageRow>,
}

/// Compact diagnostic offender sample embedded inside `DOC-21..DOC-24` evidence so agents
/// and Walidata can inspect exact culprit variables, territories, and years immediately.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalySample {
    pub indicator_id: String,
    pub indicator_name: String,
    pub ref_area_code: String,
    pub time_period: String,
    pub detail: String,
}

/// Comprehensive variable-agnostic statistical, cross-source, and structural forensics snapshot
/// automatically spanning all active indicators (current & newly ingested).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComprehensiveForensicsSnapshot {
    // DOC-21: Dynamic cross-source same-concept reconciliation & macro identities
    pub concept_clusters_paired: usize,
    pub cross_source_compared_cells: i64,
    pub cross_source_discrepant_cells: i64,
    pub cross_source_scale_mismatch_cells: i64,
    pub unflagged_cross_source_rows: i64,
    pub pdrb_deflator_checked_cells: i64,
    pub pdrb_deflator_violations: i64,
    pub cross_source_samples: Vec<AnomalySample>,

    // DOC-22: Universal robust outliers (Temporal MAD + Cross-Region Peer MAD)
    pub temporal_outlier_rows: i64,
    pub temporal_outlier_indicators: i64,
    pub unflagged_temporal_outlier_rows: i64,
    pub peer_outlier_rows: i64,
    pub peer_outlier_indicators: i64,
    pub unflagged_peer_outlier_rows: i64,
    pub outlier_samples: Vec<AnomalySample>,

    // DOC-23: Universal bounds, integer-count locale-dot bug, & composition sum != 100%
    pub fractional_count_rows: i64,
    pub fractional_count_indicators: i64,
    pub unflagged_fractional_count_rows: i64,
    pub pct_oob_rows: i64,
    pub pct_oob_indicators: i64,
    pub unflagged_pct_oob_rows: i64,
    pub dist_bad_slices: i64,
    pub dist_bad_indicators: i64,
    pub unflagged_dist_bad_rows: i64,
    pub bounds_samples: Vec<AnomalySample>,

    // DOC-24: Structural source health (zero-collapse, geo-rollup additivity, missing-year holes)
    pub zero_collapse_rows: i64,
    pub zero_collapse_indicators: i64,
    pub unflagged_zero_collapse_rows: i64,
    pub rollup_checked_slices: i64,
    pub rollup_mismatch_slices: i64,
    pub rollup_mismatch_indicators: i64,
    pub unflagged_rollup_rows: i64,
    pub missing_year_gap_series: i64,
    pub missing_year_gap_indicators: i64,
    pub structural_samples: Vec<AnomalySample>,
}

/// Dynamically classify ANY indicator (current or future, zero hardcoded indicator IDs) into
/// a canonical concept group for automatic cross-source reconciliation:
/// 1. Official Kepka BPS 996/2025 `sdsn_code` (when present)
/// 2. Macro/sectoral semantic concept extractor (PDRB ADHB/ADHK, LPE, IPM, TPT, Kemiskinan, Gini, HLS, RLS, IKLH, IDSD, RTLH, Stunting, etc.)
/// 3. Zero-config normalized title key (strips `[Seri YYYY]`, years, and territory/table boilerplate)
///    so any two future variables describing the same phenomenon across sources automatically pair.
pub fn classify_semantic_concept(
    sdsn_code: Option<&str>,
    name: &str,
    _unit: &str,
) -> Option<String> {
    let low = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();

    // 1. Canonical macro/sectoral concepts (takes priority so SDSN-tagged & untagged tables join together)
    let is_pdrb = low.contains("pdrb") || low.contains("produk domestik regional bruto");
    if is_pdrb {
        let is_quarterly = low.contains("triwulan") || low.contains("kuartal");
        if !is_quarterly {
            if (low.contains("laju pertumbuhan") || low.starts_with("pertumbuhan ekonomi"))
                && !low.contains("lapangan usaha")
                && !low.contains("pengeluaran")
                && !low.contains("sektor")
            {
                return Some("macro:laju_ekonomi".into());
            }
            if low.contains("per kapita") && (low.contains("adhb") || low.contains("harga berlaku")) {
                return Some("macro:pdrb_per_kapita_adhb".into());
            }
            if (low.contains("adhb") || low.contains("harga berlaku"))
                && !low.contains("kapita")
                && !low.contains("distribusi")
                && !low.contains("laju")
                && !low.contains("pertumbuhan")
                && !low.contains("indeks")
                && !low.contains("implisit")
                && !low.contains("industri")
            {
                return Some("macro:pdrb_adhb".into());
            }
            if (low.contains("adhk") || low.contains("harga konstan"))
                && !low.contains("kapita")
                && !low.contains("distribusi")
                && !low.contains("laju")
                && !low.contains("pertumbuhan")
                && !low.contains("indeks")
                && !low.contains("implisit")
                && !low.contains("industri")
            {
                return Some("macro:pdrb_adhk".into());
            }
        }
    }

    if (low.contains("laju pertumbuhan ekonomi") || low.starts_with("pertumbuhan ekonomi"))
        && !low.contains("lapangan usaha")
        && !low.contains("pengeluaran")
        && !low.contains("triwulan")
    {
        return Some("macro:laju_ekonomi".into());
    }
    if (low.contains("indeks pembangunan manusia") || low.contains("(ipm)"))
        && !low.contains("pertumbuhan")
        && !low.contains("laju")
        && !low.contains("gender")
        && !low.contains("komponen")
        && !low.contains("menurut indikator")
    {
        return Some("macro:ipm".into());
    }
    if (low.contains("tingkat pengangguran terbuka") || low.contains("(tpt)"))
        && !low.contains("pendidikan")
        && !low.contains("jenis kelamin")
        && !low.contains("umur")
        && !low.contains("golongan")
    {
        return Some("macro:tpt".into());
    }
    if (low.contains("persentase penduduk miskin")
        || low.contains("angka kemiskinan")
        || low.contains("kemiskinan (p0)"))
        && !low.contains("garis")
        && !low.contains("indeks")
        && !low.contains("p1")
        && !low.contains("p2")
    {
        return Some("macro:kemiskinan_p0".into());
    }
    if low.contains("gini rasio") || low.contains("rasio gini") {
        return Some("macro:gini".into());
    }
    if (low.contains("harapan lama sekolah") || low.contains("(hls)"))
        && !low.contains("gender")
        && !low.contains("jenis kelamin")
    {
        return Some("macro:hls".into());
    }
    if (low.contains("rata-rata lama sekolah") || low.contains("(rls)"))
        && !low.contains("gender")
        && !low.contains("jenis kelamin")
    {
        return Some("macro:rls".into());
    }
    if low.contains("indeks daya saing daerah") || low.contains("(idsd)") {
        return Some("macro:idsd".into());
    }
    if low.contains("indeks kualitas lingkungan hidup") || low.contains("(iklh)") {
        return Some("macro:iklh".into());
    }

    // 2. Official Kepka BPS 996/2025 SDSN code (auto-clusters any future SDSN-tagged variables)
    if let Some(code) = sdsn_code.map(str::trim).filter(|c| !c.is_empty()) {
        return Some(format!("sdsn:{}", code.to_ascii_lowercase()));
    }

    // 3. Zero-config dynamic normalized title clustering for ANY future variable across sources
    let norm = normalize_generic_concept_title(&low);
    if norm.len() >= 16 {
        Some(format!("title:{norm}"))
    } else {
        None
    }
}

/// Normalize an Indonesian indicator title into a territory- and year-independent concept stem
/// so identical concepts ingested from different portals automatically cluster for cross-checks.
pub fn normalize_generic_concept_title(raw_lower: &str) -> String {
    let mut s = raw_lower.to_string();
    for pat in [
        "[seri 2010]",
        "[seri 2000]",
        "provinsi kalimantan barat",
        "kalimantan barat",
        "kabupaten mempawah",
        "kab. mempawah",
        "kab mempawah",
        "menurut kabupaten/kota",
        "menurut kab/kota",
        "per kabupaten/kota",
        "se-kalimantan barat",
        "se kalimantan barat",
        "di kabupaten",
        "di provinsi",
        "tahun",
    ] {
        s = s.replace(pat, " ");
    }
    let tokens: Vec<String> = s
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| {
            !t.is_empty()
                && !(t.len() == 4
                    && t.chars().all(|c| c.is_ascii_digit())
                    && (1990..=2035).contains(&t.parse::<i32>().unwrap_or(0)))
        })
        .map(ToOwned::to_owned)
        .collect();
    tokens.join("_")
}

/// Returns `true` when an indicator represents a discrete integer count (people, houses, schools,
/// vessels, etc.) where fractional values such as `11.554` indicate an Indonesian thousands-separator
/// `.` misparsed as a decimal point.
pub fn is_discrete_integer_count_metric(name: &str, unit: &str) -> bool {
    let u = unit.trim().to_ascii_lowercase();
    let n = name.trim().to_ascii_lowercase();
    let unit_ok = matches!(
        u.as_str(),
        "orang"
            | "jiwa"
            | "unit"
            | "desa"
            | "kelurahan"
            | "kecamatan"
            | "sekolah"
            | "rumah"
            | "kk"
            | "pelanggan"
            | "buah"
            | "ekor"
            | "kamar"
            | "tempat tidur"
    );
    let name_starts_count = n.starts_with("jumlah ")
        || n.starts_with("banyaknya ")
        || n.starts_with("tabel jumlah ")
        || n.starts_with("data rumah ");
    let name_excluded = n.contains("rata-rata")
        || n.contains("rasio")
        || n.contains("persen")
        || n.contains("indeks")
        || n.contains("kepadatan")
        || n.contains("ribu")
        || n.contains("juta")
        || n.contains("miliar")
        || n.contains("ton")
        || n.contains("kg")
        || n.contains("hektar")
        || n.contains("ha)")
        || n.contains("km")
        || n.contains("ujian nasional");
    unit_ok && name_starts_count && !name_excluded
}

/// Detects the exact `.ddd` 3-decimal pattern with a non-zero 3rd digit (e.g. `11.554`, `2.157`),
/// the empirical signature of an Indonesian thousands separator `.` misparsed as a decimal dot.
pub fn is_three_decimal_thousands_bug(val: f64) -> bool {
    if !val.is_finite() || val <= 0.0 || (val - val.floor()).abs() < 1e-9 {
        return false;
    }
    let scaled_1000 = val * 1000.0;
    let is_exact_3dec = (scaled_1000 - scaled_1000.round()).abs() < 1e-5;
    let scaled_100 = val * 100.0;
    let has_third_digit = (scaled_100 - scaled_100.round()).abs() > 1e-4;
    is_exact_3dec && has_third_digit
}

/// Safely parses an Indonesian thousands-dotted integer string (e.g. `"2.157"` -> `2157.0`,
/// `"11.554"` -> `11554.0`) strictly when the column/metric is known to be a discrete integer count.
pub fn parse_integer_count_thousands_dot(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains(',') {
        return None;
    }
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() < 2 {
        return None;
    }
    if parts[0].is_empty() || parts[0].len() > 3 || !parts[0].chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if parts[0].starts_with('0') {
        return None;
    }
    if parts[1..]
        .iter()
        .all(|p| p.len() == 3 && p.chars().all(|c| c.is_ascii_digit()))
    {
        return parts.concat().parse::<f64>().ok();
    }
    None
}

/// Returns `true` when an indicator is a bounded `[0, 100]` share/coverage percentage
/// (explicitly excluding statistically valid >100% / <0% metrics like APK, Net Exports in PDRB
/// Pengeluaran, growth rates, inflation, sex ratios, dependency ratios, and per-1000 vital rates).
pub fn is_bounded_share_percentage_metric(name: &str, unit: &str) -> bool {
    let u = unit.trim().to_ascii_lowercase();
    if !matches!(u.as_str(), "persen" | "%") {
        return false;
    }
    let n = name.trim().to_ascii_lowercase();
    let excluded = n.contains("laju")
        || n.contains("pertumbuhan")
        || n.contains("inflasi")
        || n.contains("deflasi")
        || n.contains("perubahan")
        || n.contains("rasio")
        || n.contains("indeks")
        || n.contains("ihk")
        || n.contains("ntp")
        || n.contains("ntup")
        || n.contains("y-on-y")
        || n.contains("m-to-m")
        || n.contains("c-to-c")
        || n.contains("selisih")
        || n.contains("kontribusi")
        || n.contains("kapasitas")
        || n.contains("beban")
        || n.contains("ketergantungan")
        || n.contains("jenis kelamin")
        || n.contains("angka partisipasi kasar")
        || n.contains("(apk)")
        || n.starts_with("apk ")
        || n.contains("pengeluaran")
        || n.contains("gross death rate")
        || n.contains("(gdr)")
        || n.contains("net death rate")
        || n.contains("per 1000")
        || n.contains("per 1.000");
    !excluded
}

/// Pure helper implementing SDMX Authoritative Reference + Majority Consensus logic:
/// Given `(indicator_id, normalized_value)` pairs for a discrepant `(concept, area, period)` cell,
/// returns the indices of rows that are genuinely stale, dissenting, or unresolved-ambiguous.
/// - Tier 1: Canonical strategic BPS (`bps.<slug>` without domain digits) sets the authoritative reference.
/// - Tier 2: Strict majority consensus (`> N/2` sources within `<= 1%` of median) sets the reference.
/// - Tier 3: Unresolved tie / 2-way conflict flags ALL members for human Walidata adjudication.
pub fn select_dissenting_source_indices(entries: &[(&str, f64)]) -> Vec<usize> {
    if entries.len() < 2 {
        return Vec::new();
    }
    let min_v = entries.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
    let max_v = entries.iter().map(|(_, v)| *v).fold(f64::NEG_INFINITY, f64::max);
    let denom = max_v.abs().max(min_v.abs()).max(1e-9);
    if (max_v - min_v).abs() / denom <= 0.025 {
        return Vec::new();
    }

    let is_canonical_bps = |id: &str| {
        if let Some(rest) = id.strip_prefix("bps.") {
            !rest.is_empty()
                && !rest.contains('.')
                && rest.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        } else {
            false
        }
    };

    let canon_vals: Vec<f64> = entries
        .iter()
        .filter(|(id, _)| is_canonical_bps(id))
        .map(|(_, v)| *v)
        .collect();

    let ref_val: Option<f64> = if !canon_vals.is_empty() {
        Some(canon_vals.iter().sum::<f64>() / canon_vals.len() as f64)
    } else if entries.len() >= 3 {
        let mut sorted: Vec<f64> = entries.iter().map(|(_, v)| *v).collect();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let mid = sorted.len() / 2;
        let med = if sorted.len().is_multiple_of(2) {
            (sorted[mid - 1] + sorted[mid]) / 2.0
        } else {
            sorted[mid]
        };
        let near_med = entries
            .iter()
            .filter(|(_, v)| (v - med).abs() / med.abs().max(1e-9) <= 0.01)
            .count();
        if near_med * 2 > entries.len() {
            Some(med)
        } else {
            None
        }
    } else {
        None
    };

    match ref_val {
        None => (0..entries.len()).collect(),
        Some(rv) => entries
            .iter()
            .enumerate()
            .filter(|(_, (_, v))| (v - rv).abs() / rv.abs().max(1e-9) > 0.025)
            .map(|(i, _)| i)
            .collect(),
    }
}

impl CentralStore {
    /// Load all indicators and build dynamic `(indicator_id, concept_key)` pairs ONLY for concept
    /// families that have `>= 2` distinct indicators (zero hardcoded IDs, auto-adapts to new vars).
    async fn build_paired_concept_clusters(&self) -> SinResult<(Vec<String>, Vec<String>, usize)> {
        let rows = sqlx::query(
            "SELECT indicator_id, COALESCE(name, '') AS name, COALESCE(unit, '') AS unit, sdsn_code
             FROM indicators",
        )
        .fetch_all(self.pool())
        .await?;

        let mut by_concept: HashMap<String, Vec<String>> = HashMap::new();
        for r in rows {
            let ind_id: String = r.try_get("indicator_id")?;
            let name: String = r.try_get("name")?;
            let unit: String = r.try_get("unit")?;
            let sdsn: Option<String> = r.try_get("sdsn_code")?;
            if let Some(concept) = classify_semantic_concept(sdsn.as_deref(), &name, &unit) {
                by_concept.entry(concept).or_default().push(ind_id);
            }
        }

        let mut ind_ids: Vec<String> = Vec::new();
        let mut concepts: Vec<String> = Vec::new();
        let mut cluster_count = 0usize;
        for (concept, members) in by_concept {
            if members.len() < 2 {
                continue;
            }
            cluster_count += 1;
            for ind in members {
                ind_ids.push(ind);
                concepts.push(concept.clone());
            }
        }
        Ok((ind_ids, concepts, cluster_count))
    }

    /// Execute the comprehensive 4-wave universal forensics engine (`DOC-21..DOC-24`) in parallel
    /// across ALL active variables in PostgreSQL 16 (designed to run in < 2.5s end-to-end).
    pub async fn scan_comprehensive_forensics(&self) -> SinResult<ComprehensiveForensicsSnapshot> {
        let pool = self.pool();
        let (cluster_inds, cluster_keys, concept_clusters_paired) =
            self.build_paired_concept_clusters().await?;

        // Wave A (DOC-21): Cross-source same-concept reconciliation & PDRB ADHB/ADHK deflator identity
        let wave_a_fut = async {
            if cluster_inds.is_empty() {
                return Ok((0i64, 0i64, 0i64, 0i64, 0i64, 0i64, Vec::<AnomalySample>::new()));
            }
            let summary_row = sqlx::query(
                "WITH cmap AS (
                   SELECT ind_id, concept_key
                   FROM UNNEST($1::text[], $2::text[]) AS t(ind_id, concept_key)
                 ),
                 scalar_rows AS (
                   SELECT c.concept_key, o.indicator_id, o.ref_area_code, o.time_period,
                          o.obs_value * CASE
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ '(triliun|trilyun)' THEN 1e12::double precision
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ '(miliar|milyar)' THEN 1e9::double precision
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ 'juta' THEN 1e6::double precision
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ 'ribu' THEN 1e3::double precision
                            ELSE 1.0::double precision
                          END AS norm_val,
                          COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) AS flags
                   FROM observations o
                   JOIN indicators i ON i.indicator_id = o.indicator_id
                   JOIN cmap c ON c.ind_id = o.indicator_id
                   WHERE o.is_current = TRUE
                     AND o.obs_value IS NOT NULL
                     AND o.time_period ~ '^(19|20)[0-9]{2}$'
                     AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                     AND (
                       COALESCE(o.dimensions->>'vervar_label', '') = ''
                       OR lower(btrim(COALESCE(o.dimensions->>'vervar_label', ''))) IN (
                         'pdrb', 'produk domestik regional bruto', 'total', 'jumlah',
                         'kalimantan barat', 'indonesia',
                         'sambas', 'bengkayang', 'landak', 'mempawah', 'kabupaten mempawah',
                         'sanggau', 'ketapang', 'sintang', 'kapuas hulu', 'sekadau',
                         'melawi', 'kayong utara', 'kubu raya', 'pontianak', 'kota pontianak',
                         'singkawang', 'kota singkawang'
                       )
                     )
                     AND (
                       COALESCE(o.dimensions->>'turvar_code', '0') IN ('0', '')
                       OR lower(btrim(COALESCE(o.dimensions->>'turvar_label', ''))) IN (
                         'tidak ada', 'total', 'jumlah', 'kalimantan barat',
                         'sambas', 'bengkayang', 'landak', 'mempawah', 'kabupaten mempawah',
                         'sanggau', 'ketapang', 'sintang', 'kapuas hulu', 'sekadau',
                         'melawi', 'kayong utara', 'kubu raya', 'pontianak', 'kota pontianak',
                         'singkawang', 'kota singkawang'
                       )
                     )
                 ),
                 per_ind AS (
                   SELECT concept_key, ref_area_code, time_period, indicator_id,
                          AVG(norm_val) AS v,
                          (indicator_id ~ '^bps\\.[a-z][a-z0-9_]+$') AS is_canon_bps,
                          BOOL_AND(flags ? 'cross_source_concept_discrepancy') AS all_flagged
                   FROM scalar_rows
                   GROUP BY 1, 2, 3, 4
                   HAVING COUNT(*) = 1
                 ),
                 grouped AS (
                   SELECT concept_key, ref_area_code, time_period,
                          COUNT(*) AS n_sources,
                          MIN(v) AS min_v, MAX(v) AS max_v,
                          AVG(v) FILTER (WHERE is_canon_bps) AS canon_ref,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY v) AS med_v
                   FROM per_ind
                   GROUP BY 1, 2, 3
                   HAVING COUNT(*) >= 2
                 ),
                 grouped_ref AS (
                   SELECT g.concept_key, g.ref_area_code, g.time_period,
                          g.n_sources, g.min_v, g.max_v,
                          CASE
                            WHEN g.canon_ref IS NOT NULL THEN g.canon_ref
                            WHEN g.n_sources >= 3
                              AND (SELECT COUNT(*) FROM per_ind p2
                                   WHERE p2.concept_key = g.concept_key
                                     AND p2.ref_area_code = g.ref_area_code
                                     AND p2.time_period = g.time_period
                                     AND ABS(p2.v - g.med_v) / NULLIF(GREATEST(ABS(g.med_v), 1e-9), 0) <= 0.01) * 2 > g.n_sources
                              THEN g.med_v
                            ELSE NULL
                          END AS ref_val
                   FROM grouped g
                 ),
                 dissenting AS (
                   SELECT p.concept_key, p.ref_area_code, p.time_period, p.indicator_id, p.all_flagged
                   FROM per_ind p
                   JOIN grouped_ref gr USING (concept_key, ref_area_code, time_period)
                   WHERE ABS(gr.max_v - gr.min_v) / NULLIF(GREATEST(ABS(gr.max_v), ABS(gr.min_v), 1e-9), 0) > 0.025
                     AND (
                       gr.ref_val IS NULL
                       OR ABS(p.v - gr.ref_val) / NULLIF(GREATEST(ABS(gr.ref_val), 1e-9), 0) > 0.025
                     )
                 ),
                 pdrb_pairs AS (
                   SELECT a.ref_area_code, a.time_period,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY a.v) AS adhb,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY b.v) AS adhk
                   FROM per_ind a
                   JOIN per_ind b
                     ON b.ref_area_code = a.ref_area_code AND b.time_period = a.time_period
                   WHERE a.concept_key = 'macro:pdrb_adhb' AND b.concept_key = 'macro:pdrb_adhk'
                     AND a.v > 0 AND b.v > 0
                   GROUP BY 1, 2
                 )
                 SELECT
                   (SELECT COUNT(*) FROM grouped) AS compared_cells,
                   (SELECT COUNT(*) FROM grouped
                    WHERE ABS(max_v - min_v) / NULLIF(GREATEST(ABS(max_v), ABS(min_v), 1e-9), 0) > 0.025) AS discrepant_cells,
                   (SELECT COUNT(*) FROM grouped
                    WHERE ABS(min_v) > 0 AND GREATEST(ABS(max_v / min_v), ABS(min_v / max_v)) >= 5.0) AS scale_mismatch_cells,
                   (SELECT COUNT(*) FROM dissenting WHERE NOT all_flagged) AS unflagged_discrepant,
                   (SELECT COUNT(*) FROM pdrb_pairs) AS deflator_checked,
                   (SELECT COUNT(*) FROM pdrb_pairs
                    WHERE (adhb / adhk) < 0.8 OR (adhb / adhk) > 4.0) AS deflator_viol",
            )
            .bind(&cluster_inds)
            .bind(&cluster_keys)
            .fetch_one(pool)
            .await
            .map_err(crate::error::SinError::from)?;

            let sample_rows = sqlx::query(
                "WITH cmap AS (
                   SELECT ind_id, concept_key
                   FROM UNNEST($1::text[], $2::text[]) AS t(ind_id, concept_key)
                 ),
                 scalar_rows AS (
                   SELECT c.concept_key, o.indicator_id, o.ref_area_code, o.time_period,
                          o.obs_value AS raw_val,
                          COALESCE(o.unit, i.unit, '') AS unit_lbl,
                          o.obs_value * CASE
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ '(triliun|trilyun)' THEN 1e12::double precision
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ '(miliar|milyar)' THEN 1e9::double precision
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ 'juta' THEN 1e6::double precision
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ 'ribu' THEN 1e3::double precision
                            ELSE 1.0::double precision
                          END AS norm_val
                   FROM observations o
                   JOIN indicators i ON i.indicator_id = o.indicator_id
                   JOIN cmap c ON c.ind_id = o.indicator_id
                   WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                     AND o.time_period ~ '^(19|20)[0-9]{2}$'
                     AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                     AND (
                       COALESCE(o.dimensions->>'vervar_label', '') = ''
                       OR lower(btrim(COALESCE(o.dimensions->>'vervar_label', ''))) IN (
                         'pdrb', 'produk domestik regional bruto', 'total', 'jumlah',
                         'kalimantan barat', 'indonesia',
                         'sambas', 'bengkayang', 'landak', 'mempawah', 'kabupaten mempawah',
                         'sanggau', 'ketapang', 'sintang', 'kapuas hulu', 'sekadau',
                         'melawi', 'kayong utara', 'kubu raya', 'pontianak', 'kota pontianak',
                         'singkawang', 'kota singkawang'
                       )
                     )
                     AND (
                       COALESCE(o.dimensions->>'turvar_code', '0') IN ('0', '')
                       OR lower(btrim(COALESCE(o.dimensions->>'turvar_label', ''))) IN (
                         'tidak ada', 'total', 'jumlah', 'kalimantan barat',
                         'sambas', 'bengkayang', 'landak', 'mempawah', 'kabupaten mempawah',
                         'sanggau', 'ketapang', 'sintang', 'kapuas hulu', 'sekadau',
                         'melawi', 'kayong utara', 'kubu raya', 'pontianak', 'kota pontianak',
                         'singkawang', 'kota singkawang'
                       )
                     )
                 ),
                 per_ind AS (
                   SELECT concept_key, ref_area_code, time_period, indicator_id,
                          AVG(norm_val) AS v,
                          AVG(raw_val) AS rv,
                          MIN(unit_lbl) AS u
                   FROM scalar_rows GROUP BY 1, 2, 3, 4 HAVING COUNT(*) = 1
                 )
                 SELECT concept_key, ref_area_code, time_period,
                        string_agg(indicator_id || '=' || ROUND(rv::numeric, 2)::text || ' ' || u, ' vs ' ORDER BY indicator_id) AS pair_detail,
                        ROUND((100.0 * ABS(MAX(v) - MIN(v)) / NULLIF(GREATEST(ABS(MAX(v)), ABS(MIN(v)), 1e-9), 0))::numeric, 1)::double precision AS diff_pct
                 FROM per_ind
                 GROUP BY 1, 2, 3
                 HAVING COUNT(*) >= 2
                    AND ABS(MAX(v) - MIN(v)) / NULLIF(GREATEST(ABS(MAX(v)), ABS(MIN(v)), 1e-9), 0) > 0.025
                 ORDER BY diff_pct DESC, time_period DESC
                 LIMIT 8",
            )
            .bind(&cluster_inds)
            .bind(&cluster_keys)
            .fetch_all(pool)
            .await
            .map_err(crate::error::SinError::from)?;

            let mut samples = Vec::new();
            for r in sample_rows {
                let concept: String = r.try_get("concept_key")?;
                let area: String = r.try_get("ref_area_code")?;
                let yr: String = r.try_get("time_period")?;
                let pair: String = r.try_get("pair_detail")?;
                let diff: f64 = r.try_get("diff_pct")?;
                samples.push(AnomalySample {
                    indicator_id: concept.clone(),
                    indicator_name: format!("Reconciliation {concept}"),
                    ref_area_code: area,
                    time_period: yr,
                    detail: format!("selisih {diff:.1}%: {}", pair.chars().take(160).collect::<String>()),
                });
            }

            Ok::<_, crate::error::SinError>((
                summary_row.try_get::<i64, _>("compared_cells")?,
                summary_row.try_get::<i64, _>("discrepant_cells")?,
                summary_row.try_get::<i64, _>("scale_mismatch_cells")?,
                summary_row.try_get::<i64, _>("unflagged_discrepant")?,
                summary_row.try_get::<i64, _>("deflator_checked")?,
                summary_row.try_get::<i64, _>("deflator_viol")?,
                samples,
            ))
        };

        // Wave B (DOC-22): Universal robust outliers (Temporal MAD + Cross-Region Intensive Peer MAD)
        let wave_b_fut = async {
            let row = sqlx::query(
                "WITH ann AS (
                   SELECT indicator_id, ref_area_code,
                          COALESCE(dimensions->>'vervar_code', dimensions->>'nama_kecamatan', '') AS sk1,
                          COALESCE(dimensions->>'turvar_code', '') AS sk2,
                          time_period,
                          AVG(obs_value) AS v,
                          BOOL_AND(COALESCE(attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_temporal_outlier_mad') AS flagged
                   FROM observations
                   WHERE is_current = TRUE AND obs_value IS NOT NULL AND time_period ~ '^(19|20)[0-9]{2}$'
                   GROUP BY 1, 2, 3, 4, 5
                   HAVING COUNT(*) = 1
                 ),
                 t_med AS (
                   SELECT indicator_id, ref_area_code, sk1, sk2,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY v) AS med_v
                   FROM ann GROUP BY 1, 2, 3, 4 HAVING COUNT(*) >= 4
                 ),
                 t_mad AS (
                   SELECT a.indicator_id, a.ref_area_code, a.sk1, a.sk2, m.med_v,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY ABS(a.v - m.med_v)) AS mad_v
                   FROM ann a JOIN t_med m USING (indicator_id, ref_area_code, sk1, sk2)
                   GROUP BY 1, 2, 3, 4, 5
                 ),
                 t_out AS (
                   SELECT a.indicator_id, a.flagged
                   FROM ann a JOIN t_mad c USING (indicator_id, ref_area_code, sk1, sk2)
                   WHERE ABS(c.med_v) >= 1.0 AND ABS(a.v) > 0
                     AND ((c.mad_v > 0 AND 0.6745 * ABS(a.v - c.med_v) / c.mad_v > 10.0)
                          OR (c.mad_v = 0 AND ABS(a.v - c.med_v) >= 10.0))
                     AND GREATEST(ABS(a.v / c.med_v), ABS(c.med_v / a.v)) >= 5.0
                 ),
                 p_base AS (
                   SELECT o.indicator_id,
                          COALESCE(o.dimensions->>'vervar_code', '') AS vv,
                          o.time_period, o.ref_area_code, o.obs_value AS v,
                          (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_spatial_peer_outlier') AS flagged
                   FROM observations o JOIN indicators i ON i.indicator_id = o.indicator_id
                   WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                     AND lower(COALESCE(o.unit, i.unit, '')) ~ '(persen|%|indeks|rasio|tahun|poin)'
                     AND lower(i.name) !~ '(laju|pertumbuhan|inflasi|perubahan)'
                     AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                     AND o.ref_area_tier IN ('kabkot', 'kecamatan')
                 ),
                 p_med AS (
                   SELECT indicator_id, vv, time_period,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY v) AS med_v
                   FROM p_base GROUP BY 1, 2, 3 HAVING COUNT(*) >= 6
                 ),
                 p_mad AS (
                   SELECT b.indicator_id, b.vv, b.time_period, m.med_v,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY ABS(b.v - m.med_v)) AS mad_v
                   FROM p_base b JOIN p_med m USING (indicator_id, vv, time_period)
                   GROUP BY 1, 2, 3, 4
                 ),
                 p_out AS (
                   SELECT b.indicator_id, b.flagged
                   FROM p_base b JOIN p_mad p USING (indicator_id, vv, time_period)
                   WHERE ABS(p.med_v) >= 0.5 AND p.mad_v > 0 AND ABS(b.v) > 0
                     AND 0.6745 * ABS(b.v - p.med_v) / p.mad_v > 10.0
                     AND GREATEST(ABS(b.v / p.med_v), ABS(p.med_v / b.v)) >= 4.0
                 )
                 SELECT
                   (SELECT COUNT(*) FROM t_out) AS t_rows,
                   (SELECT COUNT(DISTINCT indicator_id) FROM t_out) AS t_inds,
                   (SELECT COUNT(*) FROM t_out WHERE NOT flagged) AS t_unflagged,
                   (SELECT COUNT(*) FROM p_out) AS p_rows,
                   (SELECT COUNT(DISTINCT indicator_id) FROM p_out) AS p_inds,
                   (SELECT COUNT(*) FROM p_out WHERE NOT flagged) AS p_unflagged",
            )
            .fetch_one(pool)
            .await
            .map_err(crate::error::SinError::from)?;

            let sample_rows = sqlx::query(
                "WITH ann AS (
                   SELECT indicator_id, ref_area_code,
                          COALESCE(dimensions->>'vervar_code', dimensions->>'nama_kecamatan', '') AS sk1,
                          COALESCE(dimensions->>'turvar_code', '') AS sk2,
                          time_period, AVG(obs_value) AS v
                   FROM observations
                   WHERE is_current = TRUE AND obs_value IS NOT NULL AND time_period ~ '^(19|20)[0-9]{2}$'
                   GROUP BY 1, 2, 3, 4, 5 HAVING COUNT(*) = 1
                 ),
                 t_med AS (
                   SELECT indicator_id, ref_area_code, sk1, sk2,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY v) AS med_v
                   FROM ann GROUP BY 1, 2, 3, 4 HAVING COUNT(*) >= 4
                 ),
                 t_mad AS (
                   SELECT a.indicator_id, a.ref_area_code, a.sk1, a.sk2, m.med_v,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY ABS(a.v - m.med_v)) AS mad_v
                   FROM ann a JOIN t_med m USING (indicator_id, ref_area_code, sk1, sk2)
                   GROUP BY 1, 2, 3, 4, 5
                 )
                 SELECT DISTINCT ON (a.indicator_id)
                        a.indicator_id, LEFT(COALESCE(i.name, ''), 55) AS name,
                        a.ref_area_code, a.time_period,
                        a.v::double precision AS val,
                        c.med_v::double precision AS med,
                        GREATEST(ABS(a.v / c.med_v), ABS(c.med_v / a.v))::double precision AS ratio_x
                 FROM ann a
                 JOIN t_mad c USING (indicator_id, ref_area_code, sk1, sk2)
                 JOIN indicators i ON i.indicator_id = a.indicator_id
                 WHERE ABS(c.med_v) >= 1.0 AND ABS(a.v) > 0
                   AND ((c.mad_v > 0 AND 0.6745 * ABS(a.v - c.med_v) / c.mad_v > 10.0)
                        OR (c.mad_v = 0 AND ABS(a.v - c.med_v) >= 10.0))
                   AND GREATEST(ABS(a.v / c.med_v), ABS(c.med_v / a.v)) >= 5.0
                 ORDER BY a.indicator_id, ratio_x DESC
                 LIMIT 8",
            )
            .fetch_all(pool)
            .await
            .map_err(crate::error::SinError::from)?;

            let mut samples = Vec::new();
            for r in sample_rows {
                let ind: String = r.try_get("indicator_id")?;
                let name: String = r.try_get("name")?;
                let area: String = r.try_get("ref_area_code")?;
                let yr: String = r.try_get("time_period")?;
                let val: f64 = r.try_get("val")?;
                let med: f64 = r.try_get("med")?;
                let ratio: f64 = r.try_get("ratio_x")?;
                samples.push(AnomalySample {
                    indicator_id: ind,
                    indicator_name: name,
                    ref_area_code: area,
                    time_period: yr,
                    detail: format!("temporal MAD outlier: nilai={val:.2} vs median={med:.2} ({ratio:.1}x)"),
                });
            }

            Ok::<_, crate::error::SinError>((
                row.try_get::<i64, _>("t_rows")?,
                row.try_get::<i64, _>("t_inds")?,
                row.try_get::<i64, _>("t_unflagged")?,
                row.try_get::<i64, _>("p_rows")?,
                row.try_get::<i64, _>("p_inds")?,
                row.try_get::<i64, _>("p_unflagged")?,
                samples,
            ))
        };

        // Wave C (DOC-23): Universal bounds, integer-count thousands-dot bug, & composition sum != 100%
        let wave_c_fut = async {
            let rows = sqlx::query(
                "SELECT o.indicator_id, COALESCE(i.name, '') AS name,
                        COALESCE(o.unit, i.unit, '') AS unit,
                        o.ref_area_code, o.time_period, o.obs_value,
                        COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) AS flags
                 FROM observations o
                 JOIN indicators i ON i.indicator_id = o.indicator_id
                 WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                   AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                   AND (
                     (o.obs_value <> FLOOR(o.obs_value) AND o.obs_value > 0
                      AND lower(COALESCE(o.unit, i.unit, '')) IN ('orang','jiwa','unit','desa','kelurahan','kecamatan','sekolah','rumah','kk','pelanggan','buah','ekor','kamar','tempat tidur'))
                     OR (lower(COALESCE(o.unit, i.unit, '')) IN ('persen', '%') AND (o.obs_value < 0 OR o.obs_value > 100.5))
                   )",
            )
            .fetch_all(pool)
            .await
            .map_err(crate::error::SinError::from)?;

            let dist_row = sqlx::query(
                "WITH dist_slices AS (
                   SELECT o.indicator_id, o.ref_area_code, o.time_period,
                          SUM(o.obs_value) AS total_pct,
                          BOOL_AND(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_distribution_sum_mismatch') AS all_flagged
                   FROM observations o JOIN indicators i ON i.indicator_id = o.indicator_id
                   WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                     AND lower(i.name) ~ '(distribusi persentase|struktur.*pdrb|komposisi.*persen)'
                     AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                     AND lower(COALESCE(o.dimensions->>'vervar_label', '')) !~ '^(total|jumlah|pdrb|produk domestik|kalimantan barat|indonesia)'
                   GROUP BY 1, 2, 3
                   HAVING COUNT(*) >= 4
                 )
                 SELECT
                   COUNT(*) FILTER (WHERE total_pct < 95.0 OR total_pct > 105.0) AS bad_slices,
                   COUNT(DISTINCT indicator_id) FILTER (WHERE total_pct < 95.0 OR total_pct > 105.0) AS bad_inds,
                   COUNT(*) FILTER (WHERE (total_pct < 95.0 OR total_pct > 105.0) AND NOT all_flagged) AS unflagged_slices
                 FROM dist_slices",
            )
            .fetch_one(pool)
            .await
            .map_err(crate::error::SinError::from)?;

            let mut frac_rows = 0i64;
            let mut frac_inds: BTreeSet<String> = BTreeSet::new();
            let mut unflagged_frac = 0i64;
            let mut pct_rows = 0i64;
            let mut pct_inds: BTreeSet<String> = BTreeSet::new();
            let mut unflagged_pct = 0i64;
            let mut samples: Vec<AnomalySample> = Vec::new();
            let mut sample_inds: BTreeSet<String> = BTreeSet::new();

            for r in rows {
                let ind: String = r.try_get("indicator_id")?;
                let name: String = r.try_get("name")?;
                let unit: String = r.try_get("unit")?;
                let area: String = r.try_get("ref_area_code")?;
                let period: String = r.try_get("time_period")?;
                let val: f64 = r.try_get("obs_value")?;
                let flags: Value = r.try_get("flags")?;
                let has_flag = |f: &str| {
                    flags
                        .as_array()
                        .map(|a| a.iter().any(|x| x.as_str() == Some(f)))
                        .unwrap_or(false)
                };

                if is_discrete_integer_count_metric(&name, &unit)
                    && is_three_decimal_thousands_bug(val)
                {
                    frac_rows += 1;
                    frac_inds.insert(ind.clone());
                    if !has_flag("upstream_fractional_count_locale_bug") {
                        unflagged_frac += 1;
                    }
                    if samples.len() < 8 && sample_inds.insert(format!("frac:{ind}")) {
                        samples.push(AnomalySample {
                            indicator_id: ind.clone(),
                            indicator_name: name.chars().take(60).collect(),
                            ref_area_code: area.clone(),
                            time_period: period.clone(),
                            detail: format!("nilai desimal .ddd ({val} {unit}) pada metrik cacah bulat -> indikasi salah parse titik ribuan"),
                        });
                    }
                }
                if is_bounded_share_percentage_metric(&name, &unit) && !(0.0..=100.5).contains(&val)
                {
                    pct_rows += 1;
                    pct_inds.insert(ind.clone());
                    if !has_flag("upstream_percentage_out_of_bounds") {
                        unflagged_pct += 1;
                    }
                    if samples.len() < 8 && sample_inds.insert(format!("pct:{ind}")) {
                        samples.push(AnomalySample {
                            indicator_id: ind.clone(),
                            indicator_name: name.chars().take(60).collect(),
                            ref_area_code: area,
                            time_period: period,
                            detail: format!("persentase keluar batas [0..100]: {val} ({unit})"),
                        });
                    }
                }
            }

            Ok::<_, crate::error::SinError>((
                frac_rows,
                frac_inds.len() as i64,
                unflagged_frac,
                pct_rows,
                pct_inds.len() as i64,
                unflagged_pct,
                dist_row.try_get::<i64, _>("bad_slices")?,
                dist_row.try_get::<i64, _>("bad_inds")?,
                dist_row.try_get::<i64, _>("unflagged_slices")?,
                samples,
            ))
        };

        // Wave D (DOC-24): Sudden zero-collapse, clean geo-rollup additivity, & missing-year holes
        let wave_d_fut = async {
            let row = sqlx::query(
                "WITH ann AS (
                   SELECT indicator_id, ref_area_code,
                          COALESCE(dimensions->>'vervar_code', '') AS sk1,
                          COALESCE(dimensions->>'turvar_code', '') AS sk2,
                          time_period::int AS yr,
                          obs_value AS v,
                          (COALESCE(attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_sudden_zero_collapse') AS z_flag
                   FROM observations
                   WHERE is_current = TRUE AND obs_value IS NOT NULL AND time_period ~ '^(19|20)[0-9]{2}$'
                 ),
                 z_stats AS (
                   SELECT indicator_id, ref_area_code, sk1, sk2,
                          COUNT(*) FILTER (WHERE v > 0) AS pos_cnt,
                          COUNT(*) FILTER (WHERE v = 0) AS zero_cnt,
                          MIN(yr) FILTER (WHERE v > 0) AS first_pos,
                          MAX(yr) FILTER (WHERE v = 0) AS last_zero,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY v) FILTER (WHERE v > 0) AS pos_med,
                          BOOL_AND(CASE WHEN v = 0 THEN z_flag ELSE TRUE END) AS zeros_flagged,
                          MIN(yr) AS min_yr, MAX(yr) AS max_yr, COUNT(DISTINCT yr) AS distinct_yrs
                   FROM ann
                   GROUP BY 1, 2, 3, 4
                 ),
                 z_bad AS (
                   SELECT indicator_id, zeros_flagged
                   FROM z_stats
                   WHERE pos_cnt >= 3 AND zero_cnt >= 1 AND pos_med >= 10.0 AND last_zero > first_pos
                 ),
                 yr_gaps AS (
                   SELECT indicator_id
                   FROM z_stats
                   WHERE distinct_yrs >= 4 AND (max_yr - min_yr + 1) > distinct_yrs
                 ),
                 geo_tot AS (
                   SELECT o.indicator_id, o.time_period,
                          COALESCE(o.dimensions->>'turvar_code', '0') AS tv,
                          o.obs_value AS prov_val,
                          (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_rollup_additivity_mismatch') AS r_flag
                   FROM observations o JOIN indicators i ON i.indicator_id = o.indicator_id
                   WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL AND o.obs_value > 10
                     AND o.indicator_id LIKE 'bps.6100.%' AND o.ref_area_code = '6100'
                     AND lower(btrim(COALESCE(o.dimensions->>'vervar_label', ''))) IN ('kalimantan barat', 'total kalbar', 'jumlah', 'total')
                     AND lower(COALESCE(o.unit, i.unit, '')) !~ '(persen|%|indeks|rasio|tahun|rata-rata|rupiah/|kuintal/hektar|ton/ha|poin)'
                     AND lower(i.name) !~ '(persentase|tingkat|laju|indeks|rasio|rata-rata|inflasi|kapita|harga|upah|gini|ipm|tpt|tpak|apm|aps|apk|produktivitas|nilai tukar|kepadatan|umur|lama sekolah|harapan|kemiskinan)'
                     AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                 ),
                 geo_kids AS (
                   SELECT o.indicator_id, o.time_period,
                          COALESCE(o.dimensions->>'turvar_code', '0') AS tv,
                          COUNT(*) AS n_kab, SUM(o.obs_value) AS sum_kab
                   FROM observations o
                   WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                     AND o.indicator_id LIKE 'bps.6100.%' AND o.ref_area_tier = 'kabkot'
                     AND o.ref_area_code ~ '^61(0[1-9]|1[0-2]|7[12])$'
                   GROUP BY 1, 2, 3 HAVING COUNT(*) >= 10
                 ),
                 geo_cmp AS (
                   SELECT t.indicator_id, t.r_flag, t.prov_val, k.sum_kab, k.n_kab
                   FROM geo_tot t JOIN geo_kids k USING (indicator_id, time_period, tv)
                   WHERE NOT (ABS((k.sum_kab / NULLIF(t.prov_val, 0)) - k.n_kab) / k.n_kab < 0.25)
                 )
                 SELECT
                   (SELECT COUNT(*) FROM z_bad) AS z_rows,
                   (SELECT COUNT(DISTINCT indicator_id) FROM z_bad) AS z_inds,
                   (SELECT COUNT(*) FROM z_bad WHERE NOT zeros_flagged) AS z_unflagged,
                   (SELECT COUNT(*) FROM geo_cmp) AS r_checked,
                   (SELECT COUNT(*) FROM geo_cmp WHERE ABS(sum_kab - prov_val) / NULLIF(ABS(prov_val), 0) > 0.10) AS r_bad,
                   (SELECT COUNT(DISTINCT indicator_id) FROM geo_cmp WHERE ABS(sum_kab - prov_val) / NULLIF(ABS(prov_val), 0) > 0.10) AS r_inds,
                   (SELECT COUNT(*) FROM geo_cmp WHERE ABS(sum_kab - prov_val) / NULLIF(ABS(prov_val), 0) > 0.10 AND NOT r_flag) AS r_unflagged,
                   (SELECT COUNT(*) FROM yr_gaps) AS gap_series,
                   (SELECT COUNT(DISTINCT indicator_id) FROM yr_gaps) AS gap_inds",
            )
            .fetch_one(pool)
            .await
            .map_err(crate::error::SinError::from)?;

            Ok::<_, crate::error::SinError>((
                row.try_get::<i64, _>("z_rows")?,
                row.try_get::<i64, _>("z_inds")?,
                row.try_get::<i64, _>("z_unflagged")?,
                row.try_get::<i64, _>("r_checked")?,
                row.try_get::<i64, _>("r_bad")?,
                row.try_get::<i64, _>("r_inds")?,
                row.try_get::<i64, _>("r_unflagged")?,
                row.try_get::<i64, _>("gap_series")?,
                row.try_get::<i64, _>("gap_inds")?,
            ))
        };

        let (
            (
                cross_source_compared_cells,
                cross_source_discrepant_cells,
                cross_source_scale_mismatch_cells,
                unflagged_cross_source_rows,
                pdrb_deflator_checked_cells,
                pdrb_deflator_violations,
                cross_source_samples,
            ),
            (
                temporal_outlier_rows,
                temporal_outlier_indicators,
                unflagged_temporal_outlier_rows,
                peer_outlier_rows,
                peer_outlier_indicators,
                unflagged_peer_outlier_rows,
                outlier_samples,
            ),
            (
                fractional_count_rows,
                fractional_count_indicators,
                unflagged_fractional_count_rows,
                pct_oob_rows,
                pct_oob_indicators,
                unflagged_pct_oob_rows,
                dist_bad_slices,
                dist_bad_indicators,
                unflagged_dist_bad_rows,
                bounds_samples,
            ),
            (
                zero_collapse_rows,
                zero_collapse_indicators,
                unflagged_zero_collapse_rows,
                rollup_checked_slices,
                rollup_mismatch_slices,
                rollup_mismatch_indicators,
                unflagged_rollup_rows,
                missing_year_gap_series,
                missing_year_gap_indicators,
            ),
        ) = tokio::try_join!(wave_a_fut, wave_b_fut, wave_c_fut, wave_d_fut)?;

        Ok(ComprehensiveForensicsSnapshot {
            concept_clusters_paired,
            cross_source_compared_cells,
            cross_source_discrepant_cells,
            cross_source_scale_mismatch_cells,
            unflagged_cross_source_rows,
            pdrb_deflator_checked_cells,
            pdrb_deflator_violations,
            cross_source_samples,
            temporal_outlier_rows,
            temporal_outlier_indicators,
            unflagged_temporal_outlier_rows,
            peer_outlier_rows,
            peer_outlier_indicators,
            unflagged_peer_outlier_rows,
            outlier_samples,
            fractional_count_rows,
            fractional_count_indicators,
            unflagged_fractional_count_rows,
            pct_oob_rows,
            pct_oob_indicators,
            unflagged_pct_oob_rows,
            dist_bad_slices,
            dist_bad_indicators,
            unflagged_dist_bad_rows,
            bounds_samples,
            zero_collapse_rows,
            zero_collapse_indicators,
            unflagged_zero_collapse_rows,
            rollup_checked_slices,
            rollup_mismatch_slices,
            rollup_mismatch_indicators,
            unflagged_rollup_rows,
            missing_year_gap_series,
            missing_year_gap_indicators,
            structural_samples: Vec::new(),
        })
    }

    /// `FIX-FLAG-02`: Idempotently stamp epistemic `attributes.data_quality_flags` onto all upstream
    /// source anomalies detected across `DOC-21..DOC-24` (cross-source discrepancies, MAD temporal &
    /// spatial peer outliers, fractional count locale bugs, out-of-bounds percentages, broken
    /// distributions, sudden zero-collapses, and geo-rollup additivity mismatches) without altering
    /// raw upstream values.
    pub async fn flag_comprehensive_forensics(&self) -> SinResult<u64> {
        let pool = self.pool();
        let mut total_flagged = 0u64;

        // 1. Stamp cross_source_concept_discrepancy ONLY on genuinely stale/dissenting/ambiguous
        // rows (keeping authoritative canonical BPS & majority-consensus rows 100% clean!), and
        // strip stale discrepancy flags from rows that now match authoritative consensus or unit scale.
        let (cluster_inds, cluster_keys, _) = self.build_paired_concept_clusters().await?;
        if !cluster_inds.is_empty() {
            let dissenting_ids: Vec<String> = sqlx::query_scalar(
                "WITH cmap AS (
                   SELECT ind_id, concept_key
                   FROM UNNEST($1::text[], $2::text[]) AS t(ind_id, concept_key)
                 ),
                 scalar_rows AS (
                   SELECT o.obs_id, c.concept_key, o.indicator_id, o.ref_area_code, o.time_period,
                          o.obs_value * CASE
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ '(triliun|trilyun)' THEN 1e12::double precision
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ '(miliar|milyar)' THEN 1e9::double precision
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ 'juta' THEN 1e6::double precision
                            WHEN lower(COALESCE(o.unit, i.unit, '')) ~ 'ribu' THEN 1e3::double precision
                            ELSE 1.0::double precision
                          END AS norm_val
                   FROM observations o
                   JOIN indicators i ON i.indicator_id = o.indicator_id
                   JOIN cmap c ON c.ind_id = o.indicator_id
                   WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                     AND o.time_period ~ '^(19|20)[0-9]{2}$'
                     AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                     AND (
                       COALESCE(o.dimensions->>'vervar_label', '') = ''
                       OR lower(btrim(COALESCE(o.dimensions->>'vervar_label', ''))) IN (
                         'pdrb', 'produk domestik regional bruto', 'total', 'jumlah',
                         'kalimantan barat', 'indonesia',
                         'sambas', 'bengkayang', 'landak', 'mempawah', 'kabupaten mempawah',
                         'sanggau', 'ketapang', 'sintang', 'kapuas hulu', 'sekadau',
                         'melawi', 'kayong utara', 'kubu raya', 'pontianak', 'kota pontianak',
                         'singkawang', 'kota singkawang'
                       )
                     )
                     AND (
                       COALESCE(o.dimensions->>'turvar_code', '0') IN ('0', '')
                       OR lower(btrim(COALESCE(o.dimensions->>'turvar_label', ''))) IN (
                         'tidak ada', 'total', 'jumlah', 'kalimantan barat',
                         'sambas', 'bengkayang', 'landak', 'mempawah', 'kabupaten mempawah',
                         'sanggau', 'ketapang', 'sintang', 'kapuas hulu', 'sekadau',
                         'melawi', 'kayong utara', 'kubu raya', 'pontianak', 'kota pontianak',
                         'singkawang', 'kota singkawang'
                       )
                     )
                 ),
                 per_ind AS (
                   SELECT concept_key, ref_area_code, time_period, indicator_id,
                          MIN(obs_id) AS obs_id, AVG(norm_val) AS v,
                          (indicator_id ~ '^bps\\.[a-z][a-z0-9_]+$') AS is_canon_bps
                   FROM scalar_rows GROUP BY 1, 2, 3, 4 HAVING COUNT(*) = 1
                 ),
                 grouped AS (
                   SELECT concept_key, ref_area_code, time_period,
                          COUNT(*) AS n_sources,
                          MIN(v) AS min_v, MAX(v) AS max_v,
                          AVG(v) FILTER (WHERE is_canon_bps) AS canon_ref,
                          percentile_cont(0.5) WITHIN GROUP (ORDER BY v) AS med_v
                   FROM per_ind
                   GROUP BY 1, 2, 3
                   HAVING COUNT(*) >= 2
                      AND ABS(MAX(v) - MIN(v)) / NULLIF(GREATEST(ABS(MAX(v)), ABS(MIN(v)), 1e-9), 0) > 0.025
                 ),
                 grouped_ref AS (
                   SELECT g.concept_key, g.ref_area_code, g.time_period,
                          CASE
                            WHEN g.canon_ref IS NOT NULL THEN g.canon_ref
                            WHEN g.n_sources >= 3
                              AND (SELECT COUNT(*) FROM per_ind p2
                                   WHERE p2.concept_key = g.concept_key
                                     AND p2.ref_area_code = g.ref_area_code
                                     AND p2.time_period = g.time_period
                                     AND ABS(p2.v - g.med_v) / NULLIF(GREATEST(ABS(g.med_v), 1e-9), 0) <= 0.01) * 2 > g.n_sources
                              THEN g.med_v
                            ELSE NULL
                          END AS ref_val
                   FROM grouped g
                 )
                 SELECT DISTINCT p.obs_id
                 FROM per_ind p
                 JOIN grouped_ref gr USING (concept_key, ref_area_code, time_period)
                 WHERE gr.ref_val IS NULL
                    OR ABS(p.v - gr.ref_val) / NULLIF(GREATEST(ABS(gr.ref_val), 1e-9), 0) > 0.025",
            )
            .bind(&cluster_inds)
            .bind(&cluster_keys)
            .fetch_all(pool)
            .await?;

            if !dissenting_ids.is_empty() {
                let r1a = sqlx::query(
                    "UPDATE observations o
                     SET attributes = jsonb_set(
                       COALESCE(o.attributes, '{}'::jsonb),
                       '{data_quality_flags}',
                       COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"cross_source_concept_discrepancy\"]'::jsonb,
                       true
                     )
                     WHERE o.obs_id = ANY($1::text[])
                       AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'cross_source_concept_discrepancy')",
                )
                .bind(&dissenting_ids)
                .execute(pool)
                .await?;
                total_flagged += r1a.rows_affected();
            }

            // Strip stale cross_source_concept_discrepancy flags from authoritative/consensus-matching rows
            let r1b = sqlx::query(
                "UPDATE observations o
                 SET attributes = jsonb_set(
                   COALESCE(o.attributes, '{}'::jsonb),
                   '{data_quality_flags}',
                   COALESCE(
                     (SELECT jsonb_agg(elem)
                      FROM jsonb_array_elements_text(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb)) AS elem
                      WHERE elem <> 'cross_source_concept_discrepancy'),
                     '[]'::jsonb
                   ),
                   true
                 )
                 WHERE o.is_current = TRUE
                   AND COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'cross_source_concept_discrepancy'
                   AND NOT (o.obs_id = ANY($1::text[]))",
            )
            .bind(&dissenting_ids)
            .execute(pool)
            .await?;
            total_flagged += r1b.rows_affected();
        }

        // 2. Stamp upstream_temporal_outlier_mad
        let r2 = sqlx::query(
            "WITH ann AS (
               SELECT indicator_id, ref_area_code,
                      COALESCE(dimensions->>'vervar_code', dimensions->>'nama_kecamatan', '') AS sk1,
                      COALESCE(dimensions->>'turvar_code', '') AS sk2,
                      time_period, MIN(obs_id) AS obs_id, AVG(obs_value) AS v
               FROM observations
               WHERE is_current = TRUE AND obs_value IS NOT NULL AND time_period ~ '^(19|20)[0-9]{2}$'
               GROUP BY 1, 2, 3, 4, 5 HAVING COUNT(*) = 1
             ),
             t_med AS (
               SELECT indicator_id, ref_area_code, sk1, sk2,
                      percentile_cont(0.5) WITHIN GROUP (ORDER BY v) AS med_v
               FROM ann GROUP BY 1, 2, 3, 4 HAVING COUNT(*) >= 4
             ),
             t_mad AS (
               SELECT a.indicator_id, a.ref_area_code, a.sk1, a.sk2, m.med_v,
                      percentile_cont(0.5) WITHIN GROUP (ORDER BY ABS(a.v - m.med_v)) AS mad_v
               FROM ann a JOIN t_med m USING (indicator_id, ref_area_code, sk1, sk2)
               GROUP BY 1, 2, 3, 4, 5
             ),
             targets AS (
               SELECT a.obs_id
               FROM ann a JOIN t_mad c USING (indicator_id, ref_area_code, sk1, sk2)
               WHERE ABS(c.med_v) >= 1.0 AND ABS(a.v) > 0
                 AND ((c.mad_v > 0 AND 0.6745 * ABS(a.v - c.med_v) / c.mad_v > 10.0)
                      OR (c.mad_v = 0 AND ABS(a.v - c.med_v) >= 10.0))
                 AND GREATEST(ABS(a.v / c.med_v), ABS(c.med_v / a.v)) >= 5.0
             )
             UPDATE observations o
             SET attributes = jsonb_set(
               COALESCE(o.attributes, '{}'::jsonb),
               '{data_quality_flags}',
               COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"upstream_temporal_outlier_mad\"]'::jsonb,
               true
             )
             FROM targets t
             WHERE o.obs_id = t.obs_id
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_temporal_outlier_mad')",
        )
        .execute(pool)
        .await?;
        total_flagged += r2.rows_affected();

        // 3. Stamp upstream_spatial_peer_outlier
        let r3 = sqlx::query(
            "WITH p_base AS (
               SELECT o.obs_id, o.indicator_id,
                      COALESCE(o.dimensions->>'vervar_code', '') AS vv,
                      o.time_period, o.obs_value AS v
               FROM observations o JOIN indicators i ON i.indicator_id = o.indicator_id
               WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                 AND lower(COALESCE(o.unit, i.unit, '')) ~ '(persen|%|indeks|rasio|tahun|poin)'
                 AND lower(i.name) !~ '(laju|pertumbuhan|inflasi|perubahan)'
                 AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                 AND o.ref_area_tier IN ('kabkot', 'kecamatan')
             ),
             p_med AS (
               SELECT indicator_id, vv, time_period,
                      percentile_cont(0.5) WITHIN GROUP (ORDER BY v) AS med_v
               FROM p_base GROUP BY 1, 2, 3 HAVING COUNT(*) >= 6
             ),
             p_mad AS (
               SELECT b.indicator_id, b.vv, b.time_period, m.med_v,
                      percentile_cont(0.5) WITHIN GROUP (ORDER BY ABS(b.v - m.med_v)) AS mad_v
               FROM p_base b JOIN p_med m USING (indicator_id, vv, time_period)
               GROUP BY 1, 2, 3, 4
             ),
             targets AS (
               SELECT b.obs_id
               FROM p_base b JOIN p_mad p USING (indicator_id, vv, time_period)
               WHERE ABS(p.med_v) >= 0.5 AND p.mad_v > 0 AND ABS(b.v) > 0
                 AND 0.6745 * ABS(b.v - p.med_v) / p.mad_v > 10.0
                 AND GREATEST(ABS(b.v / p.med_v), ABS(p.med_v / b.v)) >= 4.0
             )
             UPDATE observations o
             SET attributes = jsonb_set(
               COALESCE(o.attributes, '{}'::jsonb),
               '{data_quality_flags}',
               COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"upstream_spatial_peer_outlier\"]'::jsonb,
               true
             )
             FROM targets t
             WHERE o.obs_id = t.obs_id
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_spatial_peer_outlier')",
        )
        .execute(pool)
        .await?;
        total_flagged += r3.rows_affected();

        // 4. Stamp upstream_fractional_count_locale_bug & upstream_percentage_out_of_bounds
        let cand_rows = sqlx::query(
            "SELECT o.obs_id, COALESCE(i.name, '') AS name,
                    COALESCE(o.unit, i.unit, '') AS unit, o.obs_value,
                    COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) AS flags
             FROM observations o JOIN indicators i ON i.indicator_id = o.indicator_id
             WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
               AND (
                 (o.obs_value <> FLOOR(o.obs_value) AND o.obs_value > 0
                  AND lower(COALESCE(o.unit, i.unit, '')) IN ('orang','jiwa','unit','desa','kelurahan','kecamatan','sekolah','rumah','kk','pelanggan','buah','ekor','kamar','tempat tidur'))
                 OR (lower(COALESCE(o.unit, i.unit, '')) IN ('persen', '%') AND (o.obs_value < 0 OR o.obs_value > 100.5))
               )",
        )
        .fetch_all(pool)
        .await?;

        let mut frac_ids: Vec<String> = Vec::new();
        let mut pct_ids: Vec<String> = Vec::new();
        for r in cand_rows {
            let oid: String = r.try_get("obs_id")?;
            let name: String = r.try_get("name")?;
            let unit: String = r.try_get("unit")?;
            let val: f64 = r.try_get("obs_value")?;
            let flags: Value = r.try_get("flags")?;
            let has_flag = |f: &str| {
                flags
                    .as_array()
                    .map(|a| a.iter().any(|x| x.as_str() == Some(f)))
                    .unwrap_or(false)
            };
            if is_discrete_integer_count_metric(&name, &unit)
                && is_three_decimal_thousands_bug(val)
                && !has_flag("upstream_fractional_count_locale_bug")
            {
                frac_ids.push(oid.clone());
            }
            if is_bounded_share_percentage_metric(&name, &unit)
                && !(0.0..=100.5).contains(&val)
                && !has_flag("upstream_percentage_out_of_bounds")
            {
                pct_ids.push(oid);
            }
        }
        for chunk in frac_ids.chunks(2000) {
            let res = sqlx::query(
                "UPDATE observations
                 SET attributes = jsonb_set(
                   COALESCE(attributes, '{}'::jsonb),
                   '{data_quality_flags}',
                   COALESCE(attributes->'data_quality_flags', '[]'::jsonb) || '[\"upstream_fractional_count_locale_bug\"]'::jsonb,
                   true
                 )
                 WHERE obs_id = ANY($1::text[])",
            )
            .bind(chunk)
            .execute(pool)
            .await?;
            total_flagged += res.rows_affected();
        }
        for chunk in pct_ids.chunks(2000) {
            let res = sqlx::query(
                "UPDATE observations
                 SET attributes = jsonb_set(
                   COALESCE(attributes, '{}'::jsonb),
                   '{data_quality_flags}',
                   COALESCE(attributes->'data_quality_flags', '[]'::jsonb) || '[\"upstream_percentage_out_of_bounds\"]'::jsonb,
                   true
                 )
                 WHERE obs_id = ANY($1::text[])",
            )
            .bind(chunk)
            .execute(pool)
            .await?;
            total_flagged += res.rows_affected();
        }

        // 5. Stamp upstream_distribution_sum_mismatch
        let r5 = sqlx::query(
            "WITH bad_dist AS (
               SELECT o.indicator_id, o.ref_area_code, o.time_period
               FROM observations o JOIN indicators i ON i.indicator_id = o.indicator_id
               WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                 AND lower(i.name) ~ '(distribusi persentase|struktur.*pdrb|komposisi.*persen)'
                 AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                 AND lower(COALESCE(o.dimensions->>'vervar_label', '')) !~ '^(total|jumlah|pdrb|produk domestik|kalimantan barat|indonesia)'
               GROUP BY 1, 2, 3
               HAVING COUNT(*) >= 4 AND (SUM(o.obs_value) < 95.0 OR SUM(o.obs_value) > 105.0)
             )
             UPDATE observations o
             SET attributes = jsonb_set(
               COALESCE(o.attributes, '{}'::jsonb),
               '{data_quality_flags}',
               COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"upstream_distribution_sum_mismatch\"]'::jsonb,
               true
             )
             FROM bad_dist b
             WHERE o.is_current = TRUE
               AND o.indicator_id = b.indicator_id
               AND o.ref_area_code = b.ref_area_code
               AND o.time_period = b.time_period
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_distribution_sum_mismatch')",
        )
        .execute(pool)
        .await?;
        total_flagged += r5.rows_affected();

        // 6. Stamp upstream_sudden_zero_collapse
        let r6 = sqlx::query(
            "WITH ann AS (
               SELECT obs_id, indicator_id, ref_area_code,
                      COALESCE(dimensions->>'vervar_code', '') AS sk1,
                      COALESCE(dimensions->>'turvar_code', '') AS sk2,
                      time_period::int AS yr, obs_value AS v
               FROM observations
               WHERE is_current = TRUE AND obs_value IS NOT NULL AND time_period ~ '^(19|20)[0-9]{2}$'
             ),
             z_bad AS (
               SELECT indicator_id, ref_area_code, sk1, sk2
               FROM ann
               GROUP BY 1, 2, 3, 4
               HAVING COUNT(*) FILTER (WHERE v > 0) >= 3
                  AND COUNT(*) FILTER (WHERE v = 0) >= 1
                  AND percentile_cont(0.5) WITHIN GROUP (ORDER BY v) FILTER (WHERE v > 0) >= 10.0
                  AND MAX(yr) FILTER (WHERE v = 0) > MIN(yr) FILTER (WHERE v > 0)
             ),
             targets AS (
               SELECT a.obs_id
               FROM ann a JOIN z_bad z USING (indicator_id, ref_area_code, sk1, sk2)
               WHERE a.v = 0
             )
             UPDATE observations o
             SET attributes = jsonb_set(
               COALESCE(o.attributes, '{}'::jsonb),
               '{data_quality_flags}',
               COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"upstream_sudden_zero_collapse\"]'::jsonb,
               true
             )
             FROM targets t
             WHERE o.obs_id = t.obs_id
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_sudden_zero_collapse')",
        )
        .execute(pool)
        .await?;
        total_flagged += r6.rows_affected();

        // 7. Stamp upstream_rollup_additivity_mismatch
        let r7 = sqlx::query(
            "WITH geo_tot AS (
               SELECT o.obs_id, o.indicator_id, o.time_period,
                      COALESCE(o.dimensions->>'turvar_code', '0') AS tv, o.obs_value AS prov_val
               FROM observations o JOIN indicators i ON i.indicator_id = o.indicator_id
               WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL AND o.obs_value > 10
                 AND o.indicator_id LIKE 'bps.6100.%' AND o.ref_area_code = '6100'
                 AND lower(btrim(COALESCE(o.dimensions->>'vervar_label', ''))) IN ('kalimantan barat', 'total kalbar', 'jumlah', 'total')
                 AND lower(COALESCE(o.unit, i.unit, '')) !~ '(persen|%|indeks|rasio|tahun|rata-rata|rupiah/|kuintal/hektar|ton/ha|poin)'
                 AND lower(i.name) !~ '(persentase|tingkat|laju|indeks|rasio|rata-rata|inflasi|kapita|harga|upah|gini|ipm|tpt|tpak|apm|aps|apk|produktivitas|nilai tukar|kepadatan|umur|lama sekolah|harapan|kemiskinan)'
                 AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
             ),
             geo_kids AS (
               SELECT o.indicator_id, o.time_period,
                      COALESCE(o.dimensions->>'turvar_code', '0') AS tv,
                      COUNT(*) AS n_kab, SUM(o.obs_value) AS sum_kab
               FROM observations o
               WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                 AND o.indicator_id LIKE 'bps.6100.%' AND o.ref_area_tier = 'kabkot'
                 AND o.ref_area_code ~ '^61(0[1-9]|1[0-2]|7[12])$'
               GROUP BY 1, 2, 3 HAVING COUNT(*) >= 10
             ),
             targets AS (
               SELECT t.obs_id
               FROM geo_tot t JOIN geo_kids k USING (indicator_id, time_period, tv)
               WHERE NOT (ABS((k.sum_kab / NULLIF(t.prov_val, 0)) - k.n_kab) / k.n_kab < 0.25)
                 AND ABS(k.sum_kab - t.prov_val) / NULLIF(ABS(t.prov_val), 0) > 0.10
             )
             UPDATE observations o
             SET attributes = jsonb_set(
               COALESCE(o.attributes, '{}'::jsonb),
               '{data_quality_flags}',
               COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"upstream_rollup_additivity_mismatch\"]'::jsonb,
               true
             )
             FROM targets t
             WHERE o.obs_id = t.obs_id
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_rollup_additivity_mismatch')",
        )
        .execute(pool)
        .await?;
        total_flagged += r7.rows_affected();

        Ok(total_flagged)
    }

    /// `FIX-LOCALE-01`: Deterministically repair unambiguous Indonesian thousands-dot parser bugs
    /// (e.g. `11.554` -> `11554`, `2.157` -> `2157`, `1.444` -> `1444`) strictly on CKAN discrete
    /// integer-count metrics (`ckan.%` / `ckan_kalbar.%`), recording an auditable W3C PROV-O
    /// `attributes.parser_remediation` trail and removing `upstream_fractional_count_locale_bug`.
    pub async fn fix_ckan_fractional_thousands_dot(&self) -> SinResult<u64> {
        let pool = self.pool();
        let rows = sqlx::query(
            "SELECT o.obs_id, COALESCE(i.name, '') AS name,
                    COALESCE(o.unit, i.unit, '') AS unit, o.obs_value
             FROM observations o
             JOIN indicators i ON i.indicator_id = o.indicator_id
             WHERE o.is_current = TRUE
               AND (o.indicator_id LIKE 'ckan.%' OR o.indicator_id LIKE 'ckan_kalbar.%')
               AND o.obs_value IS NOT NULL
               AND o.obs_value > 0
               AND o.obs_value <> FLOOR(o.obs_value)",
        )
        .fetch_all(pool)
        .await?;

        let mut target_ids: Vec<String> = Vec::new();
        let mut repaired_vals: Vec<f64> = Vec::new();
        let mut raw_vals: Vec<f64> = Vec::new();

        for r in rows {
            let oid: String = r.try_get("obs_id")?;
            let name: String = r.try_get("name")?;
            let unit: String = r.try_get("unit")?;
            let val: f64 = r.try_get("obs_value")?;
            if is_discrete_integer_count_metric(&name, &unit) && is_three_decimal_thousands_bug(val)
            {
                target_ids.push(oid);
                repaired_vals.push((val * 1000.0).round());
                raw_vals.push(val);
            }
        }

        if target_ids.is_empty() {
            return Ok(0);
        }

        let res = sqlx::query(
            "UPDATE observations AS o
             SET obs_value = v.new_val,
                 attributes = jsonb_set(
                   COALESCE(o.attributes, '{}'::jsonb)
                     || jsonb_build_object(
                          'parser_remediation', 'thousands_dot_repaired',
                          'raw_obs_value_before_locale_fix', v.old_val
                        ),
                   '{data_quality_flags}',
                   COALESCE(
                     (SELECT jsonb_agg(elem)
                      FROM jsonb_array_elements_text(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb)) AS elem
                      WHERE elem <> 'upstream_fractional_count_locale_bug'),
                     '[]'::jsonb
                   ),
                   true
                 )
             FROM UNNEST($1::text[], $2::double precision[], $3::double precision[])
               AS v(obs_id, new_val, old_val)
             WHERE o.obs_id = v.obs_id",
        )
        .bind(&target_ids)
        .bind(&repaired_vals)
        .bind(&raw_vals)
        .execute(pool)
        .await?;

        Ok(res.rows_affected())
    }

    /// Query structured anomaly triage breakdown & sample rows across all active observations
    /// carrying `attributes.data_quality_flags` (`sin anomalies` / `GET /api/v1/anomalies`).
    pub async fn query_anomaly_triage(
        &self,
        flag: Option<&str>,
        area: Option<&str>,
        indicator_prefix: Option<&str>,
        limit: i64,
    ) -> SinResult<AnomalyTriageReport> {
        let pool = self.pool();
        let flag_clean = flag.map(str::trim).filter(|s| !s.is_empty());
        let area_clean = area.map(str::trim).filter(|s| !s.is_empty());
        let ind_like = indicator_prefix
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|p| format!("{p}%"));

        let totals_fut = async {
            sqlx::query(
                "SELECT COUNT(*) AS flagged_rows,
                        COUNT(DISTINCT indicator_id) AS flagged_inds
                 FROM observations
                 WHERE is_current = TRUE
                   AND jsonb_array_length(COALESCE(attributes->'data_quality_flags', '[]'::jsonb)) > 0
                   AND ($1::text IS NULL OR COALESCE(attributes->'data_quality_flags', '[]'::jsonb) ? $1)
                   AND ($2::text IS NULL OR ref_area_code = $2)
                   AND ($3::text IS NULL OR indicator_id LIKE $3)",
            )
            .bind(flag_clean)
            .bind(area_clean)
            .bind(ind_like.as_deref())
            .fetch_one(pool)
            .await
            .map_err(crate::error::SinError::from)
        };

        let by_flag_fut = async {
            sqlx::query(
                "SELECT elem AS flag_name,
                        COUNT(*) AS rows_cnt,
                        COUNT(DISTINCT o.indicator_id) AS inds_cnt
                 FROM observations o,
                      LATERAL jsonb_array_elements_text(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb)) AS elem
                 WHERE o.is_current = TRUE
                   AND jsonb_array_length(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb)) > 0
                   AND ($1::text IS NULL OR o.ref_area_code = $1)
                   AND ($2::text IS NULL OR o.indicator_id LIKE $2)
                 GROUP BY 1
                 ORDER BY rows_cnt DESC, flag_name ASC",
            )
            .bind(area_clean)
            .bind(ind_like.as_deref())
            .fetch_all(pool)
            .await
            .map_err(crate::error::SinError::from)
        };

        let rows_fut = async {
            sqlx::query(
                "SELECT o.obs_id, o.indicator_id, COALESCE(i.name, o.indicator_name) AS name,
                        o.ref_area_code, o.time_period, o.obs_value,
                        COALESCE(o.unit, i.unit, '') AS unit,
                        COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) AS flags,
                        COALESCE(o.attributes->>'source_system', '') AS source_system
                 FROM observations o
                 LEFT JOIN indicators i ON i.indicator_id = o.indicator_id
                 WHERE o.is_current = TRUE
                   AND jsonb_array_length(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb)) > 0
                   AND ($1::text IS NULL OR COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? $1)
                   AND ($2::text IS NULL OR o.ref_area_code = $2)
                   AND ($3::text IS NULL OR o.indicator_id LIKE $3)
                 ORDER BY o.time_period DESC, o.indicator_id ASC, o.ref_area_code ASC
                 LIMIT $4",
            )
            .bind(flag_clean)
            .bind(area_clean)
            .bind(ind_like.as_deref())
            .bind(limit.clamp(1, 500))
            .fetch_all(pool)
            .await
            .map_err(crate::error::SinError::from)
        };

        let (tot_row, flag_rows, detail_rows) =
            tokio::try_join!(totals_fut, by_flag_fut, rows_fut)?;

        let by_flag: Vec<FlagCountRow> = flag_rows
            .into_iter()
            .map(|r| {
                Ok(FlagCountRow {
                    flag: r.try_get("flag_name")?,
                    rows: r.try_get("rows_cnt")?,
                    indicators: r.try_get("inds_cnt")?,
                })
            })
            .collect::<SinResult<_>>()?;

        let rows: Vec<AnomalyTriageRow> = detail_rows
            .into_iter()
            .map(|r| {
                let raw_flags: Value = r.try_get("flags")?;
                let flags = raw_flags
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(ToOwned::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                Ok(AnomalyTriageRow {
                    obs_id: r.try_get("obs_id")?,
                    indicator_id: r.try_get("indicator_id")?,
                    indicator_name: r.try_get("name")?,
                    ref_area_code: r.try_get("ref_area_code")?,
                    time_period: r.try_get("time_period")?,
                    obs_value: r.try_get("obs_value")?,
                    unit: r.try_get("unit")?,
                    flags,
                    source_system: r.try_get("source_system")?,
                })
            })
            .collect::<SinResult<_>>()?;

        Ok(AnomalyTriageReport {
            schema_version: "1.0.0".into(),
            generated_at: Utc::now().to_rfc3339(),
            total_flagged_rows: tot_row.try_get("flagged_rows")?,
            total_flagged_indicators: tot_row.try_get("flagged_inds")?,
            filter_flag: flag_clean.map(ToOwned::to_owned),
            filter_area: area_clean.map(ToOwned::to_owned),
            filter_indicator_prefix: indicator_prefix
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned),
            by_flag,
            rows,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamically_clusters_same_concept_variables_without_hardcoding_ids() {
        assert_eq!(
            classify_semantic_concept(
                None,
                "[Seri 2010] PDRB Menurut Lapangan Usaha Atas Dasar Harga Berlaku",
                "Miliar Rupiah"
            )
            .as_deref(),
            Some("macro:pdrb_adhb")
        );
        assert_eq!(
            classify_semantic_concept(
                Some("SDSN-PDRB-ADHB"),
                "Produk Domestik Regional Bruto Atas Dasar Harga Berlaku",
                "Milyar Rupiah"
            )
            .as_deref(),
            Some("macro:pdrb_adhb")
        );
        // Any brand-new future variable across two different portals clusters automatically via normalized title
        let a = classify_semantic_concept(
            None,
            "Jumlah Rumah Tidak Layak Huni Kabupaten Mempawah Tahun 2024",
            "Unit",
        );
        let b = classify_semantic_concept(
            None,
            "Jumlah Rumah Tidak Layak Huni Menurut Kabupaten/Kota Tahun 2025",
            "Unit",
        );
        assert_eq!(a, b);
        assert!(a.unwrap().starts_with("title:jumlah_rumah_tidak_layak_huni"));
    }

    #[test]
    fn detects_integer_count_thousands_dot_bug_and_protects_legitimate_decimals() {
        assert!(is_discrete_integer_count_metric(
            "Jumlah Pasien Penderita 10 Penyakit Terbanyak",
            "Orang"
        ));
        assert!(is_three_decimal_thousands_bug(11.554));
        assert!(is_three_decimal_thousands_bug(2.157));
        // 2-decimal exam scores or percentages must NOT match
        assert!(!is_three_decimal_thousands_bug(99.76));
        assert!(!is_three_decimal_thousands_bug(150.0));
        assert_eq!(parse_integer_count_thousands_dot("11.554"), Some(11554.0));
        assert_eq!(parse_integer_count_thousands_dot("1.234.567"), Some(1234567.0));
        assert_eq!(parse_integer_count_thousands_dot("0.254"), None);
        assert_eq!(parse_integer_count_thousands_dot("12,5"), None);
    }

    #[test]
    fn percentage_bounds_protects_apk_and_net_exports_while_catching_true_bugs() {
        assert!(!is_bounded_share_percentage_metric(
            "Angka Partisipasi Kasar (APK)",
            "Persen"
        ));
        assert!(!is_bounded_share_percentage_metric(
            "[Seri 2010] Distribusi PDRB Menurut Pengeluaran",
            "Persen"
        ));
        assert!(is_bounded_share_percentage_metric(
            "Cakupan Imunisasi HB0 Total",
            "%"
        ));
        assert!(is_bounded_share_percentage_metric(
            "Distribusi PDRB seri 2000 Menurut Lapangan Usaha",
            "Persen"
        ));
    }

    #[test]
    fn consensus_flags_only_stale_dissenters_while_keeping_canonical_series_clean() {
        // PDRB 2023 Mempawah: canonical bps.pdrb_adhb & consensus agree on 11075.21; ONLY stale v43 (10714.01) flagged!
        let pdrb = [
            ("bps.pdrb_adhb", 11075.21),
            ("bps.6100.v187", 11075.21),
            ("bps.6100.v460", 11075.21),
            ("bps.6100.v43", 10714.01),
        ];
        assert_eq!(select_dissenting_source_indices(&pdrb), vec![3]);

        // Majority consensus without canonical bps.<slug>: 3 sources agree, 1 outlier flagged
        let majority = [
            ("bps.6100.v187", 11075.21),
            ("bps.6100.v460", 11075.21),
            ("bps.6104.v639", 11075.21),
            ("bps.6100.v43", 10714.01),
        ];
        assert_eq!(select_dissenting_source_indices(&majority), vec![3]);

        // Unresolved 2-way DSSD OPD tie: BOTH flagged for Walidata adjudication
        let tie = [("dssd.3.30.000094", 0.0), ("dssd.5.05.000080", 11.0)];
        assert_eq!(select_dissenting_source_indices(&tie), vec![0, 1]);
    }
}
