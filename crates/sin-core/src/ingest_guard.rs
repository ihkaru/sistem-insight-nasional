use std::collections::{BTreeMap, HashMap};

use serde_json::{json, Value};

use crate::forensics::{
    is_bounded_share_percentage_metric, is_discrete_integer_count_metric,
    is_three_decimal_thousands_bug,
};
use crate::models::ObservationInput;

/// Summary returned by the deterministic shift-left ingest guard (`apply_ingest_guards`)
/// executed inside `CentralStore::upsert_observations_bitemporal` BEFORE rows hit PostgreSQL.
#[derive(Debug, Clone, Default)]
pub struct IngestGuardSummary {
    pub inspected_rows: usize,
    pub flagged_rows: usize,
    pub flags_by_type: BTreeMap<String, usize>,
}

/// Deterministic sentinel missing-code detector (`-999`, `-99`, `-9999`, `99999`, `999999`, `88888`, `888888`).
pub fn is_sentinel_magic_value(val: f64) -> bool {
    const SENTINELS: [f64; 8] = [
        -999.0, -99.0, -9999.0, -99999.0, 99999.0, 999999.0, 88888.0, 888888.0,
    ];
    SENTINELS.iter().any(|&s| (val - s).abs() < 1e-9)
}

/// Deterministic calendar-year-leaked-into-obs_value detector (classic column-shift parser bug).
/// Returns `true` when `time_period` is a 4-digit year `1990..=2035`, `obs_value == year`,
/// and neither `unit` nor `indicator_name` refers to years/age/duration.
pub fn is_year_as_value_leak(
    time_period: &str,
    obs_value: f64,
    unit: &str,
    indicator_name: &str,
) -> bool {
    let tp = time_period.trim();
    if tp.len() != 4 || !tp.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let Ok(yr) = tp.parse::<i32>() else {
        return false;
    };
    if !(1990..=2035).contains(&yr) || (obs_value - f64::from(yr)).abs() > 1e-9 {
        return false;
    }
    let u = unit.trim().to_ascii_lowercase();
    let n = indicator_name.trim().to_ascii_lowercase();
    let is_temporal_metric = u.contains("tahun")
        || u.contains("usia")
        || u.contains("umur")
        || n.contains("tahun")
        || n.contains("usia")
        || n.contains("umur");
    !is_temporal_metric
}

/// Classify a canonical Indonesian BPS area code into its administrative tier so scale comparisons
/// only compare peers within the same tier (never comparing Provinsi 6100 against Kecamatan 6104080).
pub fn area_tier(code: &str) -> &'static str {
    let c = code.trim();
    if c == "0000" {
        "national"
    } else if c.len() == 4 && c.ends_with("00") {
        "province"
    } else if c.len() == 4 {
        "kabkota"
    } else if c.len() == 7 {
        "kecamatan"
    } else if c.len() >= 10 {
        "desa"
    } else {
        "other"
    }
}

/// Parent administrative code for direct hierarchical checks (`6104080 -> 6104`, `6104 -> 6100`).
pub fn parent_area_code(code: &str) -> Option<String> {
    let c = code.trim();
    if c.len() == 7 && c.chars().all(|ch| ch.is_ascii_digit()) {
        Some(c[..4].to_string())
    } else if c.len() == 4
        && !c.ends_with("00")
        && c != "0000"
        && c.chars().all(|ch| ch.is_ascii_digit())
    {
        Some(format!("{}00", &c[..2]))
    } else {
        None
    }
}

fn push_dq_flag(obs: &mut ObservationInput, flag: &str, summary: &mut IngestGuardSummary) {
    if !obs.attributes.is_object() {
        obs.attributes = json!({});
    }
    let Some(map) = obs.attributes.as_object_mut() else {
        return;
    };
    let arr = map
        .entry("data_quality_flags".to_string())
        .or_insert_with(|| Value::Array(Vec::new()));
    if !arr.is_array() {
        *arr = Value::Array(Vec::new());
    }
    if let Some(items) = arr.as_array_mut() {
        let already = items.iter().any(|v| v.as_str() == Some(flag));
        if !already {
            items.push(Value::String(flag.to_string()));
            *summary.flags_by_type.entry(flag.to_string()).or_insert(0) += 1;
        }
    }
}

