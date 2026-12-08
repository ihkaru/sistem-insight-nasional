use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::error::SinResult;
use crate::store::CentralStore;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FxMonetaryHistory {
    pub fx_labels: Vec<String>,
    pub usdidr_monthly: Vec<Option<f64>>,
    pub sgdidr_monthly: Vec<Option<f64>>,
    pub mon_labels: Vec<String>,
    pub bi_rate_monthly: Vec<Option<f64>>,
    pub reer_monthly: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommoditiesHistory {
    pub labels: Vec<String>,
    pub palm_oil: Vec<Option<f64>>,
    pub aluminum: Vec<Option<f64>>,
    pub brent: Vec<Option<f64>>,
    pub rice: Vec<Option<f64>>,
    pub urea: Vec<Option<f64>>,
    pub rubber: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClimateHistory {
    pub enso_labels: Vec<String>,
    pub enso_oni: Vec<Option<f64>>,
    pub rain_labels: Vec<String>,
    pub mempawah_rain_mm: Vec<Option<f64>>,
    pub mempawah_temp_max_c: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AseanCountrySeries {
    pub country_iso3: String,
    pub country_name: String,
    pub highlight: bool,
    pub values: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AseanMultiYearHistory {
    pub years: Vec<String>,
    pub gdp_growth: Vec<AseanCountrySeries>,
    pub gdp_per_capita_ppp: Vec<AseanCountrySeries>,
    pub inflation_cpi: Vec<AseanCountrySeries>,
    pub unemployment: Vec<AseanCountrySeries>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalSignalsHistory {
    pub fx_monetary: FxMonetaryHistory,
    pub commodities: CommoditiesHistory,
    pub climate: ClimateHistory,
    pub asean: AseanMultiYearHistory,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn build_aligned(
    labels: &[String],
    source: &BTreeMap<String, f64>,
) -> Vec<Option<f64>> {
    labels.iter().map(|tp| source.get(tp).copied()).collect()
}

fn build_asean_metric(
    years: &[String],
    rows: &BTreeMap<String, BTreeMap<String, f64>>,
) -> Vec<AseanCountrySeries> {
    let order = [
        ("IDN", "Indonesia", true),
        ("MYS", "Malaysia", false),
        ("THA", "Thailand", false),
        ("VNM", "Vietnam", false),
        ("PHL", "Filipina", false),
    ];
    let mut out = Vec::new();
    for (iso, name, highlight) in order {
        if let Some(ymap) = rows.get(iso) {
            let values = years.iter().map(|y| ymap.get(y).copied()).collect();
            out.push(AseanCountrySeries {
                country_iso3: iso.to_string(),
                country_name: name.to_string(),
                highlight,
                values,
            });
        }
    }
    out
}

/// Menarik histori multi-tahun dari PostgreSQL `observations` untuk seluruh sinyal eksternal:
/// - Kurs USD/IDR & SGD/IDR bulanan rata-rata (2020–2026, dari 1.778 baris harian ECB)
/// - BI-Rate & Indeks REER bulanan (2015–2026, 12 tahun)
/// - 6 Komoditas Global bulanan (2015–2026, 12 tahun World Bank Pink Sheet)
/// - Iklim NOAA ENSO ONI (2010–2026, 17 tahun) & Hujan/Suhu Bulanan Mempawah (2018–2026, 9 tahun)
/// - Pembanding ASEAN-5 multi-tahun (2015–2025, 11 tahun World Bank WDI)
pub async fn load_external_signals_history_from_pg(
    store: &CentralStore,
) -> SinResult<ExternalSignalsHistory> {
    // 1. Monthly FX averages (`fx.usdidr_ecb_daily`, `fx.sgdidr_ecb_daily`)
    let fx_rows = sqlx::query(
        "SELECT indicator_id, LEFT(time_period, 7) AS ym, AVG(obs_value) AS avg_val
         FROM observations
         WHERE is_current = TRUE
           AND obs_value IS NOT NULL
           AND indicator_id IN ('fx.usdidr_ecb_daily', 'fx.sgdidr_ecb_daily')
           AND time_period >= '2020-01-01'
         GROUP BY indicator_id, LEFT(time_period, 7)
         ORDER BY ym ASC",
    )
    .fetch_all(store.pool())
    .await
    .unwrap_or_default();

    let mut fx_label_set = BTreeSet::new();
    let mut usdidr_map = BTreeMap::new();
    let mut sgdidr_map = BTreeMap::new();
    for r in fx_rows {
        let ind: String = r.try_get("indicator_id")?;
        let ym: String = r.try_get("ym")?;
        let val: f64 = r.try_get("avg_val")?;
        fx_label_set.insert(ym.clone());
        if ind == "fx.usdidr_ecb_daily" {
            usdidr_map.insert(ym, round2(val));
        } else {
            sgdidr_map.insert(ym, round2(val));
        }
    }
    let fx_labels: Vec<String> = fx_label_set.into_iter().collect();

    // 2. Monetary + Commodities + Climate monthly series in one indexed scan
    let monthly_rows = sqlx::query(
        "SELECT indicator_id, time_period, obs_value
         FROM observations
         WHERE is_current = TRUE
           AND obs_value IS NOT NULL
           AND indicator_id IN (
               'mon.bi_rate_pct', 'mon.reer_indonesia_index',
               'comm.palm_oil_usd_mt', 'comm.aluminum_usd_mt', 'comm.brent_crude_usd_bbl',
               'comm.rice_thai_5pct_usd_mt', 'comm.urea_usd_mt', 'comm.rubber_tsr20_usd_kg',
               'climate.enso_oni_anomaly', 'climate.mempawah_rain_mm_monthly',
               'climate.mempawah_temp_max_c_monthly'
           )
         ORDER BY time_period ASC, obs_id ASC",
    )
    .fetch_all(store.pool())
    .await
    .unwrap_or_default();

    let mut mon_label_set = BTreeSet::new();
    let mut bi_map = BTreeMap::new();
    let mut reer_map = BTreeMap::new();

    let mut comm_label_set = BTreeSet::new();
    let mut palm_map = BTreeMap::new();
    let mut alum_map = BTreeMap::new();
    let mut brent_map = BTreeMap::new();
    let mut rice_map = BTreeMap::new();
    let mut urea_map = BTreeMap::new();
    let mut rubber_map = BTreeMap::new();

    let mut enso_label_set = BTreeSet::new();
    let mut enso_map = BTreeMap::new();

    let mut rain_label_set = BTreeSet::new();
    let mut rain_map = BTreeMap::new();
    let mut temp_map = BTreeMap::new();

    for r in monthly_rows {
        let ind: String = r.try_get("indicator_id")?;
        let tp: String = r.try_get("time_period")?;
        let val: f64 = round2(r.try_get::<f64, _>("obs_value")?);
        match ind.as_str() {
            "mon.bi_rate_pct" => {
                mon_label_set.insert(tp.clone());
                bi_map.insert(tp, val);
            }
            "mon.reer_indonesia_index" => {
                mon_label_set.insert(tp.clone());
                reer_map.insert(tp, val);
            }
            "comm.palm_oil_usd_mt" => {
                comm_label_set.insert(tp.clone());
                palm_map.insert(tp, val);
            }
            "comm.aluminum_usd_mt" => {
                comm_label_set.insert(tp.clone());
                alum_map.insert(tp, val);
            }
            "comm.brent_crude_usd_bbl" => {
                comm_label_set.insert(tp.clone());
                brent_map.insert(tp, val);
            }
            "comm.rice_thai_5pct_usd_mt" => {
                comm_label_set.insert(tp.clone());
                rice_map.insert(tp, val);
            }
            "comm.urea_usd_mt" => {
                comm_label_set.insert(tp.clone());
                urea_map.insert(tp, val);
            }
            "comm.rubber_tsr20_usd_kg" => {
                comm_label_set.insert(tp.clone());
                rubber_map.insert(tp, val);
            }
            "climate.enso_oni_anomaly" => {
                enso_label_set.insert(tp.clone());
                enso_map.insert(tp, val);
            }
            "climate.mempawah_rain_mm_monthly" => {
                rain_label_set.insert(tp.clone());
                rain_map.insert(tp, val);
            }
            "climate.mempawah_temp_max_c_monthly" => {
                rain_label_set.insert(tp.clone());
                temp_map.insert(tp, val);
            }
            _ => {}
        }
    }

    let mon_labels: Vec<String> = mon_label_set.into_iter().collect();
    let comm_labels: Vec<String> = comm_label_set.into_iter().collect();
    let enso_labels: Vec<String> = enso_label_set.into_iter().collect();
    let rain_labels: Vec<String> = rain_label_set.into_iter().collect();

    // 3. ASEAN-5 11-year WDI comparison (`2015..2025`)
    let wb_rows = sqlx::query(
        "SELECT indicator_id, dimensions->>'country_iso3' AS iso3, time_period, obs_value
         FROM observations
         WHERE is_current = TRUE
           AND obs_value IS NOT NULL
           AND indicator_id IN (
               'wb.gdp_growth_pct', 'wb.gdp_per_capita_ppp_usd',
               'wb.inflation_cpi_pct', 'wb.unemployment_pct'
           )
         ORDER BY time_period ASC, obs_id ASC",
    )
    .fetch_all(store.pool())
    .await
    .unwrap_or_default();

    let mut wb_year_set = BTreeSet::new();
    let mut wb_gdp: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
    let mut wb_ppp: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
    let mut wb_inf: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
    let mut wb_unemp: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();

    for r in wb_rows {
        let ind: String = r.try_get("indicator_id")?;
        let iso: String = r.try_get::<Option<String>, _>("iso3")?.unwrap_or_default();
        if iso.is_empty() {
            continue;
        }
        let yr: String = r.try_get("time_period")?;
        let val: f64 = round2(r.try_get::<f64, _>("obs_value")?);
        wb_year_set.insert(yr.clone());
        let bucket = match ind.as_str() {
            "wb.gdp_growth_pct" => &mut wb_gdp,
            "wb.gdp_per_capita_ppp_usd" => &mut wb_ppp,
            "wb.inflation_cpi_pct" => &mut wb_inf,
            "wb.unemployment_pct" => &mut wb_unemp,
            _ => continue,
        };
        bucket.entry(iso).or_default().insert(yr, val);
    }
    let asean_years: Vec<String> = wb_year_set.into_iter().collect();

    Ok(ExternalSignalsHistory {
        fx_monetary: FxMonetaryHistory {
            usdidr_monthly: build_aligned(&fx_labels, &usdidr_map),
            sgdidr_monthly: build_aligned(&fx_labels, &sgdidr_map),
            fx_labels,
            bi_rate_monthly: build_aligned(&mon_labels, &bi_map),
            reer_monthly: build_aligned(&mon_labels, &reer_map),
            mon_labels,
        },
        commodities: CommoditiesHistory {
            palm_oil: build_aligned(&comm_labels, &palm_map),
            aluminum: build_aligned(&comm_labels, &alum_map),
            brent: build_aligned(&comm_labels, &brent_map),
            rice: build_aligned(&comm_labels, &rice_map),
            urea: build_aligned(&comm_labels, &urea_map),
            rubber: build_aligned(&comm_labels, &rubber_map),
            labels: comm_labels,
        },
        climate: ClimateHistory {
            enso_oni: build_aligned(&enso_labels, &enso_map),
            enso_labels,
            mempawah_rain_mm: build_aligned(&rain_labels, &rain_map),
            mempawah_temp_max_c: build_aligned(&rain_labels, &temp_map),
            rain_labels,
        },
        asean: AseanMultiYearHistory {
            gdp_growth: build_asean_metric(&asean_years, &wb_gdp),
            gdp_per_capita_ppp: build_asean_metric(&asean_years, &wb_ppp),
            inflation_cpi: build_asean_metric(&asean_years, &wb_inf),
            unemployment: build_asean_metric(&asean_years, &wb_unemp),
            years: asean_years,
        },
    })
}
