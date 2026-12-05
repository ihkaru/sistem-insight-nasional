use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use chrono::{Datelike, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{SinError, SinResult};
use crate::ingest::{IngestReport, parse_djpk_spreadsheetml, sha256_bytes};
use crate::models::{
    DataClassification, DocumentChunkInput, GovernanceTier, KnowledgeDocumentInput,
    ObservationInput, SourceFormat, StatisticalActivityInput, ValidationCheckInput,
    assert_no_bnba_or_secret,
};
use crate::store::CentralStore;

const USER_AGENT: &str = "sistem-insight-nasional/1.0 (official-upstream-sync)";
const BPS_API_BASE: &str = "https://webapi.bps.go.id/v1/api/list/model/data/lang/ind";
const CKAN_BASE: &str = "https://satudata.mempawahkab.go.id/api/3/action";
const DJPK_BASE: &str = "https://djpk.kemenkeu.go.id/portal";
pub const DEFAULT_YT_GATEWAY_URL: &str = "https://yt.dvlpid.my.id";

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct YoutubeIngestRequest {
    pub video_url_or_id: String,
    pub gateway_url: String,
    #[serde(skip_serializing)]
    pub gateway_api_key: Option<String>,
    pub languages: String,
    pub collector_entity_id: String,
    pub tier: GovernanceTier,
    pub ref_area_code: String,
    pub executor_mode: String,
    pub dry_run: bool,
}

pub fn redact_secret(text: &str, secret: Option<&str>) -> String {
    match secret {
        Some(s) if !s.trim().is_empty() => text.replace(s.trim(), "<REDACTED>"),
        _ => text.to_string(),
    }
}

/// Extract canonical 11-char YouTube video ID safely (blocking path traversal / invalid chars).
pub fn extract_youtube_video_id(raw: &str) -> SinResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains("..") {
        return Err(SinError::Validation(
            "URL atau ID video YouTube tidak valid".into(),
        ));
    }
    let candidate = if trimmed.contains("://") || trimmed.contains('/') || trimmed.contains('?') {
        if let Some(idx) = trimmed.find("v=") {
            let after = &trimmed[idx + 2..];
            after.split(['&', '#', '/']).next().unwrap_or("")
        } else if let Some(idx) = trimmed.find("/live/") {
            let after = &trimmed[idx + 6..];
            after.split(['?', '&', '#', '/']).next().unwrap_or("")
        } else if let Some(idx) = trimmed.find("/shorts/") {
            let after = &trimmed[idx + 8..];
            after.split(['?', '&', '#', '/']).next().unwrap_or("")
        } else if let Some(idx) = trimmed.find("youtu.be/") {
            let after = &trimmed[idx + 9..];
            after.split(['?', '&', '#', '/']).next().unwrap_or("")
        } else {
            return Err(SinError::Validation(format!(
                "tidak dapat mengekstrak video_id dari URL YouTube: `{trimmed}`"
            )));
        }
    } else {
        trimmed
    };

    let valid = candidate.len() >= 8
        && candidate.len() <= 20
        && candidate
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(SinError::Validation(format!(
            "format video_id YouTube tidak valid: `{candidate}`"
        )));
    }
    Ok(candidate.to_string())
}

fn build_http_client() -> SinResult<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(|e| SinError::Http(e.to_string()))
}

async fn get_bytes_with_backoff(
    client: &reqwest::Client,
    url: &str,
    bearer: Option<&str>,
    secret_to_redact: Option<&str>,
) -> SinResult<Vec<u8>> {
    let mut delay_ms = 800u64;
    for attempt in 0..4u8 {
        let mut req = client.get(url);
        if let Some(tok) = bearer
            && !tok.trim().is_empty()
        {
            req = req.header("Authorization", format!("Bearer {}", tok.trim()));
        }
        match req.send().await {
            Ok(resp) => {
                let code = resp.status().as_u16();
                if resp.status().is_success() {
                    let bytes = resp
                        .bytes()
                        .await
                        .map_err(|e| SinError::Http(redact_secret(&e.to_string(), secret_to_redact)))?;
                    return Ok(bytes.to_vec());
                }
                if matches!(code, 429 | 500 | 502 | 503 | 504) && attempt < 3 {
                    let wait = resp
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|s| s.parse::<u64>().ok())
                        .map(|sec| sec.saturating_mul(1000).min(15_000))
                        .unwrap_or(delay_ms);
                    tokio::time::sleep(Duration::from_millis(wait)).await;
                    delay_ms = (delay_ms * 2).min(12_000);
                    continue;
                }
                return Err(SinError::Http(redact_secret(
                    &format!("HTTP {code} saat mengakses {url}"),
                    secret_to_redact,
                )));
            }
            Err(e) => {
                if attempt < 3 {
                    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                    delay_ms = (delay_ms * 2).min(12_000);
                    continue;
                }
                return Err(SinError::Http(redact_secret(&e.to_string(), secret_to_redact)));
            }
        }
    }
    Err(SinError::Http(redact_secret(
        &format!("batas percobaan ulang habis untuk {url}"),
        secret_to_redact,
    )))
}

