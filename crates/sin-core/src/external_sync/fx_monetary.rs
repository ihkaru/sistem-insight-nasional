use std::collections::BTreeMap;
use std::path::Path;

use chrono::{Datelike, Utc};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::error::{SinError, SinResult};
use crate::external_sync::{ExternalPersistSpec, build_external_client, persist_external_observations};
use crate::ingest::IngestReport;
use crate::models::{
    ActorRecord, GovernanceTier, ObservationInput, SourceFormat, ValidationCheckInput,
};
use crate::store::CentralStore;

pub const FX_MONETARY_ACTIVITY_ID: &str = "act-external-fx-monetary-live";
pub const FRANKFURTER_BASE_URL: &str = "https://api.frankfurter.dev/v1";
pub const BIS_SDMX_BASE_URL: &str = "https://stats.bis.org/api/v2/data/dataflow/BIS";

/// Pure deterministic parser for Frankfurter ECB daily FX range JSON (`{"rates":{"YYYY-MM-DD":{"IDR":...}}}`).
pub fn parse_frankfurter_fx_json(
    payload: &Value,
    base_currency: &str,
    indicator_id: &str,
    indicator_name: &str,
    unit: &str,
) -> Vec<ObservationInput> {
    let Some(rates) = payload.get("rates").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (date, map) in rates {
        if date.len() < 10 || !date.starts_with("20") {
            continue;
        }
        let Some(idr) = map.get("IDR").and_then(Value::as_f64).filter(|v| v.is_finite() && *v > 0.0) else {
            continue;
        };
        out.push(ObservationInput {
            indicator_id: indicator_id.to_string(),
            indicator_name: indicator_name.to_string(),
            ref_area_code: "0000".to_string(),
            ref_area_tier: GovernanceTier::Nasional,
            time_period: date.clone(),
            obs_value: Some((idr * 100.0).round() / 100.0),
            obs_value_text: None,
            unit: unit.to_string(),
            obs_status: Some("final".to_string()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "base_currency": base_currency,
                "quote_currency": "IDR",
                "frequency": "daily",
                "source_channel": "frankfurter_ecb_live",
            }),
            attributes: json!({
                "verification": "data-publik",
                "sumber_resmi": "European Central Bank (ECB) Reference Rates via Frankfurter API",
            }),
        });
    }
    out
}

/// Pure deterministic parser for BIS SDMX v2 CSV feeds (`WS_XRU`, `WS_CBPOL`, `WS_EER`).
pub fn parse_bis_sdmx_csv(
    csv_bytes: &[u8],
    indicator_id: &str,
    indicator_name: &str,
    unit: &str,
    flow_code: &str,
    source_label: &str,
) -> Vec<ObservationInput> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(csv_bytes);
    let Ok(headers) = rdr.headers().cloned() else {
        return Vec::new();
    };
    let tp_idx = headers.iter().position(|h| h.eq_ignore_ascii_case("TIME_PERIOD"));
    let val_idx = headers.iter().position(|h| h.eq_ignore_ascii_case("OBS_VALUE"));
    let (Some(tp_i), Some(val_i)) = (tp_idx, val_idx) else {
        return Vec::new();
    };
    let title_idx = headers.iter().position(|h| h.eq_ignore_ascii_case("TITLE"));

    let mut out = Vec::new();
    for rec in rdr.records().flatten() {
        let Some(tp_raw) = rec.get(tp_i).map(str::trim) else {
            continue;
        };
        if tp_raw.len() < 4 || !(tp_raw.starts_with("19") || tp_raw.starts_with("20")) {
            continue;
        }
        let Some(val) = rec
            .get(val_i)
            .map(str::trim)
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|v| v.is_finite())
        else {
            continue;
        };
        let title_attr = title_idx
            .and_then(|i| rec.get(i))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(indicator_name);
        out.push(ObservationInput {
            indicator_id: indicator_id.to_string(),
            indicator_name: indicator_name.to_string(),
            ref_area_code: "0000".to_string(),
            ref_area_tier: GovernanceTier::Nasional,
            time_period: tp_raw.to_string(),
            obs_value: Some((val * 10000.0).round() / 10000.0),
            obs_value_text: None,
            unit: unit.to_string(),
            obs_status: Some("final".to_string()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "bis_dataflow": flow_code,
                "country": "ID",
                "source_channel": "bis_sdmx_v2_live",
            }),
            attributes: json!({
                "verification": "data-publik",
                "sumber_resmi": source_label,
                "bis_title": title_attr,
            }),
        });
    }
    out
}

