use std::collections::BTreeMap;
use std::path::Path;

use chrono::{Datelike, Duration, Utc};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::error::{SinError, SinResult};
use crate::external_sync::{ExternalPersistSpec, build_external_client, persist_external_observations};
use crate::ingest::IngestReport;
use crate::models::{
    ActorRecord, GovernanceTier, ObservationInput, SourceFormat, ValidationCheckInput,
};
use crate::store::CentralStore;

pub const CLIMATE_ACTIVITY_ID: &str = "act-external-climate-bmkg-noaa-live";
pub const NOAA_ONI_URL: &str = "https://www.cpc.ncep.noaa.gov/data/indices/oni.ascii.txt";
pub const BMKG_FORECAST_BASE: &str = "https://api.bmkg.go.id/publik/prakiraan-cuaca";
pub const OPEN_METEO_ARCHIVE_BASE: &str = "https://archive-api.open-meteo.com/v1/archive";

/// Representative verified Kemendagri `adm4` village codes (all 9 kecamatan of Kab. Mempawah, verified in `geo_units`).
pub const MEMPAWAH_BMKG_VILLAGES: &[(&str, &str, &str)] = &[
    ("61.02.01.1006", "Mempawah Hilir", "Kel. Tanjung"),
    ("61.02.06.2001", "Toho", "Desa Toho Ilir"),
    ("61.02.07.1011", "Sungai Pinyuh", "Kel. Sungai Pinyuh"),
    ("61.02.08.2001", "Jongkat", "Desa Wajok Hilir"),
    ("61.02.12.2001", "Sungai Kunyit", "Desa Sungai Duri I"),
    ("61.02.15.2001", "Segedong", "Desa Peniti Besar"),
    ("61.02.16.1001", "Anjongan", "Kel. Anjungan Melancar"),
    ("61.02.17.2001", "Sadaniang", "Desa Sekabuk"),
    ("61.02.18.1001", "Mempawah Timur", "Kel. Pulau Pedalaman"),
];

fn season_to_mid_month(season: &str) -> Option<&'static str> {
    match season {
        "DJF" => Some("01"),
        "JFM" => Some("02"),
        "FMA" => Some("03"),
        "MAM" => Some("04"),
        "AMJ" => Some("05"),
        "MJJ" => Some("06"),
        "JJA" => Some("07"),
        "JAS" => Some("08"),
        "ASO" => Some("09"),
        "SON" => Some("10"),
        "OND" => Some("11"),
        "NDJ" => Some("12"),
        _ => None,
    }
}

pub fn classify_enso_phase(anom: f64) -> &'static str {
    if anom >= 1.5 {
        "El Nino Kuat"
    } else if anom >= 0.5 {
        "El Nino"
    } else if anom <= -1.5 {
        "La Nina Kuat"
    } else if anom <= -0.5 {
        "La Nina"
    } else {
        "Netral"
    }
}

/// Pure deterministic parser for NOAA CPC Oceanic Nino Index (`oni.ascii.txt`).
/// Formats periods as canonical `YYYY-MM` (matching middle month of 3-month rolling season) so `sin:doctor` period validation passes.
pub fn parse_noaa_oni_ascii(text: &str, min_year: i32) -> Vec<ObservationInput> {
    let mut out = Vec::new();
    for line in text.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 || cols[0].eq_ignore_ascii_case("SEAS") {
            continue;
        }
        let Some(mid_m) = season_to_mid_month(cols[0]) else {
            continue;
        };
        let Ok(year) = cols[1].parse::<i32>() else {
            continue;
        };
        if year < min_year {
            continue;
        }
        let Ok(anom) = cols[3].parse::<f64>() else {
            continue;
        };
        if !anom.is_finite() {
            continue;
        }
        let phase = classify_enso_phase(anom);
        out.push(ObservationInput {
            indicator_id: "climate.enso_oni_anomaly".into(),
            indicator_name: "Indeks Anomali Iklim El Nino / La Nina (NOAA Oceanic Nino Index)".into(),
            ref_area_code: "0000".into(),
            ref_area_tier: GovernanceTier::Nasional,
            time_period: format!("{year:04}-{mid_m}"),
            obs_value: Some((anom * 100.0).round() / 100.0),
            obs_value_text: None,
            unit: "derajat_C_anomali".into(),
            obs_status: Some("final".into()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "season_3m": cols[0],
                "source_channel": "noaa_cpc_oni_live",
            }),
            attributes: json!({
                "verification": "data-publik",
                "sumber_resmi": "NOAA Climate Prediction Center — Oceanic Nino Index (ONI)",
                "enso_phase": phase,
                "sst_total_c": cols[2].parse::<f64>().ok(),
            }),
        });
    }
    out
}

