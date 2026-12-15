use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::error::SinResult;
use crate::store::CentralStore;
use crate::welfare::WELFARE_SNAPSHOT_REL;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroTargetPoint {
    pub year: String,
    pub actual: Option<f64>,
    pub target: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_low: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_high: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroTargetIndicator {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub unit: String,
    pub decimals: u8,
    /// `"higher"` (naik lebih baik) atau `"lower"` (turun lebih baik)
    pub direction: String,
    pub latest_period: String,
    pub latest_actual: f64,
    pub target_2026_label: String,
    pub target_2030_label: String,
    /// `"melampaui_2030"` | `"di_atas_target"` | `"perlu_percepatan"`
    pub status: String,
    pub status_label: String,
    /// `"ok"` | `"warn"` | `"neutral"`
    pub tone: String,
    pub gap_summary: String,
    pub policy_note: String,
    pub source_actual: String,
    pub source_target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provisional_note: Option<String>,
    pub points: Vec<MacroTargetPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroTargetTrackerReport {
    pub ref_area_code: String,
    pub ref_area_name: String,
    pub data_source_mode: String,
    pub horizon_label: String,
    pub source_target: String,
    pub source_actual: String,
    pub count_melampaui_2030: usize,
    pub count_di_atas_target: usize,
    pub count_perlu_percepatan: usize,
    pub indicators: Vec<MacroTargetIndicator>,
}

struct TargetSpec {
    id: &'static str,
    pg_indicator: &'static str,
    name: &'static str,
    short_name: &'static str,
    unit: &'static str,
    decimals: u8,
    higher_is_better: bool,
    start_year: u16,
    /// `(year, target_low, target_high)` — untuk target titik tunggal, low == high
    targets: &'static [(u16, f64, f64)],
    source_actual: &'static str,
    source_target: &'static str,
    policy_note: &'static str,
}

const TARGET_SOURCE_RPJMD_RKPD: &str =
    "Perda RPJMD Kab. Mempawah No. 3/2025 & Paparan Forum Konsultasi Publik Ranwal RKPD Bapperida Mempawah (hal. 9/12)";

const MEMPAWAH_TARGET_SPECS: &[TargetSpec] = &[
    TargetSpec {
        id: "ipm",
        pg_indicator: "bps.ipm",
        name: "Indeks Pembangunan Manusia (IPM)",
        short_name: "IPM",
        unit: " poin",
        decimals: 2,
        higher_is_better: true,
        start_year: 2015,
        targets: &[
            (2025, 70.42, 70.42),
            (2026, 70.82, 70.82),
            (2027, 71.23, 71.23),
            (2028, 71.64, 71.64),
            (2029, 72.05, 72.05),
            (2030, 72.46, 72.46),
        ],
        source_actual: "BPS Kab. Mempawah — IPM Metode Baru (2015–2026)",
        source_target: TARGET_SOURCE_RPJMD_RKPD,
        policy_note: "Capaian 2026 (71,49) sudah melampaui target 2026 (70,82) maupun 2027 (71,23); tinggal +0,97 poin dalam 4 tahun menuju 2030 (72,46).",
    },
    TargetSpec {
        id: "kemiskinan",
        pg_indicator: "bps.miskin_persen",
        name: "Tingkat Kemiskinan (P0)",
        short_name: "Kemiskinan",
        unit: "%",
        decimals: 2,
        higher_is_better: false,
        start_year: 2015,
        targets: &[
            (2025, 4.80, 4.80),
            (2026, 4.77, 4.77),
            (2027, 4.74, 4.74),
            (2028, 4.71, 4.71),
            (2029, 4.68, 4.68),
            (2030, 4.65, 4.65),
        ],
        source_actual: "BPS Kab. Mempawah — Susenas Maret Persentase Penduduk Miskin (2015–2026)",
        source_target: TARGET_SOURCE_RPJMD_RKPD,
        policy_note: "Persentase kemiskinan 2026 (4,01%) sudah melampaui target 2030 (4,65%); fokus bergeser ke keluarga rentan Desil 1 yang belum tersentuh bantuan.",
    },
    TargetSpec {
        id: "tpt",
        pg_indicator: "bps.tpt",
        name: "Tingkat Pengangguran Terbuka (TPT)",
        short_name: "Pengangguran (TPT)",
        unit: "%",
        decimals: 2,
        higher_is_better: false,
        start_year: 2015,
        targets: &[
            (2025, 6.57, 6.57),
            (2026, 6.42, 6.42),
            (2027, 6.40, 6.40),
            (2028, 6.37, 6.37),
            (2029, 6.26, 6.26),
            (2030, 6.16, 6.16),
        ],
        source_actual: "BPS Kab. Mempawah — Sakernas Agustus TPT (2015–2026; 2016 tdk dirilis kab/kota)",
        source_target: TARGET_SOURCE_RPJMD_RKPD,
        policy_note: "TPT 2026 (4,30%) jauh lebih baik daripada target 2030 (6,16%), namun 57,39% pekerja masih berstatus informal sehingga kualitas kerja tetap wajib dikejar.",
    },
    TargetSpec {
        id: "pertumbuhan_ekonomi",
        pg_indicator: "bps.lpe",
        name: "Pertumbuhan Ekonomi (LPE PDRB)",
        short_name: "Pertumbuhan Ekonomi",
        unit: "%",
        decimals: 2,
        higher_is_better: true,
        start_year: 2015,
        targets: &[
            (2025, 6.65, 6.87),
            (2026, 6.70, 7.08),
            (2027, 6.80, 7.20),
            (2028, 6.90, 7.50),
            (2029, 7.10, 8.00),
            (2030, 7.25, 8.25),
        ],
        source_actual: "BPS Kab. Mempawah — LPE PDRB ADHK 2010 Tahunan (2015–2025) & Sinyal Berjalan TW III 2026 YoY (7,67%; tahunan rilis Feb–Mar 2027)",
        source_target: TARGET_SOURCE_RPJMD_RKPD,
        policy_note: "PDRB tahunan 2026 belum rilis (masih TW IV 2026; final Feb–Mar 2027). Titik 2026* (+7,67% YoY TW III; kumulatif TW I–III c-to-c +8,02%) masih sementara di atas target (6,70%–7,08%), namun belanja warga (PK-RT +4,65%) perlu dikejar.",
    },
    TargetSpec {
        id: "rasio_gini",
        pg_indicator: "bps.gini",
        name: "Rasio Gini (Ketimpangan Pengeluaran)",
        short_name: "Rasio Gini",
        unit: "",
        decimals: 3,
        higher_is_better: false,
        start_year: 2015,
        targets: &[
            (2025, 0.2471, 0.2471),
            (2026, 0.2385, 0.2385),
            (2027, 0.2298, 0.2298),
            (2028, 0.2212, 0.2212),
            (2029, 0.2124, 0.2124),
            (2030, 0.2038, 0.2038),
        ],
        source_actual: "BPS Kab. Mempawah — Rasio Gini Susenas (2015–2025)",
        source_target: TARGET_SOURCE_RPJMD_RKPD,
        policy_note: "Realisasi 2025 (0,257) masih di atas target 2025 (0,2471) & 2026 (0,2385); perlu pemerataan pendapatan kelompok 40% terbawah agar turun menuju 0,2038 di 2030.",
    },
    TargetSpec {
        id: "pdrb_per_kapita",
        pg_indicator: "bps.pdrb_per_kapita_adhb",
        name: "PDRB per Kapita (ADHB)",
        short_name: "PDRB per Kapita",
        unit: " jt",
        decimals: 2,
        higher_is_better: true,
        start_year: 2020,
        targets: &[
            (2026, 47.66, 47.66),
            (2027, 48.46, 48.46),
            (2028, 51.58, 51.58),
            (2029, 55.02, 55.02),
            (2030, 59.10, 59.10),
        ],
        source_actual: "BPS Kab. Mempawah — PDRB per Kapita ADHB (2020–2025, Juta Rupiah)",
        source_target: "Paparan Forum Konsultasi Publik Ranwal RKPD Bapperida Kab. Mempawah (hal. 9/12)",
        policy_note: "Realisasi 2025 Rp43,16 juta naik rata-rata +Rp3,64 jt/tahun (2022–2025); butuh tambahan +Rp4,50 juta untuk menembus target 2026 (Rp47,66 juta) & +Rp15,94 juta ke 2030.",
    },
];

fn fmt_id(val: f64, decimals: u8) -> String {
    let d = usize::from(decimals);
    format!("{val:.d$}").replace('.', ",")
}

fn format_target_pair(low: f64, high: f64, decimals: u8, unit: &str) -> String {
    if (high - low).abs() < 1e-6 {
        format!("{}{unit}", fmt_id(low, decimals))
    } else {
        format!("{}–{}{unit}", fmt_id(low, decimals), fmt_id(high, decimals))
    }
}

fn load_fallback_actuals_from_snapshot(
    repo_root: &Path,
) -> BTreeMap<(String, u16), f64> {
    let mut map = BTreeMap::new();
    let path = repo_root.join(WELFARE_SNAPSHOT_REL);
    let Ok(raw) = fs::read_to_string(&path) else {
        return map;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return map;
    };

    let insert_obj = |target_map: &mut BTreeMap<(String, u16), f64>,
                      ind: &str,
                      obj: Option<&serde_json::Map<String, serde_json::Value>>| {
        if let Some(m) = obj {
            for (k, v) in m {
                if let (Ok(yr), Some(num)) = (k.parse::<u16>(), v.as_f64()) {
                    target_map.insert((ind.to_string(), yr), num);
                }
            }
        }
    };

    insert_obj(
        &mut map,
        "bps.lpe",
        val.pointer("/meter_1_production_enclave/pdrb_lpe_pct")
            .and_then(|v| v.as_object()),
    );
    insert_obj(
        &mut map,
        "bps.pdrb_per_kapita_adhb",
        val.pointer("/meter_1_production_enclave/pdrb_per_kapita_adhb_juta_rp")
            .and_then(|v| v.as_object()),
    );
    insert_obj(
        &mut map,
        "bps.gini",
        val.pointer("/meter_2_household_wallet/gini_ratio")
            .and_then(|v| v.as_object()),
    );
    insert_obj(
        &mut map,
        "bps.tpt",
        val.pointer("/meter_3_job_quality/tpt_pct")
            .and_then(|v| v.as_object()),
    );
    insert_obj(
        &mut map,
        "bps.miskin_persen",
        val.pointer("/meter_4_bottom_mobility/p0_miskin_pct")
            .and_then(|v| v.as_object()),
    );

    // 2026 Q3 YoY LPE sebagai titik pantau berjalan 2026
    if let Some(arr) = val
        .pointer("/meter_1_production_enclave/quarterly_2026_expenditure")
        .and_then(|v| v.as_array())
    {
        if let Some(q3) = arr
            .iter()
            .rev()
            .find_map(|item| item.get("pdrb_yoy_pct").and_then(|v| v.as_f64()))
        {
            map.entry(("bps.lpe".to_string(), 2026)).or_insert(q3);
        }
    }

    // Verified BPS IPM 2015–2026 offline fallback (overridden by live PG `bps.ipm` whenever DB is connected)
    for (yr, ipm) in [
        (2015u16, 63.37f64),
        (2016, 63.84),
        (2017, 64.00),
        (2018, 64.90),
        (2019, 65.50),
        (2020, 66.71),
        (2021, 67.00),
        (2022, 67.91),
        (2023, 68.91),
        (2024, 69.63),
        (2025, 70.59),
        (2026, 71.49),
    ] {
        map.entry(("bps.ipm".to_string(), yr)).or_insert(ipm);
    }

    map
}

/// Memuat pelacak 6 Target Indikator Makro Kab. Mempawah (2015–2030) secara PostgreSQL-First (`INV-PG-FIRST`).
pub async fn load_mempawah_macro_targets_live(
    repo_root: &Path,
    store: Option<&CentralStore>,
) -> SinResult<MacroTargetTrackerReport> {
    let mut actuals = load_fallback_actuals_from_snapshot(repo_root);
    let mut pg_hydrated = false;

    if let Some(st) = store {
        if let Ok(rows) = sqlx::query(
            "SELECT indicator_id, time_period, obs_value
             FROM observations
             WHERE is_current = TRUE
               AND obs_value IS NOT NULL
               AND ref_area_code = '6104'
               AND indicator_id IN (
                   'bps.ipm', 'bps.miskin_persen', 'bps.tpt',
                   'bps.lpe', 'bps.gini', 'bps.pdrb_per_kapita_adhb'
               )
             ORDER BY time_period ASC, obs_id ASC",
        )
        .fetch_all(st.pool())
        .await
        {
            if !rows.is_empty() {
                pg_hydrated = true;
            }
            for r in rows {
                let ind: String = r.try_get("indicator_id")?;
                let tp: String = r.try_get("time_period")?;
                let val: f64 = r.try_get("obs_value")?;
                if let Ok(yr) = tp.trim().parse::<u16>() {
                    actuals.insert((ind, yr), val);
                }
            }
        }
    }

    let mut indicators = Vec::with_capacity(MEMPAWAH_TARGET_SPECS.len());
    let mut count_melampaui_2030 = 0usize;
    let mut count_di_atas_target = 0usize;
    let mut count_perlu_percepatan = 0usize;

    for spec in MEMPAWAH_TARGET_SPECS {
        let mut target_map: BTreeMap<u16, (f64, f64)> = BTreeMap::new();
        for &(yr, lo, hi) in spec.targets {
            target_map.insert(yr, (lo, hi));
        }

        let mut points = Vec::new();
        let mut latest_yr: u16 = spec.start_year;
        let mut latest_val: f64 = 0.0;
        let mut has_actual = false;

        for yr in spec.start_year..=2030 {
            let act = actuals.get(&(spec.pg_indicator.to_string(), yr)).copied();
            if let Some(v) = act {
                latest_yr = yr;
                latest_val = v;
                has_actual = true;
            }
            let (t_mid, t_low, t_high) = match target_map.get(&yr) {
                Some(&(lo, hi)) => {
                    let mid = ((lo + hi) * 0.5 * 10_000.0).round() / 10_000.0;
                    if (hi - lo).abs() > 1e-6 {
                        (Some(mid), Some(lo), Some(hi))
                    } else {
                        (Some(lo), None, None)
                    }
                }
                None => (None, None, None),
            };
            points.push(MacroTargetPoint {
                year: if spec.id == "pertumbuhan_ekonomi" && yr == 2026 && act.is_some() {
                    "2026*".to_string()
                } else {
                    yr.to_string()
                },
                actual: act,
                target: t_mid,
                target_low: t_low,
                target_high: t_high,
            });
        }

        if !has_actual {
            continue;
        }

        let (t26_lo, t26_hi) = target_map.get(&2026).copied().unwrap_or((0.0, 0.0));
        let (t30_lo, t30_hi) = target_map.get(&2030).copied().unwrap_or((0.0, 0.0));
        let target_2026_label = format_target_pair(t26_lo, t26_hi, spec.decimals, spec.unit);
        let target_2030_label = format_target_pair(t30_lo, t30_hi, spec.decimals, spec.unit);

        let beats_2030 = if spec.higher_is_better {
            latest_val >= t30_hi
        } else {
            latest_val <= t30_lo
        };
        let beats_2026 = if spec.higher_is_better {
            latest_val >= t26_lo
        } else {
            latest_val <= t26_hi
        };

        let is_provisional_2026 = spec.id == "pertumbuhan_ekonomi" && latest_yr == 2026;
        let (status, status_label, tone) = if beats_2030 {
            count_melampaui_2030 += 1;
            ("melampaui_2030", "Sudah Lampaui 2030", "ok")
        } else if beats_2026 {
            count_di_atas_target += 1;
            if is_provisional_2026 {
                ("di_atas_target", "Sementara Di Atas Target", "ok")
            } else {
                ("di_atas_target", "Di Atas Jalur Target", "ok")
            }
        } else {
            count_perlu_percepatan += 1;
            ("perlu_percepatan", "Perlu Percepatan", "warn")
        };

        let diff_2026 = if spec.higher_is_better {
            latest_val - t26_lo
        } else {
            t26_hi - latest_val
        };
        let diff_2030 = if spec.higher_is_better {
            latest_val - t30_lo
        } else {
            t30_lo - latest_val
        };

        let gap_summary = if beats_2030 {
            format!(
                "Lebih baik {} dibanding target 2030 ({target_2030_label})",
                fmt_id(diff_2030.abs(), spec.decimals) + spec.unit
            )
        } else if beats_2026 && is_provisional_2026 {
            format!(
                "Sementara berdasar TW III YoY (tahunan 2026 rilis Feb–Mar 2027): di atas target 2026 ({target_2026_label}); jarak ke 2030 tinggal {}",
                fmt_id(diff_2030.abs(), spec.decimals) + spec.unit
            )
        } else if beats_2026 {
            format!(
                "Melampaui target 2026 ({target_2026_label}); jarak ke 2030 tinggal {}",
                fmt_id(diff_2030.abs(), spec.decimals) + spec.unit
            )
        } else {
            format!(
                "Selisih {} dari target 2026 ({target_2026_label}) & {} menuju 2030 ({target_2030_label})",
                fmt_id(diff_2026.abs(), spec.decimals) + spec.unit,
                fmt_id(diff_2030.abs(), spec.decimals) + spec.unit
            )
        };

        let latest_period = if is_provisional_2026 {
            "TW III 2026 (sementara)".to_string()
        } else {
            latest_yr.to_string()
        };
        let provisional_note = if is_provisional_2026 {
            Some(
                "Titik 2026* (+7,67% YoY TW III 2026) masih sementara karena tahun berjalan masih di TW IV 2026; PDRB tahunan 2026 penuh baru dirilis BPS pada Feb–Mar 2027 (laju kumulatif TW I–III c-to-c: +8,02% dari TW I +8,25%, TW II +8,16%, TW III +7,67%)."
                    .to_string(),
            )
        } else {
            None
        };

        indicators.push(MacroTargetIndicator {
            id: spec.id.to_string(),
            name: spec.name.to_string(),
            short_name: spec.short_name.to_string(),
            unit: spec.unit.to_string(),
            decimals: spec.decimals,
            direction: if spec.higher_is_better {
                "higher".into()
            } else {
                "lower".into()
            },
            latest_period,
            latest_actual: latest_val,
            target_2026_label,
            target_2030_label,
            status: status.into(),
            status_label: status_label.into(),
            tone: tone.into(),
            gap_summary,
            policy_note: spec.policy_note.to_string(),
            source_actual: spec.source_actual.to_string(),
            source_target: spec.source_target.to_string(),
            provisional_note,
            points,
        });
    }

    Ok(MacroTargetTrackerReport {
        ref_area_code: "6104".into(),
        ref_area_name: "Kabupaten Mempawah (61.02 / 6104)".into(),
        data_source_mode: if pg_hydrated {
            "postgresql_live".into()
        } else {
            "snapshot_offline_fallback".into()
        },
        horizon_label: "Realisasi BPS 2015–2026 vs Target Resmi 2025–2030".into(),
        source_target: TARGET_SOURCE_RPJMD_RKPD.into(),
        source_actual: "BPS Kab. Mempawah (PostgreSQL Live: IPM, Kemiskinan, TPT, PDRB, Gini, PDRB/Kapita)".into(),
        count_melampaui_2030,
        count_di_atas_target,
        count_perlu_percepatan,
        indicators,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[tokio::test]
    async fn macro_targets_builds_all_6_indicators_with_2030_horizon_and_no_jargon() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..");
        let rep = load_mempawah_macro_targets_live(&root, None)
            .await
            .expect("macro targets load offline");
        assert_eq!(rep.indicators.len(), 6);
        assert_eq!(rep.count_melampaui_2030, 2); // Kemiskinan + TPT
        assert_eq!(rep.count_di_atas_target, 2); // IPM + Pertumbuhan Ekonomi
        assert_eq!(rep.count_perlu_percepatan, 2); // Rasio Gini + PDRB per Kapita

        let pdrb_kap = rep
            .indicators
            .iter()
            .find(|i| i.id == "pdrb_per_kapita")
            .expect("pdrb_per_kapita present");
        assert_eq!(pdrb_kap.target_2026_label, "47,66 jt");
        assert_eq!(pdrb_kap.target_2030_label, "59,10 jt");
        assert_eq!(pdrb_kap.points.first().unwrap().year, "2020");
        assert_eq!(pdrb_kap.points.last().unwrap().year, "2030");

        let lpe = rep
            .indicators
            .iter()
            .find(|i| i.id == "pertumbuhan_ekonomi")
            .expect("lpe present");
        assert_eq!(lpe.target_2026_label, "6,70–7,08%");
        assert_eq!(lpe.target_2030_label, "7,25–8,25%");
        assert_eq!(lpe.status_label, "Sementara Di Atas Target");
        assert_eq!(lpe.latest_period, "TW III 2026 (sementara)");
        assert!(lpe.provisional_note.as_deref().unwrap_or("").contains("Feb–Mar 2027"));
        let pt_2030 = lpe.points.last().unwrap();
        assert_eq!(pt_2030.target_low, Some(7.25));
        assert_eq!(pt_2030.target_high, Some(8.25));

        let serialized = serde_json::to_string(&rep).unwrap().to_lowercase();
        for banned in ["enklave", "divergensi", "lokus", "denominator", "pengungkit"] {
            assert!(
                !serialized.contains(banned),
                "macro targets must not contain rare jargon '{banned}'"
            );
        }
    }
}
