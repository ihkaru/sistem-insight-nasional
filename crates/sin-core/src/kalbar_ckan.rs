use std::collections::HashSet;
use std::time::Duration;

use chrono::{Datelike, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::doctor::resolve_exact_unambiguous_geo_label;
use crate::error::{SinError, SinResult};
use crate::ingest::{
    IngestReport, header_looks_like_pii, is_kabkot_name_column, is_year_column,
    normalize_bank_oneda_header, parse_flexible_number, parse_tabular_bytes_smart,
    pick_best_measure_from_cells, resolve_mempawah_kecamatan_code, sha256_bytes,
};
use crate::models::{
    ActorRecord, DataClassification, GovernanceTier, ObservationInput, SourceFormat,
    SourceWatermarkInput, StatisticalActivityInput, ValidationCheckInput, assert_no_bnba_or_secret,
};
use crate::store::CentralStore;

pub const CKAN_KALBAR_BASE: &str = "https://data.kalbarprov.go.id/api/3/action";
const KALBAR_USER_AGENT: &str = "sistem-insight-nasional/2.0 (kalbar-ckan-sync)";
const KALBAR_WALIDATA_ACTOR_ID: &str = "prov-61-walidata";

/// Default strategic provincial Kalbar queries targeting kabupaten/kota-level datasets
/// that directly fill Mempawah RPJMD & cross-kab/kota comparative blind spots.
pub const CKAN_KALBAR_DEFAULT_QUERIES: &[&str] = &[
    "Indeks Kualitas Lingkungan Hidup",
    "Rumah Tidak Layak Huni",
    "Indeks Daya Saing Daerah",
    "Realisasi Investasi",
    "Perkawinan",
    "Stunting",
    "Alat Tangkap",
    "Mempawah",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KalbarCkanSyncOptions {
    pub query: Option<String>,
    pub limit: usize,
    pub force: bool,
    pub dry_run: bool,
}

impl Default for KalbarCkanSyncOptions {
    fn default() -> Self {
        Self {
            query: None,
            limit: 25,
            force: false,
            dry_run: false,
        }
    }
}

#[derive(Debug, Clone)]
struct KalbarResourceCandidate {
    id: String,
    name: String,
    format: String,
    url: String,
    datastore_active: bool,
    last_modified: Option<String>,
}

/// Normalize legacy `dev-data.kalbarprov.go.id` or plaintext `http://` links published
/// by older CKAN datasets into canonical `https://data.kalbarprov.go.id/...` URLs.
pub fn normalize_kalbar_ckan_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("https://dev-data.kalbarprov.go.id/") {
        return format!("https://data.kalbarprov.go.id/{rest}");
    }
    if let Some(rest) = trimmed.strip_prefix("http://dev-data.kalbarprov.go.id/") {
        return format!("https://data.kalbarprov.go.id/{rest}");
    }
    if let Some(rest) = trimmed.strip_prefix("http://data.kalbarprov.go.id/") {
        return format!("https://data.kalbarprov.go.id/{rest}");
    }
    trimmed.to_string()
}

/// Extract the latest 4-digit year hint (`2015..=2035`) from a dataset title, slug, or resource name.
pub fn extract_year_hint(text: &str) -> Option<i32> {
    let bytes = text.as_bytes();
    let mut best: Option<i32> = None;
    for i in 0..bytes.len().saturating_sub(3) {
        if bytes[i..i + 4].iter().all(u8::is_ascii_digit) {
            let before_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
            let after_ok = i + 4 == bytes.len() || !bytes[i + 4].is_ascii_digit();
            if before_ok
                && after_ok
                && let Ok(s) = std::str::from_utf8(&bytes[i..i + 4])
                && let Ok(yr) = s.parse::<i32>()
                && (2015..=2035).contains(&yr)
            {
                best = Some(best.map_or(yr, |cur| cur.max(yr)));
            }
        }
    }
    best
}

/// Infer default `(ref_area_code, tier)` from a Kalbar CKAN package title/slug before row-level
/// `Kabupaten / Kota` or `Kecamatan` overrides are applied.
pub fn infer_kalbar_pkg_default_area(title: &str, slug: &str) -> (&'static str, GovernanceTier) {
    let combined = format!("{title} {slug}").to_ascii_lowercase();
    if combined.contains("mempawah") {
        for (needle, code) in [
            ("siantan", "6104080"),
            ("jongkat", "6104080"),
            ("segendong", "6104090"),
            ("segedong", "6104090"),
            ("mempawah hilir", "6104100"),
            ("mempawah timur", "6104101"),
            ("sungai pinyuh", "6104110"),
            ("anjongan", "6104111"),
            ("sungai kunyit", "6104120"),
            ("toho", "6104130"),
            ("sadaniang", "6104131"),
        ] {
            if combined.contains(needle) {
                return (code, GovernanceTier::Kecamatan);
            }
        }
        return ("6104", GovernanceTier::Kabkot);
    }
    ("6100", GovernanceTier::Provinsi)
}

fn is_supported_tabular_format(fmt: &str, url: &str) -> bool {
    let f = fmt.trim().to_ascii_uppercase();
    if matches!(f.as_str(), "CSV" | "XLSX" | "XLS") {
        return true;
    }
    let u = url.trim().to_ascii_lowercase();
    u.ends_with(".csv") || u.ends_with(".xlsx") || u.ends_with(".xls")
}

fn format_priority(cand: &KalbarResourceCandidate) -> u8 {
    let f = cand.format.trim().to_ascii_uppercase();
    let base = match f.as_str() {
        "CSV" => 3,
        "XLSX" => 2,
        "XLS" => 1,
        _ => 0,
    };
    if cand.datastore_active {
        base + 4
    } else {
        base
    }
}

fn value_to_trimmed_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

/// Parse CKAN DataStore JSON records directly into canonical `ObservationInput` rows with:
/// - Strict `EA-02` PII/BNBA header and payload enforcement
/// - Kab/kota & Mempawah kecamatan territorial resolution (`Kabupaten / Kota` -> `6101..6172`)
/// - Wide multi-year column unpivoting (`2020`, `2021`, ...)
/// - Metadata/code exclusion (`_id`, `kode*`, `no`) via `pick_best_measure_from_cells`
pub fn parse_ckan_datastore_records(
    records: &[Value],
    indicator_id: &str,
    indicator_name: &str,
    default_area_code: &str,
    default_tier: GovernanceTier,
    default_unit: &str,
    default_year: &str,
    extra_dims: &Map<String, Value>,
    extra_attrs: &Map<String, Value>,
) -> SinResult<(Vec<ObservationInput>, usize)> {
    let Some(first_obj) = records.first().and_then(Value::as_object) else {
        return Ok((Vec::new(), 0));
    };

    let mut normalized_keys: Vec<(String, String)> = Vec::with_capacity(first_obj.len());
    for raw_key in first_obj.keys() {
        let norm = normalize_bank_oneda_header(raw_key);
        if norm.is_empty() {
            continue;
        }
        if header_looks_like_pii(&norm) {
            return Err(SinError::PolicyBlocked(format!(
                "kolom berindikasi PII/BNBA (`{norm}`) diblokir masuk Zona 2 (EA-02)"
            )));
        }
        normalized_keys.push((raw_key.clone(), norm));
    }

    let year_cols: Vec<(String, String)> = normalized_keys
        .iter()
        .filter_map(|(raw, norm)| is_year_column(norm).map(|yr| (raw.clone(), yr)))
        .collect();
    let is_wide_years = year_cols.len() >= 2;

    let mut observations = Vec::new();
    let mut rejected = 0usize;

    for (row_idx, rec) in records.iter().enumerate() {
        let Some(obj) = rec.as_object() else {
            rejected += 1;
            continue;
        };

        let mut base_dims = extra_dims.clone();
        base_dims.insert("row_no".into(), json!(row_idx + 1));

        let mut row_time = default_year.to_string();
        let mut row_area = default_area_code.to_string();
        let mut row_tier = default_tier;
        let mut row_unit = default_unit.to_string();
        let mut row_cells: Vec<(String, String)> = Vec::new();

        for (raw_key, norm_key) in &normalized_keys {
            if is_wide_years && year_cols.iter().any(|(rk, _)| rk == raw_key) {
                continue;
            }
            let Some(val) = obj.get(raw_key) else {
                continue;
            };
            let cell = value_to_trimmed_string(val);
            if cell.is_empty() {
                continue;
            }
            let lower = norm_key.to_ascii_lowercase();
            if matches!(lower.as_str(), "tahun" | "year" | "periode" | "time_period") {
                if cell.len() >= 4 {
                    row_time = cell.clone();
                }
            } else if matches!(lower.as_str(), "satuan" | "unit") {
                row_unit = cell.clone();
            } else if matches!(lower.as_str(), "nama_kecamatan" | "kecamatan" | "nmkec") {
                if let Some(code) = resolve_mempawah_kecamatan_code(&cell) {
                    row_area = code.to_string();
                    row_tier = GovernanceTier::Kecamatan;
                }
            } else if is_kabkot_name_column(&lower) {
                if let Some((geo_code, geo_tier)) = resolve_exact_unambiguous_geo_label(&cell) {
                    row_area = geo_code.to_string();
                    row_tier = geo_tier;
                }
            }

            if !is_wide_years {
                row_cells.push((norm_key.clone(), cell.clone()));
            }
            let clean_val: String = cell.chars().take(240).collect();
            base_dims.insert(norm_key.clone(), Value::String(clean_val));
        }

        let mut attrs = extra_attrs.clone();
        attrs.insert("detected_format".into(), Value::String("ckan_datastore".into()));

        if is_wide_years {
            for (raw_key, yr) in &year_cols {
                let Some(val) = obj.get(raw_key) else {
                    continue;
                };
                let cell = value_to_trimmed_string(val);
                let Some(num) = parse_flexible_number(&cell) else {
                    continue;
                };
                let obs = ObservationInput {
                    indicator_id: indicator_id.to_string(),
                    indicator_name: indicator_name.to_string(),
                    ref_area_code: row_area.clone(),
                    ref_area_tier: row_tier,
                    time_period: yr.clone(),
                    obs_value: Some(num),
                    obs_value_text: None,
                    unit: row_unit.clone(),
                    obs_status: Some("final".into()),
                    rse_pct: None,
                    ci_lower: None,
                    ci_upper: None,
                    sample_n: None,
                    reliability_grade: None,
                    dimensions: Value::Object(base_dims.clone()),
                    attributes: Value::Object(attrs.clone()),
                };
                assert_no_bnba_or_secret(&obs.dimensions, "ckan_kalbar.dimensions")?;
                observations.push(obs);
            }
        } else {
            let (mut picked_num, picked_text) =
                pick_best_measure_from_cells(&row_cells, &row_unit, indicator_name);
            if let Some(n) = picked_num
                && crate::forensics::is_discrete_integer_count_metric(indicator_name, &row_unit)
                && crate::forensics::is_three_decimal_thousands_bug(n)
            {
                attrs.insert(
                    "parser_remediation".into(),
                    Value::String("thousands_dot_repaired".into()),
                );
                picked_num = Some((n * 1000.0).round());
            }
            if picked_num.is_none() && picked_text.is_none() {
                rejected += 1;
                continue;
            }
            let obs = ObservationInput {
                indicator_id: indicator_id.to_string(),
                indicator_name: indicator_name.to_string(),
                ref_area_code: row_area,
                ref_area_tier: row_tier,
                time_period: row_time,
                obs_value: picked_num,
                obs_value_text: picked_text,
                unit: row_unit,
                obs_status: Some("final".into()),
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: Value::Object(base_dims),
                attributes: Value::Object(attrs),
            };
            assert_no_bnba_or_secret(&obs.dimensions, "ckan_kalbar.dimensions")?;
            observations.push(obs);
        }
    }

    Ok((observations, rejected))
}

fn select_best_tabular_resources(pkg: &Value) -> Vec<KalbarResourceCandidate> {
    let mut by_stem: Vec<(String, KalbarResourceCandidate)> = Vec::new();
    let pkg_mod = pkg
        .get("metadata_modified")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);

    let Some(resources) = pkg.get("resources").and_then(Value::as_array) else {
        return Vec::new();
    };
    for r in resources {
        let Some(id) = r.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
            continue;
        };
        let raw_url = r.get("url").and_then(Value::as_str).unwrap_or("");
        let fmt = r.get("format").and_then(Value::as_str).unwrap_or("").trim();
        let ds_active = r
            .get("datastore_active")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if !ds_active && !is_supported_tabular_format(fmt, raw_url) {
            continue;
        }
        let name = r
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(id)
            .trim()
            .to_string();
        let last_mod = r
            .get("last_modified")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                r.get("created")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
            })
            .map(ToOwned::to_owned)
            .or_else(|| pkg_mod.clone());

        let cand = KalbarResourceCandidate {
            id: id.to_string(),
            name: name.clone(),
            format: fmt.to_string(),
            url: normalize_kalbar_ckan_url(raw_url),
            datastore_active: ds_active,
            last_modified: last_mod,
        };
        let stem = name
            .to_ascii_lowercase()
            .trim_end_matches(".xlsx")
            .trim_end_matches(".xls")
            .trim_end_matches(".csv")
            .trim()
            .to_string();
        if let Some((_, existing)) = by_stem.iter_mut().find(|(s, _)| s == &stem) {
            if format_priority(&cand) > format_priority(existing) {
                *existing = cand;
            }
        } else {
            by_stem.push((stem, cand));
        }
    }
    by_stem.into_iter().map(|(_, c)| c).collect()
}

