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
    pub informal_pct: f64,
    pub poverty_p0_pct: f64,
    pub tpt_pct: f64,
    pub gini: f64,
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
                 'bps.kemiskinan_persen', 'bps.tpt_persen', 'bps.gini_ratio',
                 'bps.sakernas_informal_pct', 'bps.pdrb_lpe_persen', 'bps.pkrt_lpe_persen'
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
            pt.informal_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.poverty_p0_pct".into(), pt.year.clone())) {
            pt.poverty_p0_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.tpt_pct".into(), pt.year.clone())) {
            pt.tpt_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = nat_map.get(&("nat.gini".into(), pt.year.clone())) {
            pt.gini = v;
            hydrated += 1;
        }
    }
    for pt in &mut report.mempawah.labor_welfare_series {
        if let Some(&v) = mpw_map.get(&("bps.kemiskinan_persen".into(), pt.year.clone())) {
            pt.poverty_p0_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = mpw_map.get(&("bps.tpt_persen".into(), pt.year.clone())) {
            pt.tpt_pct = v;
            hydrated += 1;
        }
        if let Some(&v) = mpw_map.get(&("bps.gini_ratio".into(), pt.year.clone())) {
            pt.gini = v;
            hydrated += 1;
        }
        if let Some(&v) = mpw_map.get(&("bps.sakernas_informal_pct".into(), pt.year.clone())) {
            pt.informal_pct = v;
            hydrated += 1;
        }
    }

    if hydrated > 0 {
        report.data_source_mode = "postgresql_live".into();
        report.pg_rows_hydrated = hydrated;
    }
    Ok(report)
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
