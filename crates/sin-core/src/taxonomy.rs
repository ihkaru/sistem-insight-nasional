use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::calendar::{PortalRoleMeta, portal_roles_catalog};
use crate::feedback::ALLOWED_FEEDBACK_VERDICTS;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct LabeledOption {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub note: String,
}

/// Canonical domain taxonomies and option sets exposed by `sin-core` SSoT
/// and shared with Inertia.js/Svelte UI and `/api/v1/taxonomy`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PortalTaxonomies {
    pub all_roles_label: String,
    pub roles: Vec<PortalRoleMeta>,
    pub role_labels: HashMap<String, String>,
    pub calendar_windows: Vec<LabeledOption>,
    pub calendar_categories: Vec<LabeledOption>,
    pub roadmap_executors: Vec<LabeledOption>,
    pub roadmap_tiers: Vec<LabeledOption>,
    pub timeline_sources: Vec<LabeledOption>,
    pub feedback_verdicts: Vec<LabeledOption>,
    pub feedback_reviewer_roles: Vec<LabeledOption>,
}

pub fn calendar_category_label(category: &str) -> &'static str {
    match category {
        "siklus-daerah" => "Perencanaan & Anggaran",
        "sdi-tata-kelola" => "Tata Kelola SDI",
        "tpid-harga" => "TPID & Harga Pangan",
        "rilis-statistik" => "Rilis Statistik BPS",
        "pembinaan-statistik" => "Pembinaan EPSS & TPSS",
        "rpjmd-target" => "Target RPJMD",
        "hukum-horizon" => "Regulasi & Horizon",
        _ => "Jadwal Lainnya",
    }
}

pub fn verdict_display_label(verdict: &str) -> &'static str {
    match verdict {
        "layak_pakai" => "Layak pakai",
        "revisi_angka" => "Revisi angka",
        "revisi_bahasa" => "Revisi bahasa",
        "tambah_konteks" => "Tambah konteks",
        "belum_relevan" => "Belum relevan",
        _ => "Lainnya",
    }
}

pub fn canonical_taxonomies() -> PortalTaxonomies {
    let roles = portal_roles_catalog();
    let mut role_labels: HashMap<String, String> = roles
        .iter()
        .map(|r| (r.id.clone(), r.label.clone()))
        .collect();
    let all_roles_label = "Gambaran Besar Keseluruhan".to_string();
    role_labels.insert("semua".to_string(), all_roles_label.clone());

    let opt = |key: &str, label: &str, note: &str| LabeledOption {
        key: key.to_string(),
        label: label.to_string(),
        note: note.to_string(),
    };

    let feedback_verdicts = ALLOWED_FEEDBACK_VERDICTS
        .iter()
        .map(|v| opt(v, verdict_display_label(v), ""))
        .collect();

    PortalTaxonomies {
        all_roles_label,
        roles,
        role_labels,
        calendar_windows: vec![
            opt("des-2026", "Mendesak · Des 2026", "Tenggat berjalan s.d. 31 Des 2026"),
            opt("rutin", "Rutin & Rilis Berkala", "Siklus mingguan, bulanan, & rilis periodik"),
            opt("q1-2027", "Triwulan I (Jan–Mar 2027)", "Renja, Musrenbang Kec/Kab, LPPD/LKPJ"),
            opt("tahunan-2027", "Target & Siklus 2027", "RKPD, APBD, & siklus pembinaan 2027"),
            opt("horizon", "Horizon 2028+ / Regulasi", "Target jangka menengah & peraturan"),
        ],
        calendar_categories: vec![
            opt("siklus-daerah", calendar_category_label("siklus-daerah"), ""),
            opt("sdi-tata-kelola", calendar_category_label("sdi-tata-kelola"), ""),
            opt("tpid-harga", calendar_category_label("tpid-harga"), ""),
            opt("rilis-statistik", calendar_category_label("rilis-statistik"), ""),
            opt("pembinaan-statistik", calendar_category_label("pembinaan-statistik"), ""),
            opt("rpjmd-target", calendar_category_label("rpjmd-target"), ""),
            opt("hukum-horizon", calendar_category_label("hukum-horizon"), ""),
        ],
        roadmap_executors: vec![
            opt("todo_all", "Semua Belum Selesai", ""),
            opt("human", "Tugas Manusia", "Koordinasi, kebijakan, pembinaan, & keputusan"),
            opt("hybrid", "Kolaborasi", "Tim BPS/OPD + sistem otomatis"),
            opt("agent", "Otomatis Sistem", "Pipeline ingestion, guardrail, & ringkasan"),
            opt("done", "Sudah Selesai", ""),
        ],
        roadmap_tiers: vec![
            opt("p0", "P0 — Kritis Sebelum 31 Des 2026", ""),
            opt("p1", "P1 — Segera (Q1 2027)", ""),
            opt("p2", "P2 — Terjadwal 2027", ""),
            opt("horizon", "P3–P4 — On-Demand / Horizon", ""),
        ],
        timeline_sources: vec![
            opt("calendar", "Jadwal Resmi Kalender", "kalender-tenggat"),
            opt("human", "Tugas Manusia", "roadmap"),
            opt("hybrid", "Kolaborasi Tim + Sistem", "roadmap"),
            opt("agent", "Otomatis Sistem", "roadmap"),
        ],
        feedback_verdicts,
        feedback_reviewer_roles: vec![
            opt("BPS Mempawah", "BPS Mempawah", "bps"),
            opt("Diskominfo / Walidata", "Diskominfo / Walidata", "walidata"),
            opt("Bapperida", "Bapperida", "pimpinan"),
            opt("OPD Produsen Data", "OPD Produsen Data", "opd"),
            opt("TPID Mempawah", "TPID Mempawah", "tpid"),
            opt("Perangkat Desa Cantik", "Perangkat Desa Cantik", "desa"),
            opt("Pimpinan Daerah", "Pimpinan Daerah", "pimpinan"),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_taxonomies_preserve_feedback_and_role_contracts() {
        let tax = canonical_taxonomies();
        assert_eq!(tax.roles.len(), 6);
        assert_eq!(tax.feedback_verdicts.len(), ALLOWED_FEEDBACK_VERDICTS.len());
        assert!(tax.role_labels.contains_key("semua"));
        assert!(tax.role_labels.contains_key("desa"));
        assert_eq!(tax.calendar_categories.len(), 7);
    }
}
