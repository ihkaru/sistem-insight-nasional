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

pub const WB_ASEAN_ACTIVITY_ID: &str = "act-external-wb-asean-peers-live";
pub const WB_API_V2_BASE: &str = "https://api.worldbank.org/v2";
pub const ASEAN_COUNTRIES_QUERY: &str = "IDN;MYS;THA;VNM;PHL";

#[derive(Debug, Clone, Copy)]
pub(crate) struct WbIndicatorSpec {
    wb_code: &'static str,
    indicator_id: &'static str,
    indicator_name: &'static str,
    unit: &'static str,
}

const WB_SPECS: &[WbIndicatorSpec] = &[
    WbIndicatorSpec {
        wb_code: "GC.TAX.TOTL.GD.ZS",
        indicator_id: "wb.tax_revenue_pct_gdp",
        indicator_name: "Rasio Penerimaan Pajak terhadap PDB — Pembanding ASEAN-5 (World Bank WDI)",
        unit: "persen",
    },
    WbIndicatorSpec {
        wb_code: "NY.GDP.MKTP.KD.ZG",
        indicator_id: "wb.gdp_growth_pct",
        indicator_name: "Pertumbuhan PDB Riil Tahunan — Pembanding ASEAN-5 (World Bank WDI)",
        unit: "persen",
    },
    WbIndicatorSpec {
        wb_code: "NY.GDP.PCAP.PP.CD",
        indicator_id: "wb.gdp_per_capita_ppp_usd",
        indicator_name: "PDB per Kapita (PPP USD) — Pembanding ASEAN-5 (World Bank WDI)",
        unit: "USD_PPP",
    },
    WbIndicatorSpec {
        wb_code: "FP.CPI.TOTL.ZG",
        indicator_id: "wb.inflation_cpi_pct",
        indicator_name: "Inflasi Tahunan (CPI) — Pembanding ASEAN-5 (World Bank WDI)",
        unit: "persen",
    },
    WbIndicatorSpec {
        wb_code: "SL.UEM.TOTL.ZS",
        indicator_id: "wb.unemployment_pct",
        indicator_name: "Tingkat Pengangguran (Estimasi ILO) — Pembanding ASEAN-5 (World Bank WDI)",
        unit: "persen",
    },
];

fn country_label_id(iso3: &str) -> &'static str {
    match iso3 {
        "IDN" => "Indonesia",
        "MYS" => "Malaysia",
        "THA" => "Thailand",
        "VNM" => "Vietnam",
        "PHL" => "Filipina",
        _ => "ASEAN",
    }
}

/// Pure deterministic parser for World Bank API v2 JSON (`[meta, [rows...]]`).
/// Uses `ref_area_code = "0000"` + `dimensions.country_iso3` so `geo_units` remains strictly Wilkerstat-clean.
pub(crate) fn parse_wb_asean_json(payload: &Value, spec: &WbIndicatorSpec) -> Vec<ObservationInput> {
    let Some(rows) = payload.as_array().and_then(|a| a.get(1)).and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for r in rows {
        let Some(val) = r.get("value").and_then(Value::as_f64).filter(|v| v.is_finite()) else {
            continue;
        };
        let Some(iso3) = r.get("countryiso3code").and_then(Value::as_str).map(str::trim).filter(|s| s.len() == 3) else {
            continue;
        };
        let Some(year) = r.get("date").and_then(Value::as_str).map(str::trim).filter(|s| s.len() == 4) else {
            continue;
        };
        out.push(ObservationInput {
            indicator_id: spec.indicator_id.to_string(),
            indicator_name: spec.indicator_name.to_string(),
            ref_area_code: "0000".to_string(),
            ref_area_tier: GovernanceTier::Nasional,
            time_period: year.to_string(),
            obs_value: Some((val * 100.0).round() / 100.0),
            obs_value_text: None,
            unit: spec.unit.to_string(),
            obs_status: Some("final".to_string()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "country_iso3": iso3,
                "country_name": country_label_id(iso3),
                "peer_group": "ASEAN-5",
                "wb_indicator": spec.wb_code,
                "source_channel": "worldbank_wdi_v2_live",
            }),
            attributes: json!({
                "verification": "data-publik",
                "sumber_resmi": format!("World Bank Open Data WDI ({})", spec.wb_code),
            }),
        });
    }
    out
}

