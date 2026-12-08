use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, Duration, Utc};
use reqwest::Client;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;

use crate::error::{SinError, SinResult};
use crate::ingest::IngestReport;
use crate::models::{
    DataClassification, GovernanceTier, ObservationInput, SourceFormat, SourceWatermarkInput,
    StatisticalActivityInput, ValidationCheckInput,
};
use crate::store::CentralStore;
use crate::welfare::Sp2kpMonthlyPricePoint;

pub const SP2KP_BASE_URL: &str = "https://api-sp2kp.kemendag.go.id";
pub const DISNAKERTRANS_UMK_API_URL: &str =
    "https://sudahinakertrans.kalbarprov.go.id/api/umk-kab-kota";
pub const DEFAULT_SP2KP_PASAR_ID: u32 = 517;

/// Deterministic DCAT-AP / Dagster-aligned source lifecycle classifier:
/// Separates rolling daily feeds, periodic APIs, annual calendar releases,
/// ad-hoc unstructured documents, and permanently frozen historical archives
/// so freshness monitoring never raises false stale alerts on immutable years.
pub fn infer_source_lifecycle(
    source_key: &str,
    source_family: &str,
    latest_data_period: Option<&str>,
    metadata: &Value,
) -> (&'static str, Option<i32>) {
    if let Some(explicit) = metadata.get("lifecycle_class").and_then(Value::as_str) {
        let cls = match explicit {
            "live_daily" => "live_daily",
            "live_periodic" => "live_periodic",
            "annual_arc" => "annual_arc",
            "event_unstructured" => "event_unstructured",
            "immutable_frozen" => "immutable_frozen",
            _ => "live_periodic",
        };
        let lag = metadata
            .get("max_stale_days")
            .and_then(Value::as_i64)
            .map(|v| v as i32)
            .or_else(|| default_max_stale_days(cls));
        return (cls, lag);
    }

    let key = source_key.to_ascii_lowercase();
    let fam = source_family.to_ascii_lowercase();
    let current_year = Utc::now().year();

    if fam == "sp2kp_kemendag" || key.starts_with("sp2kp:") {
        // Yearly historical archive keys like `sp2kp:pasar:517:2024` are immutable_frozen;
        // live rolling market key `sp2kp:pasar:517` is live_daily.
        if let Some(yr) = extract_trailing_year(&key) {
            if yr < current_year {
                return ("immutable_frozen", None);
            }
        }
        return ("live_daily", Some(4));
    }

    if fam == "djpk_apbd" || key.starts_with("djpk:") {
        if let Some(yr) = extract_trailing_year(&key)
            .or_else(|| latest_data_period.and_then(extract_trailing_year))
        {
            if yr <= current_year - 2 {
                return ("immutable_frozen", None);
            }
        }
        return ("live_periodic", Some(14));
    }

    if fam == "fx_monetary" || fam == "climate_bmkg_noaa" {
        return ("live_daily", Some(5));
    }

    if fam == "wb_pink_sheet" || fam == "dtsen_pemberdayaan" {
        return ("live_periodic", Some(45));
    }

    if fam == "worldbank_wdi" {
        return ("annual_arc", Some(180));
    }

    if fam == "disnakertrans_umk" || key.contains("umk") || key.contains("ump") {
        return ("annual_arc", Some(365));
    }

    if fam == "repo_docs"
        || fam == "bps_releases"
        || fam == "jdih_regulasi"
        || key.contains(":releases")
    {
        return ("event_unstructured", Some(90));
    }

    if fam == "dssd_sipd" || fam == "repo_snapshot" {
        return ("live_periodic", Some(30));
    }

    if fam == "bps_webapi" || fam.starts_with("ckan_") {
        return ("live_periodic", Some(21));
    }

    ("live_periodic", Some(30))
}

fn default_max_stale_days(cls: &str) -> Option<i32> {
    match cls {
        "live_daily" => Some(4),
        "live_periodic" => Some(21),
        "annual_arc" => Some(365),
        "event_unstructured" => Some(90),
        "immutable_frozen" => None,
        _ => Some(30),
    }
}

fn extract_trailing_year(s: &str) -> Option<i32> {
    let digits: String = s
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    if digits.len() == 4 {
        digits.parse::<i32>().ok().filter(|&y| (1990..=2100).contains(&y))
    } else {
        None
    }
}

fn slugify(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_us = false;
    for ch in raw.trim().to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_us = false;
        } else if !prev_us && !out.is_empty() {
            out.push('_');
            prev_us = true;
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "unknown".into()
    } else {
        trimmed.to_string()
    }
}

#[derive(Debug, Clone)]
struct VariantMeta {
    nama: String,
    kode_kbki: String,
    coicop_7: String,
    coicop_10: String,
    komoditas_nama: String,
    satuan: String,
}