/// Group timestamped ASR/caption segments into ~2-minute clean readable blocks for PostgreSQL FTS.
pub fn group_transcript_segments_2min(segments: &[Value]) -> Vec<(String, String)> {
    let mut blocks: Vec<(String, String)> = Vec::new();
    let mut cur_start: Option<f64> = None;
    let mut cur_words: Vec<String> = Vec::new();

    let fmt_ts = |sec: f64| -> String {
        let s = sec.max(0.0) as u64;
        format!("{:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
    };

    for seg in segments {
        let start = seg.get("start").and_then(Value::as_f64).unwrap_or(0.0);
        let text = seg
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if text.is_empty() {
            continue;
        }
        let st = match cur_start {
            Some(s) => s,
            None => {
                cur_start = Some(start);
                start
            }
        };
        if start - st >= 120.0 && !cur_words.is_empty() {
            blocks.push((fmt_ts(st), cur_words.join(" ")));
            cur_start = Some(start);
            cur_words = vec![text];
        } else {
            cur_words.push(text);
        }
    }
    if let Some(st) = cur_start
        && !cur_words.is_empty()
    {
        blocks.push((fmt_ts(st), cur_words.join(" ")));
    }
    blocks
}

/// Live upstream sync for official BPS WebAPI v1 strategic indicators (2024..=current_year)
/// using runtime-injected `BPS_WEBAPI_KEY` (never persisted to disk or database).
pub async fn sync_bps_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    api_key: &str,
    first_year: i32,
    last_year: i32,
    dry_run: bool,
) -> SinResult<IngestReport> {
    if api_key.trim().is_empty() {
        return Err(SinError::Validation(
            "BPS_WEBAPI_KEY wajib disetel lewat environment/Infisical untuk sync BPS live".into(),
        ));
    }
    let client = build_http_client()?;

    struct BpsSyncSpec<'a> {
        indicator_id: &'a str,
        name: &'a str,
        unit: &'a str,
        domain: &'a str,
        var_id: i64,
        vervar_m: &'a str,
        turvar: &'a str,
        turtahun: &'a str,
    }
    let specs: &[BpsSyncSpec<'_>] = &[
        BpsSyncSpec { indicator_id: "bps.ipm", name: "Indeks Pembangunan Manusia (LF SP2020)", unit: "Indeks", domain: "6100", var_id: 407, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.uhh", name: "Usia Harapan Hidup saat Lahir (LF SP2020)", unit: "Tahun", domain: "6100", var_id: 408, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.hls", name: "Harapan Lama Sekolah (HLS)", unit: "Tahun", domain: "6100", var_id: 83, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.rls", name: "Rata-Rata Lama Sekolah (RLS)", unit: "Tahun", domain: "6100", var_id: 85, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.miskin_persen", name: "Persentase Penduduk Miskin (P0)", unit: "Persen", domain: "6100", var_id: 40, vervar_m: "6104", turvar: "78", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.gini", name: "Rasio Gini Pengeluaran", unit: "Indeks", domain: "6100", var_id: 41, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.tpt", name: "Tingkat Pengangguran Terbuka (TPT)", unit: "Persen", domain: "6100", var_id: 51, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.tpak", name: "Tingkat Partisipasi Angkatan Kerja (TPAK)", unit: "Persen", domain: "6100", var_id: 50, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.ipg", name: "Indeks Pembangunan Gender (LF SP2020)", unit: "Indeks", domain: "6100", var_id: 415, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.lpe", name: "Laju Pertumbuhan Ekonomi (PDRB ADHK 2010)", unit: "Persen", domain: "6100", var_id: 459, vervar_m: "18", turvar: "193", turtahun: "0" },
    ];

    let mut windows = Vec::new();
    let mut y = first_year;
    while y <= last_year {
        let end = (y + 2).min(last_year);
        windows.push(format!("{}:{}", y - 1900, end - 1900));
        y += 3;
    }

    let mut observations = Vec::new();
    let mut total_bytes = 0i64;
    let mut payload_concat = Vec::new();
    let now_date = Utc::now().format("%Y-%m-%d").to_string();

    for spec in specs {
        for th in &windows {
            let url = format!(
                "{BPS_API_BASE}/domain/{}/var/{}/th/{th}/key/{}/",
                spec.domain,
                spec.var_id,
                api_key.trim()
            );
            let bytes = get_bytes_with_backoff(&client, &url, None, Some(api_key)).await?;
            total_bytes += bytes.len() as i64;
            payload_concat.extend_from_slice(&bytes);
            let doc: Value = serde_json::from_slice(&bytes)?;
            if doc.get("data-availability").and_then(Value::as_str) != Some("available") {
                continue;
            }
            let Some(dc) = doc.get("datacontent").and_then(Value::as_object) else {
                continue;
            };
            let last_upd = doc
                .get("last_update")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if let Some(years) = doc.get("tahun").and_then(Value::as_array) {
                for yr in years {
                    let yr_code = yr
                        .get("val")
                        .map(|v| v.as_str().map(ToOwned::to_owned).unwrap_or_else(|| v.to_string()))
                        .unwrap_or_default();
                    let yr_lbl = yr.get("label").and_then(Value::as_str).unwrap_or(&yr_code);

                    let targets: Vec<(&str, &str, GovernanceTier)> = if spec.vervar_m == "6104" {
                        vec![
                            ("6104", "6104", GovernanceTier::Kabkot),
                            ("6100", "6100", GovernanceTier::Provinsi),
                        ]
                    } else {
                        vec![(spec.vervar_m, "6104", GovernanceTier::Kabkot)]
                    };

                    for (vv_code, ref_area, tier) in targets {
                        let key = format!(
                            "{vv_code}{}{}{}{}",
                            spec.var_id, spec.turvar, yr_code, spec.turtahun
                        );
                        if let Some(val) = dc.get(&key).and_then(Value::as_f64) {
                            observations.push(ObservationInput {
                                indicator_id: spec.indicator_id.into(),
                                indicator_name: spec.name.into(),
                                ref_area_code: ref_area.into(),
                                ref_area_tier: tier,
                                time_period: yr_lbl.to_string(),
                                obs_value: Some(val),
                                obs_value_text: None,
                                unit: spec.unit.into(),
                                obs_status: Some("final".into()),
                                rse_pct: None,
                                ci_lower: None,
                                ci_upper: None,
                                sample_n: None,
                                reliability_grade: None,
                                dimensions: json!({
                                    "source_channel": "webapi_bps_live_sync",
                                    "bps_domain": spec.domain,
                                    "bps_var_id": spec.var_id,
                                }),
                                attributes: json!({
                                    "verification": "data-publik",
                                    "bps_last_update": last_upd,
                                    "synced_date": now_date,
                                }),
                            });
                        }
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    let sha256 = sha256_bytes(&payload_concat);
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "6.2 Validate Outputs".into(),
        epss_indicator_code: Some("20301".into()),
        rule_name: "bps_live_webapi_sync_2024_plus".into(),
        passed: !observations.is_empty(),
        rows_checked: observations.len() as i64,
        rows_failed: 0,
        detail: json!({
            "window": format!("{first_year}..={last_year}"),
            "variables_polled": specs.len(),
        }),
    }];

    persist_sync_batch(
        store,
        repo_root,
        dry_run,
        "act-sync-bps-live",
        "Sinkronisasi Terjadwal WebAPI BPS (6100/6104)",
        "kab-6102-bps",
        GovernanceTier::Kabkot,
        SourceFormat::ApiJson,
        &format!("webapi://bps.go.id/6100+6104/{first_year}-{last_year}"),
        &sha256,
        total_bytes,
        &observations,
        checks,
        "sin-core::sync::bps_live",
    )
    .await
}

/// Live upstream sync for official DJPK Kemenkeu SIKD APBD & TKDD (`provinsi=14&pemda=05`, Kab. Pontianak / Mempawah).
pub async fn sync_djpk_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    year: i32,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let client = build_http_client()?;
    let apbd_url = format!("{DJPK_BASE}/csv_apbd?type=apbd&periode=12&tahun={year}&provinsi=14&pemda=05");
    let tkdd_url = format!("{DJPK_BASE}/csv?type=tkdd&tahun={year}&provinsi=14&pemda=05");

    let apbd_bytes = get_bytes_with_backoff(&client, &apbd_url, None, None).await?;
    let tkdd_bytes = get_bytes_with_backoff(&client, &tkdd_url, None, None).await?;

    let mut observations = parse_djpk_spreadsheetml(
        &apbd_bytes,
        &apbd_url,
        "djpk.apbd.live",
        "Postur APBD Mempawah (SIKD DJPK Live)",
        "6104",
        GovernanceTier::Kabkot,
        "rupiah",
    );
    observations.extend(parse_djpk_spreadsheetml(
        &tkdd_bytes,
        &tkdd_url,
        "djpk.tkdd.live",
        "Alokasi & Realisasi TKDD Mempawah (SIKD DJPK Live)",
        "6104",
        GovernanceTier::Kabkot,
        "rupiah",
    ));

    let mut combined = apbd_bytes;
    combined.extend_from_slice(&tkdd_bytes);
    let sha256 = sha256_bytes(&combined);
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.2 Classify and Code".into(),
        epss_indicator_code: Some("20501".into()),
        rule_name: "djpk_sikd_live_spreadsheetml_sync".into(),
        passed: !observations.is_empty(),
        rows_checked: observations.len() as i64,
        rows_failed: 0,
        detail: json!({
            "year": year,
            "djpk_code": "14/05",
            "djpk_historical_label": "Kab. Pontianak",
        }),
    }];

    persist_sync_batch(
        store,
        repo_root,
        dry_run,
        &format!("act-sync-djpk-{year}"),
        &format!("Sinkronisasi Terjadwal SIKD DJPK Kemenkeu TA {year}"),
        "nat-fiscal-authority",
        GovernanceTier::Kabkot,
        SourceFormat::ApiJson,
        &format!("djpk://14-05/apbd+tkdd/{year}"),
        &sha256,
        combined.len() as i64,
        &observations,
        checks,
        "sin-core::sync::djpk_live",
    )
    .await
}