fn sanitize_slug_part(raw: &str, max_len: usize) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if (ch == '-' || ch == '_' || ch == ' ') && !prev_dash && !out.is_empty() {
            out.push('_');
            prev_dash = true;
        }
        if out.len() >= max_len {
            break;
        }
    }
    out.trim_matches('_').to_string()
}

fn build_http_client() -> SinResult<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(KALBAR_USER_AGENT)
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(35))
        .build()
        .map_err(|e| SinError::Http(e.to_string()))
}

async fn search_kalbar_packages(
    client: &reqwest::Client,
    opts: &KalbarCkanSyncOptions,
) -> SinResult<Vec<Value>> {
    let queries: Vec<String> = match opts.query.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(q) => vec![q.to_string()],
        None => CKAN_KALBAR_DEFAULT_QUERIES
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
    };
    let rows_per_query = if opts.query.is_some() {
        opts.limit.clamp(1, 100)
    } else {
        (opts.limit / queries.len().max(1)).clamp(3, 12)
    };

    let mut seen_pkg_ids: HashSet<String> = HashSet::new();
    let mut packages: Vec<Value> = Vec::new();

    for q in queries {
        if packages.len() >= opts.limit {
            break;
        }
        let resp = client
            .get(format!("{CKAN_KALBAR_BASE}/package_search"))
            .query(&[
                ("q", q.as_str()),
                ("rows", &rows_per_query.to_string()),
                ("sort", "score desc, metadata_modified desc"),
            ])
            .send()
            .await
            .map_err(|e| SinError::Http(format!("CKAN Kalbar package_search gagal: {e}")))?;
        if !resp.status().is_success() {
            continue;
        }
        let doc: Value = resp
            .json()
            .await
            .map_err(|e| SinError::Http(format!("JSON CKAN Kalbar invalid: {e}")))?;
        let Some(results) = doc.pointer("/result/results").and_then(Value::as_array) else {
            continue;
        };
        for pkg in results {
            if packages.len() >= opts.limit {
                break;
            }
            let Some(pid) = pkg.get("id").and_then(Value::as_str) else {
                continue;
            };
            if !seen_pkg_ids.insert(pid.to_string()) {
                continue;
            }
            if select_best_tabular_resources(pkg).is_empty() {
                continue;
            }
            packages.push(pkg.clone());
        }
    }

    Ok(packages)
}