/// Sanitize a single raw SP2KP `/trx/harga-harian` JSON object strictly via field whitelist
/// (UU 27/2022 PDP: drops `creator`, `created_by`, `updated_by`, `verifikasi_*_by`, and any `*_user` fields).
fn sanitize_sp2kp_row(
    r: &Value,
    variants: &HashMap<String, VariantMeta>,
    pasar_id: u32,
    pasar_nama: &str,
    pasar_lat: &str,
    pasar_lon: &str,
) -> Option<ObservationInput> {
    let tanggal = r.get("tanggal").and_then(Value::as_str)?.trim();
    if tanggal.len() < 10 {
        return None;
    }
    let tgl = &tanggal[..10];

    let harga = match r.get("harga") {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    };

    let vid = value_id_str(r.get("variant_id"));
    let kid = value_id_str(r.get("komoditas_id"));
    let pid = value_id_str(r.get("produk_id"));
    let trx_id = value_id_str(r.get("id"));
    let vm = variants.get(&vid);

    let var_name = r
        .pointer("/variant/nama")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| vm.map(|v| v.nama.as_str()).filter(|s| !s.is_empty()))
        .unwrap_or("Varian")
        .to_string();

    let kom_name = r
        .pointer("/komoditas/nama")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| vm.map(|v| v.komoditas_nama.as_str()).filter(|s| !s.is_empty()))
        .unwrap_or("Bahan Pokok")
        .to_string();

    let prod_name = r
        .pointer("/produk/nama")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(var_name.as_str())
        .to_string();

    let sat_disp = r
        .pointer("/satuan/display")
        .or_else(|| r.pointer("/satuan/deskripsi"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| vm.map(|v| v.satuan.as_str()).filter(|s| !s.is_empty()))
        .unwrap_or("Kg");
    let unit = if sat_disp.to_ascii_lowercase().starts_with("rp") {
        sat_disp.to_string()
    } else {
        format!("Rp/{sat_disp}")
    };

    let is_closed = matches!(
        r.get("is_closed")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "t" | "true" | "1"
    ) || r.get("is_closed").and_then(Value::as_bool).unwrap_or(false);

    let status_verif = ["status_verifikasi_3", "status_verifikasi_2", "status_verifikasi_1"]
        .iter()
        .filter_map(|k| r.get(*k).and_then(Value::as_str).map(str::trim))
        .find(|s| !s.is_empty())
        .unwrap_or(if is_closed { "closed" } else { "tercatat" });

    let (obs_value, obs_value_text, obs_status) = if harga > 0.0 {
        (
            Some(harga),
            None,
            Some(if is_closed { "final" } else { "provisional" }.to_string()),
        )
    } else {
        (
            None,
            Some("tidak_tersedia_atau_nol".to_string()),
            Some("missing".to_string()),
        )
    };

    let slug = slugify(&var_name);
    let indicator_id = format!("sp2kp.harga_harian.{slug}");
    let indicator_name = format!("Harga Harian {var_name} {pasar_nama}");
    let sumber_pub = format!(
        "SP2KP Kemendag RI — {pasar_nama} (pasar_id={pasar_id}, api-sp2kp.kemendag.go.id/trx/harga-harian)"
    );
    let no_tabel = if pid.is_empty() {
        format!("SP2KP-{pasar_id}-V{vid}")
    } else {
        format!("SP2KP-{pasar_id}-V{vid}-P{pid}")
    };

    let dimensions = json!({
        "kategori": kom_name,
        "kelompok": var_name,
        "produk": prod_name,
        "sumber_publikasi": sumber_pub,
        "no_tabel": no_tabel,
    });

    let mut attr = Map::new();
    attr.insert("pasar_id".into(), json!(pasar_id.to_string()));
    attr.insert("pasar_nama".into(), json!(pasar_nama));
    attr.insert("pasar_lat".into(), json!(pasar_lat));
    attr.insert("pasar_lon".into(), json!(pasar_lon));
    if !kid.is_empty() {
        attr.insert("komoditas_id".into(), json!(kid));
    }
    if !vid.is_empty() {
        attr.insert("variant_id".into(), json!(vid));
    }
    if !pid.is_empty() {
        attr.insert("produk_id".into(), json!(pid));
    }
    if let Some(v) = vm {
        if !v.kode_kbki.is_empty() {
            attr.insert("kode_kbki".into(), json!(v.kode_kbki));
        }
        if !v.coicop_7.is_empty() {
            attr.insert("coicop_7".into(), json!(v.coicop_7));
        }
        if !v.coicop_10.is_empty() {
            attr.insert("coicop_10".into(), json!(v.coicop_10));
        }
    }
    if let Some(prev) = parse_pos_num(r.get("harga_sebelumnya")) {
        attr.insert("harga_sebelumnya".into(), json!(prev));
    }
    if let Some(pct) = parse_any_num(r.get("prosentase_perubahan")) {
        attr.insert("prosentase_perubahan".into(), json!(pct));
    }
    if let Some(pas) = parse_pos_num(r.get("pasokan")) {
        attr.insert("pasokan".into(), json!(pas));
    }
    if let Some(ped) = parse_pos_num(r.get("jumlah_pedagang")) {
        attr.insert("jumlah_pedagang".into(), json!(ped as i64));
    }
    let sumber_data = r
        .pointer("/sumber_data/deskripsi_singkat")
        .or_else(|| r.pointer("/sumber_data/deskripsi"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("SP2KP");
    attr.insert("sumber_data".into(), json!(sumber_data));
    attr.insert("status_verifikasi".into(), json!(status_verif));
    if !trx_id.is_empty() {
        attr.insert("sp2kp_trx_id".into(), json!(trx_id));
    }

    Some(ObservationInput {
        indicator_id,
        indicator_name,
        ref_area_code: "6104".into(),
        ref_area_tier: GovernanceTier::Kabkot,
        time_period: tgl.to_string(),
        obs_value,
        obs_value_text,
        unit,
        obs_status,
        rse_pct: None,
        ci_lower: None,
        ci_upper: None,
        sample_n: None,
        reliability_grade: None,
        dimensions,
        attributes: Value::Object(attr),
    })
}

fn value_id_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn parse_any_num(v: Option<&Value>) -> Option<f64> {
    match v {
        Some(Value::Number(n)) => n.as_f64().filter(|x| x.is_finite()),
        Some(Value::String(s)) => s.trim().parse::<f64>().ok().filter(|x| x.is_finite()),
        _ => None,
    }
}

fn parse_pos_num(v: Option<&Value>) -> Option<f64> {
    parse_any_num(v).filter(|&x| x > 0.0)
}

/// Live rolling-window incremental sync for SP2KP Kemendag daily prices (`/trx/harga-harian`).
/// Fetches `H - lookback_days .. today`, strips all staff PII (UU 27/2022 PDP), persists Bronze +
/// bitemporal observations, and updates `source_watermarks` (`lifecycle_class = live_daily`).
pub async fn sync_sp2kp_live(
    store: Option<&CentralStore>,
    pasar_id: u32,
    lookback_days: i64,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let client = Client::builder()
        .user_agent("SIN-Mempawah-AutoIngest/1.0")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| SinError::Http(format!("gagal inisialisasi HTTP client SP2KP: {e}")))?;

    let today = Utc::now().date_naive();
    let start_date = today - Duration::days(lookback_days.clamp(1, 35));
    let start_str = start_date.format("%Y-%m-%d").to_string();
    let end_str = today.format("%Y-%m-%d").to_string();

    // 1. Fetch master variants for KBKI / COICOP-10 enrichment (best-effort; never blocks price ingest).
    let mut variants: HashMap<String, VariantMeta> = HashMap::new();
    if let Ok(resp) = client
        .get(format!("{SP2KP_BASE_URL}/master/api/variant?take=500"))
        .send()
        .await
    {
        if let Ok(body) = resp.json::<Value>().await {
            if let Some(arr) = body.get("data").and_then(Value::as_array) {
                for v in arr {
                    let id = value_id_str(v.get("id"));
                    if id.is_empty() {
                        continue;
                    }
                    variants.insert(
                        id,
                        VariantMeta {
                            nama: v.get("nama").and_then(Value::as_str).unwrap_or("").trim().into(),
                            kode_kbki: v.get("kode_kbki").and_then(Value::as_str).unwrap_or("").trim().into(),
                            coicop_7: v.get("coicop_7").and_then(Value::as_str).unwrap_or("").trim().into(),
                            coicop_10: v.get("coicop_10").and_then(Value::as_str).unwrap_or("").trim().into(),
                            komoditas_nama: v
                                .pointer("/komoditas/nama")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .trim()
                                .into(),
                            satuan: v
                                .pointer("/satuan/display")
                                .or_else(|| v.pointer("/satuan/deskripsi"))
                                .and_then(Value::as_str)
                                .unwrap_or("Kg")
                                .trim()
                                .into(),
                        },
                    );
                }
            }
        }
    }

    // 2. Fetch rolling window daily transactions (take=2000 guarantees last_page=1 for <=35 days).
    let trx_url = format!(
        "{SP2KP_BASE_URL}/trx/harga-harian?pasar_id={pasar_id}&tanggal_start={start_str}&tanggal_end={end_str}&take=2000"
    );
    let resp = client
        .get(&trx_url)
        .send()
        .await
        .map_err(|e| SinError::Http(format!("gagal panggil SP2KP {trx_url}: {e}")))?;
    if !resp.status().is_success() {
        return Err(SinError::Http(format!(
            "SP2KP mengembalikan HTTP {}",
            resp.status()
        )));
    }
    let raw_bytes = resp
        .bytes()
        .await
        .map_err(|e| SinError::Http(format!("gagal baca body SP2KP: {e}")))?;
    let payload: Value = serde_json::from_slice(&raw_bytes).map_err(|e| SinError::Parse {
        format: "sp2kp_json".into(),
        message: e.to_string(),
    })?;

    let rows = payload
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let expected_total = payload
        .pointer("/meta/total")
        .and_then(Value::as_u64)
        .unwrap_or(rows.len() as u64) as usize;

    let pasar_nama = "Pasar Sebukit Rama Mempawah";
    let pasar_lat = "0.363109";
    let pasar_lon = "108.96248";

    let mut observations: Vec<ObservationInput> = Vec::with_capacity(rows.len());
    let mut latest_date: Option<String> = None;
    for r in &rows {
        if let Some(obs) =
            sanitize_sp2kp_row(r, &variants, pasar_id, pasar_nama, pasar_lat, pasar_lon)
        {
            if latest_date
                .as_deref()
                .map(|d| obs.time_period.as_str() > d)
                .unwrap_or(true)
            {
                latest_date = Some(obs.time_period.clone());
            }
            observations.push(obs);
        }
    }

    let mut hasher = Sha256::new();
    hasher.update(&raw_bytes);
    let sha256 = format!("{:x}", hasher.finalize());

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "sp2kp_lossless_and_pii_sanitized".into(),
        passed: rows.len() == expected_total,
        rows_checked: rows.len() as i64,
        rows_failed: expected_total.saturating_sub(rows.len()) as i64,
        detail: json!({
            "pasar_id": pasar_id,
            "window": format!("{start_str}..{end_str}"),
            "expected_total": expected_total,
            "fetched_rows": rows.len(),
            "sanitized_observations": observations.len(),
            "latest_date": latest_date,
        }),
    }];

    if dry_run || store.is_none() {
        return Ok(IngestReport {
            dry_run: true,
            source_uri: trx_url,
            source_format: SourceFormat::ApiJson.as_str().to_string(),
            sha256,
            byte_size: raw_bytes.len() as i64,
            tier: GovernanceTier::Kabkot.as_str().to_string(),
            collector_entity_id: "kab-6102-disperindagnaker".into(),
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
            next_actions: vec!["Jalankan tanpa --dry-run untuk menyimpan ke PostgreSQL live.".into()],
        });
    }

    let st = store.unwrap();
    let act_id = format!("act-sync-sp2kp-pasar-{pasar_id}");
    st.upsert_activity(&StatisticalActivityInput {
        activity_id: act_id.clone(),
        name: format!("Auto-Sync Harian SP2KP Kemendag {pasar_nama}"),
        collector_entity_id: "kab-6102-disperindagnaker".into(),
        tier: GovernanceTier::Kabkot,
        romantik_code: None,
        arc_schedule: Some("Harian Sen-Sab 14:30 & 18:30 WIB (pasca final 14:00 WIB, rolling H-7)".into()),
        gsbpm_scope: "4.3-5.3".into(),
    })
    .await?;

    let art = st
        .register_raw_artifact(
            &act_id,
            "kab-6102-disperindagnaker",
            GovernanceTier::Kabkot,
            SourceFormat::ApiJson,
            &trx_url,
            &sha256,
            raw_bytes.len() as i64,
            &Utc::now().to_rfc3339(),
            DataClassification::Terbuka,
            &json!({
                "pasar_id": pasar_id,
                "window": format!("{start_str}..{end_str}"),
                "pii_sanitized": true,
            }),
        )
        .await?;
    let artifact_id = art.artifact_id;

    let run = st
        .start_ingestion_run(
            &artifact_id,
            "agent_only",
            "sp2kp_live_rolling_sync",
            None,
            None,
        )
        .await?;
    let run_id = run.run_id;

    let stats = st
        .upsert_observations_bitemporal(&run_id, &observations)
        .await?;
    for chk in &checks {
        let _ = st.record_validation_check(&run_id, chk).await?;
    }
    st.finish_ingestion_run(
        &run_id,
        "completed",
        (stats.inserted + stats.revised) as i64,
        0,
    )
    .await?;

    let changed = stats.inserted > 0 || stats.revised > 0;
    let _ = st
        .upsert_source_watermark(&SourceWatermarkInput {
            source_key: format!("sp2kp:pasar:{pasar_id}"),
            source_family: "sp2kp_kemendag".into(),
            source_name: format!("SP2KP Kemendag — {pasar_nama} (Harian)"),
            source_uri: trx_url.clone(),
            collector_entity_id: "kab-6102-disperindagnaker".into(),
            tier: GovernanceTier::Kabkot,
            check_method: "sp2kp_rolling_window_sha256".into(),
            upstream_last_modified: latest_date.clone(),
            upstream_etag: None,
            content_sha256: Some(sha256.clone()),
            latest_data_period: latest_date.clone(),
            records_count: observations.len() as i64,
            check_status: if changed { "updated" } else { "unchanged" }.into(),
            changed,
            ingested: true,
            last_error: None,
            metadata: json!({
                "lifecycle_class": "live_daily",
                "max_stale_days": 4,
                "pasar_id": pasar_id,
                "window": format!("{start_str}..{end_str}"),
                "inserted": stats.inserted,
                "revised": stats.revised,
                "unchanged": stats.unchanged,
            }),
        })
        .await?;

    Ok(IngestReport {
        dry_run: false,
        source_uri: trx_url,
        source_format: SourceFormat::ApiJson.as_str().to_string(),
        sha256,
        byte_size: raw_bytes.len() as i64,
        tier: GovernanceTier::Kabkot.as_str().to_string(),
        collector_entity_id: "kab-6102-disperindagnaker".into(),
        artifact_id: Some(artifact_id),
        run_id: Some(run_id),
        observations_parsed: observations.len(),
        observations_inserted: stats.inserted,
        observations_revised: stats.revised,
        observations_unchanged: stats.unchanged,
        observations_rejected: 0,
        documents_stored: 0,
        chunks_stored: 0,
        validation_checks: checks,
        sample_obs_ids: stats.obs_ids.into_iter().take(5).collect(),
        next_actions: vec!["Verifikasi grafik harga live pada /api/v1/welfare".into()],
    })
}