/// Shift-left deterministic O(N) quality & structural guard executed inside
/// `CentralStore::upsert_observations_bitemporal` BEFORE writing observations to PostgreSQL.
///
/// Catches anomalies the instant data enters from ANY source family (BPS, CKAN, Kemenkeu, Bappenas, World Bank):
/// 1. Single-row deterministic checks: sentinel magic numbers, calendar-year-as-value leaks,
///    percentage out-of-bounds (`>100` or `<0`), negative discrete counts, `.ddd` thousands-dot bugs.
/// 2. Within-batch multi-level relational checks: parent convex-hull violations on non-additive
///    rates/indexes (`parent` outside `[min(children), max(children)]`), and `child > parent`
///    violations on additive level metrics.
/// 3. Within-batch distributional checks: same-geo-tier multi-order scale spread (`P95/P05 >= 10,000x`).
pub fn apply_ingest_guards(observations: &mut [ObservationInput]) -> IngestGuardSummary {
    let mut summary = IngestGuardSummary {
        inspected_rows: observations.len(),
        ..Default::default()
    };
    if observations.is_empty() {
        return summary;
    }

    let mut row_had_flag = vec![false; observations.len()];

    // Pass 1: O(1) single-row deterministic guards
    for (idx, obs) in observations.iter_mut().enumerate() {
        let Some(val) = obs.obs_value else {
            continue;
        };
        if !val.is_finite() {
            continue;
        }
        let measure_type = obs
            .attributes
            .get("facets")
            .and_then(|f| f.get("measure_type"))
            .and_then(Value::as_str)
            .unwrap_or("level")
            .to_string();
        let name = obs.indicator_name.clone();
        let unit = obs.unit.clone();
        let period = obs.time_period.clone();

        let before = summary.flags_by_type.values().sum::<usize>();
        if is_sentinel_magic_value(val) {
            push_dq_flag(obs, "sentinel_magic_value", &mut summary);
        }
        if is_year_as_value_leak(&period, val, &unit, &name) {
            push_dq_flag(obs, "year_as_value_leak", &mut summary);
        }
        if matches!(measure_type.as_str(), "rate_pct" | "distribution_share")
            && is_bounded_share_percentage_metric(&name, &unit)
            && !(0.0..=100.0).contains(&val)
        {
            push_dq_flag(obs, "upstream_pct_bounds_exceeded", &mut summary);
        }
        if is_discrete_integer_count_metric(&name, &unit) {
            if val < 0.0 {
                push_dq_flag(obs, "upstream_negative_physical_count", &mut summary);
            } else if is_three_decimal_thousands_bug(val) {
                push_dq_flag(obs, "upstream_fractional_integer_count", &mut summary);
            }
        }
        if summary.flags_by_type.values().sum::<usize>() > before {
            row_had_flag[idx] = true;
        }
    }

    // Pass 2: Within-batch hierarchical checks (Convex-Hull on rates/indexes & Child <= Parent on additive levels)
    type SliceKey = (String, String, String); // (indicator_id, time_period, turvar_label)
    let mut slice_rows: HashMap<SliceKey, Vec<usize>> = HashMap::new();
    for (idx, obs) in observations.iter().enumerate() {
        if obs.obs_value.is_none() {
            continue;
        }
        let tv = obs
            .dimensions
            .get("turvar_label")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        slice_rows
            .entry((obs.indicator_id.clone(), obs.time_period.clone(), tv))
            .or_default()
            .push(idx);
    }

    let mut convex_hull_offenders: Vec<usize> = Vec::new();
    let mut child_gt_parent_offenders: Vec<usize> = Vec::new();

    for indices in slice_rows.values() {
        if indices.len() < 2 {
            continue;
        }
        let sample = &observations[indices[0]];
        let id_low = sample.indicator_id.to_ascii_lowercase();
        let name_low = sample.indicator_name.to_ascii_lowercase();
        let mt = sample
            .attributes
            .get("facets")
            .and_then(|f| f.get("measure_type"))
            .and_then(Value::as_str)
            .unwrap_or("level");

        // Index parents by code -> (row_idx, val)
        let mut by_code: HashMap<&str, (usize, f64)> = HashMap::new();
        for &i in indices {
            if let Some(v) = observations[i].obs_value {
                if v.is_finite() {
                    by_code.insert(observations[i].ref_area_code.as_str(), (i, v));
                }
            }
        }

        // 2a. Parent convex-hull for non-additive rates/indexes/averages (excluding gini & distribution_share)
        let is_convex_hull_metric = matches!(
            mt,
            "rate_pct" | "index" | "growth_rate" | "per_capita" | "average_or_intensity"
        ) && !id_low.contains("gini")
            && !name_low.contains("gini");

        if is_convex_hull_metric {
            let mut children_by_parent: HashMap<String, Vec<f64>> = HashMap::new();
            for (&code, &(_, val)) in &by_code {
                if let Some(parent) = parent_area_code(code) {
                    children_by_parent.entry(parent).or_default().push(val);
                }
            }
            for (parent_code, child_vals) in children_by_parent {
                if child_vals.len() < 5 {
                    continue;
                }
                if let Some(&(p_idx, p_val)) = by_code.get(parent_code.as_str()) {
                    let min_c = child_vals.iter().copied().fold(f64::INFINITY, f64::min);
                    let max_c = child_vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    if p_val < min_c - 0.05 || p_val > max_c + 0.05 {
                        convex_hull_offenders.push(p_idx);
                    }
                }
            }
        }

        // 2b. Child <= Parent for strictly additive positive level metrics
        if mt == "level" {
            for (&code, &(c_idx, c_val)) in &by_code {
                if c_val <= 0.0 {
                    continue;
                }
                if let Some(parent_code) = parent_area_code(code) {
                    if let Some(&(_, p_val)) = by_code.get(parent_code.as_str()) {
                        if p_val > 0.0 && c_val > p_val * 1.02 {
                            child_gt_parent_offenders.push(c_idx);
                        }
                    }
                }
            }
        }
    }

    for idx in convex_hull_offenders {
        push_dq_flag(&mut observations[idx], "parent_convex_hull_violation", &mut summary);
        row_had_flag[idx] = true;
    }
    for idx in child_gt_parent_offenders {
        push_dq_flag(&mut observations[idx], "child_exceeds_parent_additive", &mut summary);
        row_had_flag[idx] = true;
    }

    // Pass 3: Same-geo-tier multi-order scale spread (P95/P05 >= 10,000x on level metrics)
    let mut tier_groups: HashMap<(String, &'static str), Vec<(usize, f64)>> = HashMap::new();
    for (idx, obs) in observations.iter().enumerate() {
        let mt = obs
            .attributes
            .get("facets")
            .and_then(|f| f.get("measure_type"))
            .and_then(Value::as_str)
            .unwrap_or("level");
        if mt != "level" {
            continue;
        }
        if let Some(v) = obs.obs_value {
            if v.is_finite() && v > 0.0 {
                let tier = area_tier(&obs.ref_area_code);
                tier_groups
                    .entry((obs.indicator_id.clone(), tier))
                    .or_default()
                    .push((idx, v));
            }
        }
    }

    let mut scale_spread_offenders: Vec<usize> = Vec::new();
    for group in tier_groups.values() {
        if group.len() < 12 {
            continue;
        }
        let mut logs: Vec<f64> = group.iter().map(|(_, v)| v.log10()).collect();
        logs.sort_by(|a, b| a.total_cmp(b));
        let n = logs.len();
        let p05 = logs[(n - 1) * 5 / 100];
        let p50 = logs[n / 2];
        let p95 = logs[(n - 1) * 95 / 100];
        if p95 - p05 >= 4.0 {
            for &(idx, v) in group {
                if (v.log10() - p50).abs() >= 2.0 {
                    scale_spread_offenders.push(idx);
                }
            }
        }
    }
    for idx in scale_spread_offenders {
        push_dq_flag(&mut observations[idx], "intra_indicator_scale_spread", &mut summary);
        row_had_flag[idx] = true;
    }

    summary.flagged_rows = row_had_flag.into_iter().filter(|&f| f).count();
    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facets::extract_canonical_facets;

    fn mk_obs(
        ind_id: &str,
        name: &str,
        area: &str,
        period: &str,
        val: f64,
        unit: &str,
    ) -> ObservationInput {
        let dims = json!({});
        let facets = extract_canonical_facets(ind_id, name, period, unit, &dims);
        ObservationInput {
            indicator_id: ind_id.into(),
            indicator_name: name.into(),
            ref_area_code: area.into(),
            ref_area_tier: crate::models::GovernanceTier::Kabkot,
            time_period: period.into(),
            obs_value: Some(val),
            obs_value_text: None,
            unit: unit.into(),
            dimensions: dims,
            obs_status: Some("final".into()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            attributes: json!({"facets": facets}),
        }
    }

    #[test]
    fn shift_left_catches_sentinels_year_leaks_and_pct_oob_immediately() {
        let mut batch = vec![
            mk_obs("bps.test.1", "Jumlah Sekolah Dasar", "6104", "2024", -999.0, "Unit"),
            mk_obs("bps.test.2", "Produksi Padi", "6104", "2024", 2024.0, "Ton"),
            mk_obs("bps.6100.v146", "Kepemilikan bangunan tempat tinggal", "6100", "2016", 494.0, "Persen"),
            mk_obs("bps.test.3", "Jumlah Pasien Puskesmas", "6104", "2024", 11.554, "Orang"),
            // Legitimate age/year metric must NOT trigger year_as_value_leak
            mk_obs("bps.test.4", "Tahun Pendirian Desa", "6104", "2024", 2024.0, "Tahun"),
        ];
        let summary = apply_ingest_guards(&mut batch);
        assert_eq!(summary.flagged_rows, 4);
        assert_eq!(summary.flags_by_type.get("sentinel_magic_value"), Some(&1));
        assert_eq!(summary.flags_by_type.get("year_as_value_leak"), Some(&1));
        assert_eq!(summary.flags_by_type.get("upstream_pct_bounds_exceeded"), Some(&1));
        assert_eq!(summary.flags_by_type.get("upstream_fractional_integer_count"), Some(&1));
        assert!(batch[4].attributes.get("data_quality_flags").is_none());
    }

    #[test]
    fn shift_left_catches_parent_convex_hull_and_child_exceeds_parent_in_batch() {
        // Convex-hull violation: prov=54.61 outside kab=[10..42]
        let mut batch = vec![
            mk_obs("bps.6100.v143", "Persentase Penguasaan HP", "6100", "2015", 54.61, "Persen"),
            mk_obs("bps.6100.v143", "Persentase Penguasaan HP", "6101", "2015", 10.0, "Persen"),
            mk_obs("bps.6100.v143", "Persentase Penguasaan HP", "6102", "2015", 22.0, "Persen"),
            mk_obs("bps.6100.v143", "Persentase Penguasaan HP", "6103", "2015", 31.0, "Persen"),
            mk_obs("bps.6100.v143", "Persentase Penguasaan HP", "6104", "2015", 35.0, "Persen"),
            mk_obs("bps.6100.v143", "Persentase Penguasaan HP", "6105", "2015", 42.0, "Persen"),
            // Child > Parent violation: Kecamatan 9.9 billion vs Kabupaten 95,586
            mk_obs("bps.6104.v385", "Jumlah Penduduk Wajib KTP", "6104", "2020", 95586.0, "Orang"),
            mk_obs("bps.6104.v385", "Jumlah Penduduk Wajib KTP", "6104080", "2020", 9926969223.0, "Orang"),
        ];
        let summary = apply_ingest_guards(&mut batch);
        assert_eq!(summary.flags_by_type.get("parent_convex_hull_violation"), Some(&1));
        assert_eq!(summary.flags_by_type.get("child_exceeds_parent_additive"), Some(&1));
        let p_flags = batch[0].attributes["data_quality_flags"].to_string();
        assert!(p_flags.contains("parent_convex_hull_violation"));
        let c_flags = batch[7].attributes["data_quality_flags"].to_string();
        assert!(c_flags.contains("child_exceeds_parent_additive"));
    }
}
