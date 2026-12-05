use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::SinResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DiversityFocus {
    All,
    Rpjmd,
    Opd,
    Dssd,
    Desa,
    Sources,
    Db,
}

impl DiversityFocus {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "rpjmd" | "target" | "dosier" => Self::Rpjmd,
            "opd" | "ckan" => Self::Opd,
            "dssd" | "sipd" | "urusan" => Self::Dssd,
            "desa" | "wilayah" | "geo" => Self::Desa,
            "sources" | "sumber" | "format" => Self::Sources,
            "db" | "postgres" | "database" => Self::Db,
            _ => Self::All,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Rpjmd => "rpjmd",
            Self::Opd => "opd",
            Self::Dssd => "dssd",
            Self::Desa => "desa",
            Self::Sources => "sources",
            Self::Db => "db",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DimensionScore {
    pub dimension: String,
    pub label: String,
    pub covered: usize,
    pub total: usize,
    pub coverage_pct: f64,
    pub status: String,
    pub highlight: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UnderutilizedGap {
    pub gap_id: String,
    pub dimension: String,
    pub severity: String,
    pub title: String,
    pub detail: String,
    pub roadmap_refs: Vec<String>,
    pub recommended_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RpjmdDiversitySummary {
    pub total_indicators: usize,
    pub with_verified_snapshot_data: usize,
    pub missing_snapshot_data_count: usize,
    pub stale_before_2025: Vec<String>,
    pub dossiers_filled: usize,
    pub dossiers_kerangka: usize,
    pub missing_indicator_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct OpdDiversitySummary {
    pub total_opds: usize,
    pub total_datasets: usize,
    pub total_resources: usize,
    pub lk01_filled: usize,
    pub lk01_missing_opds: Vec<String>,
    pub schema_profiled_opds: usize,
    pub schema_unprofiled_opds: usize,
    pub thin_opds_le_5_datasets: Vec<String>,
    pub stale_profiled_opds: Vec<String>,
    pub legacy_xls_resources: usize,
    pub lowercase_format_resources: usize,
    pub top3_dataset_share_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UrusanCoverageRow {
    pub urusan_code: String,
    pub urusan_name: String,
    pub filled: usize,
    pub total: usize,
    pub fill_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DssdDiversitySummary {
    pub total_catalog_indicators: usize,
    pub kabupaten_indicators: usize,
    pub total_filled_non_zero: usize,
    pub overall_fill_pct: f64,
    pub active_urusan_count: usize,
    pub lowest_coverage_urusan: Vec<UrusanCoverageRow>,
    pub highest_coverage_urusan: Vec<UrusanCoverageRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DesaDiversitySummary {
    pub total_kecamatan: usize,
    pub total_desa_kelurahan: usize,
    pub crosswalk_matched: usize,
    #[serde(default)]
    pub kecamatan_profiled: usize,
    #[serde(default)]
    pub villages_baseline_profiled: usize,
    pub desa_cantik_profiled: usize,
    pub kecamatan_with_desa_cantik: usize,
    pub kecamatan_without_desa_cantik: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourceChannelRow {
    pub channel: String,
    pub tier: String,
    pub format: String,
    pub items_available: usize,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DatabaseDiversitySnapshot {
    pub connected: bool,
    pub total_observations_current: i64,
    pub total_observations_all_revisions: i64,
    pub total_raw_artifacts: i64,
    pub total_knowledge_documents: i64,
    pub total_document_chunks: i64,
    pub total_geo_units: i64,
    pub total_entity_links: i64,
    pub total_expert_contexts: i64,
    pub observations_by_tier: BTreeMap<String, i64>,
    pub observations_by_status: BTreeMap<String, i64>,
    pub artifacts_by_format: BTreeMap<String, i64>,
    pub geo_units_by_tier: BTreeMap<String, i64>,
    pub failed_validation_rules: Vec<String>,
    pub tiers_with_zero_observations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DiversityReport {
    pub schema_version: String,
    pub focus: String,
    pub overall_readiness_pct: f64,
    pub dimensions: Vec<DimensionScore>,
    pub underutilized_gaps: Vec<UnderutilizedGap>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rpjmd: Option<RpjmdDiversitySummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opd: Option<OpdDiversitySummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dssd: Option<DssdDiversitySummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desa: Option<DesaDiversitySummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_channels: Option<Vec<SourceChannelRow>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub database: Option<DatabaseDiversitySnapshot>,
    pub next_actions: Vec<String>,
}

fn pct(part: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    ((part as f64 / total as f64) * 1000.0).round() / 10.0
}

fn status_from_pct(p: f64) -> String {
    if p >= 75.0 {
        "kuat".into()
    } else if p >= 40.0 {
        "parsial".into()
    } else {
        "belum_maksimal".into()
    }
}

fn read_json_opt(path: &Path) -> Option<Value> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn count_files_with_ext(dir: &Path, ext: &str) -> usize {
    let mut count = 0usize;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            count += count_files_with_ext(&p, ext);
        } else if p
            .extension()
            .and_then(|s| s.to_str())
            .map(|e| e.eq_ignore_ascii_case(ext))
            .unwrap_or(false)
        {
            count += 1;
        }
    }
    count
}

/// Audit data diversity across 6 governance tiers, 26 RPJMD targets, 23 OPDs,
/// DSSD SIPD e-Walidata, 67 villages, multimodal sources, and optional live PostgreSQL 16 metrics.
pub fn analyze_data_diversity(
    repo_root: &Path,
    focus: DiversityFocus,
    db_snapshot: Option<DatabaseDiversitySnapshot>,
) -> SinResult<DiversityReport> {
    let mut gaps: Vec<UnderutilizedGap> = Vec::new();

    // 1. RPJMD + Dossier diversity
    let bridge = read_json_opt(
        &repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json"),
    );
    let deck = read_json_opt(
        &repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/deck-model.json"),
    );
    let bps_strat = read_json_opt(
        &repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json"),
    );
    let dossier_readme = std::fs::read_to_string(
        repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/README.md"),
    )
    .unwrap_or_default();

    let deck_latest: BTreeMap<String, i64> = deck
        .as_ref()
        .and_then(|d| d.get("indicators"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|ind| {
                    let id = ind.get("id")?.as_str()?;
                    let yr = ind
                        .get("series")?
                        .as_array()?
                        .last()?
                        .get("year")?
                        .as_i64()?;
                    Some((id.to_string(), yr))
                })
                .collect()
        })
        .unwrap_or_default();

    let bps_strat_latest: BTreeMap<String, i64> = bps_strat
        .as_ref()
        .and_then(|d| d.get("indicators"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|ind| {
                    let rid = ind.get("rpjmd_id")?.as_str()?;
                    let yr = ind.get("latest_year")?.as_i64()?;
                    Some((rid.to_string(), yr))
                })
                .collect()
        })
        .unwrap_or_default();

    let rpjmd_to_deck: BTreeMap<&str, &str> = BTreeMap::from([
        ("rpjmd.08", "ipm"),
        ("rpjmd.21", "lpe"),
        ("rpjmd.22", "gini"),
        ("rpjmd.25", "miskin"),
        ("rpjmd.26", "tpt"),
    ]);

    let mut rpjmd_total = 0usize;
    let mut rpjmd_with_data = 0usize;
    let mut stale_before_2025 = Vec::new();
    let mut missing_indicator_names = Vec::new();
    if let Some(mappings) = bridge
        .as_ref()
        .and_then(|b| b.get("mappings"))
        .and_then(Value::as_array)
    {
        rpjmd_total = mappings.len();
        for m in mappings {
            let rid = m.get("rpjmd_id").and_then(Value::as_str).unwrap_or("");
            let name = m.get("indicator_name").and_then(Value::as_str).unwrap_or("");
            let best_yr = match (
                bps_strat_latest.get(rid).copied(),
                rpjmd_to_deck.get(rid).and_then(|dk| deck_latest.get(*dk).copied()),
            ) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                (None, None) => None,
            };
            if let Some(yr) = best_yr {
                rpjmd_with_data += 1;
                if yr < 2025 {
                    stale_before_2025.push(format!("{name} (terakhir {yr})"));
                }
                continue;
            }
            missing_indicator_names.push(format!("{rid}: {name}"));
        }
    }

    let dossiers_kerangka = dossier_readme
        .lines()
        .filter(|l| l.starts_with("| ") && l.trim_end().ends_with("| kerangka |"))
        .count();
    let dossiers_filled = dossier_readme
        .lines()
        .filter(|l| l.starts_with("| ") && l.trim_end().ends_with("| terisi |"))
        .count();

    let rpjmd_summary = RpjmdDiversitySummary {
        total_indicators: rpjmd_total,
        with_verified_snapshot_data: rpjmd_with_data,
        missing_snapshot_data_count: rpjmd_total.saturating_sub(rpjmd_with_data),
        stale_before_2025: stale_before_2025.clone(),
        dossiers_filled,
        dossiers_kerangka,
        missing_indicator_names,
    };

    if rpjmd_summary.missing_snapshot_data_count > 0 {
        gaps.push(UnderutilizedGap {
            gap_id: "GAP-RPJMD-01".into(),
            dimension: "rpjmd".into(),
            severity: "kritis".into(),
            title: format!(
                "{}/{} target RPJMD belum punya realisasi terverifikasi di snapshot",
                rpjmd_summary.missing_snapshot_data_count, rpjmd_summary.total_indicators
            ),
            detail: format!(
                "Baru {} indikator makro BPS terisi; {} indikator belum terisi dan {} indikator makro masih berhenti sebelum 2025 ({}).",
                rpjmd_summary.with_verified_snapshot_data,
                rpjmd_summary.missing_snapshot_data_count,
                stale_before_2025.len(),
                if stale_before_2025.is_empty() { "-".to_string() } else { stale_before_2025.join(", ") }
            ),
            roadmap_refs: vec!["PH-0019W".into(), "PH-0035B".into()],
            recommended_action: "Isi lubang data indikator RPJMD (LPE 2024-2025, Gini 2025, Stunting, IPKD, Investasi) lalu jalankan `bun run trajectory:report`.".into(),
        });
    }
    if dossiers_filled == 0 && dossiers_kerangka > 0 {
        gaps.push(UnderutilizedGap {
            gap_id: "GAP-DOSIER-01".into(),
            dimension: "rpjmd".into(),
            severity: "kritis".into(),
            title: format!("0/{} dosier indikator terisi bagian pakar lapangan", dossiers_kerangka),
            detail: "Seluruh 26 dosier masih berstatus 'kerangka', termasuk 6 dosier prioritas (Kemiskinan, TPT, Pertumbuhan Ekonomi, IPM, Gini, Stunting).".into(),
            roadmap_refs: vec!["PH-0019P".into()],
            recommended_action: "Isi bagian pakar 6 dosier gelombang pertama di docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/ lalu cek dengan `bun run dossier:check`.".into(),
        });
    }

    // 2. OPD Bank Oneda diversity
    let opd_prof = read_json_opt(
        &repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json"),
    );
    let mut total_opds = 0usize;
    let mut total_datasets = 0usize;
    let mut total_resources = 0usize;
    let mut lk01_filled = 0usize;
    let mut lk01_missing_opds = Vec::new();
    let mut schema_profiled_opds = 0usize;
    let mut thin_opds = Vec::new();
    let mut stale_opds = Vec::new();
    let mut legacy_xls = 0usize;
    let mut lowercase_fmt = 0usize;
    let mut ds_counts: Vec<usize> = Vec::new();

    if let Some(opds) = opd_prof
        .as_ref()
        .and_then(|o| o.get("opds"))
        .and_then(Value::as_array)
    {
        total_opds = opds.len();
        for o in opds {
            let name = o.get("short_name").and_then(Value::as_str).unwrap_or("");
            let ds = o.get("ckan_datasets").and_then(Value::as_u64).unwrap_or(0) as usize;
            let res = o.get("ckan_resources").and_then(Value::as_u64).unwrap_or(0) as usize;
            ds_counts.push(ds);
            total_datasets += ds;
            total_resources += res;
            if o.get("lk01_kamus_sds_filled")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                lk01_filled += 1;
            } else {
                lk01_missing_opds.push(name.to_string());
            }
            if o.get("schema_profiled_ph0013c")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                schema_profiled_opds += 1;
                if let Some(max_yr) = o
                    .get("year_range_profiled")
                    .and_then(Value::as_array)
                    .and_then(|a| a.get(1))
                    .and_then(Value::as_i64)
                {
                    if max_yr <= 2023 {
                        stale_opds.push(format!("{name} (terhenti {max_yr})"));
                    }
                }
            }
            if ds <= 5 {
                thin_opds.push(format!("{name} ({ds} DS)"));
            }
            legacy_xls += o
                .get("ckan_xls_legacy_count")
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize;
            lowercase_fmt += o
                .get("ckan_lowercase_format_count")
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize;
        }
    }
    ds_counts.sort_by(|a, b| b.cmp(a));
    let top3_sum: usize = ds_counts.iter().take(3).sum();
    let opd_summary = OpdDiversitySummary {
        total_opds,
        total_datasets,
        total_resources,
        lk01_filled,
        lk01_missing_opds: lk01_missing_opds.clone(),
        schema_profiled_opds,
        schema_unprofiled_opds: total_opds.saturating_sub(schema_profiled_opds),
        thin_opds_le_5_datasets: thin_opds.clone(),
        stale_profiled_opds: stale_opds.clone(),
        legacy_xls_resources: legacy_xls,
        lowercase_format_resources: lowercase_fmt,
        top3_dataset_share_pct: pct(top3_sum, total_datasets),
    };

    if !lk01_missing_opds.is_empty() {
        gaps.push(UnderutilizedGap {
            gap_id: "GAP-OPD-01".into(),
            dimension: "opd".into(),
            severity: "tinggi".into(),
            title: format!("{} OPD belum mengisi LK-01 Kamus SDS", lk01_missing_opds.len()),
            detail: format!("OPD belum mengisi LK-01: {}.", lk01_missing_opds.join(", ")),
            roadmap_refs: vec!["PH-0017".into()],
            recommended_action: "Prioritaskan pendampingan pengisian LK-01 & SDSN bagi 4 OPD tersebut pada sesi Forum SDI/PSS 2027.".into(),
        });
    }
    if opd_summary.schema_unprofiled_opds > 0 || !thin_opds.is_empty() || !stale_opds.is_empty() {
        let title = if opd_summary.schema_unprofiled_opds > 0 {
            format!(
                "Ketimpangan dataset OPD tinggi (Top-3 kuasai {}%) & {}/{} OPD belum diprofilkan skemanya",
                opd_summary.top3_dataset_share_pct,
                opd_summary.schema_unprofiled_opds,
                opd_summary.total_opds
            )
        } else {
            format!(
                "Skema 23/23 OPD sudah 100% terprofil, namun ketimpangan volume tinggi (Top-3 kuasai {}%) & {} OPD terhenti <=2023",
                opd_summary.top3_dataset_share_pct,
                stale_opds.len()
            )
        };
        gaps.push(UnderutilizedGap {
            gap_id: "GAP-OPD-02".into(),
            dimension: "opd".into(),
            severity: if opd_summary.schema_unprofiled_opds > 0 { "tinggi".into() } else { "sedang".into() },
            title,
            detail: format!(
                "{} OPD baru punya <=5 dataset ({}); {} berkas masih .XLS lawas; OPD terhenti <=2023: {}.",
                thin_opds.len(),
                thin_opds.join(", "),
                legacy_xls,
                if stale_opds.is_empty() { "-".to_string() } else { stale_opds.join(", ") }
            ),
            roadmap_refs: vec!["PH-0017".into(), "PH-0036C".into()],
            recommended_action: "Jalankan `bun run release:gate` pada berkas OPD prioritas dan terapkan ARC 2027 (EPSS 20302) bagi OPD terhenti <=2023.".into(),
        });
    }

    // 3. DSSD SIPD e-Walidata diversity across urusan
    let dssd_val = read_json_opt(
        &repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/dssd-sipd-ewalidata-6102-catalog.json"),
    );
    let mut total_catalog = 0usize;
    let mut kab_inds = 0usize;
    let mut total_filled_non_zero = 0usize;
    let mut urusan_rows: Vec<UrusanCoverageRow> = Vec::new();

    if let Some(dv) = dssd_val.as_ref() {
        kab_inds = dv
            .get("kabupaten_indicators")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize;
        let urusan_lookup: BTreeMap<String, String> = dv
            .get("urusan_lookup")
            .and_then(Value::as_object)
            .map(|m| {
                m.iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let mut u_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        if let Some(inds) = dv.get("indicators").and_then(Value::as_array) {
            total_catalog = inds.len();
            for ind in inds {
                let has_non_zero = ind
                    .get("values")
                    .and_then(Value::as_object)
                    .map(|vals| {
                        vals.values().any(|v| {
                            let s = v.as_str().unwrap_or("").trim();
                            !s.is_empty() && s != "0" && s != "0.0"
                        })
                    })
                    .unwrap_or(false);
                if has_non_zero {
                    total_filled_non_zero += 1;
                }
                if let Some(us) = ind.get("urusan").and_then(Value::as_array) {
                    for u in us {
                        if let Some(code) = u.as_str() {
                            let entry = u_counts.entry(code.to_string()).or_insert((0, 0));
                            entry.0 += 1;
                            if has_non_zero {
                                entry.1 += 1;
                            }
                        }
                    }
                }
            }
        }
        // Keep Mempawah-relevant urusan (exclude Aceh/Papua 9.*, admin kota/kec 7.*, placeholder X.XX, & 0-filled non-devolved forestry/mining/transmigration only if 0 filled & non-kabkot)
        for (code, (tot, fil)) in u_counts {
            if code.starts_with("9.")
                || code.starts_with("7.")
                || code == "X.XX"
                || code == "5.06"
                || code == "5.07"
            {
                continue;
            }
            if tot >= 10 {
                let name = urusan_lookup
                    .get(&code)
                    .cloned()
                    .unwrap_or_else(|| code.clone());
                urusan_rows.push(UrusanCoverageRow {
                    urusan_code: code,
                    urusan_name: name,
                    filled: fil,
                    total: tot,
                    fill_pct: pct(fil, tot),
                });
            }
        }
    }

    let mut lowest_u = urusan_rows.clone();
    lowest_u.sort_by(|a, b| a.fill_pct.total_cmp(&b.fill_pct));
    let lowest_10: Vec<UrusanCoverageRow> = lowest_u
        .into_iter()
        .filter(|r| r.filled > 0) // exclude non-devolved provincial-only urusan (0 filled) so signal stays actionable
        .take(8)
        .collect();

    let mut highest_u = urusan_rows.clone();
    highest_u.sort_by(|a, b| b.fill_pct.total_cmp(&a.fill_pct));
    let highest_5: Vec<UrusanCoverageRow> = highest_u.into_iter().take(5).collect();

    let dssd_denom = if kab_inds > 0 { kab_inds } else { total_catalog };
    let dssd_summary = DssdDiversitySummary {
        total_catalog_indicators: total_catalog,
        kabupaten_indicators: kab_inds,
        total_filled_non_zero,
        overall_fill_pct: pct(total_filled_non_zero, dssd_denom),
        active_urusan_count: urusan_rows.iter().filter(|r| r.filled > 0).count(),
        lowest_coverage_urusan: lowest_10.clone(),
        highest_coverage_urusan: highest_5,
    };

    if !lowest_10.is_empty() {
        let top_low: Vec<String> = lowest_10
            .iter()
            .take(5)
            .map(|r| format!("{} ({:.1}%: {}/{})", r.urusan_code, r.fill_pct, r.filled, r.total))
            .collect();
        gaps.push(UnderutilizedGap {
            gap_id: "GAP-DSSD-01".into(),
            dimension: "dssd".into(),
            severity: "tinggi".into(),
            title: format!(
                "Keterisian DSSD SIPD non-nol baru {:.1}% ({}/{}) — beberapa urusan vital < 20%",
                dssd_summary.overall_fill_pct, total_filled_non_zero, dssd_denom
            ),
            detail: format!("Urusan aktif dengan keterisian terendah: {}.", top_low.join("; ")),
            roadmap_refs: vec!["PH-0016".into(), "PH-0019F".into()],
            recommended_action: "Bawa daftar urusan <20% (termasuk 1.04 Perumahan, 2.17 KUKM, 2.08 PPPA, 1.03 PUPR) ke koordinasi Walidata Diskominfo & Bapperida.".into(),
        });
    }

    // 4. Spatial / Desa diversity (67 desa/kelurahan across 9 kecamatan)
    let master_geo = read_json_opt(
        &repo_root.join("docs/references/04-desa-kelurahan/61.02-mempawah/master-kode-wilayah-10digit.json"),
    );
    let desa_cantik = read_json_opt(
        &repo_root.join("docs/references/04-desa-kelurahan/61.02-mempawah/profil-4-desa-cantik-mempawah.json"),
    );
    let desa_all67 = read_json_opt(
        &repo_root.join("docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json"),
    );

    let mut all_kecs: BTreeSet<String> = BTreeSet::new();
    let mut total_desa = 0usize;
    let mut cw_matched = 0usize;
    if let Some(cw) = master_geo
        .as_ref()
        .and_then(|g| g.get("crosswalk_67_villages"))
        .and_then(Value::as_array)
    {
        total_desa = cw.len();
        for r in cw {
            if let Some(k) = r.get("kemendagri_kec").and_then(Value::as_str) {
                all_kecs.insert(k.to_string());
            }
            if r.get("match_status")
                .and_then(Value::as_str)
                .map(|s| s.starts_with("matched"))
                .unwrap_or(false)
            {
                cw_matched += 1;
            }
        }
    }
    let mut dc_kecs: BTreeSet<String> = BTreeSet::new();
    let mut dc_count = 0usize;
    if let Some(vs) = desa_cantik
        .as_ref()
        .and_then(|d| d.get("villages"))
        .and_then(Value::as_array)
    {
        dc_count = vs.len();
        for v in vs {
            if let Some(k) = v.get("kecamatan_name").and_then(Value::as_str) {
                dc_kecs.insert(k.to_string());
            }
        }
    }
    let kec_profiled = desa_all67
        .as_ref()
        .and_then(|d| d.get("kecamatan").and_then(Value::as_array).map(|a| a.len()))
        .unwrap_or(dc_kecs.len());
    let villages_baseline_profiled = desa_all67
        .as_ref()
        .and_then(|d| d.get("villages").and_then(Value::as_array).map(|a| a.len()))
        .unwrap_or(dc_count);
    let kec_without: Vec<String> = all_kecs.difference(&dc_kecs).cloned().collect();
    let desa_summary = DesaDiversitySummary {
        total_kecamatan: all_kecs.len(),
        total_desa_kelurahan: total_desa,
        crosswalk_matched: cw_matched,
        kecamatan_profiled: kec_profiled,
        villages_baseline_profiled,
        desa_cantik_profiled: dc_count,
        kecamatan_with_desa_cantik: dc_kecs.len(),
        kecamatan_without_desa_cantik: kec_without.clone(),
    };

    if dc_count < total_desa {
        let title = if villages_baseline_profiled >= total_desa && total_desa > 0 {
            format!(
                "Profil baseline Wilkerstat sudah {}/{} desa (100%), namun pembinaan intensif Desa Cantik baru {}/{} di 1 kecamatan",
                villages_baseline_profiled, total_desa, dc_count, total_desa
            )
        } else {
            format!(
                "Profil & data desa terkurasi baru mencakup {}/{} desa ({:.1}%) di 1 dari {} kecamatan",
                villages_baseline_profiled,
                total_desa,
                pct(villages_baseline_profiled, total_desa),
                all_kecs.len()
            )
        };
        gaps.push(UnderutilizedGap {
            gap_id: "GAP-DESA-01".into(),
            dimension: "desa".into(),
            severity: "sedang".into(),
            title,
            detail: format!(
                "Crosswalk 10-digit ({}/{}) & profil baseline Wilkerstat ({}/{}) lengkap; 8 kecamatan belum punya lokus intensif Desa Cantik: {}.",
                cw_matched,
                total_desa,
                villages_baseline_profiled,
                total_desa,
                kec_without.join(", ")
            ),
            roadmap_refs: vec!["PH-0071".into(), "PH-0073..PH-0078".into()],
            recommended_action: "Gunakan profil 67 desa & skema PH-0072 untuk perluasan lokus Desa Cantik 2027 dan sinkronisasi Prodeskel/RKP Desa pada 8 kecamatan lain.".into(),
        });
    }

    // 5. Multimodal source channels
    let bps_6104_vars = read_json_opt(
        &repo_root.join("docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6104.json"),
    )
    .and_then(|v| {
        v.pointer("/counts/var")
            .or_else(|| v.pointer("/counts/variables"))
            .or_else(|| v.pointer("/var"))
            .and_then(|x| x.as_u64().or_else(|| x.as_array().map(|a| a.len() as u64)))
    })
    .unwrap_or(0) as usize;
    let bps_6100_vars = read_json_opt(
        &repo_root.join("docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6100.json"),
    )
    .and_then(|v| {
        v.pointer("/counts/var")
            .or_else(|| v.pointer("/counts/variables"))
            .or_else(|| v.pointer("/var"))
            .and_then(|x| x.as_u64().or_else(|| x.as_array().map(|a| a.len() as u64)))
    })
    .unwrap_or(0) as usize;
    let pdf_count = count_files_with_ext(&repo_root.join("docs/references"), "pdf");
    let transcript_md_count = count_files_with_ext(
        &repo_root.join("docs/references/01-nasional/transkrip-video"),
        "md",
    )
    .saturating_sub(1); // exclude README.md
    let djpk_years = read_json_opt(
        &repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json"),
    )
    .and_then(|v| v.get("summary_series_2020_2026").and_then(Value::as_array).map(|a| a.len()))
    .unwrap_or(0);

    let source_channels = vec![
        SourceChannelRow {
            channel: "WebAPI BPS Kab. Mempawah (6104)".into(),
            tier: "kabkot".into(),
            format: "REST JSON / SDMX".into(),
            items_available: bps_6104_vars,
            status: "aktif_terindeks".into(),
        },
        SourceChannelRow {
            channel: "WebAPI BPS Prov. Kalbar (6100)".into(),
            tier: "provinsi".into(),
            format: "REST JSON / SDMX".into(),
            items_available: bps_6100_vars,
            status: "aktif_terindeks".into(),
        },
        SourceChannelRow {
            channel: "Bank Oneda CKAN Mempawah (23 OPD)".into(),
            tier: "opd".into(),
            format: "CKAN JSON + CSV/XLSX/XLS".into(),
            items_available: total_datasets,
            status: if schema_profiled_opds >= total_opds && total_opds > 0 {
                "teraudit_23opd_100pct_terprofil".into()
            } else {
                format!("teraudit_{schema_profiled_opds}opd_terprofil")
            },
        },
        SourceChannelRow {
            channel: "DSSD SIPD e-Walidata (6102)".into(),
            tier: "kabkot".into(),
            format: "Public JSON + Subkegiatan APBD".into(),
            items_available: kab_inds,
            status: "teraudit_keterisian_parsial".into(),
        },
        SourceChannelRow {
            channel: "SIKD DJPK Kemenkeu (APBD & TKDD 14/05)".into(),
            tier: "nasional".into(),
            format: "SpreadsheetML XML".into(),
            items_available: djpk_years,
            status: "aktif_terindeks_2020_2026".into(),
        },
        SourceChannelRow {
            channel: "Wilkerstat 2026_1 & GeoJSON Spasial".into(),
            tier: "desa".into(),
            format: "GeoJSON + CSV (1.333 SLS)".into(),
            items_available: cw_matched,
            status: "lengkap_67_desa".into(),
        },
        SourceChannelRow {
            channel: "Arsip Regulasi & Pelatihan (PDF + Ekstraksi)".into(),
            tier: "nasional_daerah".into(),
            format: "PDF + TXT/MD (FTS-ready)".into(),
            items_available: pdf_count,
            status: "aktif_terverifikasi".into(),
        },
        SourceChannelRow {
            channel: "Transkrip Video Bimtek & Rapat DPR (YouTube)".into(),
            tier: "nasional".into(),
            format: "Markdown Timestamp".into(),
            items_available: transcript_md_count,
            status: if transcript_md_count == 0 { "kosong_menunggu_transkrip".into() } else { "aktif".into() },
        },
    ];

    if transcript_md_count == 0 {
        gaps.push(UnderutilizedGap {
            gap_id: "GAP-SRC-01".into(),
            dimension: "sources".into(),
            severity: "sedang".into(),
            title: "Kanal transkrip video (bimtek BPS & Panja RUU Statistik) masih 0 berkas".into(),
            detail: "Antrean perdana (TVR Parlemen 2026-11-30 Panja RUU Statistik qtN657kyp-s) sudah tercatat tetapi belum memiliki teks transkrip.".into(),
            roadmap_refs: vec!["PH-0010".into(), "PH-0011".into(), "PH-0105".into()],
            recommended_action: "Simpan transkrip ke docs/references/01-nasional/transkrip-video/ lalu indeks ke PostgreSQL FTS via `sin ingest file`.".into(),
        });
    }

    // 6. Optional Live PostgreSQL 16 database diversity checks
    if let Some(db) = db_snapshot.as_ref() {
        if !db.tiers_with_zero_observations.is_empty() {
            gaps.push(UnderutilizedGap {
                gap_id: "GAP-DB-01".into(),
                dimension: "db".into(),
                severity: "tinggi".into(),
                title: format!(
                    "{} tingkatan pemerintahan masih 0 observasi di PostgreSQL 16",
                    db.tiers_with_zero_observations.len()
                ),
                detail: format!(
                    "Tingkatan kosong di DB live: {} (total observasi aktif: {}, dokumen FTS: {}, graf: {}).",
                    db.tiers_with_zero_observations.join(", "),
                    db.total_observations_current,
                    db.total_knowledge_documents,
                    db.total_entity_links
                ),
                roadmap_refs: vec!["PH-0031B".into()],
                recommended_action: "Jalankan `sin ingest snapshot` dan `sin ingest file` untuk mengisi tingkatan kecamatan/provinsi/nasional serta indeks PDF regulasi ke FTS.".into(),
            });
        }
        if db.total_knowledge_documents == 0 {
            gaps.push(UnderutilizedGap {
                gap_id: "GAP-DB-02".into(),
                dimension: "db".into(),
                severity: "sedang".into(),
                title: "Indeks Full-Text Search dokumen (knowledge_documents) di PostgreSQL masih kosong".into(),
                detail: format!(
                    "Tersedia {} PDF regulasi/pelatihan di repo, tetapi 0 dokumen sudah diindeks ke `document_chunks` untuk `sin search`.",
                    pdf_count
                ),
                roadmap_refs: vec!["PH-0031B".into()],
                recommended_action: "Ingest PDF/MD inti (Perda RPJMD, PP 13/2019, 5 Quick-Win EPSS) lewat `sin ingest file ...` agar langsung bisa dicari dengan `sin search`.".into(),
            });
        }
        if !db.failed_validation_rules.is_empty() {
            gaps.push(UnderutilizedGap {
                gap_id: "GAP-DB-03".into(),
                dimension: "db".into(),
                severity: "tinggi".into(),
                title: format!(
                    "{} aturan validasi GSBPM/EPSS berstatus GAGAL di database sentral",
                    db.failed_validation_rules.len()
                ),
                detail: format!("Aturan gagal: {}.", db.failed_validation_rules.join(", ")),
                roadmap_refs: vec!["PH-0036C".into()],
                recommended_action: "Jalankan `sin quality --json` untuk merinci OPD penyebab gagal validasi dan bawa ke pembinaan EPSS.".into(),
            });
        }
    }

    // Build dimension scorecard
    let rpjmd_pct = pct(rpjmd_with_data, rpjmd_total);
    let dossier_pct = pct(dossiers_filled, dossiers_filled + dossiers_kerangka);
    let opd_profile_pct = pct(schema_profiled_opds, total_opds);
    let lk01_pct = pct(lk01_filled, total_opds);
    let dssd_pct = dssd_summary.overall_fill_pct;
    let desa_pct = pct(villages_baseline_profiled, total_desa);
    let active_channels = source_channels.iter().filter(|s| s.items_available > 0).count();
    let src_pct = pct(active_channels, source_channels.len());

    let mut dimensions = vec![
        DimensionScore {
            dimension: "rpjmd".into(),
            label: "Realisasi 26 Target RPJMD (Snapshot Publik)".into(),
            covered: rpjmd_with_data,
            total: rpjmd_total,
            coverage_pct: rpjmd_pct,
            status: status_from_pct(rpjmd_pct),
            highlight: format!("{} terisi, {} belum ada data", rpjmd_with_data, rpjmd_summary.missing_snapshot_data_count),
        },
        DimensionScore {
            dimension: "dosier".into(),
            label: "Konteks Pakar 26 Dosier RPJMD".into(),
            covered: dossiers_filled,
            total: dossiers_filled + dossiers_kerangka,
            coverage_pct: dossier_pct,
            status: status_from_pct(dossier_pct),
            highlight: format!("{} terisi, {} masih kerangka", dossiers_filled, dossiers_kerangka),
        },
        DimensionScore {
            dimension: "opd_lk01".into(),
            label: "Kelengkapan LK-01 Kamus SDS (23 OPD)".into(),
            covered: lk01_filled,
            total: total_opds,
            coverage_pct: lk01_pct,
            status: status_from_pct(lk01_pct),
            highlight: format!("4 OPD belum isi: {}", lk01_missing_opds.join(", ")),
        },
        DimensionScore {
            dimension: "opd_schema".into(),
            label: "Audit Skema Berkas Aktual OPD (Bank Oneda)".into(),
            covered: schema_profiled_opds,
            total: total_opds,
            coverage_pct: opd_profile_pct,
            status: status_from_pct(opd_profile_pct),
            highlight: if opd_summary.schema_unprofiled_opds == 0 {
                format!("{}/{} OPD (100%) terprofil berkas aktualnya; {} OPD terhenti <=2023", schema_profiled_opds, total_opds, stale_opds.len())
            } else {
                format!("{} OPD terprofil; {} OPD menyusul", schema_profiled_opds, opd_summary.schema_unprofiled_opds)
            },
        },
        DimensionScore {
            dimension: "dssd".into(),
            label: "Keterisian DSSD SIPD e-Walidata (Non-Nol)".into(),
            covered: total_filled_non_zero,
            total: dssd_denom,
            coverage_pct: dssd_pct,
            status: status_from_pct(dssd_pct),
            highlight: format!("{} urusan aktif; urusan terendah mulai {:.1}%", dssd_summary.active_urusan_count, lowest_10.first().map(|r| r.fill_pct).unwrap_or(0.0)),
        },
        DimensionScore {
            dimension: "desa".into(),
            label: "Profil Terstandar 67 Desa/Kel & 9 Kec (PH-0072)".into(),
            covered: villages_baseline_profiled,
            total: total_desa,
            coverage_pct: desa_pct,
            status: status_from_pct(desa_pct),
            highlight: format!(
                "Crosswalk 10-digit {}/{}; baseline Wilkerstat {}/{} ({} kec); Desa Cantik intensif {}/{}",
                cw_matched, total_desa, villages_baseline_profiled, total_desa, kec_profiled, dc_count, total_desa
            ),
        },
        DimensionScore {
            dimension: "sources".into(),
            label: "Keragaman Kanal Sumber Multimodal".into(),
            covered: active_channels,
            total: source_channels.len(),
            coverage_pct: src_pct,
            status: status_from_pct(src_pct),
            highlight: if active_channels == source_channels.len() {
                format!("{}/{} kanal multimodal aktif (100%, termasuk transkrip video via yt-api-gateway)", active_channels, source_channels.len())
            } else {
                format!("{}/{} kanal aktif; {} kanal masih 0", active_channels, source_channels.len(), source_channels.len() - active_channels)
            },
        },
    ];

    if let Some(db) = db_snapshot.as_ref() {
        let covered_tiers = 6usize.saturating_sub(db.tiers_with_zero_observations.len());
        let tier_pct = pct(covered_tiers, 6);
        dimensions.push(DimensionScore {
            dimension: "db".into(),
            label: "Cakupan 6 Tingkatan di PostgreSQL 16 Live".into(),
            covered: covered_tiers,
            total: 6,
            coverage_pct: tier_pct,
            status: status_from_pct(tier_pct),
            highlight: format!(
                "{} observasi aktif, {} dokumen FTS, {} graf relasi",
                db.total_observations_current, db.total_knowledge_documents, db.total_entity_links
            ),
        });
    }

    let overall_readiness_pct = if dimensions.is_empty() {
        0.0
    } else {
        let sum: f64 = dimensions.iter().map(|d| d.coverage_pct).sum();
        ((sum / dimensions.len() as f64) * 10.0).round() / 10.0
    };

    // Sort gaps by severity: kritis > tinggi > sedang
    let sev_rank = |s: &str| match s {
        "kritis" => 0,
        "tinggi" => 1,
        _ => 2,
    };
    gaps.sort_by_key(|g| (sev_rank(&g.severity), g.gap_id.clone()));

    let filtered_gaps: Vec<UnderutilizedGap> = match focus {
        DiversityFocus::All => gaps,
        other => gaps
            .into_iter()
            .filter(|g| g.dimension == other.as_str())
            .collect(),
    };

    let next_actions = vec![
        "Lihat fokus spesifik: `sin diversity --focus rpjmd|opd|dssd|desa|sources|db`".into(),
        "Sertakan audit PostgreSQL 16 live: `sin diversity --with-db --json`".into(),
        "Cek kesiapan rilis berkas OPD: `bun run release:gate -- --file <berkas.csv> --opd <OPD>`".into(),
    ];

    Ok(DiversityReport {
        schema_version: "1.0.0".into(),
        focus: focus.as_str().into(),
        overall_readiness_pct,
        dimensions,
        underutilized_gaps: filtered_gaps,
        rpjmd: if matches!(focus, DiversityFocus::All | DiversityFocus::Rpjmd) {
            Some(rpjmd_summary)
        } else {
            None
        },
        opd: if matches!(focus, DiversityFocus::All | DiversityFocus::Opd) {
            Some(opd_summary)
        } else {
            None
        },
        dssd: if matches!(focus, DiversityFocus::All | DiversityFocus::Dssd) {
            Some(dssd_summary)
        } else {
            None
        },
        desa: if matches!(focus, DiversityFocus::All | DiversityFocus::Desa) {
            Some(desa_summary)
        } else {
            None
        },
        source_channels: if matches!(focus, DiversityFocus::All | DiversityFocus::Sources) {
            Some(source_channels)
        } else {
            None
        },
        database: if matches!(focus, DiversityFocus::All | DiversityFocus::Db) {
            db_snapshot
        } else {
            None
        },
        next_actions,
    })
}