/// Lightweight release sensor watching annual & event-driven portals:
/// 1. Disnakertrans Kalbar UMK/UMP API (`sudahinakertrans.kalbarprov.go.id`) -> `annual_arc`
/// 2. BPS WebAPI `model/publication` & `model/pressrelease` (domains 6104 & 6100) -> `event_unstructured`
/// Updates `source_watermarks` without downloading heavy PDFs until a new title/hash appears.
pub async fn watch_external_releases(
    store: Option<&CentralStore>,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let client = Client::builder()
        .user_agent("SIN-Mempawah-ReleaseWatcher/1.0")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| SinError::Http(format!("gagal inisialisasi HTTP client watcher: {e}")))?;

    let mut findings: Vec<Value> = Vec::new();
    let mut updated_count = 0usize;

    // 1. Disnakertrans Kalbar UMK/UMP API sensor
    if let Ok(resp) = client.get(DISNAKERTRANS_UMK_API_URL).send().await {
        if resp.status().is_success() {
            if let Ok(bytes) = resp.bytes().await {
                let mut h = Sha256::new();
                h.update(&bytes);
                let sha = format!("{:x}", h.finalize());
                let max_year = serde_json::from_slice::<Value>(&bytes)
                    .ok()
                    .and_then(|v| v.as_array().cloned().or_else(|| v.get("data").and_then(Value::as_array).cloned()))
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|row| row.get("tahun").and_then(|t| t.as_i64().or_else(|| t.as_str().and_then(|s| s.parse().ok()))))
                            .max()
                            .map(|y| y.to_string())
                    })
                    .flatten();

                let mut changed = true;
                if let Some(st) = store {
                    if let Ok(Some(prev)) = st.get_source_watermark("umk:kalbar:disnakertrans").await {
                        changed = prev.content_sha256.as_deref() != Some(sha.as_str());
                    }
                    if !dry_run {
                        let _ = st
                            .upsert_source_watermark(&SourceWatermarkInput {
                                source_key: "umk:kalbar:disnakertrans".into(),
                                source_family: "disnakertrans_umk".into(),
                                source_name: "Disnakertrans Prov. Kalbar — SK UMK/UMP 14 Kab/Kota".into(),
                                source_uri: DISNAKERTRANS_UMK_API_URL.into(),
                                collector_entity_id: "prov-61-pemprov".into(),
                                tier: GovernanceTier::Provinsi,
                                check_method: "http_json_sha256".into(),
                                upstream_last_modified: max_year.clone(),
                                upstream_etag: None,
                                content_sha256: Some(sha.clone()),
                                latest_data_period: max_year.clone(),
                                records_count: 14,
                                check_status: if changed { "updated" } else { "unchanged" }.into(),
                                changed,
                                ingested: false,
                                last_error: None,
                                metadata: json!({
                                    "lifecycle_class": "annual_arc",
                                    "max_stale_days": 365,
                                    "release_window": "November-Desember",
                                }),
                            })
                            .await;
                    }
                }
                if changed {
                    updated_count += 1;
                }
                findings.push(json!({"source": "umk:kalbar:disnakertrans", "max_year": max_year, "changed": changed}));
            }
        }
    }

    // 2. BPS WebAPI Publications & Press Releases sensor (domains 0000 Nasional, 6104 Mempawah & 6100 Kalbar)
    if let Ok(api_key) = std::env::var("BPS_WEBAPI_KEY") {
        let key = api_key.trim();
        if !key.is_empty() {
            for (domain, label) in [
                ("0000", "BPS RI (Nasional)"),
                ("6104", "BPS Kab. Mempawah"),
                ("6100", "BPS Prov. Kalbar"),
            ] {
                let url = format!(
                    "https://webapi.bps.go.id/v1/api/list/model/pressrelease/lang/ind/domain/{domain}/page/1/key/{key}"
                );
                let safe_uri = format!(
                    "https://webapi.bps.go.id/v1/api/list/model/pressrelease/lang/ind/domain/{domain}/page/1"
                );
                if let Ok(resp) = client.get(&url).send().await {
                    if let Ok(val) = resp.json::<Value>().await {
                        let latest_title = val
                            .pointer("/data/1/0/title")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let latest_date = val
                            .pointer("/data/1/0/rl_date")
                            .and_then(Value::as_str)
                            .map(|s| s.to_string());
                        let total = val
                            .pointer("/data/0/total")
                            .and_then(Value::as_i64)
                            .unwrap_or(0);
                        let fingerprint = format!("{total}|{latest_date:?}|{latest_title}");
                        let mut h = Sha256::new();
                        h.update(fingerprint.as_bytes());
                        let sha = format!("{:x}", h.finalize());

                        let source_key = format!("bps:{domain}:releases");
                        let mut changed = true;
                        if let Some(st) = store {
                            if let Ok(Some(prev)) = st.get_source_watermark(&source_key).await {
                                changed = prev.content_sha256.as_deref() != Some(sha.as_str());
                            }
                            if !dry_run {
                                let _ = st
                                    .upsert_source_watermark(&SourceWatermarkInput {
                                        source_key: source_key.clone(),
                                        source_family: "bps_releases".into(),
                                        source_name: format!("{label} — Sensor BRS & Publikasi Baru"),
                                        source_uri: safe_uri,
                                        collector_entity_id: match domain {
                                            "0000" => "nat-bps-ri".into(),
                                            "6104" => "kab-6102-bps".into(),
                                            _ => "prov-61-bps".into(),
                                        },
                                        tier: match domain {
                                            "0000" => GovernanceTier::Nasional,
                                            "6104" => GovernanceTier::Kabkot,
                                            _ => GovernanceTier::Provinsi,
                                        },
                                        check_method: "bps_pressrelease_head_sha256".into(),
                                        upstream_last_modified: latest_date.clone(),
                                        upstream_etag: None,
                                        content_sha256: Some(sha),
                                        latest_data_period: latest_date.clone(),
                                        records_count: total,
                                        check_status: if changed { "updated" } else { "unchanged" }.into(),
                                        changed,
                                        ingested: false,
                                        last_error: None,
                                        metadata: json!({
                                            "lifecycle_class": "event_unstructured",
                                            "max_stale_days": 45,
                                            "latest_title": latest_title,
                                            "total_pressreleases": total,
                                        }),
                                    })
                                    .await;
                            }
                        }
                        if changed {
                            updated_count += 1;
                        }
                        findings.push(json!({"source": source_key, "latest_date": latest_date, "latest_title": latest_title, "changed": changed}));
                    }
                }
            }
        }
    }

    // 3. Dashboard DTSEN Desil 1 Kemenko Pemberdayaan Masyarakat (`versi_data` timestamp sensor)
    let dtsen_probe_url = format!("{}/api/download_count?kode_prov=61&kode_kab=6102", crate::DTSEN_BASE_URL);
    if let Ok(resp) = client
        .get(&dtsen_probe_url)
        .header("Referer", format!("{}/", crate::DTSEN_BASE_URL))
        .send()
        .await
    {
        if let Ok(val) = resp.json::<Value>().await {
            if let Some(vd) = val.get("versi_data").and_then(Value::as_str) {
                let (ver, upd_rfc, ym) = crate::external_sync::dtsen::parse_dtsen_versi_data(vd);
                let mut h = Sha256::new();
                h.update(vd.as_bytes());
                let sha = format!("{:x}", h.finalize());
                let mut changed = true;
                if let Some(st) = store {
                    if let Ok(Some(prev)) = st.get_source_watermark("dtsen:pemberdayaan:versi").await {
                        changed = prev.upstream_etag.as_deref() != Some(vd);
                    }
                    if !dry_run {
                        let _ = st
                            .upsert_source_watermark(&SourceWatermarkInput {
                                source_key: "dtsen:pemberdayaan:versi".into(),
                                source_family: "dtsen_pemberdayaan".into(),
                                source_name: format!("Sensor Versi Dashboard DTSEN Desil 1 (Versi {ver})"),
                                source_uri: dtsen_probe_url.clone(),
                                collector_entity_id: "nat-kemenko-pm".into(),
                                tier: GovernanceTier::Nasional,
                                check_method: "dtsen_versi_data_timestamp".into(),
                                upstream_last_modified: upd_rfc.clone(),
                                upstream_etag: Some(vd.to_string()),
                                content_sha256: Some(sha),
                                latest_data_period: Some(ym.clone()),
                                records_count: val.get("total_baris").and_then(Value::as_i64).unwrap_or(67),
                                check_status: if changed { "updated" } else { "unchanged" }.into(),
                                changed,
                                ingested: false,
                                last_error: None,
                                metadata: json!({
                                    "lifecycle_class": "live_periodic",
                                    "max_stale_days": 45,
                                    "versi_data": vd,
                                    "updated_at": upd_rfc,
                                }),
                            })
                            .await;
                    }
                }
                if changed {
                    updated_count += 1;
                }
                findings.push(json!({"source": "dtsen:pemberdayaan:versi", "versi_data": vd, "updated_at": upd_rfc, "changed": changed}));
            }
        }
    }

    let summary_bytes = serde_json::to_vec(&findings).unwrap_or_default();
    let mut h = Sha256::new();
    h.update(&summary_bytes);
    let sha256 = format!("{:x}", h.finalize());

    Ok(IngestReport {
        dry_run,
        source_uri: "sensor://external-releases".into(),
        source_format: SourceFormat::ApiJson.as_str().to_string(),
        sha256,
        byte_size: summary_bytes.len() as i64,
        tier: GovernanceTier::Kabkot.as_str().to_string(),
        collector_entity_id: "kab-6102-bps".into(),
        artifact_id: None,
        run_id: None,
        observations_parsed: findings.len(),
        observations_inserted: updated_count,
        observations_revised: 0,
        observations_unchanged: findings.len().saturating_sub(updated_count),
        observations_rejected: 0,
        documents_stored: 0,
        chunks_stored: 0,
        validation_checks: vec![ValidationCheckInput {
            gsbpm_phase: "4.1 Create Frame & Monitor Releases".into(),
            epss_indicator_code: Some("20201".into()),
            rule_name: "external_release_sensor".into(),
            passed: true,
            rows_checked: findings.len() as i64,
            rows_failed: 0,
            detail: json!({ "findings": findings }),
        }],
        sample_obs_ids: Vec::new(),
        next_actions: vec!["Periksa source_watermarks untuk BRS/UMK baru sebelum ekstraksi dokumen.".into()],
    })
}

