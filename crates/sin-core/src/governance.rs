use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[path = "process_workflows.rs"]
pub mod process_workflows;
pub use process_workflows::{
    load_business_processes, validate_workflow_actors, BusinessProcessDecisionPoint,
    BusinessProcessWorkflow,
};

use crate::error::{SinError, SinResult};

pub const OSCAL_CATALOG_REL: &str = "architecture/governance/epss-uu28-oscal-catalog.json";
pub const OPD_PROFILES_REL: &str =
    "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json";

#[derive(Debug, Clone, Serialize)]
pub struct GovernanceDomainSummary {
    pub id: String,
    pub title: String,
    pub weight_pct: f64,
    pub baseline_index_2026: f64,
    pub indicator_count: usize,
    pub penyelenggara_count: usize,
    pub kegiatan_count: usize,
    pub gap_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct GovernanceBudgetGate {
    pub gate_id: String,
    pub label: String,
    pub legal_basis: String,
    pub lead_actor: String,
    pub mapped_indicator_count: usize,
    pub gap_indicator_codes: Vec<String>,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GovernanceControlRow {
    pub code: String,
    pub domain_id: String,
    pub domain_title: String,
    pub aspect: String,
    pub title: String,
    pub assessment_object: String,
    pub ips_weight_pct: f64,
    pub baseline_score_2026: u8,
    pub is_gap_below_l3: bool,
    pub uu28_articles: String,
    pub ewalidata_coverage: String,
    pub ewalidata_scope_note: String,
    pub budget_gates: Vec<String>,
    pub lead_role: String,
    pub support_roles: String,
    pub shared_evidence: String,
    pub guidance: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpdBudgetGateEvaluation {
    pub short_name: String,
    pub pembinaan_role: String,
    pub lk01_filled: bool,
    pub dssd_fill_pct: f64,
    pub ckan_datasets: usize,
    pub ckan_xls_legacy_count: usize,
    pub renja_gate_status: String,
    pub rka_gate_status: String,
    pub lppd_gate_status: String,
    pub priority_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EpssGovernanceReport {
    pub oscal_version: String,
    pub catalog_title: String,
    pub official_letter: String,
    pub official_letter_date: String,
    pub baseline_ips_2026: f64,
    pub baseline_predicate_2026: String,
    pub uu28_effective_date: String,
    pub uu28_transition_deadline: String,
    pub total_controls: usize,
    pub penyelenggara_count: usize,
    pub kegiatan_count: usize,
    pub gap_count: usize,
    pub ewalidata_full_count: usize,
    pub ewalidata_partial_count: usize,
    pub ewalidata_none_count: usize,
    pub domains: Vec<GovernanceDomainSummary>,
    pub budget_gates: Vec<GovernanceBudgetGate>,
    pub controls: Vec<GovernanceControlRow>,
    pub opd_evaluations: Vec<OpdBudgetGateEvaluation>,
    pub business_processes: Vec<BusinessProcessWorkflow>,
}

#[derive(Debug, Deserialize)]
struct OpdProfilesWrapper {
    opds: Vec<OpdProfileRow>,
}

#[derive(Debug, Deserialize)]
struct OpdProfileRow {
    short_name: String,
    #[serde(default)]
    pembinaan_role: Option<String>,
    lk01_kamus_sds_filled: bool,
    ckan_datasets: usize,
    ckan_xls_legacy_count: usize,
    dssd_indicators_total: usize,
    dssd_indicators_non_zero: usize,
}

fn prop_map(props: &[Value]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for p in props {
        if let (Some(k), Some(v)) = (p["name"].as_str(), p["value"].as_str()) {
            map.insert(k.to_string(), v.to_string());
        }
    }
    map
}

fn part_prose(parts: &[Value], name: &str) -> String {
    parts
        .iter()
        .find(|p| p["name"].as_str() == Some(name))
        .and_then(|p| p["prose"].as_str())
        .unwrap_or("")
        .to_string()
}

/// Evaluate Policy-as-Code readiness across all 38 EPSS controls (NIST OSCAL 1.1.3) and 23 Mempawah OPDs.
pub fn load_epss_governance_report(repo_root: &Path) -> SinResult<EpssGovernanceReport> {
    let cat_path = repo_root.join(OSCAL_CATALOG_REL);
    let raw = fs::read_to_string(&cat_path).map_err(|_| {
        SinError::NotFound(format!(
            "katalog NIST OSCAL EPSS tidak ditemukan di `{}`",
            cat_path.display()
        ))
    })?;
    let val: Value = serde_json::from_str(&raw)?;
    let cat = &val["catalog"];
    let meta = &cat["metadata"];
    let meta_props = prop_map(meta["props"].as_array().map(Vec::as_slice).unwrap_or(&[]));

    let mut domains = Vec::new();
    let mut controls = Vec::new();
    let mut penyelenggara_count = 0usize;
    let mut kegiatan_count = 0usize;
    let mut gap_count = 0usize;
    let mut ewalidata_full_count = 0usize;
    let mut ewalidata_partial_count = 0usize;
    let mut ewalidata_none_count = 0usize;

    if let Some(groups) = cat["groups"].as_array() {
        for g in groups {
            let gid = g["id"].as_str().unwrap_or("").to_uppercase();
            let gtitle = g["title"].as_str().unwrap_or("").to_string();
            let gprops = prop_map(g["props"].as_array().map(Vec::as_slice).unwrap_or(&[]));
            let dw = gprops
                .get("domain-weight")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0)
                * 100.0;
            let dscore = gprops
                .get("baseline-domain-index-2026")
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0);

            let mut d_penyelenggara = 0usize;
            let mut d_kegiatan = 0usize;
            let mut d_gap = 0usize;
            let mut d_count = 0usize;

            if let Some(ctrls) = g["controls"].as_array() {
                for c in ctrls {
                    d_count += 1;
                    let cprops = prop_map(c["props"].as_array().map(Vec::as_slice).unwrap_or(&[]));
                    let parts = c["parts"].as_array().map(Vec::as_slice).unwrap_or(&[]);
                    let obj = cprops
                        .get("assessment-object")
                        .cloned()
                        .unwrap_or_else(|| "kegiatan_statistik".to_string());
                    let score26 = cprops
                        .get("baseline-score-2026")
                        .and_then(|s| s.parse::<u8>().ok())
                        .unwrap_or(3);
                    let is_gap = score26 < 3;
                    let ew_cov = cprops
                        .get("ewalidata-coverage")
                        .cloned()
                        .unwrap_or_else(|| "belum_tertutup".to_string());
                    let gates: Vec<String> = cprops
                        .get("budget-gates")
                        .map(|s| {
                            s.split(',')
                                .filter(|x| !x.is_empty())
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default();

                    if obj == "penyelenggara" {
                        penyelenggara_count += 1;
                        d_penyelenggara += 1;
                    } else {
                        kegiatan_count += 1;
                        d_kegiatan += 1;
                    }
                    if is_gap {
                        gap_count += 1;
                        d_gap += 1;
                    }
                    match ew_cov.as_str() {
                        "tertutup_penuh" => ewalidata_full_count += 1,
                        "parsial" => ewalidata_partial_count += 1,
                        _ => ewalidata_none_count += 1,
                    }

                    let ips_w = cprops
                        .get("ips-weight")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0)
                        * 100.0;

                    controls.push(GovernanceControlRow {
                        code: cprops.get("epss-code").cloned().unwrap_or_default(),
                        domain_id: gid.clone(),
                        domain_title: gtitle.clone(),
                        aspect: cprops.get("aspect").cloned().unwrap_or_default(),
                        title: c["title"].as_str().unwrap_or("").to_string(),
                        assessment_object: obj,
                        ips_weight_pct: (ips_w * 100.0).round() / 100.0,
                        baseline_score_2026: score26,
                        is_gap_below_l3: is_gap,
                        uu28_articles: cprops.get("uu28-2026-articles").cloned().unwrap_or_default(),
                        ewalidata_coverage: ew_cov,
                        ewalidata_scope_note: part_prose(parts, "ewalidata-scope"),
                        budget_gates: gates,
                        lead_role: cprops.get("lead-role").cloned().unwrap_or_default(),
                        support_roles: cprops.get("support-roles").cloned().unwrap_or_default(),
                        shared_evidence: part_prose(parts, "shared-evidence"),
                        guidance: part_prose(parts, "guidance"),
                    });
                }
            }

            domains.push(GovernanceDomainSummary {
                id: gid,
                title: gtitle,
                weight_pct: dw.round(),
                baseline_index_2026: dscore,
                indicator_count: d_count,
                penyelenggara_count: d_penyelenggara,
                kegiatan_count: d_kegiatan,
                gap_count: d_gap,
            });
        }
    }

    let gate_specs = [
        (
            "renja_bapperida",
            "Gerbang 1: Verifikasi Renja-PD (Bapperida)",
            "Permendagri 86/2017 Ps. 129–139 & UU 28/2026 Ps. 33",
            "Bapperida (Kabid PPEPD / 11 JF Perencana)",
            "Menyelaraskan KAK kegiatan, Daftar Data, LK-01 SDS, dan data dukung target RPJMD saat verifikasi Renja OPD.",
        ),
        (
            "rkpd_permendagri14",
            "Gerbang 2: RKPD 2027 & Subkegiatan IPS",
            "Permendagri 14/2026 Lamp. hlm. 72–73 & UU 28/2026 Ps. 95",
            "Bapperida + Diskominfo + BPS",
            "Mengunci IPS sebagai indikator resmi Urusan Statistik RKPD serta subkegiatan SIPD 2.20.02.2.01.0019 & .0023.",
        ),
        (
            "rka_tapd_sekda",
            "Gerbang 3: Verifikasi RKA-SKPD (TAPD / Sekda)",
            "PP 12/2019 Ps. 101–103 & SK Bupati 353/2025",
            "Sekretaris Daerah (Ketua TAPD & Penanggung Jawab Forum SDI)",
            "Memastikan program/kegiatan pada RKA-SKPD selaras dengan RKPD, Daftar Data Prioritas, dan bukti capaian kinerja.",
        ),
        (
            "lppd_inspektorat",
            "Gerbang 4: Validasi LPPD & Akuntabilitas SDI",
            "PP 13/2019 & UU 28/2026 Ps. 101–106",
            "Inspektorat Daerah + Diskominfo (Walidata)",
            "Menghimpun bukti mutu, konsistensi lintas sumber, bebas PII, & reviu berkala semesteran dalam satu pintu.",
        ),
    ];

    let budget_gates: Vec<GovernanceBudgetGate> = gate_specs
        .iter()
        .map(|(gid, label, legal, lead, summary)| {
            let matching: Vec<&GovernanceControlRow> = controls
                .iter()
                .filter(|c| c.budget_gates.iter().any(|g| g == gid))
                .collect();
            let gaps: Vec<String> = matching
                .iter()
                .filter(|c| c.is_gap_below_l3)
                .map(|c| c.code.clone())
                .collect();
            GovernanceBudgetGate {
                gate_id: (*gid).to_string(),
                label: (*label).to_string(),
                legal_basis: (*legal).to_string(),
                lead_actor: (*lead).to_string(),
                mapped_indicator_count: matching.len(),
                gap_indicator_codes: gaps,
                summary: (*summary).to_string(),
            }
        })
        .collect();

    let opd_evaluations = evaluate_opds_against_gates(repo_root);
    let valid_codes: HashSet<String> = controls.iter().map(|c| c.code.clone()).collect();
    let business_processes = load_business_processes(repo_root, &valid_codes)?;

    Ok(EpssGovernanceReport {
        oscal_version: meta["oscal-version"]
            .as_str()
            .unwrap_or("1.1.3")
            .to_string(),
        catalog_title: meta["title"].as_str().unwrap_or("").to_string(),
        official_letter: meta_props
            .get("baseline-letter")
            .cloned()
            .unwrap_or_else(|| "B-365/03000/ES/2026".to_string()),
        official_letter_date: meta_props
            .get("baseline-letter-date")
            .cloned()
            .unwrap_or_else(|| "2026-11-10".to_string()),
        baseline_ips_2026: meta_props
            .get("baseline-ips-2026")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(2.90),
        baseline_predicate_2026: meta_props
            .get("baseline-predicate-2026")
            .cloned()
            .unwrap_or_else(|| "Baik".to_string()),
        uu28_effective_date: meta_props
            .get("uu28-effective-date")
            .cloned()
            .unwrap_or_else(|| "2026-11-03".to_string()),
        uu28_transition_deadline: meta_props
            .get("uu28-transition-deadline")
            .cloned()
            .unwrap_or_else(|| "2027-11-03".to_string()),
        total_controls: controls.len(),
        penyelenggara_count,
        kegiatan_count,
        gap_count,
        ewalidata_full_count,
        ewalidata_partial_count,
        ewalidata_none_count,
        domains,
        budget_gates,
        controls,
        opd_evaluations,
        business_processes,
    })
}

fn evaluate_opds_against_gates(repo_root: &Path) -> Vec<OpdBudgetGateEvaluation> {
    let path = repo_root.join(OPD_PROFILES_REL);
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(wrapper) = serde_json::from_str::<OpdProfilesWrapper>(&raw) else {
        return Vec::new();
    };

    let mut out: Vec<OpdBudgetGateEvaluation> = wrapper
        .opds
        .into_iter()
        .map(|opd| {
            let dssd_pct = if opd.dssd_indicators_total > 0 {
                ((opd.dssd_indicators_non_zero as f64 / opd.dssd_indicators_total as f64)
                    * 1000.0)
                    .round()
                    / 10.0
            } else {
                0.0
            };

            let mut actions = Vec::new();
            if !opd.lk01_kamus_sds_filled {
                actions.push("Lengkapi LK-01 Kamus SDS pada Klinik Bulanan".to_string());
            }
            if opd.dssd_indicators_total > 0 && dssd_pct < 50.0 {
                actions.push(format!(
                    "Tingkatkan keterisian DSSD e-Walidata (saat ini {dssd_pct}%)"
                ));
            }
            if opd.ckan_xls_legacy_count > 0 {
                actions.push(format!(
                    "Konversi {} berkas .xls lawas Bank Oneda ke CSV/XLSX",
                    opd.ckan_xls_legacy_count
                ));
            }
            if opd.ckan_datasets <= 3 {
                actions.push("Tutup jeda rilis dataset di Bank Oneda".to_string());
            }
            if actions.is_empty() {
                actions.push("Pertahankan rilis tepat waktu & lengkapi analisis deskriptif".to_string());
            }

            let renja_status = if opd.lk01_kamus_sds_filled && dssd_pct >= 50.0 {
                "Siap"
            } else {
                "Perlu Pendampingan"
            };
            let rka_status = if opd.ckan_datasets > 3 && dssd_pct >= 40.0 {
                "Selaras"
            } else {
                "Perlu Penajaman"
            };
            let lppd_status = if opd.ckan_xls_legacy_count == 0 && dssd_pct >= 50.0 {
                "Terpenuhi"
            } else {
                "Perlu Perapian"
            };

            OpdBudgetGateEvaluation {
                short_name: opd.short_name,
                pembinaan_role: opd
                    .pembinaan_role
                    .unwrap_or_else(|| "OPD Produsen Data".to_string()),
                lk01_filled: opd.lk01_kamus_sds_filled,
                dssd_fill_pct: dssd_pct,
                ckan_datasets: opd.ckan_datasets,
                ckan_xls_legacy_count: opd.ckan_xls_legacy_count,
                renja_gate_status: renja_status.to_string(),
                rka_gate_status: rka_status.to_string(),
                lppd_gate_status: lppd_status.to_string(),
                priority_actions: actions,
            }
        })
        .collect();

    out.sort_by(|a, b| {
        a.dssd_fill_pct
            .partial_cmp(&b.dssd_fill_pct)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.short_name.cmp(&b.short_name))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn loads_oscal_catalog_38_controls_and_evaluates_23_opds() {
        let report = load_epss_governance_report(&repo_root()).expect("governance report loads");
        assert_eq!(report.oscal_version, "1.1.3");
        assert_eq!(report.total_controls, 38);
        assert_eq!(report.penyelenggara_count, 16);
        assert_eq!(report.kegiatan_count, 22);
        assert_eq!(report.gap_count, 4);
        assert!((report.baseline_ips_2026 - 2.90).abs() < 1e-6);
        assert_eq!(report.domains.len(), 5);
        assert_eq!(report.budget_gates.len(), 4);
        assert_eq!(report.opd_evaluations.len(), 23);
        assert_eq!(report.business_processes.len(), 5);
        assert!(
            validate_workflow_actors(&repo_root(), &report.business_processes)
                .expect("actor registry check")
        );

        let gap_codes: Vec<&str> = report
            .controls
            .iter()
            .filter(|c| c.is_gap_below_l3)
            .map(|c| c.code.as_str())
            .collect();
        assert_eq!(gap_codes, vec!["20502", "30302", "40302", "50301"]);
    }
}
