use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::Row;

use crate::error::SinResult;
use crate::store::CentralStore;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WelfarePressureCard {
    pub id: String,
    pub category: String,
    pub label: String,
    pub value: String,
    pub period: String,
    pub tone: String,
    pub impact_on_warga: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BmkgKecamatanForecastRow {
    pub adm4_code: String,
    pub kecamatan: String,
    pub desa_sampel: String,
    pub forecast_period: String,
    pub rain_max_mm: f64,
    pub temp_max_c: f64,
    pub wind_max_kmh: f64,
    pub status_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WelfareExternalPressureLive {
    pub total_rows_analyzed: i64,
    pub cost_of_living_cards: Vec<WelfarePressureCard>,
    pub farmer_income_cards: Vec<WelfarePressureCard>,
    pub climate_warning_cards: Vec<WelfarePressureCard>,
    pub bmkg_kecamatan_forecasts: Vec<BmkgKecamatanForecastRow>,
    pub meter2_summary_value: Option<String>,
    pub meter2_summary_period: Option<String>,
    pub meter2_summary_note: Option<String>,
    pub meter6_summary_value: Option<String>,
    pub meter6_summary_period: Option<String>,
    pub meter6_summary_note: Option<String>,
}

fn fmt_id_dec(val: f64, decimals: usize) -> String {
    let raw = format!("{val:.decimals$}");
    let mut parts = raw.split('.');
    let int_part = parts.next().unwrap_or("0");
    let dec_part = parts.next();
    let (sign, digits) = if let Some(rest) = int_part.strip_prefix('-') {
        ("-", rest)
    } else {
        ("", int_part)
    };
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (idx, ch) in digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    let int_fmt: String = grouped.chars().rev().collect();
    match dec_part {
        Some(d) if !d.is_empty() => format!("{sign}{int_fmt},{d}"),
        _ => format!("{sign}{int_fmt}"),
    }
}

pub(crate) fn classify_bmkg_weather_status(rain_mm: f64, wind_kmh: f64, temp_c: f64) -> &'static str {
    if rain_mm >= 35.0 || wind_kmh >= 25.0 {
        "Waspada Hujan/Angin"
    } else if rain_mm >= 10.0 {
        "Hujan Sedang"
    } else if temp_c >= 34.0 {
        "Panas Terik"
    } else {
        "Relatif Kondusif"
    }
}

/// Live PostgreSQL query connecting macro FX/BI-Rate, global food/fertilizer/farmer commodities,
/// NOAA ENSO, Open-Meteo rainfall, & BMKG 9-kecamatan forecasts directly to Mempawah household welfare.
pub async fn query_welfare_external_pressure_live(
    store: &CentralStore,
) -> SinResult<Option<WelfareExternalPressureLive>> {
    let total_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM observations
         WHERE is_current = TRUE
           AND (
             indicator_id LIKE 'fx.%'
             OR indicator_id LIKE 'mon.%'
             OR indicator_id LIKE 'comm.%'
             OR indicator_id LIKE 'climate.%'
           )",
    )
    .fetch_one(store.pool())
    .await
    .unwrap_or(0);

    if total_rows == 0 {
        return Ok(None);
    }

    let latest_rows = sqlx::query(
        "SELECT DISTINCT ON (indicator_id)
                indicator_id, time_period, obs_value, attributes
         FROM observations
         WHERE is_current = TRUE
           AND obs_value IS NOT NULL
           AND indicator_id IN (
             'fx.usdidr_ecb_daily',
             'mon.bi_rate_pct',
             'comm.rice_thai_5pct_usd_mt',
             'comm.urea_usd_mt',
             'comm.brent_crude_usd_bbl',
             'comm.palm_oil_usd_mt',
             'comm.rubber_tsr20_usd_kg',
             'climate.enso_oni_anomaly',
             'climate.mempawah_rain_mm_monthly',
             'climate.mempawah_temp_max_c_monthly'
           )
         ORDER BY indicator_id, time_period DESC",
    )
    .fetch_all(store.pool())
    .await
    .unwrap_or_default();

    let mut latest: BTreeMap<String, (String, f64, Value)> = BTreeMap::new();
    for r in latest_rows {
        let ind: String = r.try_get("indicator_id").unwrap_or_default();
        let tp: String = r.try_get("time_period").unwrap_or_default();
        let val: f64 = r.try_get("obs_value").unwrap_or(0.0);
        let attrs: Value = r.try_get("attributes").unwrap_or(Value::Null);
        latest.insert(ind, (tp, val, attrs));
    }

    let mut cost_of_living_cards = Vec::new();
    if let Some((tp, val, _)) = latest.get("fx.usdidr_ecb_daily") {
        cost_of_living_cards.push(WelfarePressureCard {
            id: "wp-usdidr".into(),
            category: "Biaya Impor Pangan".into(),
            label: "Nilai Tukar Rupiah (USD/IDR)".into(),
            value: format!("Rp{}", fmt_id_dec(*val, 0)),
            period: tp.clone(),
            tone: if *val >= 16_500.0 { "warn" } else { "neutral" }.into(),
            impact_on_warga: "Pelemahan Rupiah menaikkan harga pangan impor (kedelai, gandum, pakan ternak) dan biaya logistik pasar di Mempawah.".into(),
            source: "ECB via Frankfurter API — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest.get("comm.rice_thai_5pct_usd_mt") {
        cost_of_living_cards.push(WelfarePressureCard {
            id: "wp-rice".into(),
            category: "Pangan Pokok Dunia".into(),
            label: "Beras Dunia (Thai 5%)".into(),
            value: format!("${}/ton", fmt_id_dec(*val, 1)),
            period: tp.clone(),
            tone: if *val >= 550.0 { "warn" } else { "neutral" }.into(),
            impact_on_warga: "Acuan harga beras regional yang menekan harga pasar lokal ketika pasokan beras daerah menyusut.".into(),
            source: "World Bank Pink Sheet — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest.get("comm.urea_usd_mt") {
        cost_of_living_cards.push(WelfarePressureCard {
            id: "wp-urea".into(),
            category: "Biaya Tanam Petani".into(),
            label: "Pupuk Urea Global".into(),
            value: format!("${}/ton", fmt_id_dec(*val, 1)),
            period: tp.clone(),
            tone: if *val >= 380.0 { "warn" } else { "neutral" }.into(),
            impact_on_warga: "Menentukan biaya produksi petani padi dan pekebun rakyat di Mempawah serta beban subsidi pupuk.".into(),
            source: "World Bank Pink Sheet — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest.get("comm.brent_crude_usd_bbl") {
        cost_of_living_cards.push(WelfarePressureCard {
            id: "wp-brent".into(),
            category: "Ongkos Angkut & BBM".into(),
            label: "Minyak Mentah Brent".into(),
            value: format!("${}/barel", fmt_id_dec(*val, 1)),
            period: tp.clone(),
            tone: if *val >= 90.0 { "warn" } else { "neutral" }.into(),
            impact_on_warga: "Minyak di atas $90/barel menekan biaya solar nelayan, angkutan sayur/ikan, dan ruang subsidi energi.".into(),
            source: "World Bank Pink Sheet — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest.get("mon.bi_rate_pct") {
        cost_of_living_cards.push(WelfarePressureCard {
            id: "wp-birate".into(),
            category: "Bunga Kredit Warga".into(),
            label: "Suku Bunga Acuan (BI-Rate)".into(),
            value: format!("{}%", fmt_id_dec(*val, 2)),
            period: tp.clone(),
            tone: if *val >= 6.0 { "warn" } else { "neutral" }.into(),
            impact_on_warga: "Bunga tinggi menahan cicilan KPR, kredit kendaraan, dan modal kerja UMKM di luar skema KUR bersubsidi.".into(),
            source: "Bank Indonesia via BIS SDMX — PostgreSQL Live".into(),
        });
    }

    let mut farmer_income_cards = Vec::new();
    if let Some((tp, val, _)) = latest.get("comm.palm_oil_usd_mt") {
        farmer_income_cards.push(WelfarePressureCard {
            id: "wp-cpo".into(),
            category: "Pendapatan Pekebun".into(),
            label: "Minyak Sawit Dunia (CPO)".into(),
            value: format!("${}/ton", fmt_id_dec(*val, 1)),
            period: tp.clone(),
            tone: "ok".into(),
            impact_on_warga: "Harga CPO kuat menopang harga TBS petani sawit Kalbar & Mempawah, namun perlu dijaga agar minyak goreng lokal tetap terjangkau.".into(),
            source: "World Bank Pink Sheet — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest.get("comm.rubber_tsr20_usd_kg") {
        farmer_income_cards.push(WelfarePressureCard {
            id: "wp-rubber".into(),
            category: "Pendapatan Pekebun".into(),
            label: "Karet Alam Dunia (TSR20)".into(),
            value: format!("${}/kg", fmt_id_dec(*val, 2)),
            period: tp.clone(),
            tone: "neutral".into(),
            impact_on_warga: "Menentukan daya beli langsung pekebun karet rakyat di kecamatan pedalaman seperti Toho, Sadaniang, dan Anjongan.".into(),
            source: "World Bank Pink Sheet — PostgreSQL Live".into(),
        });
    }

    let mut climate_warning_cards = Vec::new();
    let mut enso_short: Option<(String, String)> = None;
    if let Some((tp, val, attrs)) = latest.get("climate.enso_oni_anomaly") {
        let phase = attrs
            .get("enso_phase")
            .and_then(Value::as_str)
            .unwrap_or("Terpantau");
        let val_str = format!("{}{} °C", if *val >= 0.0 { "+" } else { "" }, fmt_id_dec(*val, 2));
        enso_short = Some((format!("{phase} ({val_str})"), tp.clone()));
        climate_warning_cards.push(WelfarePressureCard {
            id: "wp-enso".into(),
            category: "Risiko Panen & Gambut".into(),
            label: format!("Anomali Iklim ENSO ({phase})"),
            value: val_str,
            period: tp.clone(),
            tone: if val.abs() >= 1.5 { "alert" } else if val.abs() >= 0.5 { "warn" } else { "neutral" }.into(),
            impact_on_warga: "Anomali kuat meningkatkan risiko kekeringan lahan gambut, gagal panen padi, dan lonjakan harga beras serta cabai di pasar lokal.".into(),
            source: "NOAA Climate Prediction Center (ONI) — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest.get("climate.mempawah_rain_mm_monthly") {
        climate_warning_cards.push(WelfarePressureCard {
            id: "wp-rain".into(),
            category: "Hujan Kab. Mempawah".into(),
            label: "Curah Hujan Bulanan Mempawah".into(),
            value: format!("{} mm", fmt_id_dec(*val, 1)),
            period: tp.clone(),
            tone: if *val >= 300.0 || *val <= 60.0 { "warn" } else { "neutral" }.into(),
            impact_on_warga: "Rekam hujan bulanan ERA5 untuk memantau risiko banjir rob pesisir serta jadwal tanam petani.".into(),
            source: "Open-Meteo ERA5 Historical Archive — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest.get("climate.mempawah_temp_max_c_monthly") {
        climate_warning_cards.push(WelfarePressureCard {
            id: "wp-temp".into(),
            category: "Suhu Puncak Mempawah".into(),
            label: "Suhu Maksimum Bulanan Mempawah".into(),
            value: format!("{} °C", fmt_id_dec(*val, 1)),
            period: tp.clone(),
            tone: if *val >= 34.0 { "warn" } else { "neutral" }.into(),
            impact_on_warga: "Suhu puncak tinggi mengeringkan lahan pertanian tadah hujan dan mempercepat pembusukan pascapanen hortikultura.".into(),
            source: "Open-Meteo ERA5 Historical Archive — PostgreSQL Live".into(),
        });
    }

    // 9-Kecamatan BMKG 3-day forecast table (latest available 3-day window per kecamatan)
    let bmkg_rows = sqlx::query(
        "SELECT ref_area_code,
                COALESCE(MAX(dimensions->>'kecamatan'), ref_area_code) AS kec_name,
                COALESCE(MAX(dimensions->>'desa'), '') AS desa_name,
                MIN(time_period) AS min_day,
                MAX(time_period) AS max_day,
                COALESCE(MAX(obs_value) FILTER (WHERE indicator_id = 'climate.bmkg_rain_forecast_mm'), 0) AS max_rain,
                COALESCE(MAX(obs_value) FILTER (WHERE indicator_id = 'climate.bmkg_temp_max_c'), 0) AS max_temp,
                COALESCE(MAX(obs_value) FILTER (WHERE indicator_id = 'climate.bmkg_wind_max_kmh'), 0) AS max_wind
         FROM observations
         WHERE is_current = TRUE
           AND indicator_id IN ('climate.bmkg_rain_forecast_mm', 'climate.bmkg_temp_max_c', 'climate.bmkg_wind_max_kmh')
           AND time_period >= to_char(
             (
               SELECT COALESCE(MAX(time_period), to_char(CURRENT_DATE, 'YYYY-MM-DD'))
               FROM observations
               WHERE is_current = TRUE AND indicator_id = 'climate.bmkg_rain_forecast_mm'
             )::date - INTERVAL '2 days',
             'YYYY-MM-DD'
           )
         GROUP BY ref_area_code
         ORDER BY max_rain DESC, kec_name ASC",
    )
    .fetch_all(store.pool())
    .await
    .unwrap_or_default();

    let mut bmkg_kecamatan_forecasts = Vec::new();
    let mut peak_wind = 0.0f64;
    let mut peak_temp = 0.0f64;
    let mut peak_rain = 0.0f64;
    let mut latest_bmkg_day = String::new();
    for r in bmkg_rows {
        let adm4: String = r.try_get("ref_area_code").unwrap_or_default();
        let kec: String = r.try_get("kec_name").unwrap_or_default();
        let desa: String = r.try_get("desa_name").unwrap_or_default();
        let min_day: String = r.try_get("min_day").unwrap_or_default();
        let max_day: String = r.try_get("max_day").unwrap_or_default();
        let rain: f64 = r.try_get("max_rain").unwrap_or(0.0);
        let temp: f64 = r.try_get("max_temp").unwrap_or(0.0);
        let wind: f64 = r.try_get("max_wind").unwrap_or(0.0);
        if wind > peak_wind { peak_wind = wind; }
        if temp > peak_temp { peak_temp = temp; }
        if rain > peak_rain { peak_rain = rain; }
        if max_day > latest_bmkg_day { latest_bmkg_day = max_day.clone(); }
        let period_lbl = if min_day == max_day { max_day } else { format!("{min_day} s.d. {max_day}") };
        bmkg_kecamatan_forecasts.push(BmkgKecamatanForecastRow {
            adm4_code: adm4,
            kecamatan: kec,
            desa_sampel: desa,
            forecast_period: period_lbl,
            rain_max_mm: (rain * 10.0).round() / 10.0,
            temp_max_c: (temp * 10.0).round() / 10.0,
            wind_max_kmh: (wind * 10.0).round() / 10.0,
            status_label: classify_bmkg_weather_status(rain, wind, temp).into(),
        });
    }

    let meter2_summary_value = match (latest.get("fx.usdidr_ecb_daily"), latest.get("comm.rice_thai_5pct_usd_mt")) {
        (Some((_, fx, _)), Some((_, rice, _))) => Some(format!(
            "Rp{}/USD · Beras ${}/t",
            fmt_id_dec(*fx, 0),
            fmt_id_dec(*rice, 0)
        )),
        (Some((_, fx, _)), None) => Some(format!("Rp{}/USD", fmt_id_dec(*fx, 0))),
        _ => None,
    };
    let meter2_summary_period = latest
        .get("fx.usdidr_ecb_daily")
        .map(|(tp, _, _)| tp.clone());
    let meter2_summary_note = meter2_summary_value.as_ref().map(|_| {
        let bi_str = latest
            .get("mon.bi_rate_pct")
            .map(|(_, v, _)| format!("{}%", fmt_id_dec(*v, 2)))
            .unwrap_or_else(|| "-".into());
        let urea_str = latest
            .get("comm.urea_usd_mt")
            .map(|(_, v, _)| format!("${}/t", fmt_id_dec(*v, 0)))
            .unwrap_or_else(|| "-".into());
        format!("Live PostgreSQL: BI-Rate {bi_str}, Pupuk Urea global {urea_str}; menjadi penggerak langsung harga pangan impor dan ongkos tanam petani.")
    });

    let (meter6_summary_value, meter6_summary_period, meter6_summary_note) =
        if !bmkg_kecamatan_forecasts.is_empty() || enso_short.is_some() {
            let enso_txt = enso_short
                .as_ref()
                .map(|(s, _)| s.as_str())
                .unwrap_or("Terpantau");
            let val = if !bmkg_kecamatan_forecasts.is_empty() {
                format!(
                    "ENSO {enso_txt} · Maks {}°C",
                    fmt_id_dec(peak_temp, 0)
                )
            } else {
                format!("ENSO {enso_txt}")
            };
            let period = if !latest_bmkg_day.is_empty() {
                format!("s.d. {latest_bmkg_day}")
            } else {
                enso_short.as_ref().map(|(_, p)| p.clone()).unwrap_or_else(|| "Terkini".into())
            };
            let note = format!(
                "Live PostgreSQL ({} kecamatan BMKG): puncak hujan {} mm/hari & angin {} km/jam — acuan dini nelayan pesisir dan petani padi.",
                bmkg_kecamatan_forecasts.len(),
                fmt_id_dec(peak_rain, 1),
                fmt_id_dec(peak_wind, 1),
            );
            (Some(val), Some(period), Some(note))
        } else {
            (None, None, None)
        };

    Ok(Some(WelfareExternalPressureLive {
        total_rows_analyzed: total_rows,
        cost_of_living_cards,
        farmer_income_cards,
        climate_warning_cards,
        bmkg_kecamatan_forecasts,
        meter2_summary_value,
        meter2_summary_period,
        meter2_summary_note,
        meter6_summary_value,
        meter6_summary_period,
        meter6_summary_note,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_bmkg_weather_status_deterministically() {
        assert_eq!(classify_bmkg_weather_status(40.0, 12.0, 31.0), "Waspada Hujan/Angin");
        assert_eq!(classify_bmkg_weather_status(5.0, 28.0, 31.0), "Waspada Hujan/Angin");
        assert_eq!(classify_bmkg_weather_status(15.0, 10.0, 30.0), "Hujan Sedang");
        assert_eq!(classify_bmkg_weather_status(2.0, 10.0, 35.0), "Panas Terik");
        assert_eq!(classify_bmkg_weather_status(2.0, 10.0, 31.0), "Relatif Kondusif");
    }
}