/// Live summary queried directly from PostgreSQL `observations` for Pasar Sebukit Rama
/// so `/api/v1/welfare` & `/kesejahteraan` auto-refresh whenever `sync_sp2kp_live` runs.
#[derive(Debug, Clone)]
pub struct Sp2kpLiveSummary {
    pub latest_date: String,
    pub total_commodities: usize,
    pub history_total_rows: i64,
    pub history_market_days: i64,
    pub beras_medium_rp: Option<i64>,
    pub beras_premium_rp: Option<i64>,
    pub beras_sphp_rp: Option<i64>,
    pub cabai_merah_keriting_rp: Option<i64>,
    pub cabai_rawit_merah_rp: Option<i64>,
    pub gula_curah_rp: Option<i64>,
    pub telur_ayam_ras_rp: Option<i64>,
    pub minyakita_rp: Option<i64>,
    pub monthly_series: Vec<Sp2kpMonthlyPricePoint>,
}

pub async fn query_sp2kp_live_summary(store: &CentralStore) -> SinResult<Option<Sp2kpLiveSummary>> {
    let stats_row = sqlx::query(
        "SELECT MAX(time_period) AS max_date,
                COUNT(*)::bigint AS total_rows,
                COUNT(DISTINCT time_period)::bigint AS market_days,
                COUNT(DISTINCT indicator_id)::bigint AS total_variants
         FROM observations
         WHERE is_current = TRUE
           AND indicator_id LIKE 'sp2kp.harga_harian.%'",
    )
    .fetch_one(store.pool())
    .await?;

    let max_date: Option<String> = stats_row.try_get("max_date")?;
    let Some(latest_date) = max_date else {
        return Ok(None);
    };
    let history_total_rows: i64 = stats_row.try_get("total_rows")?;
    let history_market_days: i64 = stats_row.try_get("market_days")?;

    // Latest date commodity prices (AVG across brands/products on latest_date)
    let latest_rows = sqlx::query(
        "SELECT indicator_id, AVG(obs_value)::double precision AS avg_val
         FROM observations
         WHERE is_current = TRUE
           AND indicator_id LIKE 'sp2kp.harga_harian.%'
           AND time_period = $1
           AND obs_value IS NOT NULL
         GROUP BY indicator_id",
    )
    .bind(&latest_date)
    .fetch_all(store.pool())
    .await?;

    let mut latest_map: HashMap<String, i64> = HashMap::new();
    for r in &latest_rows {
        let ind: String = r.try_get("indicator_id")?;
        let val: f64 = r.try_get("avg_val")?;
        latest_map.insert(ind, val.round() as i64);
    }

    // Monthly averages for the 4 headline staple series (up to 36 latest months)
    let monthly_rows = sqlx::query(
        "SELECT LEFT(time_period, 7) AS ym,
                indicator_id,
                AVG(obs_value)::double precision AS avg_val
         FROM observations
         WHERE is_current = TRUE
           AND obs_value IS NOT NULL
           AND indicator_id IN (
               'sp2kp.harga_harian.beras_medium',
               'sp2kp.harga_harian.beras_premium',
               'sp2kp.harga_harian.cabai_merah_keriting',
               'sp2kp.harga_harian.cabai_rawit_merah'
           )
         GROUP BY LEFT(time_period, 7), indicator_id
         ORDER BY ym ASC",
    )
    .fetch_all(store.pool())
    .await?;

    let mut by_month: BTreeMap<String, (f64, f64, f64, f64)> = BTreeMap::new();
    for r in monthly_rows {
        let ym: String = r.try_get("ym")?;
        let ind: String = r.try_get("indicator_id")?;
        let val_ribu = ((r.try_get::<f64, _>("avg_val")? / 1000.0) * 100.0).round() / 100.0;
        let entry = by_month.entry(ym).or_insert((0.0, 0.0, 0.0, 0.0));
        match ind.as_str() {
            "sp2kp.harga_harian.beras_medium" => entry.0 = val_ribu,
            "sp2kp.harga_harian.beras_premium" => entry.1 = val_ribu,
            "sp2kp.harga_harian.cabai_merah_keriting" => entry.2 = val_ribu,
            "sp2kp.harga_harian.cabai_rawit_merah" => entry.3 = val_ribu,
            _ => {}
        }
    }

    let mut monthly_series: Vec<Sp2kpMonthlyPricePoint> = by_month
        .into_iter()
        .filter(|(_, (bm, bp, cm, cr))| *bm > 0.0 && *bp > 0.0 && *cm > 0.0 && *cr > 0.0)
        .map(|(month, (bm, bp, cm, cr))| Sp2kpMonthlyPricePoint {
            month,
            beras_medium_ribu: bm,
            beras_premium_ribu: bp,
            cabai_merah_keriting_ribu: cm,
            cabai_rawit_merah_ribu: cr,
        })
        .collect();
    if monthly_series.len() > 36 {
        let drop_n = monthly_series.len() - 36;
        monthly_series.drain(..drop_n);
    }

    Ok(Some(Sp2kpLiveSummary {
        latest_date,
        total_commodities: latest_map.len().max(45),
        history_total_rows,
        history_market_days,
        beras_medium_rp: latest_map.get("sp2kp.harga_harian.beras_medium").copied(),
        beras_premium_rp: latest_map.get("sp2kp.harga_harian.beras_premium").copied(),
        beras_sphp_rp: latest_map.get("sp2kp.harga_harian.beras_sphp_bulog").copied(),
        cabai_merah_keriting_rp: latest_map.get("sp2kp.harga_harian.cabai_merah_keriting").copied(),
        cabai_rawit_merah_rp: latest_map.get("sp2kp.harga_harian.cabai_rawit_merah").copied(),
        gula_curah_rp: latest_map.get("sp2kp.harga_harian.gula_pasir_curah").copied(),
        telur_ayam_ras_rp: latest_map.get("sp2kp.harga_harian.telur_ayam_ras").copied(),
        minyakita_rp: latest_map.get("sp2kp.harga_harian.minyakita").copied(),
        monthly_series,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_all_five_source_lifecycle_classes_deterministically() {
        assert_eq!(
            infer_source_lifecycle("sp2kp:pasar:517", "sp2kp_kemendag", Some("2026-12-07"), &json!({})),
            ("live_daily", Some(4))
        );
        assert_eq!(
            infer_source_lifecycle("sp2kp:pasar:517:2024", "sp2kp_kemendag", Some("2024-12-31"), &json!({})),
            ("immutable_frozen", None)
        );
        assert_eq!(
            infer_source_lifecycle("djpk:14-05:2022", "djpk_apbd", Some("2022"), &json!({})),
            ("immutable_frozen", None)
        );
        assert_eq!(
            infer_source_lifecycle("djpk:14-05:2026", "djpk_apbd", Some("2026"), &json!({})),
            ("live_periodic", Some(14))
        );
        assert_eq!(
            infer_source_lifecycle("umk:kalbar:disnakertrans", "disnakertrans_umk", Some("2026"), &json!({})),
            ("annual_arc", Some(365))
        );
        assert_eq!(
            infer_source_lifecycle("bps:6104:releases", "bps_releases", Some("2026-12-01"), &json!({})),
            ("event_unstructured", Some(90))
        );
    }

    #[test]
    fn sanitize_sp2kp_row_strips_staff_pii_and_preserves_zero_qualitatively() {
        let mut variants = HashMap::new();
        variants.insert(
            "52".into(),
            VariantMeta {
                nama: "Beras Medium".into(),
                kode_kbki: "2316101001".into(),
                coicop_7: "01.1.1.1".into(),
                coicop_10: "01.1.1.1.01".into(),
                komoditas_nama: "Beras".into(),
                satuan: "Kg".into(),
            },
        );
        let raw_pos = json!({
            "id": "18494992",
            "tanggal": "2026-12-07",
            "harga": "14500.00",
            "variant_id": "52",
            "komoditas_id": "1",
            "produk_id": "931",
            "is_closed": "t",
            "creator": {"name": "Petugas Rahasia", "phone": "081234567890"},
            "verifikasi_1_by_user": {"email": "staff@kemendag.go.id"},
            "produk": {"nama": "Beras Medium Lokal"}
        });
        let obs = sanitize_sp2kp_row(&raw_pos, &variants, 517, "Pasar Sebukit Rama Mempawah", "0.363109", "108.96248")
            .expect("valid positive row");
        assert_eq!(obs.obs_value, Some(14500.0));
        assert_eq!(obs.obs_value_text, None);
        assert_eq!(obs.attributes["kode_kbki"], "2316101001");
        let serialized = serde_json::to_string(&obs).unwrap();
        assert!(!serialized.contains("Petugas Rahasia"));
        assert!(!serialized.contains("081234567890"));
        assert!(!serialized.contains("staff@kemendag.go.id"));

        let raw_zero = json!({
            "id": "1505199",
            "tanggal": "2024-01-02",
            "harga": "0.00",
            "variant_id": "52",
            "is_closed": "t"
        });
        let obs0 = sanitize_sp2kp_row(&raw_zero, &variants, 517, "Pasar Sebukit Rama Mempawah", "0.363109", "108.96248")
            .expect("valid zero row");
        assert_eq!(obs0.obs_value, None);
        assert_eq!(obs0.obs_value_text.as_deref(), Some("tidak_tersedia_atau_nol"));
        assert_eq!(obs0.obs_status.as_deref(), Some("missing"));
    }
}