/// Live upstream sync for Bank Oneda CKAN (`satudata.mempawahkab.go.id`) across all 23 OPDs.
/// Tracks live per-OPD dataset count, resource count, latest year, and EPSS 20302 freshness lag.
pub async fn sync_ckan_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let client = build_http_client()?;
    let now_date = Utc::now().format("%Y-%m-%d").to_string();
    let current_year = Utc::now().year();

    let mut start = 0usize;
    let rows = 100usize;
    let mut all_pkgs: Vec<Value> = Vec::new();
    let mut raw_concat = Vec::new();

    loop {
        let url = format!("{CKAN_BASE}/package_search?rows={rows}&start={start}");
        let bytes = get_bytes_with_backoff(&client, &url, None, None).await?;
        raw_concat.extend_from_slice(&bytes);
        let body: Value = serde_json::from_slice(&bytes)?;
        let count = body
            .pointer("/result/count")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize;
        let batch = body
            .pointer("/result/results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let batch_len = batch.len();
        all_pkgs.extend(batch);
        if all_pkgs.len() >= count || batch_len == 0 || start >= 2000 {
            break;
        }
        start += rows;
    }

    #[derive(Default)]
    struct OrgStats {
        title: String,
        datasets: usize,
        resources: usize,
        max_year: i32,
        xls_legacy: usize,
        lowercase_fmt: usize,
    }
    let mut by_org: BTreeMap<String, OrgStats> = BTreeMap::new();
    for pkg in &all_pkgs {
        let slug = pkg
            .pointer("/organization/name")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string();
        let title = pkg
            .pointer("/organization/title")
            .and_then(Value::as_str)
            .unwrap_or(&slug)
            .to_string();
        let st = by_org.entry(slug).or_default();
        if st.title.is_empty() {
            st.title = title;
        }
        st.datasets += 1;
        if let Some(resources) = pkg.get("resources").and_then(Value::as_array) {
            st.resources += resources.len();
            for r in resources {
                let fmt = r.get("format").and_then(Value::as_str).unwrap_or("");
                if fmt.eq_ignore_ascii_case("XLS") {
                    st.xls_legacy += 1;
                }
                if !fmt.is_empty() && fmt.chars().any(|c| c.is_ascii_lowercase()) {
                    st.lowercase_fmt += 1;
                }
                let name = r.get("name").and_then(Value::as_str).unwrap_or("");
                for yr in 2015..=(current_year + 1) {
                    if name.contains(&yr.to_string()) && yr > st.max_year {
                        st.max_year = yr;
                    }
                }
            }
        }
    }

    let mut observations = Vec::new();
    let mut stale_opds = 0i64;
    for (slug, st) in &by_org {
        if st.max_year > 0 && st.max_year <= current_year - 3 {
            stale_opds += 1;
        }
        observations.push(ObservationInput {
            indicator_id: "ckan.opd_dataset_count".into(),
            indicator_name: "Jumlah Dataset Aktif OPD di Bank Oneda (Live Sync)".into(),
            ref_area_code: "6104".into(),
            ref_area_tier: GovernanceTier::Opd,
            time_period: now_date.clone(),
            obs_value: Some(st.datasets as f64),
            obs_value_text: Some(st.title.clone()),
            unit: "dataset".into(),
            obs_status: Some("final".into()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "organization_slug": slug,
                "resources_count": st.resources,
                "xls_legacy_count": st.xls_legacy,
                "lowercase_format_count": st.lowercase_fmt,
            }),
            attributes: json!({ "source_system": "bank_oneda_ckan_live" }),
        });
        if st.max_year > 0 {
            observations.push(ObservationInput {
                indicator_id: "ckan.opd_latest_year".into(),
                indicator_name: "Tahun Terbaru Resource OPD di Bank Oneda (Live Sync)".into(),
                ref_area_code: "6104".into(),
                ref_area_tier: GovernanceTier::Opd,
                time_period: now_date.clone(),
                obs_value: Some(st.max_year as f64),
                obs_value_text: Some(st.title.clone()),
                unit: "tahun".into(),
                obs_status: Some("final".into()),
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: json!({ "organization_slug": slug }),
                attributes: json!({ "source_system": "bank_oneda_ckan_live" }),
            });
        }
    }

    let sha256 = sha256_bytes(&raw_concat);
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "7.2 Produce Dissemination Products".into(),
        epss_indicator_code: Some("20302".into()),
        rule_name: "ckan_live_23opd_timeliness_audit".into(),
        passed: stale_opds == 0 && !by_org.is_empty(),
        rows_checked: by_org.len() as i64,
        rows_failed: stale_opds,
        detail: json!({
            "organizations_scanned": by_org.len(),
            "datasets_total": all_pkgs.len(),
            "stale_opds_ge_3yr_lag": stale_opds,
        }),
    }];

    persist_sync_batch(
        store,
        repo_root,
        dry_run,
        "act-sync-ckan-live",
        "Sinkronisasi Terjadwal Bank Oneda CKAN 23 OPD",
        "kab-6102-walidata",
        GovernanceTier::Opd,
        SourceFormat::ApiJson,
        "ckan://satudata.mempawahkab.go.id/package_search",
        &sha256,
        raw_concat.len() as i64,
        &observations,
        checks,
        "sin-core::sync::ckan_live",
    )
    .await
}

