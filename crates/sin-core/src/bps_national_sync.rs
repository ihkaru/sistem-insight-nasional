use std::collections::BTreeMap;
use std::path::Path;

use chrono::{Datelike, Utc};
use reqwest::Client;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::error::{SinError, SinResult};
use crate::ingest::IngestReport;
use crate::models::{
    DataClassification, GovernanceTier, ObservationInput, SourceFormat, SourceWatermarkInput,
    StatisticalActivityInput, ValidationCheckInput,
};
use crate::store::CentralStore;
use crate::sync::build_bps_3yr_windows;

pub const BPS_NATIONAL_ACTIVITY_ID: &str = "act-bps-ri-nasional-makro-live";

#[derive(Debug, Clone, Copy)]
enum PeriodPickMode {
    /// Prefer Tahunan (`35`) -> `"{year}"`; if absent for latest/provisional year, pick latest quarter (`34/33/32/31`) -> `"{year} Q{q}"`.
    AnnualOrLatestQuarter,
    /// Prefer primary `turtahun` (e.g. Maret `61` or Agustus `190`), fallback to secondary (`62` or `189`) -> `"{year}"`.
    PreferredSubPeriod { primary: &'static str, fallback: &'static str },
}

#[derive(Debug, Clone, Copy)]
struct BpsNationalSpec {
    indicator_id: &'static str,
    indicator_name: &'static str,
    unit: &'static str,
    var_id: i64,
    vervar: &'static str,
    turvar: &'static str,
    mode: PeriodPickMode,
}

const BPS_NATIONAL_SPECS: &[BpsNationalSpec] = &[
    BpsNationalSpec {
        indicator_id: "nat.pdb_yoy_pct",
        indicator_name: "Laju Pertumbuhan PDB Riil Indonesia (BPS WebAPI 0000 var 108)",
        unit: "persen",
        var_id: 108,
        vervar: "800",
        turvar: "5",
        mode: PeriodPickMode::AnnualOrLatestQuarter,
    },
    BpsNationalSpec {
        indicator_id: "nat.pkrt_yoy_pct",
        indicator_name: "Laju Pertumbuhan Konsumsi Rumah Tangga (PK-RT) Indonesia (BPS WebAPI 0000 var 108)",
        unit: "persen",
        var_id: 108,
        vervar: "100",
        turvar: "5",
        mode: PeriodPickMode::AnnualOrLatestQuarter,
    },
    BpsNationalSpec {
        indicator_id: "nat.pkrt_share_pct",
        indicator_name: "Porsi Konsumsi Rumah Tangga (PK-RT) terhadap PDB Indonesia (BPS WebAPI 0000 var 110)",
        unit: "persen",
        var_id: 110,
        vervar: "100",
        turvar: "0",
        mode: PeriodPickMode::AnnualOrLatestQuarter,
    },
    BpsNationalSpec {
        indicator_id: "nat.poverty_p0_pct",
        indicator_name: "Persentase Penduduk Miskin (P0) Indonesia Susenas Maret (BPS WebAPI 0000 var 184)",
        unit: "persen",
        var_id: 184,
        vervar: "3",
        turvar: "0",
        mode: PeriodPickMode::PreferredSubPeriod {
            primary: "61",
            fallback: "62",
        },
    },
    BpsNationalSpec {
        indicator_id: "nat.tpt_pct",
        indicator_name: "Tingkat Pengangguran Terbuka (TPT) Indonesia Sakernas Agustus (BPS WebAPI 0000 var 543)",
        unit: "persen",
        var_id: 543,
        vervar: "9999",
        turvar: "0",
        mode: PeriodPickMode::PreferredSubPeriod {
            primary: "190",
            fallback: "189",
        },
    },
    BpsNationalSpec {
        indicator_id: "nat.gini",
        indicator_name: "Rasio Gini Indonesia Susenas Maret (BPS WebAPI 0000 var 98)",
        unit: "indeks",
        var_id: 98,
        vervar: "9999",
        turvar: "191",
        mode: PeriodPickMode::PreferredSubPeriod {
            primary: "61",
            fallback: "62",
        },
    },
];

fn extract_num(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok()))
        .filter(|x| x.is_finite())
}

