use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::error::SinResult;
use crate::forensics::AnomalySample;
use crate::ingest_guard::{area_tier, is_sentinel_magic_value, is_year_as_value_leak};
use crate::store::CentralStore;

/// Eurostat ESS Level 2–4, IMF DQAF, & ETL Silent-Failure Forensics snapshot (`DOC-26..DOC-29`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EurostatForensicsSnapshot {
    // DOC-26: Hierarchical multi-level coherence (convex-hull + sub-district child <= parent)
    pub convex_hull_checked_slices: i64,
    pub convex_hull_violation_rows: i64,
    pub unflagged_convex_hull_rows: i64,
    pub child_gt_parent_checked_pairs: i64,
    pub child_gt_parent_rows: i64,
    pub unflagged_child_gt_parent_rows: i64,
    pub hierarchical_samples: Vec<AnomalySample>,

    // DOC-27: Temporal benchmarking, implied vs published growth (revision asymmetry), & internal additivity
    pub quarterly_annual_checked_pairs: i64,
    pub quarterly_annual_mismatch_rows: i64,
    pub unflagged_quarterly_annual_rows: i64,
    pub implied_yoy_checked_pairs: i64,
    pub implied_yoy_asymmetry_rows: i64,
    pub unflagged_implied_yoy_rows: i64,
    pub gender_additivity_checked_pairs: i64,
    pub gender_additivity_mismatch_rows: i64,
    pub unflagged_gender_additivity_rows: i64,
    pub temporal_math_samples: Vec<AnomalySample>,

    // DOC-28: Panel balance & silent API pagination truncation
    pub multi_geo_indicators_checked: i64,
    pub panel_attrition_indicators: i64,
    pub panel_attrition_rows: i64,
    pub unflagged_panel_attrition_rows: i64,
    pub pagination_cap_suspect_indicators: i64,
    pub panel_samples: Vec<AnomalySample>,

    // DOC-29: Distributional forensics (sentinels, year-as-value, Hidiroglou-Berthelot, same-tier scale spread)
    pub sentinel_magic_rows: i64,
    pub unflagged_sentinel_rows: i64,
    pub year_as_value_rows: i64,
    pub unflagged_year_as_value_rows: i64,
    pub hb_checked_groups: i64,
    pub hb_outlier_rows: i64,
    pub unflagged_hb_outlier_rows: i64,
    pub scale_spread_indicators: i64,
    pub scale_spread_rows: i64,
    pub unflagged_scale_spread_rows: i64,
    pub distributional_samples: Vec<AnomalySample>,
}

/// Official-statistics **Hidiroglou–Berthelot (1986)** size-weighted ratio outlier detector.
/// Given positive pairs `(prev_val, curr_val)` for peers in the same `(indicator, year, geo_tier)`
/// (`len >= 8`), returns the indices of influential ratio outliers using `U = 0.5`, `A = 0.05`, `C = 12.0`,
/// and a minimum relative move guard (`|R_i - 1| >= 0.50`) to eliminate normal business-cycle noise.
pub fn compute_hb_outlier_indices(pairs: &[(f64, f64)]) -> Vec<usize> {
    if pairs.len() < 8 {
        return Vec::new();
    }
    let mut ratios: Vec<(usize, f64, f64)> = Vec::with_capacity(pairs.len());
    for (idx, &(prev, curr)) in pairs.iter().enumerate() {
        if prev > 0.0 && curr > 0.0 && prev.is_finite() && curr.is_finite() {
            ratios.push((idx, curr / prev, prev.max(curr)));
        }
    }
    if ratios.len() < 8 {
        return Vec::new();
    }

    let mut r_sorted: Vec<f64> = ratios.iter().map(|&(_, r, _)| r).collect();
    r_sorted.sort_by(|a, b| a.total_cmp(b));
    let r_med = percentile_sorted(&r_sorted, 50.0);
    if r_med <= 0.0 {
        return Vec::new();
    }

    let mut scores: Vec<(usize, f64, f64)> = Vec::with_capacity(ratios.len());
    for (idx, r, max_sz) in ratios {
        let s = if r < r_med {
            1.0 - (r_med / r)
        } else {
            (r / r_med) - 1.0
        };
        let e = s * max_sz.powf(0.5);
        scores.push((idx, e, r));
    }

    let mut e_sorted: Vec<f64> = scores.iter().map(|&(_, e, _)| e).collect();
    e_sorted.sort_by(|a, b| a.total_cmp(b));
    let e_q1 = percentile_sorted(&e_sorted, 25.0);
    let e_med = percentile_sorted(&e_sorted, 50.0);
    let e_q3 = percentile_sorted(&e_sorted, 75.0);

    let a_param = 0.05;
    let c_param = 12.0;
    let d_q1 = (e_med - e_q1).max((a_param * e_med).abs()).max(1e-6);
    let d_q3 = (e_q3 - e_med).max((a_param * e_med).abs()).max(1e-6);
    let low_bound = e_med - c_param * d_q1;
    let high_bound = e_med + c_param * d_q3;

    let mut out = Vec::new();
    for (idx, e, r) in scores {
        let (prev, curr) = pairs[idx];
        let max_sz = prev.max(curr);
        let rel_move = (r - 1.0).abs();
        if max_sz >= 10.0 && rel_move >= 0.50 && (e < low_bound || e > high_bound) {
            out.push(idx);
        }
    }
    out
}

