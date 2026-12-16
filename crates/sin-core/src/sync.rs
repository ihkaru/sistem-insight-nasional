use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use chrono::{Datelike, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::doctor::{is_geo_vervar_axis, resolve_exact_unambiguous_geo_label};
use crate::error::{SinError, SinResult};
use crate::ingest::{
    DEFAULT_DSSD_CATALOG_REL, IngestReport, compute_core_docs_manifest_sha256,
    parse_djpk_spreadsheetml, parse_tabular_bytes_smart, resolve_mempawah_kecamatan_code,
    sha256_bytes,
};
use crate::models::{
    DataClassification, DocumentChunkInput, GovernanceTier, KnowledgeDocumentInput,
    ObservationInput, SourceCheckItem, SourceFormat, SourceWatermarkInput, SourcesCheckReport,
    StatisticalActivityInput, ValidationCheckInput, assert_no_bnba_or_secret,
};
use crate::store::CentralStore;

const USER_AGENT: &str = "sistem-insight-nasional/1.0 (official-upstream-sync)";
const BPS_API_BASE: &str = "https://webapi.bps.go.id/v1/api/list/model/data/lang/ind";
const BPS_VAR_LIST_BASE: &str = "https://webapi.bps.go.id/v1/api/list/model/var/lang/ind";
const BPS_TH_LIST_BASE: &str = "https://webapi.bps.go.id/v1/api/list/model/th/lang/ind";
const CKAN_BASE: &str = "https://satudata.mempawahkab.go.id/api/3/action";
const DJPK_BASE: &str = "https://djpk.kemenkeu.go.id/portal";
pub const DEFAULT_YT_GATEWAY_URL: &str = "https://yt.dvlpid.my.id";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CkanSyncMode {
    Metadata,
    Priority,
    Latest,
    All,
}

impl CkanSyncMode {
    pub fn parse(raw: &str) -> SinResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "metadata" | "meta" => Ok(Self::Metadata),
            "priority" | "strategis" => Ok(Self::Priority),
            "latest" | "terbaru" => Ok(Self::Latest),
            "all" | "semua" => Ok(Self::All),
            other => Err(SinError::Validation(format!(
                "mode sync CKAN tidak dikenal: `{other}` (gunakan: metadata | priority | latest | all)"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Metadata => "metadata",
            Self::Priority => "priority",
            Self::Latest => "latest",
            Self::All => "all",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BpsSyncScope {
    Strategic,
    Catalog6104,
    Catalog6100,
    All,
}

impl BpsSyncScope {
    pub fn parse(raw: &str) -> SinResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "strategic" | "strategis" => Ok(Self::Strategic),
            "6104" | "catalog6104" | "mempawah" => Ok(Self::Catalog6104),
            "6100" | "catalog6100" | "kalbar" => Ok(Self::Catalog6100),
            "all" | "semua" => Ok(Self::All),
            other => Err(SinError::Validation(format!(
                "scope sync BPS tidak dikenal: `{other}` (gunakan: strategic | 6104 | 6100 | all)"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Strategic => "strategic",
            Self::Catalog6104 => "6104",
            Self::Catalog6100 => "6100",
            Self::All => "all",
        }
    }
}

struct HttpConditionalResponse {
    not_modified: bool,
    bytes: Vec<u8>,
    etag: Option<String>,
    last_modified: Option<String>,
}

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
        .pool_max_idle_per_host(12)
        .build()
        .map_err(|e| SinError::Http(e.to_string()))
}

/// Lightweight HTTP client for fast upstream `last_update` probes (`sin sources check`),
/// preventing reverse-proxy 503/504 timeouts when an upstream server is slow or refuses connections.
fn build_probe_http_client() -> SinResult<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(10))
        .pool_max_idle_per_host(12)
        .build()
        .map_err(|e| SinError::Http(e.to_string()))
}

/// Fail-fast GET helper for lightweight upstream probes: fails immediately on TCP connect errors
/// (e.g., Connection refused / DNS failure) and retries at most once on transient 429/5xx.
async fn get_bytes_probe_fast(
    client: &reqwest::Client,
    url: &str,
    secret_to_redact: Option<&str>,
) -> SinResult<Vec<u8>> {
    for attempt in 0..2u8 {
        match client.get(url).send().await {
            Ok(resp) => {
                let code = resp.status().as_u16();
                if resp.status().is_success() {
                    let bytes = resp
                        .bytes()
                        .await
                        .map_err(|e| SinError::Http(redact_secret(&e.to_string(), secret_to_redact)))?;
                    return Ok(bytes.to_vec());
                }
                if matches!(code, 429 | 500 | 502 | 503 | 504) && attempt == 0 {
                    tokio::time::sleep(Duration::from_millis(350)).await;
                    continue;
                }
                return Err(SinError::Http(redact_secret(
                    &format!("HTTP {code} saat mengakses {url}"),
                    secret_to_redact,
                )));
            }
            Err(e) => {
                // Do not burn seconds retrying hard TCP connection refusals
                if attempt == 0 && !e.is_connect() {
                    tokio::time::sleep(Duration::from_millis(350)).await;
                    continue;
                }
                return Err(SinError::Http(redact_secret(&e.to_string(), secret_to_redact)));
            }
        }
    }
    Err(SinError::Http(redact_secret(
        &format!("batas percobaan probe habis untuk {url}"),
        secret_to_redact,
    )))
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

async fn get_with_conditional_headers(
    client: &reqwest::Client,
    url: &str,
    if_none_match: Option<&str>,
    if_modified_since: Option<&str>,
    secret_to_redact: Option<&str>,
) -> SinResult<HttpConditionalResponse> {
    let mut delay_ms = 700u64;
    for attempt in 0..4u8 {
        let mut req = client.get(url);
        if let Some(etag) = if_none_match.filter(|s| !s.trim().is_empty()) {
            req = req.header("If-None-Match", etag.trim());
        }
        if let Some(lms) = if_modified_since.filter(|s| !s.trim().is_empty()) {
            req = req.header("If-Modified-Since", lms.trim());
        }
        match req.send().await {
            Ok(resp) => {
                let code = resp.status().as_u16();
                let etag = resp
                    .headers()
                    .get("etag")
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.trim().to_string());
                let last_modified = resp
                    .headers()
                    .get("last-modified")
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.trim().to_string());
                if code == 304 {
                    return Ok(HttpConditionalResponse {
                        not_modified: true,
                        bytes: Vec::new(),
                        etag,
                        last_modified,
                    });
                }
                if resp.status().is_success() {
                    let bytes = resp.bytes().await.map_err(|e| {
                        SinError::Http(redact_secret(&e.to_string(), secret_to_redact))
                    })?;
                    return Ok(HttpConditionalResponse {
                        not_modified: false,
                        bytes: bytes.to_vec(),
                        etag,
                        last_modified,
                    });
                }
                if matches!(code, 429 | 500 | 502 | 503 | 504) && attempt < 3 {
                    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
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
        BpsSyncSpec { indicator_id: "bps.pengeluaran_per_kapita_disesuaikan", name: "Pengeluaran Riil per Kapita per Tahun yang Disesuaikan", unit: "Ribu Rupiah/Tahun", domain: "6100", var_id: 84, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.miskin_persen", name: "Persentase Penduduk Miskin (P0)", unit: "Persen", domain: "6100", var_id: 40, vervar_m: "6104", turvar: "78", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.miskin_jumlah", name: "Jumlah Penduduk Miskin", unit: "Ribu Jiwa", domain: "6100", var_id: 40, vervar_m: "6104", turvar: "79", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.garis_kemiskinan", name: "Garis Kemiskinan", unit: "Rupiah/Kapita/Bulan", domain: "6100", var_id: 40, vervar_m: "6104", turvar: "77", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.kemiskinan_p1", name: "Indeks Kedalaman Kemiskinan (P1)", unit: "Indeks", domain: "6100", var_id: 40, vervar_m: "6104", turvar: "98", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.kemiskinan_p2", name: "Indeks Keparahan Kemiskinan (P2)", unit: "Indeks", domain: "6100", var_id: 40, vervar_m: "6104", turvar: "99", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.gini", name: "Rasio Gini Pengeluaran", unit: "Indeks", domain: "6100", var_id: 41, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.tpt", name: "Tingkat Pengangguran Terbuka (TPT)", unit: "Persen", domain: "6100", var_id: 51, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.tpak", name: "Tingkat Partisipasi Angkatan Kerja (TPAK)", unit: "Persen", domain: "6100", var_id: 50, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.ipg", name: "Indeks Pembangunan Gender (LF SP2020)", unit: "Indeks", domain: "6100", var_id: 415, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.ikg", name: "Indeks Ketimpangan Gender (IKG)", unit: "Indeks", domain: "6100", var_id: 401, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.penduduk", name: "Jumlah Penduduk Proyeksi", unit: "Jiwa", domain: "6100", var_id: 42, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.sanitasi_layak", name: "Rumah Tangga dengan Akses Sanitasi Layak", unit: "Persen", domain: "6100", var_id: 368, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.air_minum_layak", name: "Rumah Tangga dengan Akses Sumber Air Minum Layak", unit: "Persen", domain: "6100", var_id: 371, vervar_m: "6104", turvar: "418", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.luas_panen_padi", name: "Luas Panen Padi Tahunan (KSA)", unit: "Hektar", domain: "6100", var_id: 198, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.produksi_padi", name: "Produksi Padi GKG (KSA)", unit: "Ton", domain: "6100", var_id: 199, vervar_m: "6104", turvar: "0", turtahun: "0" },
        BpsSyncSpec { indicator_id: "bps.produksi_beras", name: "Produksi Beras untuk Konsumsi Pangan Penduduk", unit: "Ton", domain: "6100", var_id: 301, vervar_m: "6104", turvar: "0", turtahun: "0" },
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

    let report = persist_sync_batch(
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
    .await?;

    if let Some(st) = store
        && !dry_run
    {
        let max_lu = observations
            .iter()
            .filter_map(|o| o.attributes.get("bps_last_update").and_then(Value::as_str))
            .filter(|s| !s.is_empty())
            .max()
            .map(ToOwned::to_owned);
        let _ = st
            .upsert_source_watermark(&SourceWatermarkInput {
                source_key: format!("bps:strategic:{first_year}-{last_year}"),
                source_family: "bps_webapi".into(),
                source_name: "WebAPI BPS Indikator Strategis Mempawah (6100/6104)".into(),
                source_uri: format!("webapi://bps.go.id/6100+6104/{first_year}-{last_year}"),
                collector_entity_id: "kab-6102-bps".into(),
                tier: GovernanceTier::Kabkot,
                check_method: "bps_last_update_and_sha256".into(),
                upstream_last_modified: max_lu,
                upstream_etag: None,
                content_sha256: Some(sha256),
                latest_data_period: Some(last_year.to_string()),
                records_count: observations.len() as i64,
                check_status: if report.observations_inserted > 0 || report.observations_revised > 0
                {
                    "updated".into()
                } else {
                    "unchanged".into()
                },
                changed: report.observations_inserted > 0 || report.observations_revised > 0,
                ingested: true,
                last_error: None,
                metadata: json!({
                    "scope": "strategic",
                    "variables_polled": specs.len(),
                    "inserted": report.observations_inserted,
                    "revised": report.observations_revised,
                    "unchanged": report.observations_unchanged
                }),
            })
            .await;
    }

    Ok(report)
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

    let report = persist_sync_batch(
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
    .await?;

    if let Some(st) = store
        && !dry_run
    {
        let _ = st
            .upsert_source_watermark(&SourceWatermarkInput {
                source_key: format!("djpk:14-05:{year}"),
                source_family: "djpk_apbd".into(),
                source_name: format!("SIKD DJPK Kemenkeu APBD & TKDD Mempawah TA {year}"),
                source_uri: format!("djpk://14-05/apbd+tkdd/{year}"),
                collector_entity_id: "nat-fiscal-authority".into(),
                tier: GovernanceTier::Kabkot,
                check_method: "http_headers_and_sha256".into(),
                upstream_last_modified: Some(Utc::now().to_rfc3339()),
                upstream_etag: None,
                content_sha256: Some(sha256),
                latest_data_period: Some(year.to_string()),
                records_count: observations.len() as i64,
                check_status: if report.observations_inserted > 0 || report.observations_revised > 0
                {
                    "updated".into()
                } else {
                    "unchanged".into()
                },
                changed: report.observations_inserted > 0 || report.observations_revised > 0,
                ingested: true,
                last_error: None,
                metadata: json!({ "year": year, "djpk_code": "14/05" }),
            })
            .await;
    }

    Ok(report)
}

/// Sync ALL available DJPK Kemenkeu SIKD fiscal years (`first_year..=last_year`, e.g. `2020..=2026`).
/// Skips already-ingested audited historical years (`year <= current_year - 2`) via `source_watermarks` unless `force == true`.
pub async fn sync_djpk_all_years(
    store: Option<&CentralStore>,
    repo_root: &Path,
    first_year: i32,
    last_year: i32,
    force: bool,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let current_year = Utc::now().year();
    let mut total_bytes = 0i64;
    let mut total_parsed = 0usize;
    let mut total_inserted = 0usize;
    let mut total_revised = 0usize;
    let mut total_unchanged = 0usize;
    let mut years_synced: Vec<i32> = Vec::new();
    let mut years_skipped: Vec<i32> = Vec::new();
    let mut sample_obs_ids: Vec<String> = Vec::new();
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();

    for yr in first_year..=last_year {
        let wm_key = format!("djpk:14-05:{yr}");
        if !force
            && yr <= current_year - 2
            && let Some(st) = store
            && let Ok(Some(wm)) = st.get_source_watermark(&wm_key).await
            && matches!(wm.check_status.as_str(), "updated" | "unchanged")
            && wm.records_count > 0
        {
            years_skipped.push(yr);
            continue;
        }
        if let Ok(rep) = sync_djpk_live(store, repo_root, yr, dry_run).await {
            years_synced.push(yr);
            total_bytes += rep.byte_size;
            total_parsed += rep.observations_parsed;
            total_inserted += rep.observations_inserted;
            total_revised += rep.observations_revised;
            total_unchanged += rep.observations_unchanged;
            hasher.update(rep.sha256.as_bytes());
            for oid in rep.sample_obs_ids {
                if sample_obs_ids.len() < 5 {
                    sample_obs_ids.push(oid);
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.2 Classify and Code".into(),
        epss_indicator_code: Some("20501".into()),
        rule_name: "djpk_sikd_all_years_sync".into(),
        passed: !years_synced.is_empty() || !years_skipped.is_empty(),
        rows_checked: (years_synced.len() + years_skipped.len()) as i64,
        rows_failed: 0,
        detail: json!({
            "window": format!("{first_year}..={last_year}"),
            "years_synced": years_synced,
            "years_skipped_unchanged": years_skipped
        }),
    }];

    Ok(IngestReport {
        dry_run,
        source_format: "djpk_all_years".into(),
        source_uri: format!("djpk://14-05/apbd+tkdd/{first_year}-{last_year}"),
        sha256: hex::encode(hasher.finalize()),
        byte_size: total_bytes,
        collector_entity_id: "nat-fiscal-authority".into(),
        tier: GovernanceTier::Kabkot.as_str().to_string(),
        artifact_id: None,
        run_id: None,
        observations_parsed: total_parsed,
        observations_inserted: total_inserted,
        observations_revised: total_revised,
        observations_unchanged: total_unchanged,
        observations_rejected: 0,
        documents_stored: 0,
        chunks_stored: 0,
        sample_obs_ids,
        validation_checks: checks,
        next_actions: vec![
            "Cek kelengkapan semua tahun & watermark: sin sources completeness".into(),
        ],
    })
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

    let report = persist_sync_batch(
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
    .await?;

    if let Some(st) = store
        && !dry_run
    {
        let max_mod = all_pkgs
            .iter()
            .filter_map(|p| p.get("metadata_modified").and_then(Value::as_str))
            .max()
            .map(ToOwned::to_owned);
        let _ = st
            .upsert_source_watermark(&SourceWatermarkInput {
                source_key: "ckan:mempawah:catalog".into(),
                source_family: "ckan_bank_oneda".into(),
                source_name: "Katalog Portal Satu Data Bank Oneda (23 OPD)".into(),
                source_uri: "https://satudata.mempawahkab.go.id/api/3/action/package_search".into(),
                collector_entity_id: "kab-6102-walidata".into(),
                tier: GovernanceTier::Opd,
                check_method: "ckan_metadata_modified".into(),
                upstream_last_modified: max_mod,
                upstream_etag: None,
                content_sha256: Some(sha256),
                latest_data_period: Some(current_year.to_string()),
                records_count: all_pkgs.len() as i64,
                check_status: if report.observations_inserted > 0 || report.observations_revised > 0
                {
                    "updated".into()
                } else {
                    "unchanged".into()
                },
                changed: report.observations_inserted > 0 || report.observations_revised > 0,
                ingested: true,
                last_error: None,
                metadata: json!({
                    "datasets_total": all_pkgs.len(),
                    "organizations_total": by_org.len(),
                    "stale_opds_ge_3yr_lag": stale_opds
                }),
            })
            .await;
    }

    Ok(report)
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

    let _ = store
        .upsert_source_watermark(&SourceWatermarkInput {
            source_key: format!("yt:{video_id}"),
            source_family: "youtube_gateway".into(),
            source_name: format!("[{channel}] {title}"),
            source_uri: source_uri.clone(),
            collector_entity_id: req.collector_entity_id.clone(),
            tier: req.tier,
            check_method: "yt_gateway_sha256".into(),
            upstream_last_modified: info
                .get("upload_date")
                .or_else(|| info.get("publish_date"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned),
            upstream_etag: None,
            content_sha256: Some(sha256.clone()),
            latest_data_period: Some(Utc::now().format("%Y-%m-%d").to_string()),
            records_count: doc_rec.chunks_stored as i64,
            check_status: if stats.inserted > 0 || stats.revised > 0 {
                "updated".into()
            } else {
                "unchanged".into()
            },
            changed: stats.inserted > 0 || stats.revised > 0,
            ingested: true,
            last_error: None,
            metadata: json!({ "video_id": video_id, "channel": channel, "gateway": base }),
        })
        .await;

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

fn is_priority_opd_slug(slug: &str) -> bool {
    let s = slug.to_ascii_lowercase();
    [
        "inspektorat",
        "diskominfo",
        "dpmptsp",
        "bpkad",
        "dinkes",
        "kesehatan",
        "pupr",
        "perkimtan",
        "dishub",
        "perhubungan",
        "lingkungan",
        "dispusip",
        "perpustakaan",
        "distan",
        "pertanian",
        "perindag",
        "naker",
        "bapperida",
        "bappeda",
        "dinsos",
        "sosial",
    ]
    .iter()
    .any(|kw| s.contains(kw))
}

fn extract_year_hint(text: &str) -> i32 {
    let mut best = 0i32;
    for yr in 2015..=2030 {
        if text.contains(&yr.to_string()) && yr > best {
            best = yr;
        }
    }
    best
}

fn clean_html_label(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&nbsp;", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Incremental bulk row ingestor for Bank Oneda CKAN (`satudata.mempawahkab.go.id`, 426 datasets / 23 OPDs).
/// - Always refreshes per-OPD freshness summary (`ckan.opd_dataset_count`, `ckan.opd_latest_year`) and catalog watermark.
/// - For `mode != Metadata`, selects clean tabular resources (`Priority`, `Latest` per dataset, or `All` distinct years),
///   checks `source_watermarks` (`last_modified`/`metadata_modified` + `If-None-Match`/`If-Modified-Since`) BEFORE download,
///   auto-detects CSV/XLSX/XLS magic bytes, unpivots wide years, blocks PII/BNBA (`EA-02` -> `skipped_pii`), and checkpoints per resource.
pub async fn sync_ckan_with_options(
    store: Option<&CentralStore>,
    repo_root: &Path,
    mode: CkanSyncMode,
    force: bool,
    max_datasets: Option<usize>,
    dry_run: bool,
) -> SinResult<IngestReport> {
    if mode == CkanSyncMode::Metadata {
        return sync_ckan_live(store, repo_root, dry_run).await;
    }

    // Step 1: Always refresh catalog & 23-OPD freshness metrics first.
    let meta_report = sync_ckan_live(store, repo_root, dry_run).await?;
    let client = build_http_client()?;
    let current_year = Utc::now().year();

    // Fetch all packages via paginated package_search
    let mut start = 0usize;
    let rows = 100usize;
    let mut all_pkgs: Vec<Value> = Vec::new();
    loop {
        let url = format!("{CKAN_BASE}/package_search?rows={rows}&start={start}");
        let bytes = get_bytes_with_backoff(&client, &url, None, None).await?;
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

    // Sort priority OPDs first so strategic RPJMD/Lokus Emas datasets always ingest first!
    all_pkgs.sort_by_key(|pkg| {
        let slug = pkg
            .pointer("/organization/name")
            .and_then(Value::as_str)
            .unwrap_or("");
        let prio = if is_priority_opd_slug(slug) { 0u8 } else { 1u8 };
        let mod_ts = pkg
            .get("metadata_modified")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        (prio, std::cmp::Reverse(mod_ts))
    });

    if mode == CkanSyncMode::Priority {
        all_pkgs.retain(|pkg| {
            let slug = pkg
                .pointer("/organization/name")
                .and_then(Value::as_str)
                .unwrap_or("");
            is_priority_opd_slug(slug)
        });
    }
    if let Some(limit) = max_datasets {
        all_pkgs.truncate(limit);
    }

    if let Some(st) = store
        && !dry_run
    {
        st.seed_actors_from_registry(repo_root).await?;
    }

    let mut total_bytes = meta_report.byte_size;
    let mut total_parsed = meta_report.observations_parsed;
    let mut total_inserted = meta_report.observations_inserted;
    let mut total_revised = meta_report.observations_revised;
    let mut total_unchanged = meta_report.observations_unchanged;
    let mut total_rejected = meta_report.observations_rejected;
    let mut resources_downloaded = 0usize;
    let mut resources_skipped_unchanged = 0usize;
    let mut resources_skipped_pii = 0usize;
    let mut resources_errored = 0usize;
    let mut combined_hasher = sha2::Sha256::new();
    use sha2::Digest;
    combined_hasher.update(meta_report.sha256.as_bytes());
    let mut sample_obs_ids = meta_report.sample_obs_ids;

    for pkg in &all_pkgs {
        let pkg_slug = pkg
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("dataset")
            .to_string();
        let pkg_title = pkg
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or(&pkg_slug)
            .to_string();
        let org_slug = pkg
            .pointer("/organization/name")
            .and_then(Value::as_str)
            .unwrap_or("opd")
            .to_string();
        let org_title = pkg
            .pointer("/organization/title")
            .and_then(Value::as_str)
            .unwrap_or(&org_slug)
            .to_string();
        let pkg_modified = pkg
            .get("metadata_modified")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);

        let Some(resources) = pkg.get("resources").and_then(Value::as_array) else {
            continue;
        };

        // Filter tabular resources and group by year so paired CSV + XLSX of identical year prefer CSV (avoiding duplicate rows).
        #[derive(Clone)]
        struct ResCandidate {
            id: String,
            name: String,
            url: String,
            format: String,
            year_hint: i32,
            last_modified: Option<String>,
            is_csv: bool,
        }
        let mut by_year: BTreeMap<i32, ResCandidate> = BTreeMap::new();
        for res in resources {
            let url = res
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                continue;
            }
            let fmt = res
                .get("format")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_ascii_uppercase();
            if !matches!(fmt.as_str(), "CSV" | "XLSX" | "XLS" | "") {
                continue;
            }
            let name = res
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(&pkg_title)
                .to_string();
            let id = res
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if id.is_empty() {
                continue;
            }
            let yr = extract_year_hint(&format!("{name} {url}"));
            let is_csv = fmt == "CSV" || url.to_ascii_lowercase().ends_with(".csv");
            let lm = res
                .get("created")
                .or_else(|| res.get("last_modified"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| pkg_modified.clone());
            let cand = ResCandidate {
                id,
                name,
                url,
                format: if fmt.is_empty() { "CSV".into() } else { fmt },
                year_hint: yr,
                last_modified: lm,
                is_csv,
            };
            match by_year.get(&yr) {
                None => {
                    by_year.insert(yr, cand);
                }
                Some(prev) => {
                    // Prefer CSV over XLSX/XLS for same year; otherwise prefer newer last_modified
                    if (cand.is_csv && !prev.is_csv)
                        || (cand.is_csv == prev.is_csv && cand.last_modified > prev.last_modified)
                    {
                        by_year.insert(yr, cand);
                    }
                }
            }
        }

        let selected: Vec<ResCandidate> = match mode {
            CkanSyncMode::All => by_year.into_values().rev().collect(),
            CkanSyncMode::Latest | CkanSyncMode::Priority => {
                by_year.into_values().next_back().into_iter().collect()
            }
            CkanSyncMode::Metadata => Vec::new(),
        };

        for cand in selected {
            let wm_key = format!("ckan:mempawah:res:{}", cand.id);
            let existing_wm = if let Some(st) = store {
                st.get_source_watermark(&wm_key).await.ok().flatten()
            } else {
                None
            };

            // Incremental last_update skip BEFORE downloading bytes!
            if !force
                && let Some(wm) = &existing_wm
                && matches!(wm.check_status.as_str(), "updated" | "unchanged")
                && wm.upstream_last_modified.is_some()
                && wm.upstream_last_modified == cand.last_modified
            {
                resources_skipped_unchanged += 1;
                if let Some(st) = store
                    && !dry_run
                {
                    let _ = st
                        .upsert_source_watermark(&SourceWatermarkInput {
                            source_key: wm_key,
                            source_family: "ckan_bank_oneda".into(),
                            source_name: format!("[{org_title}] {}", cand.name),
                            source_uri: cand.url,
                            collector_entity_id: "kab-6102-opd-produsen-data".into(),
                            tier: GovernanceTier::Opd,
                            check_method: "ckan_last_modified_and_etag".into(),
                            upstream_last_modified: cand.last_modified,
                            upstream_etag: wm.upstream_etag.clone(),
                            content_sha256: wm.content_sha256.clone(),
                            latest_data_period: wm.latest_data_period.clone(),
                            records_count: wm.records_count,
                            check_status: "unchanged".into(),
                            changed: false,
                            ingested: false,
                            last_error: None,
                            metadata: json!({ "dataset_slug": pkg_slug, "org_slug": org_slug, "skipped_download": true }),
                        })
                        .await;
                }
                continue;
            }

            let if_none_match = if force {
                None
            } else {
                existing_wm.as_ref().and_then(|w| w.upstream_etag.as_deref())
            };
            let if_mod_since = if force {
                None
            } else {
                existing_wm
                    .as_ref()
                    .and_then(|w| w.upstream_last_modified.as_deref())
            };

            let fetch = match get_with_conditional_headers(
                &client,
                &cand.url,
                if_none_match,
                if_mod_since,
                None,
            )
            .await
            {
                Ok(f) => f,
                Err(e) => {
                    resources_errored += 1;
                    if let Some(st) = store
                        && !dry_run
                    {
                        let _ = st
                            .upsert_source_watermark(&SourceWatermarkInput {
                                source_key: wm_key,
                                source_family: "ckan_bank_oneda".into(),
                                source_name: format!("[{org_title}] {}", cand.name),
                                source_uri: cand.url,
                                collector_entity_id: "kab-6102-opd-produsen-data".into(),
                                tier: GovernanceTier::Opd,
                                check_method: "ckan_last_modified_and_etag".into(),
                                upstream_last_modified: cand.last_modified,
                                upstream_etag: None,
                                content_sha256: None,
                                latest_data_period: None,
                                records_count: 0,
                                check_status: "error".into(),
                                changed: false,
                                ingested: false,
                                last_error: Some(e.to_string().chars().take(240).collect()),
                                metadata: json!({ "dataset_slug": pkg_slug, "org_slug": org_slug }),
                            })
                            .await;
                    }
                    continue;
                }
            };

            if fetch.not_modified {
                resources_skipped_unchanged += 1;
                continue;
            }

            resources_downloaded += 1;
            let res_sha = sha256_bytes(&fetch.bytes);
            total_bytes += fetch.bytes.len() as i64;
            combined_hasher.update(res_sha.as_bytes());

            // Skip re-parsing if SHA-256 identical to already-ingested watermark
            if !force
                && let Some(wm) = &existing_wm
                && wm.content_sha256.as_deref() == Some(res_sha.as_str())
                && matches!(wm.check_status.as_str(), "updated" | "unchanged")
            {
                resources_skipped_unchanged += 1;
                continue;
            }

            let short_org: String = org_slug
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .take(28)
                .collect();
            let short_pkg: String = pkg_slug
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .take(48)
                .collect();
            let ind_id = format!("ckan.{short_org}.{short_pkg}");
            let default_yr = if cand.year_hint > 0 {
                cand.year_hint.to_string()
            } else {
                current_year.to_string()
            };

            let mut extra_dims = Map::new();
            extra_dims.insert("organization_slug".into(), Value::String(org_slug.clone()));
            extra_dims.insert("dataset_slug".into(), Value::String(pkg_slug.clone()));
            extra_dims.insert("resource_id".into(), Value::String(cand.id.clone()));

            let mut extra_attrs = Map::new();
            extra_attrs.insert("source_system".into(), Value::String("bank_oneda_ckan_rows".into()));
            extra_attrs.insert("organization_title".into(), Value::String(org_title.clone()));
            extra_attrs.insert("resource_name".into(), Value::String(cand.name.clone()));
            extra_attrs.insert("declared_format".into(), Value::String(cand.format.clone()));

            let parsed = parse_tabular_bytes_smart(
                &fetch.bytes,
                &ind_id,
                &pkg_title,
                "6104",
                GovernanceTier::Opd,
                "unit",
                &default_yr,
                &extra_dims,
                &extra_attrs,
            );

            match parsed {
                Err(SinError::PolicyBlocked(reason)) => {
                    resources_skipped_pii += 1;
                    if let Some(st) = store
                        && !dry_run
                    {
                        let _ = st
                            .upsert_source_watermark(&SourceWatermarkInput {
                                source_key: wm_key,
                                source_family: "ckan_bank_oneda".into(),
                                source_name: format!("[{org_title}] {}", cand.name),
                                source_uri: cand.url,
                                collector_entity_id: "kab-6102-opd-produsen-data".into(),
                                tier: GovernanceTier::Opd,
                                check_method: "ckan_last_modified_and_etag".into(),
                                upstream_last_modified: cand.last_modified.or(fetch.last_modified),
                                upstream_etag: fetch.etag,
                                content_sha256: Some(res_sha),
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
                    continue;
                }
                Err(e) => {
                    resources_errored += 1;
                    if let Some(st) = store
                        && !dry_run
                    {
                        let _ = st
                            .upsert_source_watermark(&SourceWatermarkInput {
                                source_key: wm_key,
                                source_family: "ckan_bank_oneda".into(),
                                source_name: format!("[{org_title}] {}", cand.name),
                                source_uri: cand.url,
                                collector_entity_id: "kab-6102-opd-produsen-data".into(),
                                tier: GovernanceTier::Opd,
                                check_method: "ckan_last_modified_and_etag".into(),
                                upstream_last_modified: cand.last_modified.or(fetch.last_modified),
                                upstream_etag: fetch.etag,
                                content_sha256: Some(res_sha),
                                latest_data_period: Some(default_yr),
                                records_count: 0,
                                check_status: "error".into(),
                                changed: false,
                                ingested: false,
                                last_error: Some(e.to_string().chars().take(240).collect()),
                                metadata: json!({ "dataset_slug": pkg_slug, "org_slug": org_slug }),
                            })
                            .await;
                    }
                    continue;
                }
                Ok((obs, rej, parse_meta)) => {
                    total_parsed += obs.len();
                    total_rejected += rej;
                    if let Some(st) = store
                        && !dry_run
                    {
                        let act_id = format!("act-ckan-res-{}", &cand.id[..cand.id.len().min(16)]);
                        let fmt_enum = if parse_meta
                            .get("detected_format")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .starts_with("xls")
                        {
                            SourceFormat::Excel
                        } else {
                            SourceFormat::Csv
                        };
                        let now_date = Utc::now().format("%Y-%m-%d").to_string();
                        let _ = st
                            .upsert_activity(&StatisticalActivityInput {
                                activity_id: act_id.clone(),
                                name: format!("Bank Oneda [{org_title}]: {}", cand.name),
                                collector_entity_id: "kab-6102-opd-produsen-data".into(),
                                tier: GovernanceTier::Opd,
                                romantik_code: None,
                                arc_schedule: Some("sinkronisasi-inkremental-ckan".into()),
                                gsbpm_scope: "4.Collect -> 5.Process".into(),
                            })
                            .await;
                        if let Ok(art) = st
                            .register_raw_artifact(
                                &act_id,
                                "kab-6102-opd-produsen-data",
                                GovernanceTier::Opd,
                                fmt_enum,
                                &cand.url,
                                &res_sha,
                                fetch.bytes.len() as i64,
                                &now_date,
                                DataClassification::Terbuka,
                                &json!({
                                    "dataset_slug": pkg_slug,
                                    "org_slug": org_slug,
                                    "resource_id": cand.id,
                                    "parse_meta": parse_meta,
                                }),
                            )
                            .await
                            && let Ok(run) = st
                                .start_ingestion_run(
                                    &art.artifact_id,
                                    "agent_worker",
                                    "sin-core::sync::ckan_rows",
                                    Some("data-ingestor@2.0.0"),
                                    option_env!("SIN_GIT_COMMIT"),
                                )
                                .await
                        {
                            match st.upsert_observations_bitemporal(&run.run_id, &obs).await {
                                Ok(stats) => {
                                    total_inserted += stats.inserted;
                                    total_revised += stats.revised;
                                    total_unchanged += stats.unchanged;
                                    for oid in stats.obs_ids {
                                        if sample_obs_ids.len() < 5 {
                                            sample_obs_ids.push(oid);
                                        }
                                    }
                                    let _ = st
                                        .record_validation_check(
                                            &run.run_id,
                                            &ValidationCheckInput {
                                                gsbpm_phase: "5.3 Review and Validate".into(),
                                                epss_indicator_code: Some("20201".into()),
                                                rule_name: "ckan_resource_tabular_parse".into(),
                                                passed: !obs.is_empty(),
                                                rows_checked: (obs.len() + rej) as i64,
                                                rows_failed: rej as i64,
                                                detail: json!({
                                                    "dataset_slug": pkg_slug,
                                                    "org_slug": org_slug,
                                                    "resource_id": cand.id,
                                                    "parse_meta": parse_meta,
                                                }),
                                            },
                                        )
                                        .await;
                                    let _ = st
                                        .finish_ingestion_run(
                                            &run.run_id,
                                            "completed",
                                            (stats.inserted + stats.revised) as i64,
                                            rej as i64,
                                        )
                                        .await;
                                    let max_yr = obs
                                        .iter()
                                        .map(|o| o.time_period.as_str())
                                        .max()
                                        .unwrap_or(&default_yr)
                                        .to_string();
                                    let changed = stats.inserted > 0 || stats.revised > 0;
                                    let _ = st
                                        .upsert_source_watermark(&SourceWatermarkInput {
                                            source_key: wm_key,
                                            source_family: "ckan_bank_oneda".into(),
                                            source_name: format!("[{org_title}] {}", cand.name),
                                            source_uri: cand.url,
                                            collector_entity_id: "kab-6102-opd-produsen-data".into(),
                                            tier: GovernanceTier::Opd,
                                            check_method: "ckan_last_modified_and_etag".into(),
                                            upstream_last_modified: cand
                                                .last_modified
                                                .or(fetch.last_modified),
                                            upstream_etag: fetch.etag,
                                            content_sha256: Some(res_sha),
                                            latest_data_period: Some(max_yr),
                                            records_count: obs.len() as i64,
                                            check_status: if changed {
                                                "updated".into()
                                            } else {
                                                "unchanged".into()
                                            },
                                            changed,
                                            ingested: true,
                                            last_error: None,
                                            metadata: json!({
                                                "dataset_slug": pkg_slug,
                                                "org_slug": org_slug,
                                                "inserted": stats.inserted,
                                                "revised": stats.revised,
                                                "unchanged": stats.unchanged,
                                                "parse_meta": parse_meta
                                            }),
                                        })
                                        .await;
                                }
                                Err(e) => {
                                    resources_errored += 1;
                                    let _ = st
                                        .finish_ingestion_run(&run.run_id, "failed", 0, obs.len() as i64)
                                        .await;
                                    let _ = st
                                        .upsert_source_watermark(&SourceWatermarkInput {
                                            source_key: wm_key,
                                            source_family: "ckan_bank_oneda".into(),
                                            source_name: format!("[{org_title}] {}", cand.name),
                                            source_uri: cand.url,
                                            collector_entity_id: "kab-6102-opd-produsen-data".into(),
                                            tier: GovernanceTier::Opd,
                                            check_method: "ckan_last_modified_and_etag".into(),
                                            upstream_last_modified: cand.last_modified,
                                            upstream_etag: fetch.etag,
                                            content_sha256: Some(res_sha),
                                            latest_data_period: Some(default_yr),
                                            records_count: 0,
                                            check_status: if matches!(e, SinError::PolicyBlocked(_)) {
                                                resources_skipped_pii += 1;
                                                "skipped_pii".into()
                                            } else {
                                                "error".into()
                                            },
                                            changed: false,
                                            ingested: false,
                                            last_error: Some(e.to_string().chars().take(240).collect()),
                                            metadata: json!({ "dataset_slug": pkg_slug, "org_slug": org_slug }),
                                        })
                                        .await;
                                }
                            }
                        }
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.1 Integrate Data".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: format!("ckan_bulk_rows_{}", mode.as_str()),
        passed: resources_downloaded > 0 || resources_skipped_unchanged > 0,
        rows_checked: (resources_downloaded + resources_skipped_unchanged + resources_errored + resources_skipped_pii) as i64,
        rows_failed: (resources_errored + resources_skipped_pii) as i64,
        detail: json!({
            "mode": mode.as_str(),
            "datasets_scanned": all_pkgs.len(),
            "resources_downloaded": resources_downloaded,
            "resources_skipped_unchanged": resources_skipped_unchanged,
            "resources_skipped_pii_ea02": resources_skipped_pii,
            "resources_errored": resources_errored,
            "observations_inserted": total_inserted,
            "observations_revised": total_revised,
            "observations_unchanged": total_unchanged,
        }),
    }];

    Ok(IngestReport {
        dry_run,
        source_format: format!("ckan_rows_{}", mode.as_str()),
        source_uri: format!("ckan://satudata.mempawahkab.go.id/bulk/{}", mode.as_str()),
        sha256: hex::encode(combined_hasher.finalize()),
        byte_size: total_bytes,
        collector_entity_id: "kab-6102-walidata".into(),
        tier: "opd,kecamatan".into(),
        artifact_id: meta_report.artifact_id,
        run_id: meta_report.run_id,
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
            "Cek status watermark seluruh resource Bank Oneda: sin sources status --family ckan_bank_oneda --json".into(),
            "Verifikasi sanity check NO DUMMY & EA-02: sin db sanity --strict --json".into(),
        ],
    })
}

/// Parse a single BPS `list/model/var` JSON page into `(total_pages, total_vars, items)`.
/// Explicitly surfaces BPS JSON-in-HTTP-200 `RATE_LIMITED` / `Error` responses rather than returning empty sets.
fn parse_bps_var_catalog_page(
    bytes: &[u8],
) -> SinResult<(u64, usize, Vec<(i64, String, String, Option<String>)>)> {
    let doc: Value = serde_json::from_slice(bytes)?;
    if doc.get("status").and_then(Value::as_str) == Some("Error") {
        let code = doc.get("code").and_then(Value::as_str).unwrap_or("API_ERROR");
        let msg = doc
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("BPS WebAPI error");
        return Err(SinError::Http(format!("BPS WebAPI {code}: {msg}")));
    }
    if doc.get("data-availability").and_then(Value::as_str) != Some("available") {
        return Ok((0, 0, Vec::new()));
    }
    let mut total_pages = 1u64;
    let mut total_vars = 0usize;
    let mut out = Vec::new();
    if let Some(arr) = doc.get("data").and_then(Value::as_array) {
        if let Some(meta) = arr.first() {
            total_pages = meta.get("pages").and_then(Value::as_u64).unwrap_or(1);
            total_vars = meta.get("total").and_then(Value::as_u64).unwrap_or(0) as usize;
        }
        if let Some(items) = arr.get(1).and_then(Value::as_array) {
            for it in items {
                let var_id = it
                    .get("var_id")
                    .and_then(|v| {
                        v.as_i64()
                            .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
                    })
                    .unwrap_or(0);
                if var_id <= 0 {
                    continue;
                }
                let title = clean_html_label(
                    it.get("title").and_then(Value::as_str).unwrap_or("Indikator BPS"),
                );
                let unit = clean_html_label(
                    it.get("unit").and_then(Value::as_str).unwrap_or("unit"),
                );
                let lu = it
                    .get("last_update")
                    .or_else(|| it.get("updt_date"))
                    .and_then(Value::as_str)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                out.push((
                    var_id,
                    title,
                    if unit.is_empty() { "unit".into() } else { unit },
                    lu,
                ));
            }
        }
    }
    if total_vars == 0 {
        total_vars = out.len();
    }
    Ok((total_pages, total_vars, out))
}

/// O(1) metadata-only probe of BPS `list/model/var` page 1 (`total_vars`, `total_pages`, max page-1 `last_update`).
/// Uses 1 HTTP request per domain (93% fewer API calls than paginating all 44+32 pages), avoiding BPS `RATE_LIMITED` quotas.
async fn probe_bps_catalog_meta(
    client: &reqwest::Client,
    domain: &str,
    api_key: &str,
) -> SinResult<(usize, u64, Option<String>)> {
    let key_trimmed = api_key.trim();
    let p1_url = format!("{BPS_VAR_LIST_BASE}/domain/{domain}/page/1/key/{key_trimmed}/");
    let bytes = get_bytes_probe_fast(client, &p1_url, Some(key_trimmed)).await?;
    let (total_pages, total_vars, items) = parse_bps_var_catalog_page(&bytes)?;
    let max_lu = items
        .iter()
        .filter_map(|(_, _, _, lu)| lu.as_deref())
        .max()
        .map(ToOwned::to_owned);
    Ok((total_vars, total_pages, max_lu))
}

/// Fetch live variable metadata list (`var_id`, `title`, `unit`, `last_update`) from BPS WebAPI `list/model/var`
/// using polite bounded concurrency (max 2 concurrent requests + pacing) to stay safely within BPS API quotas.
async fn fetch_bps_var_catalog(
    client: &reqwest::Client,
    domain: &str,
    api_key: &str,
) -> SinResult<Vec<(i64, String, String, Option<String>)>> {
    let key_trimmed = api_key.trim().to_string();
    let p1_url = format!("{BPS_VAR_LIST_BASE}/domain/{domain}/page/1/key/{key_trimmed}/");
    let p1_bytes = get_bytes_with_backoff(client, &p1_url, None, Some(&key_trimmed)).await?;
    let (total_pages, _, mut out) = parse_bps_var_catalog_page(&p1_bytes)?;
    let max_page = total_pages.min(60);

    if max_page > 1 {
        let sem = Arc::new(tokio::sync::Semaphore::new(2));
        let mut set = tokio::task::JoinSet::new();
        for page in 2..=max_page {
            let permit_sem = Arc::clone(&sem);
            let cli = client.clone();
            let dom = domain.to_string();
            let key = key_trimmed.clone();
            set.spawn(async move {
                let _permit = permit_sem
                    .acquire_owned()
                    .await
                    .map_err(|e| SinError::Http(format!("semaphore error: {e}")))?;
                tokio::time::sleep(Duration::from_millis(120)).await;
                let url = format!("{BPS_VAR_LIST_BASE}/domain/{dom}/page/{page}/key/{key}/");
                let bytes = get_bytes_with_backoff(&cli, &url, None, Some(&key)).await?;
                let (_, _, items) = parse_bps_var_catalog_page(&bytes)?;
                Ok::<_, SinError>(items)
            });
        }
        while let Some(joined) = set.join_next().await {
            match joined {
                Ok(Ok(items)) => out.extend(items),
                Ok(Err(e)) => return Err(e),
                Err(e) => return Err(SinError::Http(format!("task join error: {e}"))),
            }
        }
    }

    out.sort_by_key(|(vid, _, _, _)| *vid);
    out.dedup_by_key(|(vid, _, _, _)| *vid);
    Ok(out)
}

/// Build newest-first BPS WebAPI `/th/{start}:{end}` windows strictly adhering to BPS's max 3-year window limit.
pub fn build_bps_3yr_windows(first_year: i32, last_year: i32) -> Vec<String> {
    let mut windows = Vec::new();
    let mut end = last_year;
    while end >= first_year {
        let start = (end - 2).max(first_year);
        windows.push(format!("{}:{}", start - 1900, end - 1900));
        end = start - 1;
    }
    windows
}

/// Group exact BPS `th_id` values (e.g., `[112, 118, 120, 121, 122, 124, 125]`) into newest-first
/// `/th/{start}:{end}` chunks where every chunk spans at most 3 years (`end - start <= 2`).
pub fn chunk_bps_th_ids_max3(th_ids: &[i32]) -> Vec<String> {
    let mut sorted: Vec<i32> = th_ids.iter().copied().filter(|&id| id > 0).collect();
    sorted.sort_unstable();
    sorted.dedup();
    sorted.reverse(); // newest first
    let mut windows = Vec::new();
    let mut i = 0usize;
    while i < sorted.len() {
        let high = sorted[i];
        let mut low = high;
        let mut j = i + 1;
        while j < sorted.len() && high - sorted[j] <= 2 {
            low = sorted[j];
            j += 1;
        }
        windows.push(format!("{low}:{high}"));
        i = j;
    }
    windows
}

/// Query official BPS WebAPI `list/model/th` to discover ALL exact available years (`th_id`, label) for a variable.
async fn fetch_bps_var_years(
    client: &reqwest::Client,
    domain: &str,
    var_id: i64,
    api_key: &str,
) -> SinResult<Vec<(i32, String)>> {
    let mut out = Vec::new();
    let mut page = 1u64;
    let mut total_pages = 1u64;
    while page <= total_pages && page <= 10 {
        let url = format!(
            "{BPS_TH_LIST_BASE}/domain/{domain}/var/{var_id}/page/{page}/key/{}/",
            api_key.trim()
        );
        let bytes = get_bytes_with_backoff(client, &url, None, Some(api_key)).await?;
        let doc: Value = serde_json::from_slice(&bytes)?;
        if doc.get("data-availability").and_then(Value::as_str) != Some("available") {
            break;
        }
        if let Some(arr) = doc.get("data").and_then(Value::as_array) {
            if let Some(meta) = arr.first() {
                total_pages = meta.get("pages").and_then(Value::as_u64).unwrap_or(1);
            }
            if let Some(items) = arr.get(1).and_then(Value::as_array) {
                for it in items {
                    let th_id = it
                        .get("th_id")
                        .and_then(|v| {
                            v.as_i64()
                                .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
                        })
                        .unwrap_or(0) as i32;
                    let th_lbl = it
                        .get("th")
                        .map(|v| {
                            v.as_str()
                                .map(ToOwned::to_owned)
                                .unwrap_or_else(|| v.to_string())
                        })
                        .unwrap_or_default();
                    if th_id > 0 {
                        out.push((th_id, th_lbl));
                    }
                }
            }
        }
        page += 1;
    }
    Ok(out)
}

/// Validate Indonesian BPS 4-digit province/kabkot geography code (excluding sentinel totals like
/// `9999`/`6199` and 4-digit year rows like `2024`).
fn is_valid_bps_geo_code(code: &str, label: &str) -> bool {
    if code.len() != 4 || !code.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    if label.trim() == code {
        return false;
    }
    let Ok(prov) = code[..2].parse::<u32>() else {
        return false;
    };
    let Ok(sub) = code[2..].parse::<u32>() else {
        return false;
    };
    let valid_prov = matches!(
        prov,
        11..=19 | 21 | 31..=36 | 51..=53 | 61..=65 | 71..=76 | 81..=82 | 91..=97
    );
    let valid_sub = sub == 0 || (1..=39).contains(&sub) || (71..=79).contains(&sub);
    valid_prov && valid_sub
}

/// Decouple SDMX `DATA_PROVIDER` (`bps_domain` / publishing satker) from `REF_AREA` (actual territory).
/// Handles multi-kab/kota peer tables, sequential CPI/IHK codes, upstream BPS code typos
/// (e.g. `6100="Sambas"` -> `6101`), AND protects non-geo axes (`is_geo_axis == false`, such as
/// seaports or import partner countries) from false territorial re-tagging.
fn resolve_bps_vervar_area(
    domain: &str,
    vv_code: &str,
    vv_lbl: &str,
    is_geo_axis: bool,
) -> (String, GovernanceTier) {
    let trimmed = vv_code.trim();
    if is_geo_axis
        && let Some((geo_code, tier)) = resolve_exact_unambiguous_geo_label(vv_lbl)
    {
        return (geo_code.to_string(), tier);
    }
    if trimmed == "0000" {
        return ("0000".to_string(), GovernanceTier::Nasional);
    }
    if is_valid_bps_geo_code(trimmed, vv_lbl) {
        let tier = if trimmed.ends_with("00") {
            GovernanceTier::Provinsi
        } else {
            GovernanceTier::Kabkot
        };
        return (trimmed.to_string(), tier);
    }
    if domain == "6104"
        && let Some(kec_code) = resolve_mempawah_kecamatan_code(vv_lbl)
    {
        return (kec_code.to_string(), GovernanceTier::Kecamatan);
    }
    let fallback_tier = if domain.ends_with("00") {
        GovernanceTier::Provinsi
    } else {
        GovernanceTier::Kabkot
    };
    (domain.to_string(), fallback_tier)
}

fn resolve_bps_cell_area(
    domain: &str,
    vv_code: &str,
    vv_lbl: &str,
    vervar_is_geo_axis: bool,
    tv_lbl: &str,
    turvar_is_geo_axis: bool,
) -> (String, GovernanceTier) {
    if turvar_is_geo_axis
        && let Some((geo_code, tier)) = resolve_exact_unambiguous_geo_label(tv_lbl)
    {
        return (geo_code.to_string(), tier);
    }
    resolve_bps_vervar_area(domain, vv_code, vv_lbl, vervar_is_geo_axis)
}

fn json_number_f64(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok()))
}

/// Extract observations from one BPS WebAPI v1 `/list/model/data` payload.
/// Handles BPS legacy key quirks where `doc["turtahun"]` reports `95` ("Tahun") while `datacontent`
/// uses suffix `0` or `85` (e.g. 6104 var 63, 239, 226, 228), or where older years omit `turvar`
/// disaggregation and store `turvar=0` + `turtahun=0` (e.g. 6104 var 50 2010–2015).
/// Never duplicates cells when the declared `(turvar, turtahun)` key already matches.
fn extract_bps_window_observations(
    doc: &Value,
    domain: &str,
    var_id: i64,
    ind_id: &str,
    title: &str,
    unit: &str,
    doc_lu: &Option<String>,
) -> Vec<ObservationInput> {
    let Some(dc) = doc.get("datacontent").and_then(Value::as_object) else {
        return Vec::new();
    };

    let parse_labeled = |field: &str, default_code: &str, default_lbl: &str| -> Vec<(String, String)> {
        doc.get(field)
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|x| {
                        let code = x
                            .get("val")
                            .map(|v| v.as_str().map(ToOwned::to_owned).unwrap_or_else(|| v.to_string()))
                            .unwrap_or_else(|| default_code.into());
                        let lbl = clean_html_label(
                            x.get("label").and_then(Value::as_str).unwrap_or(default_lbl),
                        );
                        (code, lbl)
                    })
                    .collect()
            })
            .filter(|v: &Vec<(String, String)>| !v.is_empty())
            .unwrap_or_else(|| vec![(default_code.into(), default_lbl.into())])
    };

    let vervars = doc
        .get("vervar")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|x| {
                    let code = x
                        .get("val")
                        .map(|v| v.as_str().map(ToOwned::to_owned).unwrap_or_else(|| v.to_string()))
                        .unwrap_or_default();
                    let lbl = clean_html_label(x.get("label").and_then(Value::as_str).unwrap_or(&code));
                    (code, lbl)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let turvars = parse_labeled("turvar", "0", "Total");
    let tahuns = doc
        .get("tahun")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|x| {
                    let code = x
                        .get("val")
                        .map(|v| v.as_str().map(ToOwned::to_owned).unwrap_or_else(|| v.to_string()))
                        .unwrap_or_default();
                    let lbl = clean_html_label(x.get("label").and_then(Value::as_str).unwrap_or(&code));
                    (code, lbl)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let turtahuns = parse_labeled("turtahun", "0", "Tahunan");

    let vervar_label_title = doc
        .get("labelvervar")
        .and_then(Value::as_str)
        .map(clean_html_label)
        .unwrap_or_else(|| "Kategori".into());

    let declared_tt_codes: Vec<&str> = turtahuns.iter().map(|(c, _)| c.as_str()).collect();
    let legacy_tt_fallbacks: Vec<&str> = ["0", "85"]
        .into_iter()
        .filter(|fb| !declared_tt_codes.contains(fb))
        .collect();
    let has_zero_turvar = turvars.iter().any(|(c, _)| c == "0");

    let vervar_is_geo_axis = is_geo_vervar_axis(vervars.iter().map(|(_, lbl)| lbl.as_str()));
    let turvar_is_geo_axis =
        !vervar_is_geo_axis && is_geo_vervar_axis(turvars.iter().map(|(_, lbl)| lbl.as_str()));

    let mut out = Vec::new();
    for (vv_code, vv_lbl) in &vervars {
        let make_obs = |tv_code: &str, tv_lbl: &str, tt_code: &str, period: String, val: f64| {
            let (ref_area, tier) = resolve_bps_cell_area(
                domain,
                vv_code,
                vv_lbl,
                vervar_is_geo_axis,
                tv_lbl,
                turvar_is_geo_axis,
            );
            ObservationInput {
                indicator_id: ind_id.to_string(),
                indicator_name: title.to_string(),
                ref_area_code: ref_area,
                ref_area_tier: tier,
                time_period: period,
                obs_value: Some(val),
                obs_value_text: None,
                unit: unit.to_string(),
                obs_status: Some("final".into()),
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: json!({
                    "bps_domain": domain,
                    "bps_var_id": var_id,
                    "vervar_code": vv_code,
                    "vervar_label": vv_lbl,
                    "turvar_code": tv_code,
                    "turvar_label": tv_lbl,
                    "turtahun_code": tt_code,
                }),
                attributes: json!({
                    "source_system": "webapi_bps_catalog_bulk",
                    "labelvervar": vervar_label_title,
                    "bps_last_update": doc_lu,
                    "verification": "data-publik"
                }),
            }
        };

        for (th_code, th_lbl) in &tahuns {
            let mut matched_any_for_year = false;
            for (tv_code, tv_lbl) in &turvars {
                let mut matched_declared_tt = false;
                for (tt_code, tt_lbl) in &turtahuns {
                    let cell_key = format!("{vv_code}{var_id}{tv_code}{th_code}{tt_code}");
                    let Some(val) = dc.get(&cell_key).and_then(json_number_f64) else {
                        continue;
                    };
                    matched_declared_tt = true;
                    matched_any_for_year = true;
                    let period = if tt_code == "0"
                        || tt_lbl.eq_ignore_ascii_case("tahun")
                        || tt_lbl.eq_ignore_ascii_case("tahunan")
                        || tt_lbl.eq_ignore_ascii_case("tidak ada")
                    {
                        th_lbl.clone()
                    } else {
                        format!("{th_lbl} {tt_lbl}")
                    };
                    out.push(make_obs(tv_code, tv_lbl, tt_code, period, val));
                }
                if !matched_declared_tt {
                    for fb_tt in &legacy_tt_fallbacks {
                        let cell_key = format!("{vv_code}{var_id}{tv_code}{th_code}{fb_tt}");
                        if let Some(val) = dc.get(&cell_key).and_then(json_number_f64) {
                            matched_any_for_year = true;
                            out.push(make_obs(tv_code, tv_lbl, fb_tt, th_lbl.clone(), val));
                            break;
                        }
                    }
                }
            }
            if !matched_any_for_year && !has_zero_turvar {
                for tt_code in declared_tt_codes
                    .iter()
                    .copied()
                    .chain(legacy_tt_fallbacks.iter().copied())
                {
                    let cell_key = format!("{vv_code}{var_id}0{th_code}{tt_code}");
                    if let Some(val) = dc.get(&cell_key).and_then(json_number_f64) {
                        out.push(make_obs("0", "Total", tt_code, th_lbl.clone(), val));
                        break;
                    }
                }
            }
        }
    }
    out
}

/// Incremental bulk sync for official BPS WebAPI v1 (`strategic`, `6104` Mempawah catalog, `6100` Kalbar catalog, or `all`).
/// When `all_years == true`, discovers ALL exact available years per variable via `list/model/th`, chunks them into `<=3`-year
/// `/th/` windows newest-first, and checks `source_watermarks` (`upstream_last_modified` + `bps_available_years`) to skip unchanged variables!
#[allow(clippy::too_many_arguments)]
pub async fn sync_bps_with_options(
    store: Option<&CentralStore>,
    repo_root: &Path,
    api_key: &str,
    scope: BpsSyncScope,
    first_year: i32,
    last_year: i32,
    all_years: bool,
    force: bool,
    max_vars: Option<usize>,
    dry_run: bool,
) -> SinResult<IngestReport> {
    if scope == BpsSyncScope::Strategic {
        let eff_first = if all_years { 2015 } else { first_year };
        return sync_bps_live(store, repo_root, api_key, eff_first, last_year, dry_run).await;
    }
    if api_key.trim().is_empty() {
        return Err(SinError::Validation(
            "BPS_WEBAPI_KEY wajib disetel lewat environment/Infisical untuk sync BPS katalog penuh".into(),
        ));
    }

    let client = build_http_client()?;
    if let Some(st) = store
        && !dry_run
    {
        st.seed_actors_from_registry(repo_root).await?;
    }

    let domains: Vec<&str> = match scope {
        BpsSyncScope::Catalog6104 => vec!["6104"],
        BpsSyncScope::Catalog6100 => vec!["6100"],
        BpsSyncScope::All => vec!["6104", "6100"],
        BpsSyncScope::Strategic => vec![],
    };
    let fallback_windows = build_bps_3yr_windows(first_year, last_year);

    let mut total_bytes = 0i64;
    let mut total_parsed = 0usize;
    let mut total_inserted = 0usize;
    let mut total_revised = 0usize;
    let mut total_unchanged = 0usize;
    let mut vars_fetched = 0usize;
    let mut vars_skipped_unchanged = 0usize;
    let mut vars_unavailable = 0usize;
    let mut vars_errored = 0usize;
    let mut sample_obs_ids: Vec<String> = Vec::new();
    use sha2::Digest;
    let mut combined_hasher = sha2::Sha256::new();

    // First run strategic sync too when scope == All so core RPJMD indicators get their canonical `bps.*` IDs
    if scope == BpsSyncScope::All {
        let strat_first = if all_years { 2015 } else { first_year };
        let strat = sync_bps_live(store, repo_root, api_key, strat_first, last_year, dry_run).await?;
        total_bytes += strat.byte_size;
        total_parsed += strat.observations_parsed;
        total_inserted += strat.observations_inserted;
        total_revised += strat.observations_revised;
        total_unchanged += strat.observations_unchanged;
        combined_hasher.update(strat.sha256.as_bytes());
    }

    for domain in domains {
        let mut catalog = fetch_bps_var_catalog(&client, domain, api_key).await?;
        // Sort newest var_ids first so active 2024-2026 tables ingest ahead of legacy 2016-2019 series.
        catalog.sort_by(|a, b| b.0.cmp(&a.0));
        if let Some(limit) = max_vars {
            catalog.truncate(limit);
        }

        for (var_id, title, unit, cat_last_update) in catalog {
            let wm_key = format!("bps:{domain}:var:{var_id}");
            let (tier_act, collector_id) = if domain == "6104" {
                (GovernanceTier::Kabkot, "kab-6102-bps")
            } else {
                (GovernanceTier::Provinsi, "prov-61-bps")
            };
            let existing_wm = if let Some(st) = store {
                st.get_source_watermark(&wm_key).await.ok().flatten()
            } else {
                None
            };

            // Discover exact available years via BPS official `list/model/th` when all_years == true!
            let (var_windows, available_year_labels): (Vec<String>, Vec<String>) = if all_years {
                match fetch_bps_var_years(&client, domain, var_id, api_key).await {
                    Ok(yrs) if !yrs.is_empty() => {
                        let ids: Vec<i32> = yrs.iter().map(|(id, _)| *id).collect();
                        let mut lbls: Vec<String> = yrs.into_iter().map(|(_, l)| l).collect();
                        lbls.sort();
                        lbls.dedup();
                        (chunk_bps_th_ids_max3(&ids), lbls)
                    }
                    Ok(_) => (Vec::new(), Vec::new()),
                    Err(_) => (fallback_windows.clone(), Vec::new()),
                }
            } else {
                (fallback_windows.clone(), Vec::new())
            };

            // Fast skip when `list/model/th` shows 0 available years
            if all_years && var_windows.is_empty() {
                vars_unavailable += 1;
                if let Some(st) = store
                    && !dry_run
                {
                    let _ = st
                        .upsert_source_watermark(&SourceWatermarkInput {
                            source_key: wm_key,
                            source_family: "bps_webapi".into(),
                            source_name: format!("[BPS {domain}] {title}"),
                            source_uri: format!("webapi://bps.go.id/{domain}/var/{var_id}"),
                            collector_entity_id: collector_id.into(),
                            tier: tier_act,
                            check_method: "bps_th_list_and_last_update".into(),
                            upstream_last_modified: cat_last_update,
                            upstream_etag: None,
                            content_sha256: None,
                            latest_data_period: None,
                            records_count: 0,
                            check_status: "unchanged".into(),
                            changed: false,
                            ingested: false,
                            last_error: None,
                            metadata: json!({
                                "domain": domain,
                                "var_id": var_id,
                                "bps_available_years": [],
                                "no_years_published": true
                            }),
                        })
                        .await;
                }
                tokio::time::sleep(Duration::from_millis(120)).await;
                continue;
            }

            // Fast skip when catalog `last_update` is already known & unchanged (only if >0 rows exist)
            if !force
                && let Some(wm) = &existing_wm
                && matches!(wm.check_status.as_str(), "updated" | "unchanged")
                && wm.records_count > 0
                && cat_last_update.is_some()
                && wm.upstream_last_modified == cat_last_update
            {
                vars_skipped_unchanged += 1;
                continue;
            }

            let ind_id = format!("bps.{domain}.v{var_id}");
            let mut var_obs: Vec<ObservationInput> = Vec::new();
            let mut max_period: Option<String> = None;
            let mut doc_lu: Option<String> = cat_last_update.clone();
            let mut var_raw_bytes = Vec::new();
            let mut var_had_err: Option<String> = None;
            let mut skipped_by_latest_window = false;

            for (win_idx, th) in var_windows.iter().enumerate() {
                let url = format!(
                    "{BPS_API_BASE}/domain/{domain}/var/{var_id}/th/{th}/key/{}/",
                    api_key.trim()
                );
                let bytes = match get_bytes_with_backoff(&client, &url, None, Some(api_key)).await {
                    Ok(b) => b,
                    Err(e) => {
                        var_had_err = Some(e.to_string());
                        break;
                    }
                };
                total_bytes += bytes.len() as i64;
                var_raw_bytes.extend_from_slice(&bytes);

                let Ok(doc) = serde_json::from_slice::<Value>(&bytes) else {
                    var_had_err = Some("respons JSON BPS tidak valid".into());
                    break;
                };
                if doc.get("data-availability").and_then(Value::as_str) != Some("available") {
                    tokio::time::sleep(Duration::from_millis(140)).await;
                    continue;
                }
                if let Some(lu) = doc
                    .get("last_update")
                    .and_then(Value::as_str)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                {
                    if doc_lu.as_deref().map(|cur| lu.as_str() > cur).unwrap_or(true) {
                        doc_lu = Some(lu.clone());
                    }
                    // If newest chunk's `last_update` AND available_years count match stored watermark -> skip older windows!
                    let prev_yrs_len = existing_wm
                        .as_ref()
                        .and_then(|w| w.metadata.get("bps_available_years"))
                        .and_then(Value::as_array)
                        .map(|a| a.len());
                    let years_match = !all_years
                        || prev_yrs_len == Some(available_year_labels.len());
                    if win_idx == 0
                        && !force
                        && years_match
                        && let Some(wm) = &existing_wm
                        && matches!(wm.check_status.as_str(), "updated" | "unchanged")
                        && wm.records_count > 0
                        && wm.upstream_last_modified.as_deref() == Some(lu.as_str())
                    {
                        skipped_by_latest_window = true;
                        break;
                    }
                }
                let extracted = extract_bps_window_observations(
                    &doc, domain, var_id, &ind_id, &title, &unit, &doc_lu,
                );
                for obs in extracted {
                    if max_period
                        .as_deref()
                        .map(|cur| obs.time_period.as_str() > cur)
                        .unwrap_or(true)
                    {
                        max_period = Some(obs.time_period.clone());
                    }
                    var_obs.push(obs);
                }
                tokio::time::sleep(Duration::from_millis(180)).await;
            }

            if skipped_by_latest_window {
                vars_skipped_unchanged += 1;
                if let Some(st) = store
                    && !dry_run
                    && let Some(wm) = &existing_wm
                {
                    let _ = st
                        .upsert_source_watermark(&SourceWatermarkInput {
                            source_key: wm_key,
                            source_family: "bps_webapi".into(),
                            source_name: format!("[BPS {domain}] {title}"),
                            source_uri: format!("webapi://bps.go.id/{domain}/var/{var_id}"),
                            collector_entity_id: collector_id.into(),
                            tier: tier_act,
                            check_method: "bps_th_list_and_last_update".into(),
                            upstream_last_modified: doc_lu,
                            upstream_etag: None,
                            content_sha256: wm.content_sha256.clone(),
                            latest_data_period: wm.latest_data_period.clone(),
                            records_count: wm.records_count,
                            check_status: "unchanged".into(),
                            changed: false,
                            ingested: false,
                            last_error: None,
                            metadata: json!({
                                "domain": domain,
                                "var_id": var_id,
                                "all_years": all_years,
                                "bps_available_years": available_year_labels,
                                "skipped_older_windows": true
                            }),
                        })
                        .await;
                }
                continue;
            }

            if let Some(err_msg) = var_had_err {
                vars_errored += 1;
                if let Some(st) = store
                    && !dry_run
                {
                    let _ = st
                        .upsert_source_watermark(&SourceWatermarkInput {
                            source_key: wm_key,
                            source_family: "bps_webapi".into(),
                            source_name: format!("[BPS {domain}] {title}"),
                            source_uri: format!("webapi://bps.go.id/{domain}/var/{var_id}"),
                            collector_entity_id: collector_id.into(),
                            tier: tier_act,
                            check_method: "bps_th_list_and_last_update".into(),
                            upstream_last_modified: doc_lu,
                            upstream_etag: None,
                            content_sha256: None,
                            latest_data_period: None,
                            records_count: 0,
                            check_status: "error".into(),
                            changed: false,
                            ingested: false,
                            last_error: Some(err_msg.chars().take(240).collect()),
                            metadata: json!({
                                "domain": domain,
                                "var_id": var_id,
                                "bps_available_years": available_year_labels
                            }),
                        })
                        .await;
                }
                continue;
            }

            let var_sha = sha256_bytes(&var_raw_bytes);
            combined_hasher.update(var_sha.as_bytes());
            if var_obs.is_empty() {
                vars_unavailable += 1;
                if let Some(st) = store
                    && !dry_run
                {
                    let _ = st
                        .upsert_source_watermark(&SourceWatermarkInput {
                            source_key: wm_key,
                            source_family: "bps_webapi".into(),
                            source_name: format!("[BPS {domain}] {title}"),
                            source_uri: format!("webapi://bps.go.id/{domain}/var/{var_id}"),
                            collector_entity_id: collector_id.into(),
                            tier: tier_act,
                            check_method: "bps_th_list_and_last_update".into(),
                            upstream_last_modified: doc_lu,
                            upstream_etag: None,
                            content_sha256: Some(var_sha),
                            latest_data_period: None,
                            records_count: 0,
                            check_status: "unchanged".into(),
                            changed: false,
                            ingested: false,
                            last_error: None,
                            metadata: json!({
                                "domain": domain,
                                "var_id": var_id,
                                "all_years": all_years,
                                "bps_available_years": available_year_labels,
                                "window": format!("{first_year}..={last_year}"),
                                "no_data_in_window": true
                            }),
                        })
                        .await;
                }
                continue;
            }

            vars_fetched += 1;
            total_parsed += var_obs.len();
            if let Some(st) = store
                && !dry_run
            {
                let act_id = format!("act-bps-{domain}-v{var_id}");
                let now_date = Utc::now().format("%Y-%m-%d").to_string();
                let _ = st
                    .upsert_activity(&StatisticalActivityInput {
                        activity_id: act_id.clone(),
                        name: format!("WebAPI BPS {domain} var {var_id}: {title}"),
                        collector_entity_id: collector_id.into(),
                        tier: tier_act,
                        romantik_code: None,
                        arc_schedule: Some("sinkronisasi-inkremental-bps".into()),
                        gsbpm_scope: "4.Collect -> 5.Process".into(),
                    })
                    .await;
                if let Ok(art) = st
                    .register_raw_artifact(
                        &act_id,
                        collector_id,
                        tier_act,
                        SourceFormat::ApiJson,
                        &format!("webapi://bps.go.id/{domain}/var/{var_id}"),
                        &var_sha,
                        var_raw_bytes.len() as i64,
                        &now_date,
                        DataClassification::Terbuka,
                        &json!({ "domain": domain, "var_id": var_id, "last_update": doc_lu, "window": format!("{first_year}..={last_year}") }),
                    )
                    .await
                    && let Ok(run) = st
                        .start_ingestion_run(
                            &art.artifact_id,
                            "agent_worker",
                            "sin-core::sync::bps_catalog_bulk",
                            Some("data-ingestor@2.0.0"),
                            option_env!("SIN_GIT_COMMIT"),
                        )
                        .await
                    && let Ok(stats) = st.upsert_observations_bitemporal(&run.run_id, &var_obs).await
                {
                    total_inserted += stats.inserted;
                    total_revised += stats.revised;
                    total_unchanged += stats.unchanged;
                    for oid in stats.obs_ids {
                        if sample_obs_ids.len() < 5 {
                            sample_obs_ids.push(oid);
                        }
                    }
                    let _ = st
                        .finish_ingestion_run(
                            &run.run_id,
                            "completed",
                            (stats.inserted + stats.revised) as i64,
                            0,
                        )
                        .await;
                    let changed = stats.inserted > 0 || stats.revised > 0;
                    let _ = st
                        .upsert_source_watermark(&SourceWatermarkInput {
                            source_key: wm_key,
                            source_family: "bps_webapi".into(),
                            source_name: format!("[BPS {domain}] {title}"),
                            source_uri: format!("webapi://bps.go.id/{domain}/var/{var_id}"),
                            collector_entity_id: collector_id.into(),
                            tier: tier_act,
                            check_method: "bps_th_list_and_last_update".into(),
                            upstream_last_modified: doc_lu,
                            upstream_etag: None,
                            content_sha256: Some(var_sha),
                            latest_data_period: max_period,
                            records_count: var_obs.len() as i64,
                            check_status: if changed {
                                "updated".into()
                            } else {
                                "unchanged".into()
                            },
                            changed,
                            ingested: true,
                            last_error: None,
                            metadata: json!({
                                "domain": domain,
                                "var_id": var_id,
                                "all_years": all_years,
                                "bps_available_years": available_year_labels,
                                "inserted": stats.inserted,
                                "revised": stats.revised,
                                "unchanged": stats.unchanged
                            }),
                        })
                        .await;
                }
            }

            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "6.2 Validate Outputs".into(),
        epss_indicator_code: Some("20301".into()),
        rule_name: format!("bps_catalog_bulk_sync_{}", scope.as_str()),
        passed: vars_fetched > 0 || vars_skipped_unchanged > 0,
        rows_checked: (vars_fetched + vars_skipped_unchanged + vars_unavailable + vars_errored) as i64,
        rows_failed: vars_errored as i64,
        detail: json!({
            "scope": scope.as_str(),
            "vars_fetched": vars_fetched,
            "vars_skipped_unchanged": vars_skipped_unchanged,
            "vars_unavailable": vars_unavailable,
            "vars_errored": vars_errored,
            "observations_inserted": total_inserted,
            "observations_revised": total_revised,
            "observations_unchanged": total_unchanged,
        }),
    }];

    Ok(IngestReport {
        dry_run,
        source_format: format!("bps_catalog_{}", scope.as_str()),
        source_uri: format!("webapi://bps.go.id/catalog/{}", scope.as_str()),
        sha256: hex::encode(combined_hasher.finalize()),
        byte_size: total_bytes,
        collector_entity_id: "kab-6102-bps".into(),
        tier: "kabkot,kecamatan,provinsi".into(),
        artifact_id: None,
        run_id: None,
        observations_parsed: total_parsed,
        observations_inserted: total_inserted,
        observations_revised: total_revised,
        observations_unchanged: total_unchanged,
        observations_rejected: 0,
        documents_stored: 0,
        chunks_stored: 0,
        sample_obs_ids,
        validation_checks: checks,
        next_actions: vec![
            "Cek status watermark BPS: sin sources status --family bps_webapi --json".into(),
            "Cek pembaruan ringan tanpa unduh ulang: sin sources check --family bps --json".into(),
        ],
    })
}

/// Probe live `last_update` concurrently across a domain's strategic anchor variables.
async fn probe_bps_domain_anchors(
    client: &reqwest::Client,
    domain: &str,
    anchors: &[i64],
    api_key: &str,
) -> Option<String> {
    let cur_yr = Utc::now().year();
    let latest_th = format!("{}:{}", cur_yr - 1902, cur_yr - 1900);
    let key_trimmed = api_key.trim().to_string();
    let mut set = tokio::task::JoinSet::new();
    for &anchor_var in anchors {
        let cli = client.clone();
        let dom = domain.to_string();
        let th = latest_th.clone();
        let key = key_trimmed.clone();
        set.spawn(async move {
            let probe_url = format!("{BPS_API_BASE}/domain/{dom}/var/{anchor_var}/th/{th}/key/{key}/");
            let b = get_bytes_probe_fast(&cli, &probe_url, Some(&key)).await.ok()?;
            let doc = serde_json::from_slice::<Value>(&b).ok()?;
            doc.get("last_update")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        });
    }
    let mut max_lu: Option<String> = None;
    while let Some(res) = set.join_next().await {
        if let Ok(Some(lu)) = res
            && max_lu.as_deref().map(|cur| lu.as_str() > cur).unwrap_or(true)
        {
            max_lu = Some(lu);
        }
    }
    max_lu
}

/// Lightweight, concurrent per-source `last_update` probe across ALL 7 source families (upstream APIs + local canonical catalogs).
/// Runs all families in parallel (`tokio::join!`) using fail-fast bounded concurrency so `POST /api/v1/sources/check?family=all`
/// completes in a few seconds well under reverse-proxy timeouts, comparing upstream timestamps (`created`/`metadata_modified`,
/// BPS `last_update`, DJPK HTTP `HEAD` headers across 2020..current_year, DSSD `max(lastupdate)`, and SHA-256 manifests)
/// against PostgreSQL `source_watermarks` WITHOUT performing heavy tabular downloads.
pub async fn check_sources_last_update(
    store: Option<&CentralStore>,
    repo_root: &Path,
    family: &str,
    bps_api_key: Option<&str>,
) -> SinResult<SourcesCheckReport> {
    let client = build_probe_http_client()?;
    let fam = family.trim().to_ascii_lowercase();
    let check_all = fam.is_empty() || fam == "all";
    let checked_at = Utc::now().to_rfc3339();

    let run_snapshot = check_all || fam == "snapshot" || fam == "repo_snapshot";
    let run_docs = check_all || fam == "docs" || fam == "repo_docs";
    let run_dssd = check_all || fam == "dssd" || fam == "dssd_sipd";
    let run_ckan = check_all || fam == "ckan" || fam == "ckan_bank_oneda";
    let run_djpk = check_all || fam == "djpk" || fam == "djpk_apbd";
    let run_bps = check_all || fam == "bps" || fam == "bps_webapi" || fam == "bps_webapi_6100";

    // 1. Snapshot (SHA-256 file check)
    let f_snapshot = async {
        if !run_snapshot {
            return None;
        }
        let snap_rel = "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/snapshot-makro-sektoral.json";
        let full = repo_root.join(snap_rel);
        let sha = std::fs::read(&full).ok().map(|b| sha256_bytes(&b));
        let stored = if let Some(st) = store {
            st.get_source_watermark("snapshot:mempawah-makro-sektoral")
                .await
                .ok()
                .flatten()
        } else {
            None
        };
        let needs = stored
            .as_ref()
            .and_then(|w| w.content_sha256.as_deref())
            != sha.as_deref();
        Some(SourceCheckItem {
            source_family: "repo_snapshot".into(),
            source_key: "snapshot:mempawah-makro-sektoral".into(),
            check_method: "file_sha256".into(),
            status: if needs { "update_available".into() } else { "up_to_date".into() },
            upstream_last_modified: sha,
            stored_last_modified: stored.as_ref().and_then(|w| w.content_sha256.clone()),
            needs_ingest: needs,
            items_checked: 1,
            items_needing_update: usize::from(needs),
            detail: json!({ "source_uri": snap_rel }),
        })
    };

    // 2. Core Documents Manifest (22 regulatory PDFs/OCR/EPSS/transcripts · manifest SHA-256)
    let f_docs = async {
        if !run_docs {
            return None;
        }
        let (batch_sha, files_found, files_missing) = compute_core_docs_manifest_sha256(repo_root);
        let stored = if let Some(st) = store {
            st.get_source_watermark("docs:core-manifest")
                .await
                .ok()
                .flatten()
        } else {
            None
        };
        let needs = stored
            .as_ref()
            .and_then(|w| w.content_sha256.as_deref())
            != Some(batch_sha.as_str());
        Some(SourceCheckItem {
            source_family: "repo_docs".into(),
            source_key: "docs:core-manifest".into(),
            check_method: "manifest_sha256".into(),
            status: if needs { "update_available".into() } else { "up_to_date".into() },
            upstream_last_modified: Some(batch_sha),
            stored_last_modified: stored.as_ref().and_then(|w| w.content_sha256.clone()),
            needs_ingest: needs,
            items_checked: files_found + files_missing,
            items_needing_update: usize::from(needs),
            detail: json!({
                "source_uri": "manifest://core-documents",
                "files_found": files_found,
                "files_missing": files_missing
            }),
        })
    };

    // 3. DSSD SIPD e-Walidata 6102 catalog (`max(lastupdate)` + SHA-256)
    let f_dssd = async {
        if !run_dssd {
            return None;
        }
        let full = repo_root.join(DEFAULT_DSSD_CATALOG_REL);
        let stored = if let Some(st) = store {
            st.get_source_watermark("dssd:6102:catalog").await.ok().flatten()
        } else {
            None
        };
        let bytes = std::fs::read(&full).ok()?;
        let sha = sha256_bytes(&bytes);
        let max_lu: Option<String> = serde_json::from_slice::<Value>(&bytes)
            .ok()
            .and_then(|v| {
                v.get("indicators").and_then(Value::as_array).and_then(|arr| {
                    arr.iter()
                        .filter_map(|i| i.get("lastupdate").and_then(Value::as_str))
                        .max()
                        .map(ToOwned::to_owned)
                })
            });
        let needs = stored.as_ref().and_then(|w| w.content_sha256.as_deref()) != Some(sha.as_str());
        Some(SourceCheckItem {
            source_family: "dssd_sipd".into(),
            source_key: "dssd:6102:catalog".into(),
            check_method: "dssd_max_lastupdate_sha256".into(),
            status: if needs { "update_available".into() } else { "up_to_date".into() },
            upstream_last_modified: max_lu,
            stored_last_modified: stored
                .as_ref()
                .and_then(|w| w.upstream_last_modified.clone()),
            needs_ingest: needs,
            items_checked: 1,
            items_needing_update: usize::from(needs),
            detail: json!({ "source_uri": DEFAULT_DSSD_CATALOG_REL, "sha256": sha }),
        })
    };

    // 4. Bank Oneda CKAN (`package_search` concurrent pages + resource `created` watermark probe)
    let ckan_client = client.clone();
    let f_ckan = async move {
        if !run_ckan {
            return None;
        }
        let rows = 100usize;
        let p0_url = format!("{CKAN_BASE}/package_search?rows={rows}&start=0");
        let mut pkgs: Vec<Value> = Vec::new();
        let mut ckan_err: Option<String> = None;

        match get_bytes_probe_fast(&ckan_client, &p0_url, None).await {
            Ok(bytes) => {
                let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                let count = body
                    .pointer("/result/count")
                    .and_then(Value::as_u64)
                    .unwrap_or(0) as usize;
                let batch = body
                    .pointer("/result/results")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                pkgs.extend(batch);

                if count > rows {
                    let sem = Arc::new(tokio::sync::Semaphore::new(2));
                    let mut set = tokio::task::JoinSet::new();
                    let mut start = rows;
                    while start < count.min(2000) {
                        let permit_sem = Arc::clone(&sem);
                        let cli = ckan_client.clone();
                        let url = format!("{CKAN_BASE}/package_search?rows={rows}&start={start}");
                        set.spawn(async move {
                            let _p = permit_sem.acquire_owned().await.ok();
                            let b = get_bytes_probe_fast(&cli, &url, None).await?;
                            let doc: Value = serde_json::from_slice(&b).unwrap_or(Value::Null);
                            Ok::<_, SinError>(
                                doc.pointer("/result/results")
                                    .and_then(Value::as_array)
                                    .cloned()
                                    .unwrap_or_default(),
                            )
                        });
                        start += rows;
                    }
                    while let Some(res) = set.join_next().await {
                        match res {
                            Ok(Ok(b)) => pkgs.extend(b),
                            Ok(Err(e)) => {
                                ckan_err = Some(e.to_string());
                                break;
                            }
                            Err(e) => {
                                ckan_err = Some(format!("task join error: {e}"));
                                break;
                            }
                        }
                    }
                }
            }
            Err(e) => {
                ckan_err = Some(e.to_string());
            }
        }

        let stored_wms: HashMap<String, Option<String>> = if let Some(st) = store {
            st.list_source_watermarks(Some("ckan_bank_oneda"), None, 2000)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|w| (w.source_key, w.upstream_last_modified))
                .collect()
        } else {
            HashMap::new()
        };
        let stored_cat = stored_wms
            .get("ckan:mempawah:catalog")
            .cloned()
            .flatten();

        if let Some(err) = ckan_err {
            return Some(SourceCheckItem {
                source_family: "ckan_bank_oneda".into(),
                source_key: "ckan:mempawah:catalog".into(),
                check_method: "ckan_created_etag_sha256".into(),
                status: "error".into(),
                upstream_last_modified: None,
                stored_last_modified: stored_cat,
                needs_ingest: false,
                items_checked: 0,
                items_needing_update: 0,
                detail: json!({
                    "error": err,
                    "stored_watermarks_count": stored_wms.len()
                }),
            });
        }

        let max_mod = pkgs
            .iter()
            .filter_map(|p| p.get("metadata_modified").and_then(Value::as_str))
            .max()
            .map(ToOwned::to_owned);
        let mut needing_update = 0usize;
        for pkg in &pkgs {
            let pkg_mod = pkg
                .get("metadata_modified")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            let latest_res = pkg
                .get("resources")
                .and_then(Value::as_array)
                .and_then(|arr| {
                    arr.iter()
                        .filter(|r| {
                            let url = r.get("url").and_then(Value::as_str).unwrap_or("").trim();
                            let fmt = r.get("format").and_then(Value::as_str).unwrap_or("").trim();
                            (url.starts_with("http://") || url.starts_with("https://"))
                                && matches!(fmt.to_ascii_uppercase().as_str(), "CSV" | "XLSX" | "XLS" | "")
                        })
                        .max_by_key(|r| {
                            let n = r.get("name").and_then(Value::as_str).unwrap_or("");
                            let u = r.get("url").and_then(Value::as_str).unwrap_or("");
                            let f = r.get("format").and_then(Value::as_str).unwrap_or("");
                            let is_csv = f.eq_ignore_ascii_case("CSV") || u.to_ascii_lowercase().ends_with(".csv");
                            let created = r
                                .get("created")
                                .or_else(|| r.get("last_modified"))
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string();
                            (extract_year_hint(&format!("{n} {u}")), is_csv, created)
                        })
                });
            if let Some(res) = latest_res
                && let Some(rid) = res.get("id").and_then(Value::as_str)
            {
                let res_created = res
                    .get("created")
                    .or_else(|| res.get("last_modified"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
                    .or(pkg_mod);
                let wm_key = format!("ckan:mempawah:res:{rid}");
                match stored_wms.get(&wm_key) {
                    None => needing_update += 1,
                    Some(stored_lm)
                        if stored_lm.is_some()
                            && res_created.is_some()
                            && stored_lm != &res_created =>
                    {
                        if res_created.as_deref() > stored_lm.as_deref() {
                            needing_update += 1;
                        }
                    }
                    _ => {}
                }
            }
        }
        Some(SourceCheckItem {
            source_family: "ckan_bank_oneda".into(),
            source_key: "ckan:mempawah:catalog".into(),
            check_method: "ckan_created_etag_sha256".into(),
            status: if needing_update > 0 {
                "update_available".into()
            } else {
                "up_to_date".into()
            },
            upstream_last_modified: max_mod,
            stored_last_modified: stored_cat,
            needs_ingest: needing_update > 0,
            items_checked: pkgs.len(),
            items_needing_update: needing_update,
            detail: json!({
                "datasets_total": pkgs.len(),
                "datasets_with_newer_or_missing_resource": needing_update
            }),
        })
    };

    // 5. DJPK Kemenkeu SIKD (watermark coverage 2020..=current_year + 1 polite HTTP HEAD to active fiscal year so DJPK WAF is never triggered)
    let djpk_fallback_client = client.clone();
    let f_djpk = async move {
        if !run_djpk {
            return None;
        }
        let djpk_client = build_http_client().unwrap_or(djpk_fallback_client);
        let end_yr = Utc::now().year().max(2020);
        let years: Vec<i32> = (2020..=end_yr).collect();
        let stored_map: HashMap<String, (Option<String>, Option<String>)> = if let Some(st) = store {
            st.list_source_watermarks(Some("djpk_apbd"), None, 50)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|w| (w.source_key, (w.upstream_last_modified, w.upstream_etag)))
                .collect()
        } else {
            HashMap::new()
        };

        let mut missing_years: Vec<i32> = Vec::new();
        for &yr in &years {
            let wm_key = format!("djpk:14-05:{yr}");
            if !stored_map.contains_key(&wm_key) {
                missing_years.push(yr);
            }
        }

        // Single polite HEAD probe against active fiscal year (avoids triggering Kemenkeu WAF with 7 parallel connections)
        let active_url = format!("{DJPK_BASE}/csv_apbd?type=apbd&periode=12&tahun={end_yr}&provinsi=14&pemda=05");
        let active_wm = stored_map.get(&format!("djpk:14-05:{end_yr}"));
        let stored_max = stored_map
            .values()
            .filter_map(|(lm, _)| lm.as_deref())
            .max()
            .map(ToOwned::to_owned);

        match djpk_client.head(&active_url).send().await {
            Ok(resp) => {
                let code = resp.status().as_u16();
                let lm = resp
                    .headers()
                    .get("last-modified")
                    .and_then(|v| v.to_str().ok())
                    .map(ToOwned::to_owned);
                let etag = resp
                    .headers()
                    .get("etag")
                    .and_then(|v| v.to_str().ok())
                    .map(ToOwned::to_owned);
                let active_changed = active_wm.is_none()
                    || (lm.is_some() && active_wm.and_then(|(s_lm, _)| s_lm.as_deref()) != lm.as_deref())
                    || (etag.is_some() && active_wm.and_then(|(_, s_et)| s_et.as_deref()) != etag.as_deref());
                let mut needing_update = missing_years.len();
                if active_changed && !missing_years.contains(&end_yr) {
                    needing_update += 1;
                }
                Some(SourceCheckItem {
                    source_family: "djpk_apbd".into(),
                    source_key: format!("djpk:14-05:2020-{end_yr}"),
                    check_method: "http_head_active_year_plus_watermark_coverage".into(),
                    status: if needing_update > 0 {
                        "update_available".into()
                    } else {
                        "up_to_date".into()
                    },
                    upstream_last_modified: lm.or(etag),
                    stored_last_modified: stored_max,
                    needs_ingest: needing_update > 0,
                    items_checked: years.len(),
                    items_needing_update: needing_update,
                    detail: json!({
                        "years_range": format!("2020..={end_yr}"),
                        "active_year_probed": end_yr,
                        "active_http_status": code,
                        "missing_historical_years": missing_years
                    }),
                })
            }
            Err(e) => Some(SourceCheckItem {
                source_family: "djpk_apbd".into(),
                source_key: format!("djpk:14-05:2020-{end_yr}"),
                check_method: "http_head_active_year_plus_watermark_coverage".into(),
                status: "error".into(),
                upstream_last_modified: None,
                stored_last_modified: stored_max,
                needs_ingest: !missing_years.is_empty(),
                items_checked: years.len(),
                items_needing_update: missing_years.len(),
                detail: json!({
                    "years_range": format!("2020..={end_yr}"),
                    "active_year_probed": end_yr,
                    "missing_historical_years": missing_years,
                    "error": e.to_string()
                }),
            }),
        }
    };

    // 6 & 7. BPS WebAPI 6104 & 6100 · O(1) polite probe (1 page-1 catalog total + 2 strategic anchors per domain = 6 calls total, zero rate-limit!)
    let bps_client = client.clone();
    let f_bps = async move {
        let mut out: Vec<SourceCheckItem> = Vec::new();
        if !run_bps {
            return out;
        }
        let Some(key) = bps_api_key.filter(|k| !k.trim().is_empty()) else {
            out.push(SourceCheckItem {
                source_family: "bps_webapi".into(),
                source_key: "bps:6104:catalog".into(),
                check_method: "bps_o1_catalog_total_and_anchor_last_update".into(),
                status: "skipped_no_api_key".into(),
                upstream_last_modified: None,
                stored_last_modified: None,
                needs_ingest: false,
                items_checked: 0,
                items_needing_update: 0,
                detail: json!({ "note": "Setel BPS_WEBAPI_KEY via environment/Infisical untuk cek last_update live BPS" }),
            });
            return out;
        };

        let stored_list = if let Some(st) = store {
            st.list_source_watermarks(Some("bps_webapi"), None, 2000)
                .await
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        let domains_to_check: Vec<(&'static str, &'static str, &'static [i64])> = if fam == "bps_webapi_6100" {
            vec![("6100", "bps_webapi_6100", &[407, 40])]
        } else {
            vec![
                ("6104", "bps_webapi", &[30, 34]),
                ("6100", "bps_webapi_6100", &[407, 40]),
            ]
        };

        for (idx, (dom, fam_label, anchors)) in domains_to_check.into_iter().enumerate() {
            if idx > 0 {
                tokio::time::sleep(Duration::from_millis(180)).await;
            }
            let prefix = format!("bps:{dom}:var:");
            let stored_dom: Vec<_> = stored_list
                .iter()
                .filter(|w| w.source_key.starts_with(&prefix))
                .collect();
            let stored_healthy = stored_dom.iter().filter(|w| w.check_status != "error").count();
            let stored_errors = stored_dom.iter().filter(|w| w.check_status == "error").count();
            let stored_max = stored_list
                .iter()
                .filter(|w| {
                    w.source_key.starts_with(&prefix)
                        || (dom == "6104" && w.source_key.starts_with("bps:strategic"))
                })
                .filter_map(|w| w.upstream_last_modified.as_deref())
                .max()
                .map(ToOwned::to_owned);

            let meta_res = probe_bps_catalog_meta(&bps_client, dom, key).await;
            tokio::time::sleep(Duration::from_millis(120)).await;
            let live_anchor_max = probe_bps_domain_anchors(&bps_client, dom, anchors, key).await;

            match meta_res {
                Ok((total_vars, total_pages, page1_lu)) => {
                    let upstream_lu = match (live_anchor_max.as_deref(), page1_lu.as_deref()) {
                        (Some(a), Some(c)) => Some(if a >= c { a.to_string() } else { c.to_string() }),
                        (Some(a), None) => Some(a.to_string()),
                        (None, Some(c)) => Some(c.to_string()),
                        (None, None) => None,
                    };
                    let missing_vars = total_vars.saturating_sub(stored_healthy);
                    let mut needing_update = missing_vars + stored_errors;
                    let anchor_newer = upstream_lu
                        .as_deref()
                        .zip(stored_max.as_deref())
                        .map(|(up, st)| up > st)
                        .unwrap_or(upstream_lu.is_some() && stored_max.is_none());
                    if anchor_newer && needing_update == 0 {
                        needing_update = 1;
                    }
                    out.push(SourceCheckItem {
                        source_family: fam_label.into(),
                        source_key: format!("bps:{dom}:catalog"),
                        check_method: "bps_o1_catalog_total_and_anchor_last_update".into(),
                        status: if needing_update > 0 {
                            "update_available".into()
                        } else {
                            "up_to_date".into()
                        },
                        upstream_last_modified: upstream_lu,
                        stored_last_modified: stored_max,
                        needs_ingest: needing_update > 0,
                        items_checked: total_vars,
                        items_needing_update: needing_update,
                        detail: json!({
                            "domain": dom,
                            "catalog_pages": total_pages,
                            "variables_in_catalog": total_vars,
                            "stored_healthy_watermarks": stored_healthy,
                            "stored_error_watermarks": stored_errors,
                            "anchors_probed": anchors,
                            "anchor_strategic_newer": anchor_newer
                        }),
                    });
                }
                Err(e) => {
                    out.push(SourceCheckItem {
                        source_family: fam_label.into(),
                        source_key: format!("bps:{dom}:catalog"),
                        check_method: "bps_o1_catalog_total_and_anchor_last_update".into(),
                        status: "error".into(),
                        upstream_last_modified: live_anchor_max,
                        stored_last_modified: stored_max,
                        needs_ingest: false,
                        items_checked: stored_healthy,
                        items_needing_update: 0,
                        detail: json!({
                            "domain": dom,
                            "stored_healthy_watermarks": stored_healthy,
                            "error": e.to_string()
                        }),
                    });
                }
            }
        }
        out
    };

    let (r_snap, r_docs, r_dssd, r_ckan, r_djpk, r_bps) =
        tokio::join!(f_snapshot, f_docs, f_dssd, f_ckan, f_djpk, f_bps);

    let mut checks: Vec<SourceCheckItem> = Vec::new();
    if let Some(c) = r_snap {
        checks.push(c);
    }
    if let Some(c) = r_docs {
        checks.push(c);
    }
    if let Some(c) = r_dssd {
        checks.push(c);
    }
    if let Some(c) = r_ckan {
        checks.push(c);
    }
    if let Some(c) = r_djpk {
        checks.push(c);
    }
    checks.extend(r_bps);

    let families_needing_update = checks.iter().filter(|c| c.needs_ingest).count();
    let error_families: Vec<&str> = checks
        .iter()
        .filter(|c| c.status == "error")
        .map(|c| c.source_family.as_str())
        .collect();
    let mut next_actions = Vec::new();
    for c in checks.iter().filter(|c| c.needs_ingest) {
        match c.source_family.as_str() {
            "dssd_sipd" => next_actions.push("Jalankan: sin ingest dssd".into()),
            "ckan_bank_oneda" => next_actions.push("Jalankan sinkronisasi inkremental CKAN: sin sync ckan --mode all".into()),
            "bps_webapi" => next_actions.push("Jalankan sinkronisasi inkremental BPS 6104: sin sync bps --scope 6104 --all-years".into()),
            "bps_webapi_6100" => next_actions.push("Jalankan sinkronisasi inkremental BPS Prov. Kalbar 6100: sin sync bps --scope 6100 --all-years".into()),
            "djpk_apbd" => next_actions.push("Jalankan: sin sync djpk --all-years".into()),
            "repo_snapshot" => next_actions.push("Jalankan: sin ingest snapshot".into()),
            "repo_docs" => next_actions.push("Jalankan: sin ingest docs".into()),
            _ => {}
        }
    }
    for ef in &error_families {
        next_actions.push(format!(
            "Sumber `{ef}` tidak terjangkau sementara dari server (upstream error/rate-limit); data yang sudah ter-ingesti di PostgreSQL tetap aman · ulangi `sin sources check --family {ef}` nanti."
        ));
    }
    if next_actions.is_empty() {
        next_actions.push("Seluruh sumber yang diperiksa sudah mutakhir (up-to-date).".into());
    }

    Ok(SourcesCheckReport {
        schema_version: "1.0.0".into(),
        checked_at,
        total_families_checked: checks.len(),
        families_needing_update,
        checks,
        next_actions,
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
    fn builds_bps_3yr_windows_strictly_within_api_limit() {
        assert_eq!(
            build_bps_3yr_windows(2020, 2026),
            vec!["124:126", "121:123", "120:120"]
        );
        assert_eq!(build_bps_3yr_windows(2024, 2026), vec!["124:126"]);
        assert_eq!(
            chunk_bps_th_ids_max3(&[112, 118, 120, 121, 122, 124, 125]),
            vec!["124:125", "120:122", "118:118", "112:112"]
        );
    }

    #[test]
    fn extracts_bps_legacy_turtahun_and_turvar_without_duplicating_modern_cells() {
        // Legacy var 63 / 239: turtahun metadata declares 95, datacontent uses 85 or 0
        let doc_legacy_tt = json!({
            "vervar": [{"val": 6104, "label": "<b><u>Mempawah</u></b>"}],
            "turvar": [{"val": "0", "label": "Tidak ada"}],
            "tahun": [{"val": 115, "label": "2015"}],
            "turtahun": [{"val": 95, "label": "Tahun"}],
            "datacontent": {"610463011585": 8.19}
        });
        let obs1 = extract_bps_window_observations(
            &doc_legacy_tt, "6104", 63, "bps.6104.v63", "Angka Buta Huruf", "Persen", &None,
        );
        assert_eq!(obs1.len(), 1);
        assert_eq!(obs1[0].time_period, "2015");
        assert_eq!(obs1[0].obs_value, Some(8.19));

        // Legacy var 50 (TPAK): turvar declares [168, 169], 2015 stores turvar=0 & turtahun=0
        let doc_legacy_tv = json!({
            "vervar": [{"val": 6104, "label": "Mempawah"}],
            "turvar": [{"val": 168, "label": "Laki-laki"}, {"val": 169, "label": "Perempuan"}],
            "tahun": [{"val": 115, "label": "2015"}, {"val": 125, "label": "2025"}],
            "turtahun": [{"val": 95, "label": "Tahun"}],
            "datacontent": {
                "61045001150": 69.68,
                "61045016812595": 85.32,
                "61045016912595": 55.7
            }
        });
        let obs2 = extract_bps_window_observations(
            &doc_legacy_tv, "6104", 50, "bps.6104.v50", "TPAK", "Persen", &None,
        );
        assert_eq!(obs2.len(), 3);
        assert!(obs2.iter().any(|o| o.time_period == "2015" && o.obs_value == Some(69.68)));

        // Modern var 78 with BOTH 85 and 95 in datacontent: must NOT duplicate
        let doc_both = json!({
            "vervar": [{"val": 6104, "label": "Mempawah"}],
            "turvar": [{"val": "0", "label": "Tidak ada"}],
            "tahun": [{"val": 120, "label": "2020"}],
            "turtahun": [{"val": 95, "label": "Tahun"}],
            "datacontent": {"610478012085": 68.83, "610478012095": 68.83}
        });
        let obs3 = extract_bps_window_observations(
            &doc_both, "6104", 78, "bps.6104.v78", "TPAK Kab/Kota", "Persen", &None,
        );
        assert_eq!(obs3.len(), 1);
        assert_eq!(obs3[0].obs_value, Some(68.83));

        // Decouple DATA_PROVIDER (domain) from REF_AREA (territory) across peer & DOB/pemekaran rows
        assert_eq!(resolve_bps_vervar_area("6104", "6100", "Kalimantan Barat", true), ("6100".into(), GovernanceTier::Provinsi));
        assert_eq!(resolve_bps_vervar_area("6104", "6112", "Kubu Raya", true), ("6112".into(), GovernanceTier::Kabkot));
        assert_eq!(resolve_bps_vervar_area("6100", "6104", "Mempawah", true), ("6104".into(), GovernanceTier::Kabkot));
        assert_eq!(resolve_bps_vervar_area("6100", "6171", "Pontianak", true), ("6171".into(), GovernanceTier::Kabkot));
        assert_eq!(resolve_bps_vervar_area("6104", "1", "1. Berusaha Sendiri", false), ("6104".into(), GovernanceTier::Kabkot));
        assert_eq!(resolve_bps_vervar_area("6100", "9999", "Jumlah", true), ("6100".into(), GovernanceTier::Provinsi));
        assert_eq!(resolve_bps_vervar_area("6100", "6199", "Total Kalbar", true), ("6100".into(), GovernanceTier::Provinsi));
        assert_eq!(resolve_bps_vervar_area("6100", "2024", "2024", false), ("6100".into(), GovernanceTier::Provinsi));

        // Exact unambiguous geo labels when BPS uses sequential vervar codes (e.g. 6100 v1 Inflasi / v2 IHK)
        // AND upstream typo correction (bps.6100.v443/v445 where Sambas was coded 6100 instead of 6101)
        assert_eq!(resolve_bps_vervar_area("6100", "1", "Indonesia", true), ("0000".into(), GovernanceTier::Nasional));
        assert_eq!(resolve_bps_vervar_area("6100", "2", "Kalimantan Barat", true), ("6100".into(), GovernanceTier::Provinsi));
        assert_eq!(resolve_bps_vervar_area("6100", "1", "Kota Pontianak", true), ("6171".into(), GovernanceTier::Kabkot));
        assert_eq!(resolve_bps_vervar_area("6100", "2", "Pontianak", true), ("6171".into(), GovernanceTier::Kabkot));
        assert_eq!(resolve_bps_vervar_area("6100", "3", "Singkawang", true), ("6172".into(), GovernanceTier::Kabkot));
        assert_eq!(resolve_bps_vervar_area("6100", "4", "Kab. Pontianak", true), ("6104".into(), GovernanceTier::Kabkot));
        assert_eq!(resolve_bps_vervar_area("6100", "6100", "Sambas", true), ("6101".into(), GovernanceTier::Kabkot));
        // Non-geo axes (seaports v353/v356, import partner countries v257) MUST stay at publishing domain (6100)
        assert_eq!(resolve_bps_vervar_area("6100", "8", "Pontianak", false), ("6100".into(), GovernanceTier::Provinsi));
        assert_eq!(resolve_bps_vervar_area("6100", "35", "Indonesia", false), ("6100".into(), GovernanceTier::Provinsi));
        // Must NOT falsely match partial station/airport or kecamatan names
        assert_eq!(resolve_bps_vervar_area("6100", "1", "Supadio-Kubu Raya", true), ("6100".into(), GovernanceTier::Provinsi));
        assert_eq!(resolve_bps_vervar_area("6104", "1", "Mempawah Hilir", false), ("6104100".into(), GovernanceTier::Kecamatan));
        assert_eq!(resolve_bps_vervar_area("6104", "2", "Mempawah Timur", false), ("6104101".into(), GovernanceTier::Kecamatan));

        // Horizontal turvar geo-axis decoupling (e.g. bps.6100.v457 PDRB Lapangan Usaha & bps.6104.v596 Penduduk Kelompok Umur)
        let doc_turvar_geo = json!({
            "vervar": [
                {"val": 1, "label": "A. Pertanian, Kehutanan, dan Perikanan"},
                {"val": 2, "label": "C. Industri Pengolahan"}
            ],
            "turvar": [
                {"val": 6101, "label": "Sambas"},
                {"val": 6104, "label": "Mempawah"},
                {"val": 6171, "label": "Pontianak"},
                {"val": 6100, "label": "Kalimantan Barat"}
            ],
            "tahun": [{"val": 124, "label": "2024"}],
            "turtahun": [{"val": 0, "label": "Tahunan"}],
            "datacontent": {
                "145761041240": 1520.45,
                "245761711240": 4210.10,
                "145761001240": 35000.0
            }
        });
        let obs_tv = extract_bps_window_observations(
            &doc_turvar_geo,
            "6100",
            457,
            "bps.6100.v457",
            "PDRB ADHB Menurut Lapangan Usaha",
            "Miliar Rupiah",
            &None,
        );
        assert_eq!(obs_tv.len(), 3);
        let mempawah_row = obs_tv.iter().find(|o| o.obs_value == Some(1520.45)).unwrap();
        assert_eq!(mempawah_row.ref_area_code, "6104");
        assert_eq!(mempawah_row.ref_area_tier, GovernanceTier::Kabkot);
        let ptk_row = obs_tv.iter().find(|o| o.obs_value == Some(4210.10)).unwrap();
        assert_eq!(ptk_row.ref_area_code, "6171");
        let prov_row = obs_tv.iter().find(|o| o.obs_value == Some(35000.0)).unwrap();
        assert_eq!(prov_row.ref_area_code, "6100");
        assert_eq!(prov_row.ref_area_tier, GovernanceTier::Provinsi);

        // Protected non-admin PLN UP3 axis ("Area Mempawah", "Area Pontianak") MUST remain at 6100
        let doc_pln_up3 = json!({
            "vervar": [{"val": 1, "label": "Rumah Tangga"}],
            "turvar": [
                {"val": 1, "label": "Area Mempawah"},
                {"val": 2, "label": "Area Pontianak"},
                {"val": 3, "label": "Area Sanggau"}
            ],
            "tahun": [{"val": 124, "label": "2024"}],
            "turtahun": [{"val": 0, "label": "Tahunan"}],
            "datacontent": {"138311240": 95000.0}
        });
        let obs_pln = extract_bps_window_observations(
            &doc_pln_up3,
            "6100",
            383,
            "bps.6100.v383",
            "Jumlah Pelanggan Listrik PLN",
            "Pelanggan",
            &None,
        );
        assert_eq!(obs_pln.len(), 1);
        assert_eq!(obs_pln[0].ref_area_code, "6100");
        assert_eq!(obs_pln[0].ref_area_tier, GovernanceTier::Provinsi);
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

    #[tokio::test]
    async fn check_sources_last_update_supports_docs_and_snapshot_offline() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root");
        let rep = check_sources_last_update(None, repo_root, "docs", None)
            .await
            .expect("docs check");
        assert_eq!(rep.total_families_checked, 1);
        assert_eq!(rep.checks[0].source_family, "repo_docs");
        assert_eq!(rep.checks[0].source_key, "docs:core-manifest");
        assert_eq!(rep.checks[0].check_method, "manifest_sha256");
        assert!(rep.checks[0].items_checked >= 22);
        assert!(rep.checks[0].upstream_last_modified.is_some());
    }

    #[test]
    fn bps_catalog_parser_extracts_total_and_surfaces_rate_limit_json() {
        let rate_limited = br#"{"status":"Error","message":"Request rate limit exceeded.","code":"RATE_LIMITED","retry_after":60}"#;
        let err = parse_bps_var_catalog_page(rate_limited).unwrap_err();
        assert!(err.to_string().contains("RATE_LIMITED"));

        let ok_page = br#"{"status":"OK","data-availability":"available","data":[{"page":1,"pages":44,"per_page":10,"count":10,"total":434},[{"var_id":30,"title":"Indeks Pembangunan Manusia","unit":"Indeks"}]]}"#;
        let (pages, total, items) = parse_bps_var_catalog_page(ok_page).expect("valid bps page");
        assert_eq!(pages, 44);
        assert_eq!(total, 434);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].0, 30);
    }
}