/// Pure deterministic parser for BPS WebAPI `domain=0000` datacontent keyed as `{vervar}{var_id}{turvar}{th}{turtahun}`.
fn parse_bps_national_datacontent(
    spec: &BpsNationalSpec,
    payload: &Value,
    last_update: Option<&str>,
) -> Vec<ObservationInput> {
    let Some(dc) = payload.get("datacontent").and_then(Value::as_object) else {
        return Vec::new();
    };
    let Some(tahun_arr) = payload.get("tahun").and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for t in tahun_arr {
        let Some(th_val) = t.get("val").and_then(|v| {
            v.as_i64()
                .map(|n| n.to_string())
                .or_else(|| v.as_str().map(|s| s.trim().to_string()))
        }) else {
            continue;
        };
        let Some(year_label) = t
            .get("label")
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| s.len() == 4)
        else {
            continue;
        };

        let picked: Option<(String, f64, &'static str, &'static str)> = match spec.mode {
            PeriodPickMode::AnnualOrLatestQuarter => {
                let annual_key = format!("{}{}{}{}35", spec.vervar, spec.var_id, spec.turvar, th_val);
                if let Some(val) = dc.get(&annual_key).and_then(extract_num) {
                    Some((year_label.clone(), val, "35", "final"))
                } else {
                    let quarters = [("34", "Q4"), ("33", "Q3"), ("32", "Q2"), ("31", "Q1")];
                    quarters.into_iter().find_map(|(tt, q_lbl)| {
                        let k = format!("{}{}{}{}{}", spec.vervar, spec.var_id, spec.turvar, th_val, tt);
                        dc.get(&k)
                            .and_then(extract_num)
                            .map(|val| (format!("{year_label} {q_lbl}"), val, tt, "provisional"))
                    })
                }
            }
            PeriodPickMode::PreferredSubPeriod { primary, fallback } => {
                let p_key = format!("{}{}{}{}{}", spec.vervar, spec.var_id, spec.turvar, th_val, primary);
                if let Some(val) = dc.get(&p_key).and_then(extract_num) {
                    Some((year_label.clone(), val, primary, "final"))
                } else {
                    let f_key = format!("{}{}{}{}{}", spec.vervar, spec.var_id, spec.turvar, th_val, fallback);
                    dc.get(&f_key)
                        .and_then(extract_num)
                        .map(|val| (year_label.clone(), val, fallback, "provisional"))
                }
            }
        };

        if let Some((time_period, obs_value, turtahun_code, obs_status)) = picked {
            out.push(ObservationInput {
                indicator_id: spec.indicator_id.to_string(),
                indicator_name: spec.indicator_name.to_string(),
                ref_area_code: "0000".to_string(),
                ref_area_tier: GovernanceTier::Nasional,
                time_period,
                obs_value: Some(obs_value),
                obs_value_text: None,
                unit: spec.unit.to_string(),
                obs_status: Some(obs_status.to_string()),
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: json!({
                    "bps_domain": "0000",
                    "bps_var_id": spec.var_id,
                    "vervar_code": spec.vervar,
                    "turvar_code": spec.turvar,
                    "turtahun_code": turtahun_code,
                    "source_channel": "bps_webapi_0000_live",
                }),
                attributes: json!({
                    "scope": "indonesia",
                    "bps_last_update": last_update,
                    "sumber_resmi": format!("BPS RI WebAPI domain=0000 var={}", spec.var_id),
                }),
            });
        }
    }
    out
}