/// Live auto-sync for official Rupiah FX (Frankfurter ECB daily USD/IDR & SGD/IDR + BIS SDMX USD/IDR),
/// Bank Indonesia Policy Rate (BI-Rate via BIS WS_CBPOL), and Indonesia REER (BIS WS_EER).
pub async fn sync_fx_monetary_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    from_year: i32,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let client = build_external_client("SIN-ExternalFxMonetarySync/1.0", 25)?;
    let eff_from = from_year.clamp(2015, Utc::now().year());
    let today = Utc::now().format("%Y-%m-%d").to_string();

    let mut deduped: BTreeMap<(String, String), ObservationInput> = BTreeMap::new();
    let mut hasher = Sha256::new();
    let mut total_bytes = 0i64;
    let mut feed_counts: BTreeMap<&'static str, usize> = BTreeMap::new();

    // 1. Frankfurter ECB daily USD/IDR & SGD/IDR (yearly windows to keep payload small and reliable)
    for (base, ind_id, ind_name, unit, feed_key) in [
        (
            "USD",
            "fx.usdidr_ecb_daily",
            "Kurs Referensi Harian USD/IDR (Bank Sentral Eropa / Frankfurter)",
            "IDR/USD",
            "frankfurter_usdidr",
        ),
        (
            "SGD",
            "fx.sgdidr_ecb_daily",
            "Kurs Referensi Harian SGD/IDR (Bank Sentral Eropa / Frankfurter)",
            "IDR/SGD",
            "frankfurter_sgdidr",
        ),
    ] {
        let mut count = 0usize;
        let url = format!(
            "{FRANKFURTER_BASE_URL}/{eff_from}-01-01..{today}?base={base}&symbols=IDR"
        );
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    total_bytes += bytes.len() as i64;
                    hasher.update(&bytes);
                    if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
                        for obs in parse_frankfurter_fx_json(&val, base, ind_id, ind_name, unit) {
                            count += 1;
                            deduped.insert((obs.indicator_id.clone(), obs.time_period.clone()), obs);
                        }
                    }
                }
            }
        }
        feed_counts.insert(feed_key, count);
    }

    // 2. BIS SDMX v2 Official Feeds: BI-Rate (WS_CBPOL), USD/IDR (WS_XRU), & Real Effective Exchange Rate (WS_EER)
    let bis_feeds = [
        (
            "bis_bi_rate",
            format!("{BIS_SDMX_BASE_URL}/WS_CBPOL/1.0/M.ID?startPeriod=2015-01&format=csv"),
            "mon.bi_rate_pct",
            "Suku Bunga Acuan Bank Indonesia (BI-Rate / 7DRRR via BIS SDMX)",
            "persen",
            "WS_CBPOL",
            "Bank Indonesia via BIS SDMX REST API v2 (WS_CBPOL)",
        ),
        (
            "bis_usdidr",
            format!("{BIS_SDMX_BASE_URL}/WS_XRU/1.0/D.ID.IDR.A?startPeriod={eff_from}-01-01&format=csv"),
            "fx.usdidr_bis_daily",
            "Kurs Harian USD/IDR Otoritatif (BIS SDMX WS_XRU)",
            "IDR/USD",
            "WS_XRU",
            "Bank for International Settlements (BIS SDMX WS_XRU)",
        ),
        (
            "bis_reer",
            format!("{BIS_SDMX_BASE_URL}/WS_EER/1.0/M.R.B.ID?startPeriod=2015-01&format=csv"),
            "mon.reer_indonesia_index",
            "Nilai Tukar Efektif Riil Rupiah (REER Indonesia, 64 Mitra Dagang)",
            "indeks",
            "WS_EER",
            "Bank for International Settlements (BIS SDMX WS_EER)",
        ),
    ];

    for (feed_key, url, ind_id, ind_name, unit, flow_code, src_lbl) in bis_feeds {
        let mut count = 0usize;
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    total_bytes += bytes.len() as i64;
                    hasher.update(&bytes);
                    for obs in parse_bis_sdmx_csv(&bytes, ind_id, ind_name, unit, flow_code, src_lbl) {
                        count += 1;
                        deduped.insert((obs.indicator_id.clone(), obs.time_period.clone()), obs);
                    }
                }
            }
        }
        feed_counts.insert(feed_key, count);
    }

    let observations: Vec<ObservationInput> = deduped.into_values().collect();
    if observations.is_empty() {
        return Err(SinError::Http(
            "gagal menarik data kurs/BI-Rate dari Frankfurter dan BIS SDMX".into(),
        ));
    }

    let sha256 = format!("{:x}", hasher.finalize());
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "external_fx_monetary_completeness".into(),
        passed: feed_counts.get("frankfurter_usdidr").copied().unwrap_or(0) > 0
            || feed_counts.get("bis_bi_rate").copied().unwrap_or(0) > 0,
        rows_checked: observations.len() as i64,
        rows_failed: 0,
        detail: json!({
            "feed_counts": feed_counts,
            "from_year": eff_from,
            "today": today,
        }),
    }];

    let spec = ExternalPersistSpec {
        activity_id: FX_MONETARY_ACTIVITY_ID,
        activity_name: "Sinkronisasi Otomatis Kurs Rupiah (ECB/BIS) & Suku Bunga Acuan BI-Rate",
        arc_schedule: "Harian Senin-Sabtu 09:00 WIB & 18:00 WIB (Frankfurter ECB + BIS SDMX)",
        actor: ActorRecord {
            entity_id: "nat-central-bank".into(),
            display_name: "Bank Indonesia (TPIP & Kantor Perwakilan Wilayah Kalbar)".into(),
            tier: "nasional".into(),
            role: "otoritas_moneter_referensi".into(),
        },
        tier: GovernanceTier::Nasional,
        source_format: SourceFormat::ApiJson,
        source_uri: "https://api.frankfurter.dev/v1 + https://stats.bis.org/api/v2/data/dataflow/BIS",
        sha256: &sha256,
        byte_size: total_bytes,
        ingestor_name: "external_fx_monetary_sync",
        artifact_metadata: json!({
            "sources": ["frankfurter_ecb", "bis_ws_cbpol", "bis_ws_xru", "bis_ws_eer"],
            "feed_counts": feed_counts,
        }),
        watermark_key: "external:fx_monetary:idn",
        watermark_family: "fx_monetary",
        watermark_name: "Kurs USD/IDR & SGD/IDR (ECB/BIS) + BI-Rate & REER Indonesia",
        check_method: "api_sha256_daily_range",
        lifecycle_class: "live_daily",
        max_stale_days: 5,
        next_action: "sin sync fx",
    };

    persist_external_observations(store, repo_root, &spec, observations, checks, dry_run).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_frankfurter_fx_json_and_bis_sdmx_csv_deterministically() {
        let fx_json = json!({
            "amount": 1.0,
            "base": "USD",
            "rates": {
                "2026-12-04": { "IDR": 18407.0 },
                "2026-12-07": { "IDR": 18375.25 }
            }
        });
        let fx_rows = parse_frankfurter_fx_json(
            &fx_json,
            "USD",
            "fx.usdidr_ecb_daily",
            "Kurs USD/IDR",
            "IDR/USD",
        );
        assert_eq!(fx_rows.len(), 2);
        assert_eq!(fx_rows[0].time_period, "2026-12-04");
        assert_eq!(fx_rows[1].obs_value, Some(18375.25));
        assert_eq!(fx_rows[1].attributes["verification"], json!("data-publik"));

        let bis_csv = b"FREQ,REF_AREA,TITLE,TIME_PERIOD,OBS_VALUE\nM,ID,\"Central bank policy rates - Indonesia\",2026-10,5.75\nM,ID,\"Central bank policy rates - Indonesia\",2026-11,6\n";
        let bis_rows = parse_bis_sdmx_csv(
            bis_csv,
            "mon.bi_rate_pct",
            "BI-Rate",
            "persen",
            "WS_CBPOL",
            "Bank Indonesia via BIS",
        );
        assert_eq!(bis_rows.len(), 2);
        assert_eq!(bis_rows[0].time_period, "2026-10");
        assert_eq!(bis_rows[0].obs_value, Some(5.75));
        assert_eq!(bis_rows[1].time_period, "2026-11");
        assert_eq!(bis_rows[1].obs_value, Some(6.0));
    }
}