/// Live auto-sync for World Bank WDI ASEAN-5 macroeconomic benchmarks (IDN, MYS, THA, VNM, PHL).
pub async fn sync_worldbank_asean_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    from_year: i32,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let client = build_external_client("SIN-ExternalWbAseanSync/1.0", 25)?;
    let eff_to = Utc::now().year();
    let eff_from = from_year.clamp(2010, eff_to);

    let mut deduped: BTreeMap<(String, String, String), ObservationInput> = BTreeMap::new();
    let mut hasher = Sha256::new();
    let mut total_bytes = 0i64;
    let mut per_ind: BTreeMap<&'static str, usize> = BTreeMap::new();

    for spec in WB_SPECS {
        let url = format!(
            "{WB_API_V2_BASE}/country/{ASEAN_COUNTRIES_QUERY}/indicator/{}?date={eff_from}:{eff_to}&format=json&per_page=200",
            spec.wb_code
        );
        let mut count = 0usize;
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    total_bytes += bytes.len() as i64;
                    hasher.update(&bytes);
                    if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
                        for obs in parse_wb_asean_json(&val, spec) {
                            count += 1;
                            let iso = obs
                                .dimensions
                                .get("country_iso3")
                                .and_then(Value::as_str)
                                .unwrap_or("IDN")
                                .to_string();
                            deduped.insert((obs.indicator_id.clone(), iso, obs.time_period.clone()), obs);
                        }
                    }
                }
            }
        }
        per_ind.insert(spec.indicator_id, count);
    }

    let observations: Vec<ObservationInput> = deduped.into_values().collect();
    if observations.is_empty() {
        return Err(SinError::Http(
            "gagal menarik indikator pembanding ASEAN-5 dari World Bank API v2".into(),
        ));
    }

    let sha256 = format!("{:x}", hasher.finalize());
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "worldbank_asean5_benchmarks_completeness".into(),
        passed: observations.len() >= 50,
        rows_checked: observations.len() as i64,
        rows_failed: 0,
        detail: json!({
            "countries": ASEAN_COUNTRIES_QUERY,
            "range": format!("{eff_from}:{eff_to}"),
            "counts": per_ind,
        }),
    }];

    let spec = ExternalPersistSpec {
        activity_id: WB_ASEAN_ACTIVITY_ID,
        activity_name: "Sinkronisasi Otomatis Pembanding Makro ASEAN-5 (World Bank WDI v2)",
        arc_schedule: "Bulanan (setiap tanggal 5 pukul 11:00 WIB)",
        actor: ActorRecord {
            entity_id: "int-worldbank".into(),
            display_name: "World Bank Open Data & Commodity Markets".into(),
            tier: "nasional".into(),
            role: "sumber_referensi_internasional".into(),
        },
        tier: GovernanceTier::Nasional,
        source_format: SourceFormat::ApiJson,
        source_uri: "https://api.worldbank.org/v2/country/IDN;MYS;THA;VNM;PHL/indicator",
        sha256: &sha256,
        byte_size: total_bytes,
        ingestor_name: "external_wb_asean_sync",
        artifact_metadata: json!({
            "countries": ["IDN", "MYS", "THA", "VNM", "PHL"],
            "counts": per_ind,
        }),
        watermark_key: "external:wb_wdi:asean5",
        watermark_family: "worldbank_wdi",
        watermark_name: "World Bank WDI — Pembanding ASEAN-5 (Tax Ratio, PDB, PPP, Inflasi, Pengangguran)",
        check_method: "api_sha256_annual",
        lifecycle_class: "annual_arc",
        max_stale_days: 180,
        next_action: "sin sync asean",
    };

    persist_external_observations(store, repo_root, &spec, observations, checks, dry_run).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_worldbank_asean_v2_json_cleanly() {
        let sample = json!([
            {"page": 1, "total": 2},
            [
                {"countryiso3code": "MYS", "date": "2024", "value": 12.431},
                {"countryiso3code": "IDN", "date": "2024", "value": null},
                {"countryiso3code": "PHL", "date": "2024", "value": 14.37}
            ]
        ]);
        let rows = parse_wb_asean_json(&sample, &WB_SPECS[0]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].ref_area_code, "0000");
        assert_eq!(rows[0].dimensions["country_iso3"], json!("MYS"));
        assert_eq!(rows[0].obs_value, Some(12.43));
        assert_eq!(rows[1].dimensions["country_name"], json!("Filipina"));
    }
}
