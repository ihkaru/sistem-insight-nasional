use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::error::{SinError, SinResult};
use crate::store::CentralStore;

pub const GROWTH_QUALITY_SNAPSHOT_REL: &str =
    "docs/references/01-nasional/snapshot-data/growth-quality-indonesia-mempawah.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrowthQualityThesis {
    pub kicker: String,
    pub title: String,
    pub summary: String,
    pub key_principle: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralRuleCard {
    pub id: String,
    pub code: String,
    pub title: String,
    pub mechanism: String,
    pub indonesia_proof: String,
    pub mempawah_proof: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiscalLeakStage {
    pub id: String,
    pub stage: String,
    pub assumption: String,
    pub reality: String,
    pub indonesia_evidence: String,
    pub mempawah_evidence: String,
    pub severity: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransmissionChannelCard {
    pub id: String,
    pub name: String,
    pub speed_badge: String,
    pub tone: String,
    pub how_it_works: String,
    pub why_it_works: String,
    pub indonesia_status: String,
    pub mempawah_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrowthQualityKpi {
    pub label: String,
    pub value: String,
    pub period: String,
    pub tone: String,
    pub note: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrowthConsumptionPoint {
    pub period: String,
    pub gdp_growth_pct: f64,
    pub pkrt_growth_pct: f64,
    pub pkrt_share_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NationalFiscalSpacePoint {
    pub year: String,
    pub tax_ratio_pct: f64,
    pub deficit_pct_gdp: f64,
    pub debt_ratio_pct_gdp: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NationalFiscalLeakagePoint {
    pub year: String,
    pub tax_expenditure_t: f64,
    pub debt_interest_t: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalApbdStructurePoint {
    pub year: String,
    pub pendapatan_miliar_rp: f64,
    pub pad_share_pct: f64,
    pub tkdd_share_pct: f64,
    pub pegawai_share_pct: f64,
    pub modal_share_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaborWelfarePoint {
    pub year: String,
    pub informal_pct: Option<f64>,
    pub poverty_p0_pct: f64,
    pub tpt_pct: Option<f64>,
    pub gini: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndonesiaGrowthQuality {
    pub scope_id: String,
    pub scope_name: String,
    pub subtitle: String,
    pub verdict_status: String,
    pub verdict_badge: String,
    pub verdict_title: String,
    pub verdict_summary: String,
    pub kpis: Vec<GrowthQualityKpi>,
    pub growth_vs_consumption: Vec<GrowthConsumptionPoint>,
    pub fiscal_space_series: Vec<NationalFiscalSpacePoint>,
    pub fiscal_leakage_triliun: Vec<NationalFiscalLeakagePoint>,
    pub labor_welfare_series: Vec<LaborWelfarePoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MempawahGrowthQuality {
    pub scope_id: String,
    pub scope_name: String,
    pub subtitle: String,
    pub verdict_status: String,
    pub verdict_badge: String,
    pub verdict_title: String,
    pub verdict_summary: String,
    pub kpis: Vec<GrowthQualityKpi>,
    pub growth_vs_consumption: Vec<GrowthConsumptionPoint>,
    pub apbd_structure_series: Vec<LocalApbdStructurePoint>,
    pub labor_welfare_series: Vec<LaborWelfarePoint>,
    pub local_countermeasures: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalSignalCard {
    pub id: String,
    pub category: String,
    pub label: String,
    pub value: String,
    pub period: String,
    pub tone: String,
    pub relevance: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AseanTaxPeerRow {
    pub country_iso3: String,
    pub country_name: String,
    pub year: String,
    pub tax_ratio_pct: f64,
    pub gdp_growth_pct: Option<f64>,
    pub highlight: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalSignalsLive {
    pub total_external_rows: i64,
    pub fx_monetary_cards: Vec<ExternalSignalCard>,
    pub commodity_cards: Vec<ExternalSignalCard>,
    pub climate_cards: Vec<ExternalSignalCard>,
    pub asean_tax_peers: Vec<AseanTaxPeerRow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<crate::ExternalSignalsHistory>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrowthQualityReport {
    pub schema_version: String,
    pub generated_date: String,
    #[serde(default = "default_source_mode")]
    pub data_source_mode: String,
    #[serde(default)]
    pub pg_rows_hydrated: usize,
    pub core_thesis: GrowthQualityThesis,
    pub four_structural_rules: Vec<StructuralRuleCard>,
    pub four_fiscal_leaks: Vec<FiscalLeakStage>,
    pub two_channels: Vec<TransmissionChannelCard>,
    pub indonesia: IndonesiaGrowthQuality,
    pub mempawah: MempawahGrowthQuality,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_signals: Option<ExternalSignalsLive>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macro_targets_2030: Option<crate::MacroTargetTrackerReport>,
}

fn default_source_mode() -> String {
    "snapshot_offline_fallback".to_string()
}

pub fn load_growth_quality_report(repo_root: &Path) -> SinResult<GrowthQualityReport> {
    let path = repo_root.join(GROWTH_QUALITY_SNAPSHOT_REL);
    let raw = fs::read_to_string(&path).map_err(|e| {
        SinError::NotFound(format!(
            "gagal membaca snapshot kualitas pertumbuhan {}: {e}",
            path.display()
        ))
    })?;
    serde_json::from_str::<GrowthQualityReport>(&raw).map_err(|e| SinError::Parse {
        format: "growth_quality_json".into(),
        message: e.to_string(),
    })
}

/// PostgreSQL-First live loader (`INV-PG-FIRST`): queries verified national (`0000`) and
/// Mempawah (`6104`) numeric observations directly from PostgreSQL `observations` and hydrates
/// the GrowthQualityReport, keeping static JSON solely for qualitative structural narrative &
/// offline unit test fallback.
pub async fn load_growth_quality_report_live(
    repo_root: &Path,
    store: Option<&CentralStore>,
) -> SinResult<GrowthQualityReport> {
    let mut report = load_growth_quality_report(repo_root)?;
    if let Ok(targets) = crate::load_mempawah_macro_targets_live(repo_root, store).await {
        report.macro_targets_2030 = Some(targets);
    }
    let Some(st) = store else {
        return Ok(report);
    };

    let rows = match sqlx::query(
        "SELECT indicator_id, ref_area_code, time_period, obs_value
         FROM observations
         WHERE is_current = TRUE
           AND obs_value IS NOT NULL
           AND (
             (ref_area_code = '0000' AND indicator_id LIKE 'nat.%')
             OR (ref_area_code = '6104' AND indicator_id IN (
                 'bps.miskin_persen', 'bps.tpt', 'bps.gini',
                 'bps.sakernas_informal_pct', 'bps.lpe',
                 'djpk.apbd.pendapatan_realisasi', 'djpk.apbd.pad_kemandirian_pct',
                 'djpk.apbd.tkdd_realisasi', 'djpk.apbd.belanja_pegawai_share_pct',
                 'djpk.apbd.belanja_modal_share_pct'
             ))
           )
         ORDER BY time_period ASC, valid_from ASC, obs_id ASC",
    )
    .fetch_all(st.pool())
    .await
    {
        Ok(r) => r,
        Err(_) => return Ok(report),
    };

    if rows.is_empty() {
        return Ok(report);
    }

    let mut nat_map: BTreeMap<(String, String), f64> = BTreeMap::new();
    let mut mpw_map: BTreeMap<(String, String), f64> = BTreeMap::new();
    for r in &rows {
        let ind: String = r.try_get("indicator_id")?;
        let area: String = r.try_get("ref_area_code")?;
        let tp: String = r.try_get("time_period")?;
        let val: f64 = r.try_get("obs_value")?;
        if area == "0000" {
            nat_map.insert((ind, tp), val);
        } else if area == "6104" {
            mpw_map.insert((ind, tp), val);
        }
    }

    let mut hydrated = 0usize;
    for pt in &mut report.indonesia.growth_vs_consumption {
        if let Some(&v) = nat_map.get(&("nat.pdb_yoy_pct".into(), pt.period.clone())) {
            pt.gdp_growth_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.pkrt_yoy_pct".into(), pt.period.clone())) {
            pt.pkrt_growth_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.pkrt_share_pct".into(), pt.period.clone())) {
            pt.pkrt_share_pct = v;
            hydrated += 1;
        }
    }
    for pt in &mut report.indonesia.fiscal_space_series {
        if let Some(&v) = nat_map.get(&("nat.apbn_tax_ratio_pct".into(), pt.year.clone())) {
            pt.tax_ratio_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.apbn_deficit_pct_gdp".into(), pt.year.clone())) {
            pt.deficit_pct_gdp = v;
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.apbn_debt_ratio_pct_gdp".into(), pt.year.clone())) {
            pt.debt_ratio_pct_gdp = v;
            hydrated += 1;
        }
    }
    for pt in &mut report.indonesia.fiscal_leakage_triliun {
        if let Some(&v) = nat_map.get(&("nat.apbn_tax_expenditure_t".into(), pt.year.clone())) {
            pt.tax_expenditure_t = v;
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.apbn_debt_interest_t".into(), pt.year.clone())) {
            pt.debt_interest_t = Some(v);
            hydrated += 1;
        }
    }
    for pt in &mut report.indonesia.labor_welfare_series {
        if let Some(&v) = nat_map.get(&("nat.informal_pct".into(), pt.year.clone())) {
            pt.informal_pct = Some(v);
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.poverty_p0_pct".into(), pt.year.clone())) {
            pt.poverty_p0_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.tpt_pct".into(), pt.year.clone())) {
            pt.tpt_pct = Some(v);
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.gini".into(), pt.year.clone())) {
            pt.gini = Some(v);
            hydrated += 1;
        }
    }
    for pt in &mut report.mempawah.growth_vs_consumption {
        if let Some(&v) = mpw_map.get(&("bps.lpe".into(), pt.period.clone())) {
            pt.gdp_growth_pct = v;
            hydrated += 1;
        }
    }
    for pt in &mut report.mempawah.apbd_structure_series {
        let yr = pt.year.trim_end_matches('*').to_string();
        if let Some(&v) = mpw_map.get(&("djpk.apbd.pendapatan_realisasi".into(), yr.clone())) {
            pt.pendapatan_miliar_rp = ((v / 1_000_000_000.0) * 10.0).round() / 10.0;
            hydrated += 1;
            if let Some(&tkdd) = mpw_map.get(&("djpk.apbd.tkdd_realisasi".into(), yr.clone())) {
                if v > 0.0 {
                    pt.tkdd_share_pct = ((tkdd / v) * 10_000.0).round() / 100.0;
                    hydrated += 1;
                }
            }
        }
        if let Some(&v) = mpw_map.get(&("djpk.apbd.pad_kemandirian_pct".into(), yr.clone())) {
            pt.pad_share_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = mpw_map.get(&("djpk.apbd.belanja_pegawai_share_pct".into(), yr.clone())) {
            pt.pegawai_share_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = mpw_map.get(&("djpk.apbd.belanja_modal_share_pct".into(), yr.clone())) {
            pt.modal_share_pct = v;
            hydrated += 1;
        }
    }
    // Append realisasi berjalan 2026* langsung dari PostgreSQL DJPK jika tersedia
    if !report.mempawah.apbd_structure_series.iter().any(|p| p.year.starts_with("2026")) {
        if let (Some(&pend), Some(&pad), Some(&peg), Some(&mod_s)) = (
            mpw_map.get(&("djpk.apbd.pendapatan_realisasi".into(), "2026".into())),
            mpw_map.get(&("djpk.apbd.pad_kemandirian_pct".into(), "2026".into())),
            mpw_map.get(&("djpk.apbd.belanja_pegawai_share_pct".into(), "2026".into())),
            mpw_map.get(&("djpk.apbd.belanja_modal_share_pct".into(), "2026".into())),
        ) {
            let tkdd_pct = mpw_map
                .get(&("djpk.apbd.tkdd_realisasi".into(), "2026".into()))
                .map(|&t| if pend > 0.0 { ((t / pend) * 10_000.0).round() / 100.0 } else { 0.0 })
                .unwrap_or(0.0);
            report.mempawah.apbd_structure_series.push(LocalApbdStructurePoint {
                year: "2026*".into(),
                pendapatan_miliar_rp: ((pend / 1_000_000_000.0) * 10.0).round() / 10.0,
                pad_share_pct: pad,
                tkdd_share_pct: tkdd_pct,
                pegawai_share_pct: peg,
                modal_share_pct: mod_s,
            });
            hydrated += 4;
        }
    }
    for pt in &mut report.mempawah.labor_welfare_series {
        if let Some(&v) = mpw_map.get(&("bps.miskin_persen".into(), pt.year.clone())) {
            pt.poverty_p0_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = mpw_map.get(&("bps.tpt".into(), pt.year.clone())) {
            pt.tpt_pct = Some(v);
            hydrated += 1;
        }
        if let Some(&v) = mpw_map.get(&("bps.gini".into(), pt.year.clone())) {
            pt.gini = Some(v);
            hydrated += 1;
        }
        if let Some(&v) = mpw_map.get(&("bps.sakernas_informal_pct".into(), pt.year.clone())) {
            pt.informal_pct = Some(v);
            hydrated += 1;
        }
    }

    if let Ok(Some(ext)) = load_external_signals_from_pg(st, &nat_map).await {
        hydrated += ext.fx_monetary_cards.len()
            + ext.commodity_cards.len()
            + ext.climate_cards.len()
            + ext.asean_tax_peers.len();
        if let Some(ref h) = ext.history {
            hydrated += h.fx_monetary.fx_labels.len()
                + h.commodities.labels.len()
                + h.climate.enso_labels.len()
                + h.asean.years.len();
        }
        report.external_signals = Some(ext);
    }

    if hydrated > 0 {
        report.data_source_mode = "postgresql_live".into();
        report.pg_rows_hydrated = hydrated;
    }
    Ok(report)
}

fn fmt_id_num(v: f64, decimals: usize) -> String {
    let fixed = format!("{v:.decimals$}");
    let mut parts = fixed.split('.');
    let int_part = parts.next().unwrap_or("0");
    let frac_part = parts.next();
    let neg = int_part.starts_with('-');
    let digits = int_part.trim_start_matches('-');
    let mut grouped = String::new();
    for (idx, ch) in digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    let int_fmt: String = grouped.chars().rev().collect();
    match (neg, frac_part) {
        (true, Some(f)) => format!("-{int_fmt},{f}"),
        (false, Some(f)) => format!("{int_fmt},{f}"),
        (true, None) => format!("-{int_fmt}"),
        (false, None) => int_fmt,
    }
}

async fn load_external_signals_from_pg(
    store: &CentralStore,
    nat_map: &BTreeMap<(String, String), f64>,
) -> SinResult<Option<ExternalSignalsLive>> {
    let total_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM observations
         WHERE is_current = TRUE
           AND (indicator_id LIKE 'fx.%' OR indicator_id LIKE 'mon.%'
             OR indicator_id LIKE 'comm.%' OR indicator_id LIKE 'climate.%'
             OR indicator_id LIKE 'wb.%')",
    )
    .fetch_one(store.pool())
    .await
    .unwrap_or(0);

    if total_rows == 0 {
        return Ok(None);
    }

    let latest_rows = sqlx::query(
        "SELECT DISTINCT ON (indicator_id)
                indicator_id, time_period, obs_value, unit, attributes
         FROM observations
         WHERE is_current = TRUE
           AND obs_value IS NOT NULL
           AND indicator_id IN (
             'fx.usdidr_ecb_daily', 'fx.sgdidr_ecb_daily', 'mon.bi_rate_pct', 'mon.reer_indonesia_index',
             'comm.palm_oil_usd_mt', 'comm.aluminum_usd_mt', 'comm.brent_crude_usd_bbl',
             'comm.rubber_tsr20_usd_kg', 'comm.rice_thai_5pct_usd_mt', 'comm.urea_usd_mt',
             'climate.enso_oni_anomaly', 'climate.mempawah_rain_mm_monthly'
           )
         ORDER BY indicator_id, time_period DESC, obs_id DESC",
    )
    .fetch_all(store.pool())
    .await?;

    let mut latest_map: BTreeMap<String, (String, f64, serde_json::Value)> = BTreeMap::new();
    for r in latest_rows {
        let id: String = r.try_get("indicator_id")?;
        let tp: String = r.try_get("time_period")?;
        let val: f64 = r.try_get("obs_value")?;
        let attrs: serde_json::Value = r.try_get("attributes")?;
        latest_map.insert(id, (tp, val, attrs));
    }

    let mut fx_monetary_cards = Vec::new();
    if let Some((tp, val, _)) = latest_map.get("fx.usdidr_ecb_daily") {
        fx_monetary_cards.push(ExternalSignalCard {
            id: "fx-usdidr".into(),
            category: "Moneter".into(),
            label: "Kurs USD/IDR (Referensi Bank Sentral)".into(),
            value: format!("Rp{}", fmt_id_num(*val, 0)),
            period: tp.clone(),
            tone: if *val >= 16500.0 { "alert" } else { "neutral" }.into(),
            relevance: "Pelemahan Rupiah langsung menaikkan biaya pangan impor, bahan baku pabrik, dan beban utang valas.".into(),
            source: "ECB Reference Rates (Frankfurter API) — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest_map.get("mon.bi_rate_pct") {
        fx_monetary_cards.push(ExternalSignalCard {
            id: "mon-birate".into(),
            category: "Moneter".into(),
            label: "Suku Bunga Acuan BI-Rate".into(),
            value: format!("{}%", fmt_id_num(*val, 2)),
            period: tp.clone(),
            tone: if *val >= 5.75 { "warn" } else { "neutral" }.into(),
            relevance: "Suku bunga tinggi menjaga Rupiah, tetapi menahan kredit usaha lokal dan cicilan rumah tangga.".into(),
            source: "Bank Indonesia via BIS SDMX (WS_CBPOL) — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest_map.get("fx.sgdidr_ecb_daily") {
        fx_monetary_cards.push(ExternalSignalCard {
            id: "fx-sgdidr".into(),
            category: "Moneter".into(),
            label: "Kurs SGD/IDR (Jalur Dagang Regional)".into(),
            value: format!("Rp{}", fmt_id_num(*val, 0)),
            period: tp.clone(),
            tone: "neutral".into(),
            relevance: "Acuan biaya perdagangan dan logistik pelabuhan lintas batas Kalimantan Barat–Singapura.".into(),
            source: "ECB Reference Rates (Frankfurter API) — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest_map.get("mon.reer_indonesia_index") {
        fx_monetary_cards.push(ExternalSignalCard {
            id: "mon-reer".into(),
            category: "Moneter".into(),
            label: "Daya Saing Riil Rupiah (Indeks REER)".into(),
            value: fmt_id_num(*val, 2),
            period: tp.clone(),
            tone: "neutral".into(),
            relevance: "Mengukur daya saing harga ekspor Indonesia terhadap 64 negara mitra dagang utama.".into(),
            source: "BIS SDMX (WS_EER Indonesia) — PostgreSQL Live".into(),
        });
    }

    let commodity_defs = [
        ("comm.palm_oil_usd_mt", "Minyak Sawit (CPO Global)", "USD/ton", "Menentukan pendapatan pekebun sawit Kalbar/Mempawah & DBH Sawit."),
        ("comm.aluminum_usd_mt", "Aluminium Global (LME)", "USD/ton", "Penentu prospek nilai tambah smelter alumina SGAR di Kabupaten Mempawah."),
        ("comm.brent_crude_usd_bbl", "Minyak Mentah Brent", "USD/barel", "Menaikkan beban subsidi energi APBN & biaya bahan bakar melaut nelayan."),
        ("comm.rice_thai_5pct_usd_mt", "Beras Acuan Global (Thai 5%)", "USD/ton", "Sinyal dini 1–3 bulan sebelum harga beras lokal Pasar Sebukit Rama bergerak."),
        ("comm.rubber_tsr20_usd_kg", "Karet Alam (TSR20)", "USD/kg", "Berpengaruh langsung pada isi dompet petani karet rakyat pedalaman."),
        ("comm.urea_usd_mt", "Pupuk Urea Global", "USD/ton", "Menentukan biaya tanam petani padi Mempawah & ruang subsidi pupuk."),
    ];
    let mut commodity_cards = Vec::new();
    for (ind_id, lbl, unit_lbl, rel) in commodity_defs {
        if let Some((tp, val, _)) = latest_map.get(ind_id) {
            let decs = if unit_lbl == "USD/kg" { 2 } else { 1 };
            commodity_cards.push(ExternalSignalCard {
                id: ind_id.replace('.', "-"),
                category: "Komoditas".into(),
                label: lbl.into(),
                value: format!("${} {}", fmt_id_num(*val, decs), unit_lbl.replace("USD/", "/")),
                period: tp.clone(),
                tone: if ind_id == "comm.brent_crude_usd_bbl" && *val >= 90.0 { "alert" } else { "neutral" }.into(),
                relevance: rel.into(),
                source: "World Bank Commodity Markets (Pink Sheet) — PostgreSQL Live".into(),
            });
        }
    }

    let mut climate_cards = Vec::new();
    if let Some((tp, val, attrs)) = latest_map.get("climate.enso_oni_anomaly") {
        let phase = attrs
            .get("enso_phase")
            .and_then(|v| v.as_str())
            .unwrap_or("Terpantau");
        climate_cards.push(ExternalSignalCard {
            id: "climate-enso".into(),
            category: "Iklim".into(),
            label: format!("Sinyal Iklim ENSO ({phase})"),
            value: format!("{}{} °C", if *val >= 0.0 { "+" } else { "" }, fmt_id_num(*val, 2)),
            period: tp.clone(),
            tone: if val.abs() >= 1.5 { "alert" } else if val.abs() >= 0.5 { "warn" } else { "neutral" }.into(),
            relevance: "Anomali El Nino/La Nina memicu kekeringan atau banjir sawah — berkorelasi langsung dengan turunnya panen beras Mempawah.".into(),
            source: "NOAA Climate Prediction Center (ONI) — PostgreSQL Live".into(),
        });
    }
    if let Some((tp, val, _)) = latest_map.get("climate.mempawah_rain_mm_monthly") {
        climate_cards.push(ExternalSignalCard {
            id: "climate-rain-mpw".into(),
            category: "Iklim".into(),
            label: "Curah Hujan Bulanan Kab. Mempawah".into(),
            value: format!("{} mm", fmt_id_num(*val, 1)),
            period: tp.clone(),
            tone: "neutral".into(),
            relevance: "Rekam hujan bulanan ERA5 untuk memantau risiko banjir pesisir, kekeringan gambut, & jadwal tanam padi.".into(),
            source: "Open-Meteo ERA5 Historical Archive (Mempawah) — PostgreSQL Live".into(),
        });
    }

    // Aggregate latest BMKG forecast across all 9 Mempawah kecamatan from PostgreSQL
    if let Ok(Some(bmkg_row)) = sqlx::query(
        "SELECT MAX(time_period) AS latest_day,
                COUNT(DISTINCT ref_area_code) AS kec_count,
                AVG(obs_value) FILTER (WHERE indicator_id = 'climate.bmkg_rain_forecast_mm') AS avg_rain,
                MAX(obs_value) FILTER (WHERE indicator_id = 'climate.bmkg_temp_max_c') AS max_temp,
                MAX(obs_value) FILTER (WHERE indicator_id = 'climate.bmkg_wind_max_kmh') AS max_wind
         FROM observations
         WHERE is_current = TRUE
           AND indicator_id IN ('climate.bmkg_rain_forecast_mm', 'climate.bmkg_temp_max_c', 'climate.bmkg_wind_max_kmh')
           AND time_period >= to_char(CURRENT_DATE, 'YYYY-MM-DD')",
    )
    .fetch_optional(store.pool())
    .await
    {
        let kec_count: i64 = bmkg_row.try_get("kec_count").unwrap_or(0);
        if kec_count > 0 {
            let latest_day: String = bmkg_row.try_get::<Option<String>, _>("latest_day").unwrap_or(None).unwrap_or_else(|| "Terkini".into());
            let avg_rain: f64 = bmkg_row.try_get::<Option<f64>, _>("avg_rain").unwrap_or(None).unwrap_or(0.0);
            let max_temp: f64 = bmkg_row.try_get::<Option<f64>, _>("max_temp").unwrap_or(None).unwrap_or(0.0);
            let max_wind: f64 = bmkg_row.try_get::<Option<f64>, _>("max_wind").unwrap_or(None).unwrap_or(0.0);
            climate_cards.push(ExternalSignalCard {
                id: "climate-bmkg-9kec".into(),
                category: "Cuaca".into(),
                label: format!("Prakiraan BMKG ({kec_count} Kecamatan Mempawah)"),
                value: format!("Maks {}°C · Angin {} km/jam", fmt_id_num(max_temp, 0), fmt_id_num(max_wind, 1)),
                period: format!("s.d. {latest_day}"),
                tone: if max_wind >= 25.0 || avg_rain >= 35.0 { "warn" } else { "neutral" }.into(),
                relevance: format!("Rata-rata prakiraan hujan {} mm/hari di 9 kecamatan — acuan dini nelayan pesisir & operasional Pelabuhan Kijing.", fmt_id_num(avg_rain, 1)),
                source: "BMKG Open Data Prakiraan Cuaca Desa (api.bmkg.go.id) — PostgreSQL Live".into(),
            });
        }
    }

    // ASEAN-5 Tax Ratio & GDP growth peers directly from PostgreSQL (`wb.tax_revenue_pct_gdp` + `wb.gdp_growth_pct`)
    let tax_rows = sqlx::query(
        "SELECT DISTINCT ON (dimensions->>'country_iso3')
                dimensions->>'country_iso3' AS iso3,
                COALESCE(dimensions->>'country_name', dimensions->>'country_iso3') AS cname,
                time_period,
                obs_value
         FROM observations
         WHERE is_current = TRUE
           AND indicator_id = 'wb.tax_revenue_pct_gdp'
           AND obs_value IS NOT NULL
         ORDER BY dimensions->>'country_iso3', time_period DESC",
    )
    .fetch_all(store.pool())
    .await
    .unwrap_or_default();

    let gdp_rows = sqlx::query(
        "SELECT DISTINCT ON (dimensions->>'country_iso3')
                dimensions->>'country_iso3' AS iso3,
                obs_value
         FROM observations
         WHERE is_current = TRUE
           AND indicator_id = 'wb.gdp_growth_pct'
           AND obs_value IS NOT NULL
         ORDER BY dimensions->>'country_iso3', time_period DESC",
    )
    .fetch_all(store.pool())
    .await
    .unwrap_or_default();

    let mut gdp_map: BTreeMap<String, f64> = BTreeMap::new();
    for r in gdp_rows {
        if let (Ok(iso), Ok(v)) = (r.try_get::<String, _>("iso3"), r.try_get::<f64, _>("obs_value")) {
            gdp_map.insert(iso, v);
        }
    }

    let mut asean_tax_peers: Vec<AseanTaxPeerRow> = Vec::new();
    for r in tax_rows {
        let iso3: String = r.try_get("iso3").unwrap_or_default();
        let cname: String = r.try_get("cname").unwrap_or_else(|_| iso3.clone());
        let year: String = r.try_get("time_period").unwrap_or_default();
        let tax_ratio_pct: f64 = r.try_get("obs_value").unwrap_or(0.0);
        if iso3.is_empty() {
            continue;
        }
        asean_tax_peers.push(AseanTaxPeerRow {
            highlight: iso3 == "IDN",
            gdp_growth_pct: gdp_map.get(&iso3).copied(),
            country_iso3: iso3,
            country_name: cname,
            year,
            tax_ratio_pct,
            source_note: Some("World Bank WDI".into()),
        });
    }
    // World Bank WDI (GC.TAX.TOTL.GD.ZS) belum menerbitkan angka terbaru untuk Indonesia;
    // lengkapi langsung dari PostgreSQL `nat.apbn_tax_ratio_pct` (Kemenkeu RI LKPP 2024) agar pembanding utuh.
    if !asean_tax_peers.iter().any(|r| r.country_iso3 == "IDN") {
        let idn_tax = nat_map
            .get(&("nat.apbn_tax_ratio_pct".into(), "2024".into()))
            .copied()
            .map(|v| ("2024".to_string(), v))
            .or_else(|| {
                nat_map
                    .iter()
                    .rev()
                    .find(|((k, _), _)| k == "nat.apbn_tax_ratio_pct")
                    .map(|((_, y), &v)| (y.clone(), v))
            });
        if let Some((yr, tax_ratio_pct)) = idn_tax {
            asean_tax_peers.push(AseanTaxPeerRow {
                country_iso3: "IDN".into(),
                country_name: "Indonesia".into(),
                year: yr,
                tax_ratio_pct,
                gdp_growth_pct: gdp_map.get("IDN").copied(),
                highlight: true,
                source_note: Some("Kemenkeu RI LKPP (WDI kosong)".into()),
            });
        }
    }
    asean_tax_peers.sort_by(|a, b| {
        b.tax_ratio_pct
            .partial_cmp(&a.tax_ratio_pct)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let history = crate::load_external_signals_history_from_pg(store).await.ok();

    Ok(Some(ExternalSignalsLive {
        total_external_rows: total_rows,
        fx_monetary_cards,
        commodity_cards,
        climate_cards,
        asean_tax_peers,
        history,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn growth_quality_report_loads_indonesia_and_mempawah_with_full_provenance() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..");
        let report = load_growth_quality_report(&root).expect("growth quality snapshot loads");
        assert_eq!(report.four_structural_rules.len(), 4);
        assert_eq!(report.four_fiscal_leaks.len(), 4);
        assert_eq!(report.two_channels.len(), 2);
        assert_eq!(report.indonesia.scope_id, "indonesia");
        assert_eq!(report.mempawah.scope_id, "mempawah");
        assert!(report.indonesia.growth_vs_consumption.len() >= 7);
        assert!(report.mempawah.growth_vs_consumption.len() >= 7);
        assert!(report.indonesia.fiscal_space_series.len() >= 6);
        assert!(report.mempawah.apbd_structure_series.len() >= 6);
        for rule in &report.four_structural_rules {
            assert!(!rule.source.trim().is_empty());
        }
        for leak in &report.four_fiscal_leaks {
            assert!(!leak.source.trim().is_empty());
        }
        for kpi in report.indonesia.kpis.iter().chain(report.mempawah.kpis.iter()) {
            assert!(!kpi.source.trim().is_empty());
        }

        // Anti-jargon guard on all visible narrative & KPI strings
        let mut texts: Vec<&str> = vec![
            &report.core_thesis.kicker,
            &report.core_thesis.title,
            &report.core_thesis.summary,
            &report.core_thesis.key_principle,
            &report.indonesia.scope_name,
            &report.indonesia.subtitle,
            &report.indonesia.verdict_badge,
            &report.indonesia.verdict_title,
            &report.indonesia.verdict_summary,
            &report.mempawah.scope_name,
            &report.mempawah.subtitle,
            &report.mempawah.verdict_badge,
            &report.mempawah.verdict_title,
            &report.mempawah.verdict_summary,
        ];
        for r in &report.four_structural_rules {
            texts.extend([r.title.as_str(), r.mechanism.as_str(), r.indonesia_proof.as_str(), r.mempawah_proof.as_str()]);
        }
        for l in &report.four_fiscal_leaks {
            texts.extend([l.stage.as_str(), l.assumption.as_str(), l.reality.as_str(), l.indonesia_evidence.as_str(), l.mempawah_evidence.as_str()]);
        }
        for c in &report.two_channels {
            texts.extend([c.name.as_str(), c.how_it_works.as_str(), c.why_it_works.as_str(), c.indonesia_status.as_str(), c.mempawah_status.as_str()]);
        }
        for k in report.indonesia.kpis.iter().chain(report.mempawah.kpis.iter()) {
            texts.extend([k.label.as_str(), k.value.as_str(), k.note.as_str()]);
        }
        for cm in &report.mempawah.local_countermeasures {
            texts.push(cm.as_str());
        }
        let joined = texts.join("\n").to_lowercase();
        for banned in [
            "enklave",
            "divergensi",
            "engel b40",
            "lokus",
            "denominator",
            "tax buoyancy",
            "tax expenditure",
            "crowding-in",
            "rent-seeking",
            "pengungkit",
        ] {
            assert!(
                !joined.contains(banned),
                "growth quality display copy must not contain rare jargon '{banned}'"
            );
        }
    }
}