/// Sanctioned YouTube transcript ingestor calling audited microservice `yt-api-gateway`
/// (`https://yt.dvlpid.my.id`, repo `ipds6104/yt-api-gateway`), indexing 2-minute timestamped chunks
/// into PostgreSQL 16 `knowledge_documents` & `document_chunks` (`tsvector` GIN) for `sin search`.
pub async fn ingest_youtube_transcript(
    store: Option<&CentralStore>,
    repo_root: &Path,
    req: &YoutubeIngestRequest,
) -> SinResult<IngestReport> {
    let video_id = extract_youtube_video_id(&req.video_url_or_id)?;
    let base = req.gateway_url.trim_end_matches('/');
    let client = build_http_client()?;
    let secret = req.gateway_api_key.as_deref();

    let info_url = format!("{base}/v1/videos/{video_id}/basic-info");
    let info_bytes = get_bytes_with_backoff(&client, &info_url, secret, secret).await?;
    let info: Value = serde_json::from_slice(&info_bytes)?;
    let title = info
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or(&video_id)
        .to_string();
    let channel = info
        .pointer("/channel/title")
        .or_else(|| info.get("author"))
        .and_then(Value::as_str)
        .unwrap_or("YouTube")
        .to_string();

    let langs = if req.languages.trim().is_empty() {
        "id"
    } else {
        req.languages.trim()
    };
    let tr_url = format!("{base}/v1/transcripts?video_id={video_id}&format=segments&languages={langs}");
    let tr_bytes = get_bytes_with_backoff(&client, &tr_url, secret, secret).await?;
    let tr: Value = serde_json::from_slice(&tr_bytes)?;
    let segments = tr
        .get("segments")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let blocks = group_transcript_segments_2min(&segments);
    if blocks.is_empty() {
        return Err(SinError::Parse {
            format: "youtube_transcript".into(),
            message: format!("tidak ada segmen transkrip untuk video `{video_id}`"),
        });
    }

    let sha256 = sha256_bytes(&tr_bytes);
    let now_date = Utc::now().format("%Y-%m-%d").to_string();
    let mut observations = Vec::with_capacity(blocks.len());
    let mut chunks = Vec::with_capacity(blocks.len());

    for (idx, (ts, text)) in blocks.iter().enumerate() {
        let dims = json!({
            "video_id": video_id,
            "channel": channel,
            "timestamp": ts,
            "chunk": idx + 1,
        });
        assert_no_bnba_or_secret(&dims, "ingest_youtube.dimensions")?;
        observations.push(ObservationInput {
            indicator_id: format!("video.{video_id}.chunk"),
            indicator_name: format!("[{ts}] {title}"),
            ref_area_code: req.ref_area_code.clone(),
            ref_area_tier: req.tier,
            time_period: now_date.clone(),
            obs_value: Some(text.split_whitespace().count() as f64),
            obs_value_text: Some(text.clone()),
            unit: "kata".into(),
            obs_status: Some("provisional".into()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: dims,
            attributes: json!({
                "source_system": "yt_api_gateway",
                "track_kind": tr.get("track_kind").and_then(Value::as_str).unwrap_or("asr"),
                "language": tr.get("language").and_then(Value::as_str).unwrap_or(langs),
            }),
        });
        chunks.push(DocumentChunkInput {
            chunk_index: idx as i32,
            page_number: Some((idx + 1) as i32),
            section_heading: Some(format!("[{ts}] {title}")),
            content: text.clone(),
            metadata: json!({ "video_id": video_id, "channel": channel, "timestamp": ts }),
        });
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "4.3 Run Collection".into(),
        epss_indicator_code: Some("40103".into()),
        rule_name: "yt_api_gateway_transcript_parse".into(),
        passed: !chunks.is_empty(),
        rows_checked: segments.len() as i64,
        rows_failed: 0,
        detail: json!({
            "video_id": video_id,
            "channel": channel,
            "segments": segments.len(),
            "blocks_2min": chunks.len(),
            "gateway": base,
        }),
    }];

    if req.dry_run {
        return Ok(IngestReport {
            dry_run: true,
            source_format: "youtube_transcript".into(),
            source_uri: format!("https://www.youtube.com/watch?v={video_id}"),
            sha256,
            byte_size: tr_bytes.len() as i64,
            collector_entity_id: req.collector_entity_id.clone(),
            tier: req.tier.as_str().to_string(),
            artifact_id: None,
            run_id: None,
            observations_parsed: observations.len(),
            observations_inserted: 0,
            observations_revised: 0,
            observations_unchanged: 0,
            observations_rejected: 0,
            documents_stored: 1,
            chunks_stored: chunks.len(),
            sample_obs_ids: Vec::new(),
            validation_checks: checks,
            next_actions: vec![format!(
                "Jalankan tanpa `--dry-run` untuk menyimpan transkrip `{title}` ke Full-Text Search PostgreSQL 16"
            )],
        });
    }

    let store = store.ok_or_else(|| {
        SinError::Validation(
            "koneksi PostgreSQL wajib tersedia saat menulis tanpa `--dry-run` (setel DATABASE_URL=postgres://...)".into(),
        )
    })?;
    store.seed_actors_from_registry(repo_root).await?;

    let act_id = format!("act-yt-{video_id}");
    store
        .upsert_activity(&StatisticalActivityInput {
            activity_id: act_id.clone(),
            name: format!("Transkrip Video: {title}"),
            collector_entity_id: req.collector_entity_id.clone(),
            tier: req.tier,
            romantik_code: None,
            arc_schedule: None,
            gsbpm_scope: "4.Collect -> 5.Process".into(),
        })
        .await?;

    let source_uri = format!("https://www.youtube.com/watch?v={video_id}");
    let artifact = store
        .register_raw_artifact(
            &act_id,
            &req.collector_entity_id,
            req.tier,
            SourceFormat::TextDoc,
            &source_uri,
            &sha256,
            tr_bytes.len() as i64,
            &now_date,
            DataClassification::Terbuka,
            &json!({ "video_id": video_id, "channel": channel, "gateway": base }),
        )
        .await?;

    let run = store
        .start_ingestion_run(
            &artifact.artifact_id,
            &req.executor_mode,
            "sin-core::sync::youtube_transcript",
            Some("yt-api-gateway@1.0.0"),
            option_env!("SIN_GIT_COMMIT"),
        )
        .await?;

    let stats = store
        .upsert_observations_bitemporal(&run.run_id, &observations)
        .await?;
    let doc_rec = store
        .store_knowledge_document(
            &KnowledgeDocumentInput {
                artifact_id: artifact.artifact_id.clone(),
                collector_entity_id: req.collector_entity_id.clone(),
                title: format!("[{channel}] {title}"),
                doc_type: "video_transcript".into(),
                tier: req.tier,
                ref_area_code: Some(req.ref_area_code.clone()),
                published_date: Some(now_date),
                classification: DataClassification::Terbuka,
                source_uri: source_uri.clone(),
                sha256: sha256.clone(),
                metadata: json!({
                    "video_id": video_id,
                    "channel": channel,
                    "segments": segments.len(),
                    "gateway": base,
                }),
            },
            &chunks,
        )
        .await?;

    for chk in &checks {
        store.record_validation_check(&run.run_id, chk).await?;
    }
    store
        .finish_ingestion_run(
            &run.run_id,
            "completed",
            (stats.inserted + stats.revised) as i64,
            0,
        )
        .await?;

    Ok(IngestReport {
        dry_run: false,
        source_format: "youtube_transcript".into(),
        source_uri,
        sha256,
        byte_size: tr_bytes.len() as i64,
        collector_entity_id: req.collector_entity_id.clone(),
        tier: req.tier.as_str().to_string(),
        artifact_id: Some(artifact.artifact_id),
        run_id: Some(run.run_id),
        observations_parsed: observations.len(),
        observations_inserted: stats.inserted,
        observations_revised: stats.revised,
        observations_unchanged: stats.unchanged,
        observations_rejected: 0,
        documents_stored: 1,
        chunks_stored: doc_rec.chunks_stored,
        sample_obs_ids: stats.obs_ids.into_iter().take(5).collect(),
        validation_checks: checks,
        next_actions: vec![
            "Cari isi transkrip dengan Full-Text Search: sin search \"RUU Statistik\" --json".into(),
        ],
    })
}