/// Pure deterministic parser for Open-Meteo Mempawah historical daily rainfall & max temperature.
/// Aggregates full history into monthly totals/averages (`YYYY-MM`) AND retains recent 30 days daily (`YYYY-MM-DD`).
pub fn parse_open_meteo_mempawah(payload: &Value, keep_daily_from: &str) -> Vec<ObservationInput> {
    let Some(daily) = payload.get("daily").and_then(Value::as_object) else {
        return Vec::new();
    };
    let Some(times) = daily.get("time").and_then(Value::as_array) else {
        return Vec::new();
    };
    let rains = daily.get("precipitation_sum").and_then(Value::as_array);
    let temps = daily.get("temperature_2m_max").and_then(Value::as_array);

    let mut monthly_rain: BTreeMap<String, f64> = BTreeMap::new();
    let mut monthly_temp: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    let mut out = Vec::new();

    for (i, t_val) in times.iter().enumerate() {
        let Some(date) = t_val.as_str().filter(|s| s.len() >= 10) else {
            continue;
        };
        let ym = date[0..7].to_string();
        if let Some(r) = rains.and_then(|a| a.get(i)).and_then(Value::as_f64).filter(|v| v.is_finite()) {
            *monthly_rain.entry(ym.clone()).or_insert(0.0) += r;
            if date >= keep_daily_from {
                out.push(ObservationInput {
                    indicator_id: "climate.mempawah_rain_mm_daily".into(),
                    indicator_name: "Curah Hujan Harian Kab. Mempawah (Open-Meteo ERA5)".into(),
                    ref_area_code: "6104".into(),
                    ref_area_tier: GovernanceTier::Kabkot,
                    time_period: date.to_string(),
                    obs_value: Some((r * 10.0).round() / 10.0),
                    obs_value_text: None,
                    unit: "mm".into(),
                    obs_status: Some("final".into()),
                    rse_pct: None,
                    ci_lower: None,
                    ci_upper: None,
                    sample_n: None,
                    reliability_grade: None,
                    dimensions: json!({
                        "frequency": "daily",
                        "coords": "0.37N,108.96E",
                        "source_channel": "open_meteo_archive_live",
                    }),
                    attributes: json!({
                        "verification": "data-publik",
                        "sumber_resmi": "Open-Meteo Historical Weather Archive (ERA5 Reanalysis)",
                    }),
                });
            }
        }
        if let Some(tc) = temps.and_then(|a| a.get(i)).and_then(Value::as_f64).filter(|v| v.is_finite()) {
            let e = monthly_temp.entry(ym).or_insert((0.0, 0));
            e.0 += tc;
            e.1 += 1;
        }
    }

    for (ym, total_mm) in monthly_rain {
        out.push(ObservationInput {
            indicator_id: "climate.mempawah_rain_mm_monthly".into(),
            indicator_name: "Total Curah Hujan Bulanan Kab. Mempawah (Open-Meteo ERA5)".into(),
            ref_area_code: "6104".into(),
            ref_area_tier: GovernanceTier::Kabkot,
            time_period: ym,
            obs_value: Some((total_mm * 10.0).round() / 10.0),
            obs_value_text: None,
            unit: "mm".into(),
            obs_status: Some("final".into()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "frequency": "monthly",
                "coords": "0.37N,108.96E",
                "source_channel": "open_meteo_archive_live",
            }),
            attributes: json!({
                "verification": "data-publik",
                "sumber_resmi": "Open-Meteo Historical Weather Archive (ERA5 Reanalysis)",
            }),
        });
    }

    for (ym, (sum_t, n)) in monthly_temp {
        if n == 0 {
            continue;
        }
        let avg = sum_t / n as f64;
        out.push(ObservationInput {
            indicator_id: "climate.mempawah_temp_max_c_monthly".into(),
            indicator_name: "Rata-rata Suhu Maksimum Bulanan Kab. Mempawah (Open-Meteo ERA5)".into(),
            ref_area_code: "6104".into(),
            ref_area_tier: GovernanceTier::Kabkot,
            time_period: ym,
            obs_value: Some((avg * 100.0).round() / 100.0),
            obs_value_text: None,
            unit: "derajat_C".into(),
            obs_status: Some("final".into()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "frequency": "monthly",
                "coords": "0.37N,108.96E",
                "source_channel": "open_meteo_archive_live",
            }),
            attributes: json!({
                "verification": "data-publik",
                "sumber_resmi": "Open-Meteo Historical Weather Archive (ERA5 Reanalysis)",
            }),
        });
    }

    out
}