/// Live upstream auto-sync for official BPS RI Nasional (`domain=0000`) macroeconomic & welfare
/// indicators powering `/kualitas-pertumbuhan` (PDB, PK-RT growth & share, Kemiskinan P0, TPT, Gini).
pub async fn sync_bps_national_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    api_key: &str,
    first_year: i32,
    last_year: i32,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err(SinError::Validation(
            "BPS_WEBAPI_KEY wajib disetel untuk sync BPS RI Nasional (0000)".into(),
        ));
    }

    let eff_last = last_year.max(Utc::now().year());
    let eff_first = first_year.min(eff_last);
    let windows = build_bps_3yr_windows(eff_first, eff_last);

    let client = Client::builder()
        .user_agent("SIN-Mempawah-BpsNationalSync/1.0")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| SinError::Http(format!("gagal inisialisasi HTTP client BPS 0000: {e}")))?;

    let mut deduped: BTreeMap<(String, String), ObservationInput> = BTreeMap::new();
    let mut hasher = Sha256::new();
    let mut total_bytes: i64 = 0;
    let mut max_last_update: Option<String> = None;

    for spec in BPS_NATIONAL_SPECS {
        for win in &windows {
            let url = format!(
                "https://webapi.bps.go.id/v1/api/list/model/data/lang/ind/domain/0000/var/{}/vervar/{}/th/{}/key/{}",
                spec.var_id, spec.vervar, win, key
            );
            let resp = match client.get(&url).send().await {
                Ok(r) if r.status().is_success() => r,
                _ => continue,
            };
            let bytes = match resp.bytes().await {
                Ok(b) => b,
                Err(_) => continue,
            };
            total_bytes += bytes.len() as i64;
            hasher.update(&bytes);

            let Ok(payload) = serde_json::from_slice::<Value>(&bytes) else {
                continue;
            };
            if payload.get("data-availability").and_then(Value::as_str) != Some("available") {
                continue;
            }
            let last_upd = payload
                .get("last_update")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            if let Some(ref lu) = last_upd {
                if max_last_update.as_deref().map(|cur| lu.as_str() > cur).unwrap_or(true) {
                    max_last_update = Some(lu.clone());
                }
            }
            for obs in parse_bps_national_datacontent(spec, &payload, last_upd.as_deref()) {
                deduped.insert((obs.indicator_id.clone(), obs.time_period.clone()), obs);
            }
        }
    }

    let observations: Vec<ObservationInput> = deduped.into_values().collect();
    let sha256 = format!("{:x}", hasher.finalize());
    let safe_uri = format!(
        "https://webapi.bps.go.id/v1/api/list/model/data/lang/ind/domain/0000?vars=108,110,184,543,98&years={eff_first}-{eff_last}"
    );
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "bps_0000_macro_completeness".into(),
        passed: !observations.is_empty(),
        rows_checked: observations.len() as i64,
        rows_failed: 0,
        detail: json!({
            "domain": "0000",
            "indicators_targeted": BPS_NATIONAL_SPECS.len(),
            "windows": windows,
            "max_last_update": max_last_update,
        }),
    }];

    if dry_run || store.is_none() {
        return Ok(IngestReport {
            dry_run: true,
            source_uri: safe_uri,
            source_format: SourceFormat::ApiJson.as_str().to_string(),
            sha256,
            byte_size: total_bytes,
            tier: GovernanceTier::Nasional.as_str().to_string(),
            collector_entity_id: "nat-bps-ri".into(),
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
            next_actions: vec!["Jalankan tanpa dry_run untuk menyimpan seri BPS RI (0000) ke PostgreSQL".into()],
        });
    }

    let st = store.expect("checked above");
    st.seed_actors_from_registry(repo_root).await?;
    st.upsert_activity(&StatisticalActivityInput {
        activity_id: BPS_NATIONAL_ACTIVITY_ID.into(),
        name: "Sinkronisasi Otomatis Indikator Makro & Kesejahteraan Nasional BPS RI (0000)".into(),
        collector_entity_id: "nat-bps-ri".into(),
        tier: GovernanceTier::Nasional,
        romantik_code: None,
        arc_schedule: Some("Mingguan Selasa 11:15 WIB (BPS WebAPI 0000)".into()),
        gsbpm_scope: "4.3-5.3".into(),
    })
    .await?;

    let art = st
        .register_raw_artifact(
            BPS_NATIONAL_ACTIVITY_ID,
            "nat-bps-ri",
            GovernanceTier::Nasional,
            SourceFormat::ApiJson,
            &safe_uri,
            &sha256,
            total_bytes.max(1),
            &Utc::now().to_rfc3339(),
            DataClassification::Terbuka,
            &json!({
                "domain": "0000",
                "vars": [108, 110, 184, 543, 98],
                "max_last_update": max_last_update,
            }),
        )
        .await?;
    let artifact_id = art.artifact_id;

    let run = st
        .start_ingestion_run(
            &artifact_id,
            "agent_worker",
            "bps_national_0000_live_sync",
            None,
            None,
        )
        .await?;
    let run_id = run.run_id;

    let stats = st
        .upsert_observations_bitemporal(&run_id, &observations)
        .await?;
    for c in &checks {
        let _ = st.record_validation_check(&run_id, c).await?;
    }
    st.finish_ingestion_run(
        &run_id,
        "completed",
        (stats.inserted + stats.revised) as i64,
        0,
    )
    .await?;

    let latest_period = observations
        .iter()
        .map(|o| o.time_period.clone())
        .max();
    let changed = stats.inserted > 0 || stats.revised > 0;
    let _ = st
        .upsert_source_watermark(&SourceWatermarkInput {
            source_key: "bps:0000:macro".into(),
            source_family: "bps_webapi".into(),
            source_name: "BPS RI (0000) — Makro PDB, PK-RT, Kemiskinan, TPT & Gini Nasional".into(),
            source_uri: safe_uri.clone(),
            collector_entity_id: "nat-bps-ri".into(),
            tier: GovernanceTier::Nasional,
            check_method: "bps_webapi_last_update_sha256".into(),
            upstream_last_modified: max_last_update.clone(),
            upstream_etag: None,
            content_sha256: Some(sha256.clone()),
            latest_data_period: latest_period,
            records_count: observations.len() as i64,
            check_status: if changed { "updated" } else { "unchanged" }.into(),
            changed,
            ingested: true,
            last_error: None,
            metadata: json!({
                "lifecycle_class": "live_periodic",
                "max_stale_days": 30,
                "domain": "0000",
                "vars": [108, 110, 184, 543, 98],
                "inserted": stats.inserted,
                "revised": stats.revised,
                "unchanged": stats.unchanged,
            }),
        })
        .await?;

    Ok(IngestReport {
        dry_run: false,
        source_uri: safe_uri,
        source_format: SourceFormat::ApiJson.as_str().to_string(),
        sha256,
        byte_size: total_bytes,
        tier: GovernanceTier::Nasional.as_str().to_string(),
        collector_entity_id: "nat-bps-ri".into(),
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
        next_actions: vec!["Verifikasi /api/v1/growth-quality dengan data BPS RI (0000) live".into()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bps_0000_annual_and_latest_quarter_correctly() {
        let payload = json!({
            "tahun": [
                {"val": 125, "label": "2025"},
                {"val": 126, "label": "2026"}
            ],
            "datacontent": {
                "800108512535": 5.11,
                "800108512631": 5.61,
                "800108512632": 5.29,
                "800108512633": 5.47
            }
        });
        let rows = parse_bps_national_datacontent(&BPS_NATIONAL_SPECS[0], &payload, Some("2026-11-05"));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].time_period, "2025");
        assert_eq!(rows[0].obs_value, Some(5.11));
        assert_eq!(rows[0].obs_status.as_deref(), Some("final"));
        assert_eq!(rows[1].time_period, "2026 Q3");
        assert_eq!(rows[1].obs_value, Some(5.47));
        assert_eq!(rows[1].obs_status.as_deref(), Some("provisional"));
    }

    #[test]
    fn parses_bps_0000_preferred_subperiod_with_fallback() {
        let payload = json!({
            "tahun": [
                {"val": 125, "label": "2025"},
                {"val": 126, "label": "2026"}
            ],
            "datacontent": {
                "99995430125189": 4.76,
                "99995430125190": 4.85,
                "99995430126189": 4.68
            }
        });
        let tpt_spec = &BPS_NATIONAL_SPECS[4];
        let rows = parse_bps_national_datacontent(tpt_spec, &payload, Some("2026-11-06"));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].time_period, "2025");
        assert_eq!(rows[0].obs_value, Some(4.85));
        assert_eq!(rows[0].obs_status.as_deref(), Some("final"));
        assert_eq!(rows[1].time_period, "2026");
        assert_eq!(rows[1].obs_value, Some(4.68));
        assert_eq!(rows[1].obs_status.as_deref(), Some("provisional"));
    }
}