#[allow(clippy::too_many_arguments)]
async fn persist_sync_batch(
    store: Option<&CentralStore>,
    repo_root: &Path,
    dry_run: bool,
    activity_id: &str,
    activity_name: &str,
    collector_entity_id: &str,
    tier: GovernanceTier,
    format: SourceFormat,
    source_uri: &str,
    sha256: &str,
    byte_size: i64,
    observations: &[ObservationInput],
    checks: Vec<ValidationCheckInput>,
    ingestor_name: &str,
) -> SinResult<IngestReport> {
    for obs in observations {
        assert_no_bnba_or_secret(&obs.dimensions, "sync.dimensions")?;
        assert_no_bnba_or_secret(&obs.attributes, "sync.attributes")?;
    }

    if dry_run {
        return Ok(IngestReport {
            dry_run: true,
            source_format: format.as_str().to_string(),
            source_uri: source_uri.to_string(),
            sha256: sha256.to_string(),
            byte_size,
            collector_entity_id: collector_entity_id.to_string(),
            tier: tier.as_str().to_string(),
            artifact_id: None,
            run_id: None,
            observations_parsed: observations.len(),
            observations_inserted: 0,
            observations_revised: 0,
            observations_unchanged: 0,
            observations_rejected: 0,
            documents_stored: 0,
            chunks_stored: 0,
            sample_obs_ids: Vec::new(),
            validation_checks: checks,
            next_actions: vec!["Jalankan tanpa `--dry-run` untuk menyimpan hasil sinkronisasi bitemporal ke PostgreSQL 16".into()],
        });
    }

    let store = store.ok_or_else(|| {
        SinError::Validation(
            "koneksi PostgreSQL wajib tersedia saat menulis tanpa `--dry-run` (setel DATABASE_URL=postgres://...)".into(),
        )
    })?;
    store.seed_actors_from_registry(repo_root).await?;
    let now_date = Utc::now().format("%Y-%m-%d").to_string();

    store
        .upsert_activity(&StatisticalActivityInput {
            activity_id: activity_id.to_string(),
            name: activity_name.to_string(),
            collector_entity_id: collector_entity_id.to_string(),
            tier,
            romantik_code: None,
            arc_schedule: Some("Terjadwal otomatis via sin-server schedule:work".into()),
            gsbpm_scope: "4.Collect -> 5.Process -> 6.Analyse".into(),
        })
        .await?;

    let artifact = store
        .register_raw_artifact(
            activity_id,
            collector_entity_id,
            tier,
            format,
            source_uri,
            sha256,
            byte_size,
            &now_date,
            DataClassification::Terbuka,
            &json!({ "ingestor": ingestor_name, "live_sync": true }),
        )
        .await?;

    let run = store
        .start_ingestion_run(
            &artifact.artifact_id,
            "agent_worker",
            ingestor_name,
            Some("data-ingestor@1.0.0"),
            option_env!("SIN_GIT_COMMIT"),
        )
        .await?;

    let stats = store
        .upsert_observations_bitemporal(&run.run_id, observations)
        .await?;
    for chk in &checks {
        store.record_validation_check(&run.run_id, chk).await?;
    }
    store
        .finish_ingestion_run(
            &run.run_id,
            "completed",
            (stats.inserted + stats.revised) as i64,
            0,
        )
        .await?;

    let tiers_touched: BTreeSet<&str> = observations
        .iter()
        .map(|o| o.ref_area_tier.as_str())
        .collect();

    Ok(IngestReport {
        dry_run: false,
        source_format: format.as_str().to_string(),
        source_uri: source_uri.to_string(),
        sha256: sha256.to_string(),
        byte_size,
        collector_entity_id: collector_entity_id.to_string(),
        tier: tiers_touched.into_iter().collect::<Vec<_>>().join(","),
        artifact_id: Some(artifact.artifact_id),
        run_id: Some(run.run_id),
        observations_parsed: observations.len(),
        observations_inserted: stats.inserted,
        observations_revised: stats.revised,
        observations_unchanged: stats.unchanged,
        observations_rejected: 0,
        documents_stored: 0,
        chunks_stored: 0,
        sample_obs_ids: stats.obs_ids.into_iter().take(5).collect(),
        validation_checks: checks,
        next_actions: vec![
            "Verifikasi mutu validasi & kebaruan: sin quality --json".into(),
            "Cek keragaman live: sin diversity --with-db --json".into(),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_youtube_video_ids_and_blocks_traversal() {
        assert_eq!(
            extract_youtube_video_id("https://www.youtube.com/live/qtN657kyp-s?si=QIQWTv-1ldZE5oTL").unwrap(),
            "qtN657kyp-s"
        );
        assert_eq!(
            extract_youtube_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42s").unwrap(),
            "dQw4w9WgXcQ"
        );
        assert_eq!(
            extract_youtube_video_id("https://youtu.be/qtN657kyp-s").unwrap(),
            "qtN657kyp-s"
        );
        assert_eq!(extract_youtube_video_id("qtN657kyp-s").unwrap(), "qtN657kyp-s");
        assert!(extract_youtube_video_id("../admin/keys").is_err());
    }

    #[test]
    fn redacts_secrets_and_groups_transcript_segments() {
        assert_eq!(
            redact_secret("err at key/supersecret123/", Some("supersecret123")),
            "err at key/<REDACTED>/"
        );
        let segs = vec![
            json!({"start": 0.5, "text": "Selamat pagi"}),
            json!({"start": 60.0, "text": "rapat panja"}),
            json!({"start": 125.0, "text": "bab kedua RUU"}),
        ];
        let blocks = group_transcript_segments_2min(&segs);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].0, "00:00:00");
        assert_eq!(blocks[0].1, "Selamat pagi rapat panja");
        assert_eq!(blocks[1].0, "00:02:05");
        assert_eq!(blocks[1].1, "bab kedua RUU");
    }
}