/// Incremental, privacy-safe CKAN connector for Portal Satu Data Provinsi Kalimantan Barat
/// (`https://data.kalbarprov.go.id`). Automatically resolves 14 Kalbar kabupaten/kota (`6101..6172`),
/// rewrites legacy `dev-data.kalbarprov.go.id` links, prefers DataStore API with XLSX/XLS/CSV fallback,
/// enforces `EA-02` PII blocking, and tracks incremental freshness via `source_watermarks`.
pub async fn sync_ckan_kalbar(
    store: Option<&CentralStore>,
    opts: &KalbarCkanSyncOptions,
) -> SinResult<IngestReport> {
    let client = build_http_client()?;
    let current_year = Utc::now().year();

    if let Some(st) = store
        && !opts.dry_run
    {
        let _ = st
            .upsert_actor(&ActorRecord {
                entity_id: KALBAR_WALIDATA_ACTOR_ID.into(),
                display_name: "Dinas Komunikasi dan Informatika Provinsi Kalimantan Barat (Portal Satu Data Kalbar)".into(),
                tier: "provinsi".into(),
                role: "walidata".into(),
            })
            .await;
    }

    let packages = search_kalbar_packages(&client, opts).await?;
    let mut combined_hasher = Sha256::new();
    let mut total_bytes: i64 = 0;
    let mut total_parsed: usize = 0;
    let mut total_inserted: usize = 0;
    let mut total_revised: usize = 0;
    let mut total_unchanged: usize = 0;
    let mut total_rejected: usize = 0;
    let mut resources_ingested: usize = 0;
    let mut resources_skipped_unchanged: usize = 0;
    let mut resources_skipped_pii: usize = 0;
    let mut resources_skipped_unavailable: usize = 0;
    let mut sample_obs_ids: Vec<String> = Vec::new();
    let mut last_artifact_id: Option<String> = None;
    let mut last_run_id: Option<String> = None;

    for pkg in &packages {
        let pkg_slug = pkg.get("name").and_then(Value::as_str).unwrap_or("dataset");
        let pkg_title = pkg
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(pkg_slug);
        let org_slug = pkg
            .pointer("/organization/name")
            .and_then(Value::as_str)
            .unwrap_or("prov-kalbar");
        let org_title = pkg
            .pointer("/organization/title")
            .and_then(Value::as_str)
            .unwrap_or(org_slug);

        let (default_area, default_tier) = infer_kalbar_pkg_default_area(pkg_title, pkg_slug);
        let short_slug = sanitize_slug_part(pkg_slug, 52);
        let ind_id = format!("ckan_kalbar.{short_slug}");

        for cand in select_best_tabular_resources(pkg) {
            let wm_key = format!("ckan:kalbar:res:{}", cand.id);
            let existing_wm = if let Some(st) = store {
                st.get_source_watermark(&wm_key).await.ok().flatten()
            } else {
                None
            };

            if !opts.force
                && let Some(wm) = &existing_wm
                && matches!(wm.check_status.as_str(), "updated" | "unchanged")
                && wm.upstream_last_modified.is_some()
                && wm.upstream_last_modified == cand.last_modified
            {
                resources_skipped_unchanged += 1;
                continue;
            }

            let yr_hint = extract_year_hint(&cand.name)
                .or_else(|| extract_year_hint(pkg_title))
                .or_else(|| extract_year_hint(pkg_slug))
                .unwrap_or(current_year);
            let default_yr = yr_hint.to_string();

            let mut extra_dims = Map::new();
            extra_dims.insert("organization_slug".into(), Value::String(org_slug.to_string()));
            extra_dims.insert("dataset_slug".into(), Value::String(pkg_slug.to_string()));
            extra_dims.insert("resource_id".into(), Value::String(cand.id.clone()));

            let mut extra_attrs = Map::new();
            extra_attrs.insert("source_system".into(), Value::String("ckan_kalbar_prov".into()));
            extra_attrs.insert("organization_title".into(), Value::String(org_title.to_string()));
            extra_attrs.insert("resource_name".into(), Value::String(cand.name.clone()));
            extra_attrs.insert("declared_format".into(), Value::String(cand.format.clone()));
            extra_attrs.insert("verification".into(), Value::String("data-publik".into()));

            // Path A: Prefer CKAN DataStore JSON when active (fast & avoids legacy file URL issues)
            let mut parsed_res: Option<SinResult<(Vec<ObservationInput>, usize, Vec<u8>, SourceFormat)>> = None;
            if cand.datastore_active {
                let ds_resp = client
                    .get(format!("{CKAN_KALBAR_BASE}/datastore_search"))
                    .query(&[("resource_id", cand.id.as_str()), ("limit", "2000")])
                    .send()
                    .await;
                if let Ok(r) = ds_resp
                    && r.status().is_success()
                    && let Ok(raw_bytes) = r.bytes().await
                    && let Ok(doc) = serde_json::from_slice::<Value>(&raw_bytes)
                    && let Some(records) = doc.pointer("/result/records").and_then(Value::as_array)
                    && !records.is_empty()
                {
                    let res = parse_ckan_datastore_records(
                        records,
                        &ind_id,
                        pkg_title,
                        default_area,
                        default_tier,
                        "unit",
                        &default_yr,
                        &extra_dims,
                        &extra_attrs,
                    )
                    .map(|(obs, rej)| (obs, rej, raw_bytes.to_vec(), SourceFormat::ApiJson));
                    parsed_res = Some(res);
                }
            }

            // Path B: Direct tabular download (CSV/XLSX/XLS) using normalized URL
            if parsed_res.is_none() && !cand.url.is_empty() {
                match client.get(&cand.url).send().await {
                    Ok(r) if r.status().is_success() => {
                        if let Ok(bytes) = r.bytes().await
                            && !bytes.is_empty()
                        {
                            let sniff_head = String::from_utf8_lossy(&bytes[..bytes.len().min(64)])
                                .to_ascii_lowercase();
                            if !sniff_head.contains("<!doctype html") && !sniff_head.contains("<html") {
                                let res = parse_tabular_bytes_smart(
                                    &bytes,
                                    &ind_id,
                                    pkg_title,
                                    default_area,
                                    default_tier,
                                    "unit",
                                    &default_yr,
                                    &extra_dims,
                                    &extra_attrs,
                                )
                                .map(|(obs, rej, meta)| {
                                    let fmt_enum = if meta
                                        .get("detected_format")
                                        .and_then(Value::as_str)
                                        .unwrap_or("")
                                        .starts_with("xls")
                                    {
                                        SourceFormat::Excel
                                    } else {
                                        SourceFormat::Csv
                                    };
                                    (obs, rej, bytes.to_vec(), fmt_enum)
                                });
                                parsed_res = Some(res);
                            }
                        }
                    }
                    _ => {}
                }
            }

            let Some(outcome) = parsed_res else {
                resources_skipped_unavailable += 1;
                continue;
            };

            match outcome {
                Err(SinError::PolicyBlocked(reason)) => {
                    resources_skipped_pii += 1;
                    if let Some(st) = store
                        && !opts.dry_run
                    {
                        let _ = st
                            .upsert_source_watermark(&SourceWatermarkInput {
                                source_key: wm_key,
                                source_family: "ckan_kalbar_prov".into(),
                                source_name: format!("[{org_title}] {}", cand.name),
                                source_uri: cand.url,
                                collector_entity_id: KALBAR_WALIDATA_ACTOR_ID.into(),
                                tier: GovernanceTier::Provinsi,
                                check_method: "ckan_kalbar_metadata_modified".into(),
                                upstream_last_modified: cand.last_modified,
                                upstream_etag: None,
                                content_sha256: None,
                                latest_data_period: Some(default_yr),
                                records_count: 0,
                                check_status: "skipped_pii".into(),
                                changed: false,
                                ingested: false,
                                last_error: Some(reason.chars().take(240).collect()),
                                metadata: json!({ "dataset_slug": pkg_slug, "org_slug": org_slug, "ea02_blocked": true }),
                            })
                            .await;
                    }
                }
                Err(_) => {
                    resources_skipped_unavailable += 1;
                }
                Ok((obs, rej, raw_bytes, fmt_enum)) => {
                    if obs.is_empty() {
                        resources_skipped_unavailable += 1;
                        continue;
                    }
                    let res_sha = sha256_bytes(&raw_bytes);
                    total_bytes += raw_bytes.len() as i64;
                    combined_hasher.update(res_sha.as_bytes());
                    total_parsed += obs.len();
                    total_rejected += rej;
                    resources_ingested += 1;

                    let latest_period = obs
                        .iter()
                        .map(|o| o.time_period.as_str())
                        .max()
                        .map(ToOwned::to_owned)
                        .unwrap_or_else(|| default_yr.clone());

                    if let Some(st) = store
                        && !opts.dry_run
                    {
                        let act_id = format!("act-kalbar-ckan-{}", &cand.id[..cand.id.len().min(16)]);
                        let now_date = Utc::now().format("%Y-%m-%d").to_string();
                        let _ = st
                            .upsert_activity(&StatisticalActivityInput {
                                activity_id: act_id.clone(),
                                name: format!("Satu Data Kalbar [{org_title}]: {}", cand.name),
                                collector_entity_id: KALBAR_WALIDATA_ACTOR_ID.into(),
                                tier: GovernanceTier::Provinsi,
                                romantik_code: None,
                                arc_schedule: Some("sinkronisasi-inkremental-ckan-kalbar".into()),
                                gsbpm_scope: "4.Collect -> 5.Process".into(),
                            })
                            .await;
                        if let Ok(art) = st
                            .register_raw_artifact(
                                &act_id,
                                KALBAR_WALIDATA_ACTOR_ID,
                                GovernanceTier::Provinsi,
                                fmt_enum,
                                &cand.url,
                                &res_sha,
                                raw_bytes.len() as i64,
                                &now_date,
                                DataClassification::Terbuka,
                                &json!({
                                    "dataset_slug": pkg_slug,
                                    "org_slug": org_slug,
                                    "resource_id": cand.id,
                                }),
                            )
                            .await
                            && let Ok(run) = st
                                .start_ingestion_run(
                                    &art.artifact_id,
                                    "agent_worker",
                                    "sin-core::kalbar_ckan::sync",
                                    Some("data-ingestor@2.0.0"),
                                    option_env!("SIN_GIT_COMMIT"),
                                )
                                .await
                        {
                            if let Ok(stats) = st
                                .upsert_observations_bitemporal(&run.run_id, &obs)
                                .await
                            {
                                total_inserted += stats.inserted;
                                total_revised += stats.revised;
                                total_unchanged += stats.unchanged;
                                if sample_obs_ids.len() < 8 {
                                    for id in stats.obs_ids {
                                        if sample_obs_ids.len() < 8 {
                                            sample_obs_ids.push(id);
                                        }
                                    }
                                }
                                let _ = st
                                    .finish_ingestion_run(
                                        &run.run_id,
                                        "completed",
                                        (stats.inserted + stats.revised) as i64,
                                        rej as i64,
                                    )
                                    .await;
                                last_artifact_id = Some(art.artifact_id);
                                last_run_id = Some(run.run_id);

                                let _ = st
                                    .upsert_source_watermark(&SourceWatermarkInput {
                                        source_key: wm_key,
                                        source_family: "ckan_kalbar_prov".into(),
                                        source_name: format!("[{org_title}] {}", cand.name),
                                        source_uri: cand.url,
                                        collector_entity_id: KALBAR_WALIDATA_ACTOR_ID.into(),
                                        tier: GovernanceTier::Provinsi,
                                        check_method: "ckan_kalbar_metadata_modified".into(),
                                        upstream_last_modified: cand.last_modified,
                                        upstream_etag: None,
                                        content_sha256: Some(res_sha),
                                        latest_data_period: Some(latest_period),
                                        records_count: obs.len() as i64,
                                        check_status: if stats.inserted > 0 || stats.revised > 0 {
                                            "updated".into()
                                        } else {
                                            "unchanged".into()
                                        },
                                        changed: stats.inserted > 0 || stats.revised > 0,
                                        ingested: true,
                                        last_error: None,
                                        metadata: json!({
                                            "dataset_slug": pkg_slug,
                                            "org_slug": org_slug,
                                            "indicator_id": ind_id,
                                        }),
                                    })
                                    .await;
                            }
                        }
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(60)).await;
        }
    }

    let query_label = opts
        .query
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("curated_rpjmd_kalbar");
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.1 Integrate Data".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "ckan_kalbar_prov_sync".into(),
        passed: resources_ingested > 0 || resources_skipped_unchanged > 0,
        rows_checked: (resources_ingested
            + resources_skipped_unchanged
            + resources_skipped_pii
            + resources_skipped_unavailable) as i64,
        rows_failed: resources_skipped_pii as i64,
        detail: json!({
            "query": query_label,
            "packages_matched": packages.len(),
            "resources_ingested": resources_ingested,
            "resources_skipped_unchanged": resources_skipped_unchanged,
            "resources_skipped_pii_ea02": resources_skipped_pii,
            "resources_skipped_unavailable": resources_skipped_unavailable,
            "observations_inserted": total_inserted,
            "observations_revised": total_revised,
            "observations_unchanged": total_unchanged,
        }),
    }];

    Ok(IngestReport {
        dry_run: opts.dry_run,
        source_format: "ckan_kalbar_prov".into(),
        source_uri: format!("ckan://data.kalbarprov.go.id/search/{query_label}"),
        sha256: hex::encode(combined_hasher.finalize()),
        byte_size: total_bytes,
        collector_entity_id: KALBAR_WALIDATA_ACTOR_ID.into(),
        tier: "provinsi,kabkot".into(),
        artifact_id: last_artifact_id,
        run_id: last_run_id,
        observations_parsed: total_parsed,
        observations_inserted: total_inserted,
        observations_revised: total_revised,
        observations_unchanged: total_unchanged,
        observations_rejected: total_rejected,
        documents_stored: 0,
        chunks_stored: 0,
        sample_obs_ids,
        validation_checks: checks,
        next_actions: vec![
            "Cek status watermark Portal Satu Data Kalbar: sin sources status --family ckan_kalbar_prov --json".into(),
            "Jalankan audit kualitas & semantik 20-cek: sin doctor --fix --strict".into(),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_legacy_dev_data_kalbar_urls_and_extracts_years() {
        assert_eq!(
            normalize_kalbar_ckan_url("https://dev-data.kalbarprov.go.id/dataset/abc/file.xlsx"),
            "https://data.kalbarprov.go.id/dataset/abc/file.xlsx"
        );
        assert_eq!(
            normalize_kalbar_ckan_url("http://data.kalbarprov.go.id/dataset/abc/file.csv"),
            "https://data.kalbarprov.go.id/dataset/abc/file.csv"
        );
        assert_eq!(
            extract_year_hint("Indeks Kualitas Lingkungan Hidup Tahun 2020-2024"),
            Some(2024)
        );
        assert_eq!(
            infer_kalbar_pkg_default_area(
                "Data Kependudukan Kecamatan Mempawah Timur Kabupaten Mempawah 2022",
                "data-kependudukan-kecamatan-mempawah-timur"
            ),
            ("6104101", GovernanceTier::Kecamatan)
        );
        assert_eq!(
            infer_kalbar_pkg_default_area(
                "Indeks Kualitas Lingkungan Hidup Se-Kalimantan Barat",
                "iklh-kalbar"
            ),
            ("6100", GovernanceTier::Provinsi)
        );
    }

    #[test]
    fn datastore_parser_resolves_kabkot_avoids_id_and_blocks_pii() {
        let records = vec![
            json!({
                "_id": 1,
                "KODE WILAYAH": 6102,
                "KABUPATEN/KOTA": "Mempawah",
                "JUMLAH PROYEK PMDN": 516,
                "REALISASI (Rp. Juta)": "122.619,20"
            }),
            json!({
                "_id": 2,
                "KODE WILAYAH": 6171,
                "KABUPATEN/KOTA": "Kota Pontianak",
                "JUMLAH PROYEK PMDN": 890,
                "REALISASI (Rp. Juta)": "450.000,00"
            }),
        ];
        let (obs, rej) = parse_ckan_datastore_records(
            &records,
            "ckan_kalbar.realisasi_investasi",
            "Realisasi Investasi",
            "6100",
            GovernanceTier::Provinsi,
            "Juta Rupiah",
            "2023",
            &Map::new(),
            &Map::new(),
        )
        .unwrap();
        assert_eq!(rej, 0);
        assert_eq!(obs.len(), 2);
        // Must resolve Mempawah -> 6104 (NOT Kemendagri 6102 Bengkayang!) and pick Realisasi (NOT _id or 6102!)
        assert_eq!(obs[0].ref_area_code, "6104");
        assert_eq!(obs[0].ref_area_tier, GovernanceTier::Kabkot);
        assert_eq!(obs[0].obs_value, Some(122619.2));
        assert_eq!(obs[1].ref_area_code, "6171");
        assert_eq!(obs[1].obs_value, Some(450000.0));

        // Strict EA-02 PII guard
        let pii_records = vec![json!({
            "_id": 1,
            "NIK": "6102010101010001",
            "KABUPATEN/KOTA": "Mempawah",
            "JUMLAH": 1
        })];
        let err = parse_ckan_datastore_records(
            &pii_records,
            "ckan_kalbar.pii_test",
            "Test PII",
            "6100",
            GovernanceTier::Provinsi,
            "Orang",
            "2024",
            &Map::new(),
            &Map::new(),
        )
        .unwrap_err();
        assert!(matches!(err, SinError::PolicyBlocked(_)));
    }
}