fn percentile_sorted(sorted: &[f64], pct: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let pos = ((sorted.len() - 1) as f64) * (pct / 100.0);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    if lo == hi {
        sorted[lo]
    } else {
        let frac = pos - (lo as f64);
        sorted[lo] * (1.0 - frac) + sorted[hi] * frac
    }
}

struct FlagBatch {
    flag: &'static str,
    obs_ids: Vec<String>,
}

impl CentralStore {
    async fn stamp_dq_flag_ids(&self, batch: &FlagBatch) -> SinResult<u64> {
        if batch.obs_ids.is_empty() {
            return Ok(0);
        }
        let mut total = 0u64;
        let json_arr = format!("[\"{}\"]", batch.flag);
        for chunk in batch.obs_ids.chunks(5000) {
            let ids: Vec<String> = chunk.to_vec();
            let res = sqlx::query(
                "UPDATE observations AS o
                 SET attributes = jsonb_set(
                     COALESCE(o.attributes, '{}'::jsonb),
                     '{data_quality_flags}',
                     COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || $2::jsonb,
                     true
                 )
                 WHERE o.obs_id = ANY($1)
                   AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? $3)",
            )
            .bind(&ids)
            .bind(&json_arr)
            .bind(batch.flag)
            .execute(self.pool())
            .await?;
            total += res.rows_affected();
        }
        Ok(total)
    }

    async fn collect_eurostat_findings(&self) -> SinResult<(EurostatForensicsSnapshot, Vec<FlagBatch>)> {
        let pool = self.pool();

        // ---------------------------------------------------------------------
        // DOC-26a: Parent Convex-Hull Violations (Prov 6100 vs Kab & Kab 6104 vs Kec)
        // ---------------------------------------------------------------------
        let ch_fut = sqlx::query(
            "WITH child_stats AS (
                SELECT indicator_id, time_period, COALESCE(dimensions->>'turvar_label', '') AS tv,
                       CASE WHEN length(ref_area_code) = 7 THEN left(ref_area_code, 4)
                            ELSE left(ref_area_code, 2) || '00' END AS parent_code,
                       count(DISTINCT ref_area_code) AS n_child,
                       min(obs_value) AS min_c, max(obs_value) AS max_c
                FROM observations
                WHERE is_current = TRUE AND obs_value IS NOT NULL
                  AND (
                    ref_area_code ~ '^61(?:0[1-9]|1[0-2]|7[12])$'
                    OR ref_area_code ~ '^6104[0-9]{3}$'
                  )
                  AND COALESCE(attributes->'facets'->>'measure_type', '') IN ('rate_pct', 'index', 'growth_rate', 'per_capita', 'average_or_intensity')
                  AND indicator_id NOT ILIKE '%gini%'
                  AND NOT (COALESCE(attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                GROUP BY 1, 2, 3, 4
                HAVING count(DISTINCT ref_area_code) >= 5
             ),
             parents AS (
                SELECT o.obs_id, o.indicator_id, COALESCE(i.name, o.indicator_name) AS name,
                       o.ref_area_code, o.time_period, COALESCE(o.dimensions->>'turvar_label', '') AS tv,
                       o.obs_value AS p_val,
                       (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'parent_convex_hull_violation') AS flagged
                FROM observations o
                LEFT JOIN indicators i ON i.indicator_id = o.indicator_id
                WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                  AND o.ref_area_code IN ('6100', '6104')
                  AND COALESCE(o.attributes->'facets'->>'measure_type', '') IN ('rate_pct', 'index', 'growth_rate', 'per_capita', 'average_or_intensity')
                  AND o.indicator_id NOT ILIKE '%gini%'
                  AND COALESCE(i.name, o.indicator_name) NOT ILIKE '%gini%'
                  AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
             )
             SELECT p.obs_id, p.indicator_id, p.name, p.ref_area_code, p.time_period,
                    p.p_val, c.min_c, c.max_c, p.flagged,
                    (p.p_val < c.min_c - 0.05 OR p.p_val > c.max_c + 0.05) AS is_bad
             FROM parents p
             JOIN child_stats c
               ON c.indicator_id = p.indicator_id
              AND c.time_period = p.time_period
              AND c.tv = p.tv
              AND c.parent_code = p.ref_area_code",
        )
        .fetch_all(pool);

        // ---------------------------------------------------------------------
        // DOC-26b: Sub-District & Regional Child > Parent on Additive Level Metrics
        // ---------------------------------------------------------------------
        let cgp_fut = sqlx::query(
            "WITH parents AS (
                SELECT indicator_id, ref_area_code, time_period,
                       COALESCE(dimensions->>'turvar_label', '') AS tv,
                       max(obs_value) AS p_val
                FROM observations
                WHERE is_current = TRUE AND obs_value > 0
                  AND ref_area_code IN ('6100', '6104')
                  AND COALESCE(attributes->'facets'->>'measure_type', '') = 'level'
                  AND NOT (COALESCE(attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                GROUP BY 1, 2, 3, 4
             )
             SELECT o.obs_id, o.indicator_id, COALESCE(i.name, o.indicator_name) AS name,
                    o.ref_area_code, o.time_period, o.obs_value AS c_val, p.p_val,
                    (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'child_exceeds_parent_additive') AS flagged,
                    (o.obs_value > p.p_val * 1.02) AS is_bad
             FROM observations o
             LEFT JOIN indicators i ON i.indicator_id = o.indicator_id
             JOIN parents p
               ON p.indicator_id = o.indicator_id
              AND p.time_period = o.time_period
              AND p.tv = COALESCE(o.dimensions->>'turvar_label', '')
              AND p.ref_area_code = CASE WHEN length(o.ref_area_code) = 7 THEN left(o.ref_area_code, 4) ELSE left(o.ref_area_code, 2) || '00' END
             WHERE o.is_current = TRUE AND o.obs_value > 0
               AND (o.ref_area_code ~ '^61(?:0[1-9]|1[0-2]|7[12])$' OR o.ref_area_code ~ '^6104[0-9]{3}$')
               AND COALESCE(o.attributes->'facets'->>'measure_type', '') = 'level'
               AND COALESCE(i.name, o.indicator_name) !~* '(selisih|netto|neraca|surplus|defisit|perubahan|rata.?rata|kepadatan|indeks|rasio)'
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')",
        )
        .fetch_all(pool);

        // ---------------------------------------------------------------------
        // DOC-27a: Quarterly-to-Annual Benchmarking (sum Q1..Q4 vs Annual)
        // ---------------------------------------------------------------------
        let qa_fut = sqlx::query(
            "WITH q_sum AS (
                SELECT ref_area_code, left(time_period, 4) AS yr,
                       attributes->'facets'->>'price_basis' AS pb,
                       sum(obs_value) AS sum_4q,
                       array_agg(obs_id) AS q_ids,
                       bool_and(COALESCE(attributes->'data_quality_flags', '[]'::jsonb) ? 'quarterly_annual_benchmark_mismatch') AS all_flagged
                FROM observations
                WHERE is_current = TRUE AND obs_value > 0
                  AND attributes->'facets'->>'measure_type' = 'level'
                  AND attributes->'facets'->>'pdrb_approach' = 'total'
                  AND attributes->'facets'->>'price_basis' IN ('ADHB', 'ADHK')
                  AND time_period ~ '^[0-9]{4} Triwulan (I|II|III|IV)$'
                GROUP BY 1, 2, 3
                HAVING count(DISTINCT time_period) = 4
             ),
             ann AS (
                SELECT obs_id, indicator_id, ref_area_code, time_period AS yr,
                       attributes->'facets'->>'price_basis' AS pb,
                       obs_value AS ann_v
                FROM observations
                WHERE is_current = TRUE AND obs_value > 0
                  AND indicator_id IN ('bps.pdrb_adhb', 'bps.pdrb_adhk')
                  AND time_period ~ '^[0-9]{4}$'
             )
             SELECT a.obs_id, a.indicator_id, a.ref_area_code, a.yr, a.pb,
                    q.sum_4q, a.ann_v, q.all_flagged,
                    (abs(q.sum_4q - a.ann_v) / a.ann_v > 0.02) AS is_bad
             FROM q_sum q
             JOIN ann a USING (ref_area_code, yr, pb)",
        )
        .fetch_all(pool);

        // ---------------------------------------------------------------------
        // DOC-27b: Implied Growth vs Published YoY (Revision Vintage Asymmetry)
        // ---------------------------------------------------------------------
        let yoy_fut = sqlx::query(
            "WITH adhk AS (
                SELECT indicator_id, ref_area_code, left(time_period, 4)::int AS yr,
                       substring(time_period from 'Triwulan .*$') AS q, obs_value
                FROM observations
                WHERE is_current = TRUE AND obs_value > 0
                  AND attributes->'facets'->>'price_basis' = 'ADHK'
                  AND attributes->'facets'->>'measure_type' = 'level'
                  AND attributes->'facets'->>'pdrb_approach' = 'total'
                  AND time_period ~ '^[0-9]{4} Triwulan (I|II|III|IV)$'
             ),
             implied AS (
                SELECT c.ref_area_code, (c.yr::text || ' ' || c.q) AS time_period,
                       ((c.obs_value / p.obs_value) - 1.0) * 100.0 AS imp_yoy
                FROM adhk c
                JOIN adhk p
                  ON p.indicator_id = c.indicator_id
                 AND p.ref_area_code = c.ref_area_code
                 AND p.q = c.q
                 AND p.yr = c.yr - 1
             ),
             pub AS (
                SELECT o.obs_id, o.indicator_id, COALESCE(i.name, o.indicator_name) AS name,
                       o.ref_area_code, o.time_period, o.obs_value AS pub_yoy,
                       (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'revision_vintage_asymmetry') AS flagged
                FROM observations o
                LEFT JOIN indicators i ON i.indicator_id = o.indicator_id
                WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
                  AND o.attributes->'facets'->>'growth_basis' = 'yoy'
                  AND o.attributes->'facets'->>'frequency' = 'quarterly'
                  AND o.attributes->'facets'->>'pdrb_approach' = 'total'
             )
             SELECT p.obs_id, p.indicator_id, p.name, p.ref_area_code, p.time_period,
                    i.imp_yoy, p.pub_yoy, p.flagged,
                    (abs(i.imp_yoy - p.pub_yoy) > 0.25) AS is_bad
             FROM implied i
             JOIN pub p USING (ref_area_code, time_period)",
        )
        .fetch_all(pool);

        // ---------------------------------------------------------------------
        // DOC-27c: Internal Gender Sub-Component Additivity (L + P == Total)
        // ---------------------------------------------------------------------
        let sex_fut = sqlx::query(
            "WITH sex_piv AS (
                SELECT o.indicator_id, COALESCE(i.name, o.indicator_name) AS name,
                       o.ref_area_code, o.time_period,
                       COALESCE(o.dimensions->>'vervar_label', '') AS vv,
                       sum(o.obs_value) FILTER (WHERE o.attributes->'facets'->>'sex' = 'L') AS v_l,
                       sum(o.obs_value) FILTER (WHERE o.attributes->'facets'->>'sex' = 'P') AS v_p,
                       sum(o.obs_value) FILTER (WHERE o.attributes->'facets'->>'sex' = 'total') AS v_tot,
                       max(o.obs_id) FILTER (WHERE o.attributes->'facets'->>'sex' = 'total') AS tot_obs_id,
                       bool_or(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'internal_subcomponent_additivity_mismatch')
                         FILTER (WHERE o.attributes->'facets'->>'sex' = 'total') AS flagged
                FROM observations o
                LEFT JOIN indicators i ON i.indicator_id = o.indicator_id
                WHERE o.is_current = TRUE AND o.obs_value > 0
                  AND o.attributes->'facets'->>'measure_type' = 'level'
                  AND (o.attributes->'facets' ? 'sex')
                  AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
                GROUP BY 1, 2, 3, 4, 5
                HAVING count(*) FILTER (WHERE o.attributes->'facets'->>'sex' = 'L') = 1
                   AND count(*) FILTER (WHERE o.attributes->'facets'->>'sex' = 'P') = 1
                   AND count(*) FILTER (WHERE o.attributes->'facets'->>'sex' = 'total') = 1
             )
             SELECT tot_obs_id AS obs_id, indicator_id, name, ref_area_code, time_period,
                    v_l, v_p, v_tot, COALESCE(flagged, false) AS flagged,
                    (abs((v_l + v_p) - v_tot) / v_tot > 0.02) AS is_bad
             FROM sex_piv",
        )
        .fetch_all(pool);

        // ---------------------------------------------------------------------
        // DOC-28: Panel Attrition + Silent API Pagination Cutoff
        // ---------------------------------------------------------------------
        let panel_fut = sqlx::query(
            "WITH ind_period_geo AS (
                SELECT indicator_id, time_period, count(DISTINCT ref_area_code) AS n_geo
                FROM observations
                WHERE is_current = TRUE AND obs_value IS NOT NULL
                GROUP BY 1, 2
             ),
             ind_stats AS (
                SELECT indicator_id,
                       percentile_cont(0.5) WITHIN GROUP (ORDER BY n_geo) AS med_geo,
                       max(n_geo) AS max_geo,
                       max(time_period) AS latest_period
                FROM ind_period_geo
                GROUP BY 1
                HAVING max(n_geo) >= 10 AND count(*) >= 3
             ),
             bad_latest AS (
                SELECT s.indicator_id, s.latest_period, g.n_geo, s.med_geo
                FROM ind_stats s
                JOIN ind_period_geo g
                  ON g.indicator_id = s.indicator_id AND g.time_period = s.latest_period
                WHERE g.n_geo < s.med_geo * 0.70
             )
             SELECT (SELECT count(*) FROM ind_stats) AS total_multi_geo,
                    o.obs_id, o.indicator_id, COALESCE(i.name, o.indicator_name) AS name,
                    o.ref_area_code, o.time_period, b.n_geo, b.med_geo,
                    (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'panel_attrition_partial_release') AS flagged
             FROM bad_latest b
             JOIN observations o
               ON o.is_current = TRUE AND o.indicator_id = b.indicator_id AND o.time_period = b.latest_period
             LEFT JOIN indicators i ON i.indicator_id = o.indicator_id",
        )
        .fetch_all(pool);

        let pag_fut = sqlx::query(
            "SELECT indicator_id, count(*) AS cnt
             FROM observations
             WHERE is_current = TRUE
             GROUP BY indicator_id
             HAVING count(*) IN (1000, 2000, 5000, 10000, 50000)",
        )
        .fetch_all(pool);

        // ---------------------------------------------------------------------
        // DOC-29a: Sentinel Magic Values & Year-as-Value
        // ---------------------------------------------------------------------
        let sent_fut = sqlx::query(
            "SELECT o.obs_id, o.indicator_id, COALESCE(i.name, o.indicator_name) AS name,
                    o.ref_area_code, o.time_period, o.obs_value, COALESCE(o.unit, i.unit, '') AS unit,
                    (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'sentinel_magic_value') AS sent_flag,
                    (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'year_as_value_leak') AS yr_flag
             FROM observations o
             LEFT JOIN indicators i ON i.indicator_id = o.indicator_id
             WHERE o.is_current = TRUE AND o.obs_value IS NOT NULL
               AND (
                    o.obs_value IN (-999, -99, -9999, -99999, 99999, 999999, 88888, 888888)
                    OR (o.time_period ~ '^(19|20)[0-9]{2}$' AND o.obs_value = o.time_period::double precision)
               )",
        )
        .fetch_all(pool);

        // ---------------------------------------------------------------------
        // DOC-29b & 29c: Hidiroglou-Berthelot + Same-Geo-Tier Scale Spread (single scan of positive level rows)
        // ---------------------------------------------------------------------
        let level_fut = sqlx::query(
            "SELECT o.obs_id, o.indicator_id, COALESCE(i.name, o.indicator_name) AS name,
                    o.ref_area_code, o.time_period, COALESCE(o.dimensions->>'vervar_label', '') AS vv,
                    o.obs_value,
                    (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'hidiroglou_berthelot_ratio_outlier') AS hb_flag,
                    (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'intra_indicator_scale_spread') AS sc_flag
             FROM observations o
             LEFT JOIN indicators i ON i.indicator_id = o.indicator_id
             WHERE o.is_current = TRUE AND o.obs_value > 0
               AND COALESCE(o.attributes->'facets'->>'measure_type', '') = 'level'
               AND COALESCE(o.dimensions->>'turvar_label', '') IN ('', 'Tidak Ada')
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_multi_measure_table')
             ORDER BY o.obs_id",
        )
        .fetch_all(pool);

        let (ch_rows, cgp_rows, qa_rows, yoy_rows, sex_rows, panel_rows, pag_rows, sent_rows, level_rows) =
            tokio::try_join!(
                ch_fut, cgp_fut, qa_fut, yoy_fut, sex_fut, panel_fut, pag_fut, sent_fut, level_fut
            )?;

        // Aggregate DOC-26
        let mut ch_checked = 0i64;
        let mut ch_bad = 0i64;
        let mut ch_unflagged = 0i64;
        let mut ch_ids = Vec::new();
        let mut hier_samples = Vec::new();
        for r in ch_rows {
            ch_checked += 1;
            let is_bad: bool = r.try_get("is_bad")?;
            if is_bad {
                ch_bad += 1;
                let flagged: bool = r.try_get("flagged")?;
                let oid: String = r.try_get("obs_id")?;
                if !flagged {
                    ch_unflagged += 1;
                    ch_ids.push(oid);
                }
                if hier_samples.len() < 4 {
                    let pv: f64 = r.try_get("p_val")?;
                    let min_c: f64 = r.try_get("min_c")?;
                    let max_c: f64 = r.try_get("max_c")?;
                    hier_samples.push(AnomalySample {
                        indicator_id: r.try_get("indicator_id")?,
                        indicator_name: r.try_get("name")?,
                        ref_area_code: r.try_get("ref_area_code")?,
                        time_period: r.try_get("time_period")?,
                        detail: format!("convex_hull: parent={pv:.2} outside children=[{min_c:.2}..{max_c:.2}]"),
                    });
                }
            }
        }

        let mut cgp_checked = 0i64;
        let mut cgp_bad = 0i64;
        let mut cgp_unflagged = 0i64;
        let mut cgp_ids = Vec::new();
        for r in cgp_rows {
            cgp_checked += 1;
            let is_bad: bool = r.try_get("is_bad")?;
            if is_bad {
                cgp_bad += 1;
                let flagged: bool = r.try_get("flagged")?;
                let oid: String = r.try_get("obs_id")?;
                if !flagged {
                    cgp_unflagged += 1;
                    cgp_ids.push(oid);
                }
                if hier_samples.len() < 8 {
                    let cv: f64 = r.try_get("c_val")?;
                    let pv: f64 = r.try_get("p_val")?;
                    hier_samples.push(AnomalySample {
                        indicator_id: r.try_get("indicator_id")?,
                        indicator_name: r.try_get("name")?,
                        ref_area_code: r.try_get("ref_area_code")?,
                        time_period: r.try_get("time_period")?,
                        detail: format!("child_gt_parent: child={cv:.2} > parent={pv:.2}"),
                    });
                }
            }
        }

        // Aggregate DOC-27
        let mut qa_checked = 0i64;
        let mut qa_bad = 0i64;
        let mut qa_unflagged = 0i64;
        let mut qa_ids = Vec::new();
        let mut tm_samples = Vec::new();
        for r in qa_rows {
            qa_checked += 1;
            let is_bad: bool = r.try_get("is_bad")?;
            if is_bad {
                qa_bad += 1;
                let flagged: bool = r.try_get("all_flagged")?;
                if !flagged {
                    qa_unflagged += 1;
                    qa_ids.push(r.try_get("obs_id")?);
                }
            }
        }

        let mut yoy_checked = 0i64;
        let mut yoy_bad = 0i64;
        let mut yoy_unflagged = 0i64;
        let mut yoy_ids = Vec::new();
        for r in yoy_rows {
            yoy_checked += 1;
            let is_bad: bool = r.try_get("is_bad")?;
            if is_bad {
                yoy_bad += 1;
                let flagged: bool = r.try_get("flagged")?;
                let oid: String = r.try_get("obs_id")?;
                if !flagged {
                    yoy_unflagged += 1;
                    yoy_ids.push(oid);
                }
                if tm_samples.len() < 4 {
                    let imp: f64 = r.try_get("imp_yoy")?;
                    let pub_y: f64 = r.try_get("pub_yoy")?;
                    tm_samples.push(AnomalySample {
                        indicator_id: r.try_get("indicator_id")?,
                        indicator_name: r.try_get("name")?,
                        ref_area_code: r.try_get("ref_area_code")?,
                        time_period: r.try_get("time_period")?,
                        detail: format!("revision_asymmetry: implied_yoy={imp:.2}% vs published={pub_y:.2}%"),
                    });
                }
            }
        }

        let mut sex_checked = 0i64;
        let mut sex_bad = 0i64;
        let mut sex_unflagged = 0i64;
        let mut sex_ids = Vec::new();
        for r in sex_rows {
            sex_checked += 1;
            let is_bad: bool = r.try_get("is_bad")?;
            if is_bad {
                sex_bad += 1;
                let flagged: bool = r.try_get("flagged")?;
                let oid: String = r.try_get("obs_id")?;
                if !flagged {
                    sex_unflagged += 1;
                    sex_ids.push(oid);
                }
                if tm_samples.len() < 8 {
                    let vl: f64 = r.try_get("v_l")?;
                    let vp: f64 = r.try_get("v_p")?;
                    let vt: f64 = r.try_get("v_tot")?;
                    tm_samples.push(AnomalySample {
                        indicator_id: r.try_get("indicator_id")?,
                        indicator_name: r.try_get("name")?,
                        ref_area_code: r.try_get("ref_area_code")?,
                        time_period: r.try_get("time_period")?,
                        detail: format!("L+P_additivity: L({vl:.1})+P({vp:.1}) != Total({vt:.1})"),
                    });
                }
            }
        }

        // Aggregate DOC-28
        let mut multi_geo_total = 0i64;
        let mut pa_inds = BTreeSet::new();
        let mut pa_rows = 0i64;
        let mut pa_unflagged = 0i64;
        let mut pa_ids = Vec::new();
        let mut panel_samples = Vec::new();
        let mut sampled_pa_inds = BTreeSet::new();
        for r in panel_rows {
            multi_geo_total = r.try_get("total_multi_geo")?;
            pa_rows += 1;
            let ind_id: String = r.try_get("indicator_id")?;
            pa_inds.insert(ind_id.clone());
            let flagged: bool = r.try_get("flagged")?;
            if !flagged {
                pa_unflagged += 1;
                pa_ids.push(r.try_get("obs_id")?);
            }
            if panel_samples.len() < 6 && sampled_pa_inds.insert(ind_id.clone()) {
                let ng: i64 = r.try_get("n_geo")?;
                let mg: f64 = r.try_get("med_geo")?;
                panel_samples.push(AnomalySample {
                    indicator_id: ind_id,
                    indicator_name: r.try_get("name")?,
                    ref_area_code: r.try_get("ref_area_code")?,
                    time_period: r.try_get("time_period")?,
                    detail: format!("panel_attrition: latest_areas={ng} vs median={mg:.0}"),
                });
            }
        }
        let pagination_cap_suspects = pag_rows.len() as i64;

        // Aggregate DOC-29a (sentinels & year-as-value)
        let mut sent_rows_cnt = 0i64;
        let mut sent_unflagged = 0i64;
        let mut sent_ids = Vec::new();
        let mut yr_rows_cnt = 0i64;
        let mut yr_unflagged = 0i64;
        let mut yr_ids = Vec::new();
        let mut dist_samples = Vec::new();

        for r in sent_rows {
            let oid: String = r.try_get("obs_id")?;
            let ind_id: String = r.try_get("indicator_id")?;
            let name: String = r.try_get("name")?;
            let area: String = r.try_get("ref_area_code")?;
            let tp: String = r.try_get("time_period")?;
            let val: f64 = r.try_get("obs_value")?;
            let unit: String = r.try_get("unit")?;
            if is_sentinel_magic_value(val) {
                sent_rows_cnt += 1;
                let f: bool = r.try_get("sent_flag")?;
                if !f {
                    sent_unflagged += 1;
                    sent_ids.push(oid.clone());
                }
                if dist_samples.len() < 3 {
                    dist_samples.push(AnomalySample {
                        indicator_id: ind_id.clone(),
                        indicator_name: name.clone(),
                        ref_area_code: area.clone(),
                        time_period: tp.clone(),
                        detail: format!("sentinel_magic_value={val}"),
                    });
                }
            }
            if is_year_as_value_leak(&tp, val, &unit, &name) {
                yr_rows_cnt += 1;
                let f: bool = r.try_get("yr_flag")?;
                if !f {
                    yr_unflagged += 1;
                    yr_ids.push(oid);
                }
                if dist_samples.len() < 5 {
                    dist_samples.push(AnomalySample {
                        indicator_id: ind_id,
                        indicator_name: name,
                        ref_area_code: area,
                        time_period: tp,
                        detail: format!("year_as_value_leak={val} (unit={unit})"),
                    });
                }
            }
        }

        // Aggregate DOC-29b (Hidiroglou-Berthelot) & DOC-29c (Same-Geo-Tier Scale Spread) in Rust
        struct LevelRow {
            obs_id: String,
            ind_id: String,
            name: String,
            area: String,
            tier: &'static str,
            vv: String,
            period: String,
            year: Option<i32>,
            val: f64,
            hb_flag: bool,
            sc_flag: bool,
        }
        let mut parsed_levels: Vec<LevelRow> = Vec::with_capacity(level_rows.len());
        for r in level_rows {
            let area: String = r.try_get("ref_area_code")?;
            let tier = area_tier(&area);
            let period: String = r.try_get("time_period")?;
            let year = if period.len() == 4 && period.chars().all(|c| c.is_ascii_digit()) {
                period.parse::<i32>().ok()
            } else {
                None
            };
            parsed_levels.push(LevelRow {
                obs_id: r.try_get("obs_id")?,
                ind_id: r.try_get("indicator_id")?,
                name: r.try_get("name")?,
                area,
                tier,
                vv: r.try_get("vv")?,
                period,
                year,
                val: r.try_get("obs_value")?,
                hb_flag: r.try_get("hb_flag")?,
                sc_flag: r.try_get("sc_flag")?,
            });
        }

        // 29b: Build deterministic annual consecutive pairs by (indicator_id, tier, vervar_label, year)
        let mut by_ind_area_vv_yr: HashMap<(&str, &str, &str, i32), usize> = HashMap::new();
        for (idx, lr) in parsed_levels.iter().enumerate() {
            if let Some(yr) = lr.year {
                by_ind_area_vv_yr
                    .entry((lr.ind_id.as_str(), lr.area.as_str(), lr.vv.as_str(), yr))
                    .or_insert(idx);
            }
        }
        let mut hb_groups: HashMap<(&str, &'static str, &str, i32), Vec<(usize, f64, f64)>> =
            HashMap::new();
        for (&(ind, area, vv, yr), &curr_idx) in &by_ind_area_vv_yr {
            if let Some(&prev_idx) = by_ind_area_vv_yr.get(&(ind, area, vv, yr - 1)) {
                let tier = parsed_levels[curr_idx].tier;
                hb_groups
                    .entry((ind, tier, vv, yr))
                    .or_default()
                    .push((curr_idx, parsed_levels[prev_idx].val, parsed_levels[curr_idx].val));
            }
        }
        let mut hb_checked_groups = 0i64;
        let mut hb_outlier_rows = 0i64;
        let mut hb_unflagged = 0i64;
        let mut hb_ids = Vec::new();
        for group in hb_groups.values() {
            if group.len() < 8 {
                continue;
            }
            hb_checked_groups += 1;
            let pairs: Vec<(f64, f64)> = group.iter().map(|&(_, p, c)| (p, c)).collect();
            for rel_i in compute_hb_outlier_indices(&pairs) {
                let (row_idx, prev_v, curr_v) = group[rel_i];
                let lr = &parsed_levels[row_idx];
                hb_outlier_rows += 1;
                if !lr.hb_flag {
                    hb_unflagged += 1;
                    hb_ids.push(lr.obs_id.clone());
                }
                if dist_samples.len() < 8 {
                    dist_samples.push(AnomalySample {
                        indicator_id: lr.ind_id.clone(),
                        indicator_name: lr.name.clone(),
                        ref_area_code: lr.area.clone(),
                        time_period: lr.period.clone(),
                        detail: format!("HB_ratio_outlier: {prev_v:.2} -> {curr_v:.2} ({:.2}x)", curr_v / prev_v),
                    });
                }
            }
        }

        // 29c: Same-geo-tier multi-order scale spread (P95/P05 >= 10^4 within same indicator & tier)
        let mut sc_groups: HashMap<(&str, &'static str), Vec<usize>> = HashMap::new();
        for (idx, lr) in parsed_levels.iter().enumerate() {
            sc_groups.entry((lr.ind_id.as_str(), lr.tier)).or_default().push(idx);
        }
        let mut sc_inds = BTreeSet::new();
        let mut sc_rows = 0i64;
        let mut sc_unflagged = 0i64;
        let mut sc_ids = Vec::new();
        for (&(ind_id, _tier), idxs) in &sc_groups {
            if idxs.len() < 20 {
                continue;
            }
            let mut logs: Vec<f64> = idxs.iter().map(|&i| parsed_levels[i].val.log10()).collect();
            logs.sort_by(|a, b| a.total_cmp(b));
            let p05 = percentile_sorted(&logs, 5.0);
            let p50 = percentile_sorted(&logs, 50.0);
            let p95 = percentile_sorted(&logs, 95.0);
            if p95 - p05 >= 4.0 {
                sc_inds.insert(ind_id.to_string());
                for &i in idxs {
                    let lr = &parsed_levels[i];
                    if (lr.val.log10() - p50).abs() >= 2.0 {
                        sc_rows += 1;
                        if !lr.sc_flag {
                            sc_unflagged += 1;
                            sc_ids.push(lr.obs_id.clone());
                        }
                    }
                }
            }
        }

        let snap = EurostatForensicsSnapshot {
            convex_hull_checked_slices: ch_checked,
            convex_hull_violation_rows: ch_bad,
            unflagged_convex_hull_rows: ch_unflagged,
            child_gt_parent_checked_pairs: cgp_checked,
            child_gt_parent_rows: cgp_bad,
            unflagged_child_gt_parent_rows: cgp_unflagged,
            hierarchical_samples: hier_samples,
            quarterly_annual_checked_pairs: qa_checked,
            quarterly_annual_mismatch_rows: qa_bad,
            unflagged_quarterly_annual_rows: qa_unflagged,
            implied_yoy_checked_pairs: yoy_checked,
            implied_yoy_asymmetry_rows: yoy_bad,
            unflagged_implied_yoy_rows: yoy_unflagged,
            gender_additivity_checked_pairs: sex_checked,
            gender_additivity_mismatch_rows: sex_bad,
            unflagged_gender_additivity_rows: sex_unflagged,
            temporal_math_samples: tm_samples,
            multi_geo_indicators_checked: multi_geo_total,
            panel_attrition_indicators: pa_inds.len() as i64,
            panel_attrition_rows: pa_rows,
            unflagged_panel_attrition_rows: pa_unflagged,
            pagination_cap_suspect_indicators: pagination_cap_suspects,
            panel_samples,
            sentinel_magic_rows: sent_rows_cnt,
            unflagged_sentinel_rows: sent_unflagged,
            year_as_value_rows: yr_rows_cnt,
            unflagged_year_as_value_rows: yr_unflagged,
            hb_checked_groups,
            hb_outlier_rows,
            unflagged_hb_outlier_rows: hb_unflagged,
            scale_spread_indicators: sc_inds.len() as i64,
            scale_spread_rows: sc_rows,
            unflagged_scale_spread_rows: sc_unflagged,
            distributional_samples: dist_samples,
        };

        let batches = vec![
            FlagBatch { flag: "parent_convex_hull_violation", obs_ids: ch_ids },
            FlagBatch { flag: "child_exceeds_parent_additive", obs_ids: cgp_ids },
            FlagBatch { flag: "quarterly_annual_benchmark_mismatch", obs_ids: qa_ids },
            FlagBatch { flag: "revision_vintage_asymmetry", obs_ids: yoy_ids },
            FlagBatch { flag: "internal_subcomponent_additivity_mismatch", obs_ids: sex_ids },
            FlagBatch { flag: "panel_attrition_partial_release", obs_ids: pa_ids },
            FlagBatch { flag: "sentinel_magic_value", obs_ids: sent_ids },
            FlagBatch { flag: "year_as_value_leak", obs_ids: yr_ids },
            FlagBatch { flag: "hidiroglou_berthelot_ratio_outlier", obs_ids: hb_ids },
            FlagBatch { flag: "intra_indicator_scale_spread", obs_ids: sc_ids },
        ];

        Ok((snap, batches))
    }

    /// Read-only Eurostat ESS Level 2–4 & IMF DQAF forensics scan (`DOC-26..DOC-29`).
    pub async fn scan_eurostat_forensics(&self) -> SinResult<EurostatForensicsSnapshot> {
        let (snap, _) = self.collect_eurostat_findings().await?;
        Ok(snap)
    }

    /// `FIX-FLAG-03`: Deterministically & idempotently stamp epistemic `attributes.data_quality_flags`
    /// onto all unflagged `DOC-26..DOC-29` Eurostat/DQAF anomalies across all 269k+ observations.
    pub async fn flag_eurostat_forensics(&self) -> SinResult<u64> {
        let (_, batches) = self.collect_eurostat_findings().await?;
        let mut total = 0u64;
        for b in &batches {
            total += self.stamp_dq_flag_ids(b).await?;
        }
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidiroglou_berthelot_catches_large_economy_shock_while_ignoring_tiny_noise() {
        // 9 normal districts growing ~4-6%, 1 tiny district growing 60% (low economic weight),
        // and 1 major district exploding 8x (high economic weight -> HB outlier!)
        let pairs = vec![
            (1000.0, 1050.0),
            (1200.0, 1260.0),
            (950.0, 995.0),
            (1500.0, 1580.0),
            (1100.0, 1140.0),
            (1300.0, 1365.0),
            (850.0, 890.0),
            (1400.0, 1470.0),
            (2.0, 3.2),        // tiny unit (+60%) -> low size weight, should NOT dominate
            (5000.0, 40000.0), // major unit (8x!) -> MUST be caught by Hidiroglou-Berthelot
        ];
        let outliers = compute_hb_outlier_indices(&pairs);
        assert!(outliers.contains(&9), "expected major 8x jump to be flagged, got {outliers:?}");
        assert!(!outliers.contains(&0));
    }
}