/// Pure deterministic parser aggregating 3-hourly BMKG village forecasts into daily per-village metrics.
pub fn parse_bmkg_village_forecast(
    payload: &Value,
    adm4_code: &str,
    kecamatan: &str,
    desa_label: &str,
) -> Vec<ObservationInput> {
    let Some(data_arr) = payload.get("data").and_then(Value::as_array) else {
        return Vec::new();
    };
    let Some(cuaca_days) = data_arr.first().and_then(|d| d.get("cuaca")).and_then(Value::as_array) else {
        return Vec::new();
    };

    #[derive(Default)]
    struct DayAgg {
        rain_sum: f64,
        max_temp: Option<f64>,
        max_wind: Option<f64>,
        desc_sample: String,
    }
    let mut by_day: BTreeMap<String, DayAgg> = BTreeMap::new();

    for day_slots in cuaca_days {
        let Some(slots) = day_slots.as_array() else {
            continue;
        };
        for slot in slots {
            let Some(date) = slot
                .get("local_datetime")
                .and_then(Value::as_str)
                .filter(|s| s.len() >= 10)
                .map(|s| s[0..10].to_string())
            else {
                continue;
            };
            let agg = by_day.entry(date).or_default();
            if let Some(tp) = slot.get("tp").and_then(Value::as_f64).filter(|v| v.is_finite()) {
                agg.rain_sum += tp;
            }
            if let Some(t) = slot.get("t").and_then(Value::as_f64).filter(|v| v.is_finite()) {
                agg.max_temp = Some(agg.max_temp.map_or(t, |cur| cur.max(t)));
            }
            if let Some(ws) = slot.get("ws").and_then(Value::as_f64).filter(|v| v.is_finite()) {
                agg.max_wind = Some(agg.max_wind.map_or(ws, |cur| cur.max(ws)));
            }
            if agg.desc_sample.is_empty() {
                if let Some(d) = slot.get("weather_desc").and_then(Value::as_str) {
                    agg.desc_sample = d.to_string();
                }
            }
        }
    }

    let mut out = Vec::new();
    for (date, agg) in by_day {
        let base_dims = json!({
            "adm4": adm4_code,
            "kecamatan": kecamatan,
            "desa": desa_label,
            "source_channel": "bmkg_publik_live",
        });
        let base_attrs = json!({
            "verification": "data-publik",
            "sumber_resmi": "BMKG Open Data Prakiraan Cuaca per Desa (api.bmkg.go.id)",
            "weather_desc": agg.desc_sample,
        });
        out.push(ObservationInput {
            indicator_id: "climate.bmkg_rain_forecast_mm".into(),
            indicator_name: "Prakiraan Akumulasi Hujan Harian per Desa (BMKG)".into(),
            ref_area_code: adm4_code.to_string(),
            ref_area_tier: GovernanceTier::Desa,
            time_period: date.clone(),
            obs_value: Some((agg.rain_sum * 10.0).round() / 10.0),
            obs_value_text: None,
            unit: "mm".into(),
            obs_status: Some("provisional".into()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: base_dims.clone(),
            attributes: base_attrs.clone(),
        });
        if let Some(max_t) = agg.max_temp {
            out.push(ObservationInput {
                indicator_id: "climate.bmkg_temp_max_c".into(),
                indicator_name: "Prakiraan Suhu Maksimum Harian per Desa (BMKG)".into(),
                ref_area_code: adm4_code.to_string(),
                ref_area_tier: GovernanceTier::Desa,
                time_period: date.clone(),
                obs_value: Some((max_t * 10.0).round() / 10.0),
                obs_value_text: None,
                unit: "derajat_C".into(),
                obs_status: Some("provisional".into()),
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: base_dims.clone(),
                attributes: base_attrs.clone(),
            });
        }
        if let Some(max_w) = agg.max_wind {
            out.push(ObservationInput {
                indicator_id: "climate.bmkg_wind_max_kmh".into(),
                indicator_name: "Prakiraan Kecepatan Angin Maksimum Harian per Desa (BMKG)".into(),
                ref_area_code: adm4_code.to_string(),
                ref_area_tier: GovernanceTier::Desa,
                time_period: date,
                obs_value: Some((max_w * 10.0).round() / 10.0),
                obs_value_text: None,
                unit: "km/jam".into(),
                obs_status: Some("provisional".into()),
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: base_dims,
                attributes: base_attrs,
            });
        }
    }
    out
}

/// Live auto-sync for NOAA ENSO/ONI + Open-Meteo Mempawah historical climate + BMKG 9-kecamatan forecasts.
pub async fn sync_climate_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    from_year: i32,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let client = build_external_client("SIN-ExternalClimateSync/1.0", 25)?;
    let eff_from = from_year.clamp(2010, Utc::now().year());
    let today_dt = Utc::now().date_naive();
    let archive_end = (today_dt - Duration::days(2)).format("%Y-%m-%d").to_string();
    let keep_daily_from = (today_dt - Duration::days(32)).format("%Y-%m-%d").to_string();

    let mut deduped: BTreeMap<(String, String, String), ObservationInput> = BTreeMap::new();
    let mut hasher = Sha256::new();
    let mut total_bytes = 0i64;
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();

    // 1. NOAA CPC ONI (El Nino / La Nina since 2010)
    let mut oni_n = 0usize;
    if let Ok(resp) = client.get(NOAA_ONI_URL).send().await {
        if resp.status().is_success() {
            if let Ok(bytes) = resp.bytes().await {
                total_bytes += bytes.len() as i64;
                hasher.update(&bytes);
                let txt = String::from_utf8_lossy(&bytes);
                for obs in parse_noaa_oni_ascii(&txt, 2010) {
                    oni_n += 1;
                    deduped.insert(
                        (obs.indicator_id.clone(), obs.ref_area_code.clone(), obs.time_period.clone()),
                        obs,
                    );
                }
            }
        }
    }
    counts.insert("noaa_oni", oni_n);

    // 2. Open-Meteo Mempawah Historical Climate (ERA5 0.37N, 108.96E)
    let mut om_n = 0usize;
    let om_url = format!(
        "{OPEN_METEO_ARCHIVE_BASE}?latitude=0.37&longitude=108.96&start_date={eff_from}-01-01&end_date={archive_end}&daily=precipitation_sum,temperature_2m_max&timezone=Asia/Jakarta"
    );
    if let Ok(resp) = client.get(&om_url).send().await {
        if resp.status().is_success() {
            if let Ok(bytes) = resp.bytes().await {
                total_bytes += bytes.len() as i64;
                hasher.update(&bytes);
                if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
                    for obs in parse_open_meteo_mempawah(&val, &keep_daily_from) {
                        om_n += 1;
                        deduped.insert(
                            (obs.indicator_id.clone(), obs.ref_area_code.clone(), obs.time_period.clone()),
                            obs,
                        );
                    }
                }
            }
        }
    }
    counts.insert("open_meteo_mempawah", om_n);

    // 3. BMKG Official Village Forecasts across all 9 Kecamatan of Mempawah
    let mut bmkg_n = 0usize;
    let mut bmkg_villages_ok = 0usize;
    for &(adm4, kec, desa) in MEMPAWAH_BMKG_VILLAGES {
        let u = format!("{BMKG_FORECAST_BASE}?adm4={adm4}");
        if let Ok(resp) = client.get(&u).send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    total_bytes += bytes.len() as i64;
                    hasher.update(&bytes);
                    if let Ok(val) = serde_json::from_slice::<Value>(&bytes) {
                        let parsed = parse_bmkg_village_forecast(&val, adm4, kec, desa);
                        if !parsed.is_empty() {
                            bmkg_villages_ok += 1;
                        }
                        for obs in parsed {
                            bmkg_n += 1;
                            deduped.insert(
                                (obs.indicator_id.clone(), obs.ref_area_code.clone(), obs.time_period.clone()),
                                obs,
                            );
                        }
                    }
                }
            }
        }
    }
    counts.insert("bmkg_mempawah_9kec", bmkg_n);

    let observations: Vec<ObservationInput> = deduped.into_values().collect();
    if observations.is_empty() {
        return Err(SinError::Http(
            "gagal menarik data iklim/cuaca dari NOAA, Open-Meteo, dan BMKG".into(),
        ));
    }

    let sha256 = format!("{:x}", hasher.finalize());
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "external_climate_bmkg_noaa_completeness".into(),
        passed: oni_n > 0 && bmkg_villages_ok >= 5,
        rows_checked: observations.len() as i64,
        rows_failed: (MEMPAWAH_BMKG_VILLAGES.len() - bmkg_villages_ok) as i64,
        detail: json!({
            "feed_counts": counts,
            "bmkg_villages_ok": bmkg_villages_ok,
            "bmkg_villages_total": MEMPAWAH_BMKG_VILLAGES.len(),
        }),
    }];

    let spec = ExternalPersistSpec {
        activity_id: CLIMATE_ACTIVITY_ID,
        activity_name: "Sinkronisasi Otomatis Iklim El Nino (NOAA), Hujan Mempawah (Open-Meteo), & Cuaca 9 Kecamatan (BMKG)",
        arc_schedule: "Harian 07:15 WIB (BMKG 9 Kecamatan + Open-Meteo + NOAA ONI)",
        actor: ActorRecord {
            entity_id: "nat-bmkg".into(),
            display_name: "BMKG, NOAA CPC, & Open-Meteo (Iklim & Cuaca Agraria)".into(),
            tier: "nasional".into(),
            role: "otoritas_meteorologi_iklim".into(),
        },
        tier: GovernanceTier::Kabkot,
        source_format: SourceFormat::ApiJson,
        source_uri: "https://api.bmkg.go.id/publik/prakiraan-cuaca + https://www.cpc.ncep.noaa.gov/data/indices/oni.ascii.txt",
        sha256: &sha256,
        byte_size: total_bytes,
        ingestor_name: "external_climate_sync",
        artifact_metadata: json!({
            "feed_counts": counts,
            "bmkg_villages_ok": bmkg_villages_ok,
        }),
        watermark_key: "external:climate:mempawah_enso",
        watermark_family: "climate_bmkg_noaa",
        watermark_name: "Iklim ENSO NOAA + Curah Hujan Mempawah + Prakiraan BMKG 9 Kecamatan",
        check_method: "api_sha256_daily",
        lifecycle_class: "live_daily",
        max_stale_days: 3,
        next_action: "sin sync climate",
    };

    persist_external_observations(store, repo_root, &spec, observations, checks, dry_run).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_noaa_oni_and_bmkg_village_forecast_with_valid_iso_periods() {
        let oni_txt = " SEAS  YR   TOTAL   ANOM\n  ASO 2026  29.28   2.51\n  SON 2026  29.44   2.73\n";
        let oni = parse_noaa_oni_ascii(oni_txt, 2020);
        assert_eq!(oni.len(), 2);
        assert_eq!(oni[0].time_period, "2026-09");
        assert_eq!(oni[1].time_period, "2026-10");
        assert_eq!(oni[1].obs_value, Some(2.73));
        assert_eq!(oni[1].attributes["enso_phase"], json!("El Nino Kuat"));

        let bmkg = json!({
            "data": [{
                "cuaca": [[
                    {"local_datetime": "2026-12-08 11:00:00", "t": 31.0, "ws": 10.7, "tp": 2.4, "weather_desc": "Hujan Ringan"},
                    {"local_datetime": "2026-12-08 14:00:00", "t": 33.0, "ws": 12.1, "tp": 5.1, "weather_desc": "Hujan Sedang"}
                ]]
            }]
        });
        let rows = parse_bmkg_village_forecast(&bmkg, "61.02.01.1006", "Mempawah Hilir", "Kel. Tanjung");
        assert_eq!(rows.len(), 3);
        let rain = rows.iter().find(|r| r.indicator_id == "climate.bmkg_rain_forecast_mm").unwrap();
        assert_eq!(rain.time_period, "2026-12-08");
        assert_eq!(rain.obs_value, Some(7.5));
        assert_eq!(rain.ref_area_code, "61.02.01.1006");
    }
}
