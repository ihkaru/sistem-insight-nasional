use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sqlx::Row;

use crate::error::SinResult;
use crate::ingest::{is_metadata_code_column, parse_flexible_number, pick_best_measure_from_cells};
use crate::store::CentralStore;

/// Result of deterministic statistical, parser-corruption, and cross-year/region forensic probes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatisticalForensicsSnapshot {
    pub geo_code_leaked_rows: i64,
    pub geo_code_leaked_indicators: i64,
    pub pct_count_inverted_rows: i64,
    pub pct_count_inverted_indicators: i64,
    pub strategic_dup_cells: i64,
    pub strategic_conflict_cells: i64,
    pub unit_desync_rows: i64,
    pub unit_desync_indicators: i64,
    pub gini_out_of_bounds_rows: i64,
    pub hls_lt_rls_violations: i64,
    pub fgt_poverty_order_violations: i64,
    pub total_negative_physical_rows: i64,
    pub unflagged_negative_physical_rows: i64,
    pub total_multi_measure_indicators: i64,
    pub unflagged_multi_measure_indicators: i64,
    pub decimal_flatline_series: i64,
    pub full_vector_copy_pairs: i64,
    pub cross_region_broadcast_slices: i64,
    pub scale_break_100x_series: i64,
    pub unflagged_forensic_rows: i64,
    pub total_flagged_advisory_rows: i64,
}

/// Returns `true` when an indicator represents a physical/structural constant that naturally
/// remains identical across years (e.g. river length, road length, land area, village count).
pub fn is_structural_constant_indicator(name: &str) -> bool {
    let low = name.trim().to_ascii_lowercase();
    low.contains("panjang sungai")
        || low.contains("panjang tanggul")
        || low.contains("panjang jalan")
        || low.contains("panjang jaringan irigasi")
        || low.contains("luas wilayah")
        || low.contains("luas daerah irigasi")
        || low.contains("banyaknya desa")
        || low.contains("jumlah desa")
        || low.contains("jumlah kecamatan")
        || low.contains("marka jalan")
}

/// Precedence score for authoritative single-series strategic BPS observations when deduplicating
/// across overlapping ingestion channels (`webapi_bps_live_sync` > `webapi_bps_2026` > legacy `webapi_bps`).
pub fn strategic_channel_precedence(source_channel: &str) -> u8 {
    match source_channel.trim() {
        "webapi_bps_live_sync" => 3,
        "webapi_bps_2026" => 2,
        "webapi_bps" => 1,
        _ => 1,
    }
}

/// Checks whether a row's numeric `obs_value` literally equals the numeric value of any `kode*`
/// metadata column inside its own `dimensions` JSONB object (strong proof of geo-code leak).
pub fn value_matches_own_code_dimension(obs_value: f64, dims: &Value) -> bool {
    let Some(obj) = dims.as_object() else {
        return false;
    };
    for (k, v) in obj {
        let low = k.trim().to_ascii_lowercase();
        if !(low.starts_with("kode")
            || low.starts_with("kd_")
            || matches!(low.as_str(), "kdkec" | "kddesa" | "kdkab" | "kdprov"))
        {
            continue;
        }
        let raw = match v {
            Value::String(s) => s.as_str(),
            Value::Number(n) => {
                if let Some(f) = n.as_f64()
                    && (f - obs_value).abs() < 1e-9
                {
                    return true;
                }
                continue;
            }
            _ => continue,
        };
        if let Some(parsed) = parse_flexible_number(raw)
            && (parsed - obs_value).abs() < 1e-9
        {
            return true;
        }
    }
    false
}

/// Extract `(key, string_value)` pairs from a JSONB `dimensions` object for measure recovery.
pub fn dims_to_cell_pairs(dims: &Value) -> Vec<(String, String)> {
    let Some(obj) = dims.as_object() else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(obj.len());
    for (k, v) in obj {
        if is_metadata_code_column(k) {
            continue;
        }
        match v {
            Value::String(s) if !s.trim().is_empty() => out.push((k.clone(), s.clone())),
            Value::Number(n) => out.push((k.clone(), n.to_string())),
            _ => {}
        }
    }
    out
}

/// Recover a `[0.0, 100.0]` percentage value from `dimensions` when a CKAN row has `unit ~ 'persen'`
/// but `obs_value > 100` (because the parser earlier grabbed a `jumlah_*` denominator column).
pub fn recover_percentage_from_dims(dims: &Value) -> Option<f64> {
    let obj = dims.as_object()?;
    for (k, v) in obj {
        let low = k.trim().to_ascii_lowercase();
        if !(low.contains("persen")
            || low.contains("cakupan")
            || low.contains("rasio")
            || low.contains("proporsi")
            || low.contains('%'))
        {
            continue;
        }
        let val = match v {
            Value::Number(n) => n.as_f64(),
            Value::String(s) => parse_flexible_number(s),
            _ => None,
        };
        if let Some(n) = val
            && n.is_finite()
            && (0.0..=100.0).contains(&n)
        {
            return Some(n);
        }
    }
    None
}

impl CentralStore {
    /// Execute fast, parallelized statistical & value-integrity forensics across active `observations`.
    pub async fn scan_statistical_forensics(&self) -> SinResult<StatisticalForensicsSnapshot> {
        let pool = self.pool();

        // Wave 1: CKAN parser-corruption probes (~19k rows, < 60ms)
        let ckan_rows_fut = async {
            sqlx::query(
                "SELECT o.indicator_id, o.obs_value, COALESCE(o.unit, i.unit, '') AS unit, o.dimensions
                 FROM observations o
                 JOIN indicators i ON i.indicator_id = o.indicator_id
                 WHERE o.is_current = TRUE
                   AND (o.indicator_id LIKE 'ckan.%' OR o.indicator_id LIKE 'ckan_kalbar.%')
                   AND o.obs_value IS NOT NULL
                   AND (
                     o.obs_value IN (61, 6100, 6102, 6104)
                     OR (o.obs_value >= 610200 AND o.obs_value <= 610299)
                     OR (o.obs_value >= 6104000 AND o.obs_value <= 6104999)
                     OR (lower(COALESCE(o.unit, i.unit, '')) ~ '(persen|%)' AND o.obs_value > 100)
                   )",
            )
            .fetch_all(pool)
            .await
            .map_err(crate::error::SinError::from)
        };

        // Wave 2: Strategic single-series BPS logical duplicates, conflicts, & mathematical identities (~3.5k rows, < 25ms)
        let strategic_dup_fut = async {
            sqlx::query(
                "WITH dup AS (
                   SELECT indicator_id, ref_area_code, time_period,
                          COUNT(*) AS c,
                          COUNT(DISTINCT ROUND(obs_value::numeric, 4)) AS distinct_vals
                   FROM observations
                   WHERE is_current = TRUE
                     AND indicator_id ~ '^bps\\.[a-z][a-z0-9_]+$'
                     AND indicator_id NOT IN ('bps.pendapatan-daerah-bps', 'bps.status-pekerjaan')
                     AND NOT (dimensions ? 'vervar_code')
                     AND NOT (dimensions ? 'turvar_code')
                   GROUP BY 1, 2, 3
                   HAVING COUNT(*) > 1
                 ),
                 edu AS (
                   SELECT h.ref_area_code, h.time_period
                   FROM observations h
                   JOIN observations r
                     ON r.ref_area_code = h.ref_area_code AND r.time_period = h.time_period
                   WHERE h.is_current AND r.is_current
                     AND h.indicator_id = 'bps.hls' AND r.indicator_id = 'bps.rls'
                     AND h.obs_value IS NOT NULL AND r.obs_value IS NOT NULL
                     AND h.obs_value < r.obs_value
                 ),
                 fgt AS (
                   SELECT p0.ref_area_code, p0.time_period
                   FROM observations p0
                   JOIN observations p1 ON p1.ref_area_code = p0.ref_area_code AND p1.time_period = p0.time_period
                   JOIN observations p2 ON p2.ref_area_code = p0.ref_area_code AND p2.time_period = p0.time_period
                   WHERE p0.is_current AND p1.is_current AND p2.is_current
                     AND p0.indicator_id IN ('bps.miskin', 'bps.miskin_persen')
                     AND p1.indicator_id = 'bps.kemiskinan_p1'
                     AND p2.indicator_id = 'bps.kemiskinan_p2'
                     AND (p0.obs_value < p1.obs_value OR p1.obs_value < p2.obs_value)
                 )
                 SELECT
                   (SELECT COUNT(*) FROM dup) AS dup_cells,
                   (SELECT COUNT(*) FROM dup WHERE distinct_vals > 1) AS conflict_cells,
                   (SELECT COUNT(*) FROM edu) AS hls_lt_rls,
                   (SELECT COUNT(*) FROM fgt) AS fgt_viol",
            )
            .fetch_one(pool)
            .await
            .map_err(crate::error::SinError::from)
        };

        // Wave 3: Single-pass unit desync, domain bounds, negative physical values, & existing flags
        let domain_unit_fut = async {
            sqlx::query(
                "SELECT
                   COUNT(*) FILTER (
                     WHERE NULLIF(btrim(i.unit), '') IS NOT NULL
                       AND lower(btrim(COALESCE(o.unit, ''))) <> lower(btrim(i.unit))
                   ) AS unit_desync_rows,
                   COUNT(DISTINCT o.indicator_id) FILTER (
                     WHERE NULLIF(btrim(i.unit), '') IS NOT NULL
                       AND lower(btrim(COALESCE(o.unit, ''))) <> lower(btrim(i.unit))
                   ) AS unit_desync_inds,
                   COUNT(*) FILTER (
                     WHERE o.obs_value IS NOT NULL
                       AND lower(i.name) ~ '(gini rasio|rasio gini)'
                       AND (o.obs_value <= 0 OR o.obs_value >= 1)
                   ) AS gini_oob,
                   COUNT(*) FILTER (
                     WHERE o.obs_value < 0
                       AND lower(i.name) ~ '^(jumlah|luas|produksi|penduduk|banyaknya)'
                   ) AS total_neg_phys,
                   COUNT(*) FILTER (
                     WHERE o.obs_value < 0
                       AND lower(i.name) ~ '^(jumlah|luas|produksi|penduduk|banyaknya)'
                       AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_negative_physical_value')
                   ) AS unflagged_neg_phys,
                   COUNT(*) FILTER (
                     WHERE jsonb_array_length(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb)) > 0
                   ) AS flagged_advisory_rows
                 FROM observations o
                 JOIN indicators i ON i.indicator_id = o.indicator_id
                 WHERE o.is_current = TRUE",
            )
            .fetch_one(pool)
            .await
            .map_err(crate::error::SinError::from)
        };

        // Wave 4: Multi-measure mixed-unit BPS tables (distinct parenthetical units inside turvar_label)
        let multi_measure_fut = async {
            sqlx::query(
                "WITH mm AS (
                   SELECT indicator_id,
                          COUNT(DISTINCT lower((regexp_match(dimensions->>'turvar_label', '\\(([^()]+)\\)\\s*$'))[1])) AS distinct_tv_units,
                          BOOL_AND(COALESCE(attributes->'data_quality_flags', '[]'::jsonb) ? 'multi_measure_mixed_unit') AS all_flagged
                   FROM observations
                   WHERE is_current = TRUE
                     AND indicator_id LIKE 'bps.%'
                     AND dimensions->>'turvar_label' ~ '\\([^()]+\\)\\s*$'
                   GROUP BY 1
                   HAVING COUNT(DISTINCT lower((regexp_match(dimensions->>'turvar_label', '\\(([^()]+)\\)\\s*$'))[1])) >= 2
                 )
                 SELECT
                   COUNT(*) AS total_mm,
                   COUNT(*) FILTER (WHERE NOT all_flagged) AS unflagged_mm
                 FROM mm",
            )
            .fetch_one(pool)
            .await
            .map_err(crate::error::SinError::from)
        };

        // Wave 5: Temporal & spatial forensics (decimal flatlines, full-vector copy-paste, cross-region broadcast, >=100x scale breaks)
        let temporal_spatial_fut = async {
            sqlx::query(
                "WITH flat AS (
                   SELECT o.indicator_id, o.ref_area_code,
                          COALESCE(o.dimensions->>'vervar_label','') AS vv,
                          COALESCE(o.dimensions->>'turvar_label','') AS tv,
                          BOOL_AND(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'suspected_carry_forward_flatline') AS all_flagged,
                          COUNT(*) AS row_cnt
                   FROM observations o
                   JOIN indicators i ON i.indicator_id = o.indicator_id
                   WHERE o.is_current = TRUE
                     AND o.obs_value IS NOT NULL AND o.obs_value <> 0
                     AND o.obs_value <> floor(o.obs_value)
                     AND lower(i.name) !~ '(panjang sungai|panjang tanggul|panjang jalan|panjang jaringan irigasi|luas wilayah|luas daerah irigasi|banyaknya desa|jumlah desa|jumlah kecamatan|marka jalan)'
                   GROUP BY 1, 2, 3, 4
                   HAVING COUNT(DISTINCT left(o.time_period, 4)) >= 4 AND COUNT(DISTINCT o.obs_value) = 1
                 ),
                 bcast AS (
                   SELECT indicator_id, time_period, COALESCE(dimensions->>'turvar_label','') AS tv, obs_value
                   FROM observations
                   WHERE is_current = TRUE AND obs_value IS NOT NULL AND obs_value <> 0 AND obs_value <> 100
                     AND (obs_value <> floor(obs_value) OR obs_value >= 10)
                   GROUP BY 1, 2, 3, 4
                   HAVING COUNT(DISTINCT ref_area_code) >= 5
                 ),
                 vec AS (
                   SELECT indicator_id, COALESCE(dimensions->>'turvar_label','') AS tv, time_period,
                          string_agg(ref_area_code || '=' || obs_value::text, '|' ORDER BY ref_area_code) AS sig
                   FROM observations
                   WHERE is_current = TRUE AND obs_value IS NOT NULL AND obs_value <> 0
                     AND time_period ~ '^(19|20)[0-9]{2}$'
                   GROUP BY 1, 2, 3
                   HAVING COUNT(DISTINCT ref_area_code) >= 5
                 ),
                 vec_lag AS (
                   SELECT indicator_id, tv, time_period, sig,
                          LAG(sig) OVER (PARTITION BY indicator_id, tv ORDER BY time_period) AS prev_sig,
                          LAG(time_period) OVER (PARTITION BY indicator_id, tv ORDER BY time_period) AS prev_yr
                   FROM vec
                 ),
                 ann_uniq AS (
                   SELECT indicator_id, ref_area_code,
                          COALESCE(dimensions->>'vervar_label','') AS vv,
                          COALESCE(dimensions->>'turvar_label','') AS tv,
                          time_period,
                          MIN(obs_value) AS obs_value,
                          BOOL_AND(COALESCE(attributes->'data_quality_flags', '[]'::jsonb) ? 'unit_scale_break_100x') AS has_flag
                   FROM observations
                   WHERE is_current = TRUE AND obs_value IS NOT NULL AND obs_value >= 1
                     AND time_period ~ '^(19|20)[0-9]{2}$'
                   GROUP BY 1, 2, 3, 4, 5
                   HAVING COUNT(*) = 1
                 ),
                 ann AS (
                   SELECT indicator_id, ref_area_code, vv, tv, time_period, obs_value, has_flag,
                          LAG(obs_value) OVER (PARTITION BY indicator_id, ref_area_code, vv, tv ORDER BY time_period) AS prev_val,
                          LAG(time_period) OVER (PARTITION BY indicator_id, ref_area_code, vv, tv ORDER BY time_period) AS prev_p
                   FROM ann_uniq
                 ),
                 scale_brk AS (
                   SELECT indicator_id, ref_area_code, vv, tv,
                          BOOL_AND(has_flag) AS all_flagged,
                          COUNT(*) AS jump_cnt
                   FROM ann
                   WHERE prev_val >= 1
                     AND (time_period::int - prev_p::int) = 1
                     AND (obs_value / prev_val >= 100 OR prev_val / obs_value >= 100)
                   GROUP BY 1, 2, 3, 4
                 )
                 SELECT
                   (SELECT COUNT(*) FROM flat) AS flat_series,
                   (SELECT COALESCE(SUM(row_cnt), 0)::bigint FROM flat WHERE NOT all_flagged) AS unflagged_flat_rows,
                   (SELECT COUNT(*) FROM bcast) AS bcast_slices,
                   (SELECT COUNT(*) FROM vec_lag WHERE sig = prev_sig AND (time_period::int - prev_yr::int) = 1) AS vec_copy_pairs,
                   (SELECT COUNT(*) FROM scale_brk) AS scale_brk_series,
                   (SELECT COALESCE(SUM(jump_cnt), 0)::bigint FROM scale_brk WHERE NOT all_flagged) AS unflagged_scale_rows",
            )
            .fetch_one(pool)
            .await
            .map_err(crate::error::SinError::from)
        };

        let (ckan_rows, dup_row, dom_row, mm_row, ts_row) = tokio::try_join!(
            ckan_rows_fut,
            strategic_dup_fut,
            domain_unit_fut,
            multi_measure_fut,
            temporal_spatial_fut,
        )?;

        let mut geo_leak_rows = 0i64;
        let mut geo_leak_inds: BTreeSet<String> = BTreeSet::new();
        let mut pct_inv_rows = 0i64;
        let mut pct_inv_inds: BTreeSet<String> = BTreeSet::new();

        for r in ckan_rows {
            let ind_id: String = r.try_get("indicator_id")?;
            let val: f64 = r.try_get("obs_value")?;
            let unit: String = r.try_get("unit")?;
            let dims: Value = r.try_get("dimensions")?;

            if value_matches_own_code_dimension(val, &dims) {
                geo_leak_rows += 1;
                geo_leak_inds.insert(ind_id.clone());
            }
            let u_low = unit.to_ascii_lowercase();
            if (u_low.contains("persen") || u_low == "%")
                && val > 100.0
                && recover_percentage_from_dims(&dims).is_some()
            {
                pct_inv_rows += 1;
                pct_inv_inds.insert(ind_id);
            }
        }

        let unflagged_flat_rows: i64 = ts_row.try_get("unflagged_flat_rows")?;
        let unflagged_scale_rows: i64 = ts_row.try_get("unflagged_scale_rows")?;

        Ok(StatisticalForensicsSnapshot {
            geo_code_leaked_rows: geo_leak_rows,
            geo_code_leaked_indicators: geo_leak_inds.len() as i64,
            pct_count_inverted_rows: pct_inv_rows,
            pct_count_inverted_indicators: pct_inv_inds.len() as i64,
            strategic_dup_cells: dup_row.try_get("dup_cells")?,
            strategic_conflict_cells: dup_row.try_get("conflict_cells")?,
            unit_desync_rows: dom_row.try_get("unit_desync_rows")?,
            unit_desync_indicators: dom_row.try_get("unit_desync_inds")?,
            gini_out_of_bounds_rows: dom_row.try_get("gini_oob")?,
            hls_lt_rls_violations: dup_row.try_get("hls_lt_rls")?,
            fgt_poverty_order_violations: dup_row.try_get("fgt_viol")?,
            total_negative_physical_rows: dom_row.try_get("total_neg_phys")?,
            unflagged_negative_physical_rows: dom_row.try_get("unflagged_neg_phys")?,
            total_multi_measure_indicators: mm_row.try_get("total_mm")?,
            unflagged_multi_measure_indicators: mm_row.try_get("unflagged_mm")?,
            decimal_flatline_series: ts_row.try_get("flat_series")?,
            full_vector_copy_pairs: ts_row.try_get("vec_copy_pairs")?,
            cross_region_broadcast_slices: ts_row.try_get("bcast_slices")?,
            scale_break_100x_series: ts_row.try_get("scale_brk_series")?,
            unflagged_forensic_rows: unflagged_flat_rows + unflagged_scale_rows,
            total_flagged_advisory_rows: dom_row.try_get("flagged_advisory_rows")?,
        })
    }

    /// FIX-VAL-02: Recover CKAN rows where a `kode*` column (61, 6102, 6104, 6104080..6104121)
    /// leaked into `obs_value`. Re-extracts the true measure or categorical text from `dimensions`,
    /// or bitemporally retires purely metadata-only ghost rows.
    pub async fn fix_ckan_geo_code_leaks(&self) -> SinResult<u64> {
        let rows = sqlx::query(
            "SELECT o.obs_id, o.indicator_name, COALESCE(o.unit, i.unit, '') AS unit, o.obs_value, o.dimensions
             FROM observations o
             JOIN indicators i ON i.indicator_id = o.indicator_id
             WHERE o.is_current = TRUE
               AND (o.indicator_id LIKE 'ckan.%' OR o.indicator_id LIKE 'ckan_kalbar.%')
               AND o.obs_value IS NOT NULL
               AND (
                 o.obs_value IN (61, 6100, 6102, 6104)
                 OR (o.obs_value >= 610200 AND o.obs_value <= 610299)
                 OR (o.obs_value >= 6104000 AND o.obs_value <= 6104999)
               )",
        )
        .fetch_all(self.pool())
        .await?;

        let mut upd_num_ids: Vec<String> = Vec::new();
        let mut upd_num_vals: Vec<f64> = Vec::new();
        let mut upd_txt_ids: Vec<String> = Vec::new();
        let mut upd_txt_vals: Vec<String> = Vec::new();
        let mut retire_ids: Vec<String> = Vec::new();

        for r in rows {
            let obs_id: String = r.try_get("obs_id")?;
            let ind_name: String = r.try_get("indicator_name")?;
            let unit: String = r.try_get("unit")?;
            let val: f64 = r.try_get("obs_value")?;
            let dims: Value = r.try_get("dimensions")?;

            if !value_matches_own_code_dimension(val, &dims) {
                continue;
            }
            let cells = dims_to_cell_pairs(&dims);
            let (new_num, new_txt) = pick_best_measure_from_cells(&cells, &unit, &ind_name);
            if let Some(n) = new_num
                && !value_matches_own_code_dimension(n, &dims)
            {
                upd_num_ids.push(obs_id);
                upd_num_vals.push(n);
            } else if let Some(t) = new_txt {
                upd_txt_ids.push(obs_id);
                upd_txt_vals.push(t);
            } else {
                retire_ids.push(obs_id);
            }
        }

        if upd_num_ids.is_empty() && upd_txt_ids.is_empty() && retire_ids.is_empty() {
            return Ok(0);
        }

        let mut tx = self.pool().begin().await?;
        let mut affected = 0u64;

        for start in (0..upd_num_ids.len()).step_by(1000) {
            let end = (start + 1000).min(upd_num_ids.len());
            let res = sqlx::query(
                "UPDATE observations AS o
                 SET obs_value = v.new_val,
                     attributes = COALESCE(o.attributes, '{}'::jsonb) || '{\"remediated_geo_code_leak\":true}'::jsonb
                 FROM UNNEST($1::text[], $2::double precision[]) AS v(obs_id, new_val)
                 WHERE o.obs_id = v.obs_id",
            )
            .bind(&upd_num_ids[start..end])
            .bind(&upd_num_vals[start..end])
            .execute(&mut *tx)
            .await?;
            affected += res.rows_affected();
        }

        for start in (0..upd_txt_ids.len()).step_by(1000) {
            let end = (start + 1000).min(upd_txt_ids.len());
            let res = sqlx::query(
                "UPDATE observations AS o
                 SET obs_value = NULL,
                     obs_value_text = v.new_txt,
                     attributes = COALESCE(o.attributes, '{}'::jsonb) || '{\"remediated_geo_code_leak\":true}'::jsonb
                 FROM UNNEST($1::text[], $2::text[]) AS v(obs_id, new_txt)
                 WHERE o.obs_id = v.obs_id",
            )
            .bind(&upd_txt_ids[start..end])
            .bind(&upd_txt_vals[start..end])
            .execute(&mut *tx)
            .await?;
            affected += res.rows_affected();
        }

        for chunk in retire_ids.chunks(1000) {
            let res = sqlx::query(
                "UPDATE observations
                 SET is_current = FALSE, valid_to = now()
                 WHERE obs_id = ANY($1::text[])",
            )
            .bind(chunk)
            .execute(&mut *tx)
            .await?;
            affected += res.rows_affected();
        }

        tx.commit().await?;
        Ok(affected)
    }

    /// FIX-VAL-03: Recover true `[0, 100]` percentages from `dimensions` on CKAN rows where
    /// `unit` is percentage but `obs_value > 100` (denominator count was previously selected).
    pub async fn fix_ckan_percentage_inversions(&self) -> SinResult<u64> {
        let rows = sqlx::query(
            "SELECT o.obs_id, o.dimensions
             FROM observations o
             JOIN indicators i ON i.indicator_id = o.indicator_id
             WHERE o.is_current = TRUE
               AND (o.indicator_id LIKE 'ckan.%' OR o.indicator_id LIKE 'ckan_kalbar.%')
               AND o.obs_value IS NOT NULL
               AND o.obs_value > 100
               AND lower(COALESCE(o.unit, i.unit, '')) ~ '(persen|%)'",
        )
        .fetch_all(self.pool())
        .await?;

        let mut upd_ids: Vec<String> = Vec::new();
        let mut upd_vals: Vec<f64> = Vec::new();

        for r in rows {
            let obs_id: String = r.try_get("obs_id")?;
            let dims: Value = r.try_get("dimensions")?;
            if let Some(pct) = recover_percentage_from_dims(&dims) {
                upd_ids.push(obs_id);
                upd_vals.push(pct);
            }
        }

        if upd_ids.is_empty() {
            return Ok(0);
        }

        let mut tx = self.pool().begin().await?;
        let mut affected = 0u64;
        for start in (0..upd_ids.len()).step_by(1000) {
            let end = (start + 1000).min(upd_ids.len());
            let res = sqlx::query(
                "UPDATE observations AS o
                 SET obs_value = v.new_val,
                     attributes = COALESCE(o.attributes, '{}'::jsonb) || '{\"remediated_pct_column\":true}'::jsonb
                 FROM UNNEST($1::text[], $2::double precision[]) AS v(obs_id, new_val)
                 WHERE o.obs_id = v.obs_id",
            )
            .bind(&upd_ids[start..end])
            .bind(&upd_vals[start..end])
            .execute(&mut *tx)
            .await?;
            affected += res.rows_affected();
        }
        tx.commit().await?;
        Ok(affected)
    }

    /// FIX-DUP-01: Bitemporally deduplicate overlapping active rows on canonical single-series
    /// strategic `bps.*` indicators (e.g. `bps.ipm`, `bps.gini`, `bps.tpt`) using strict channel
    /// precedence (`webapi_bps_live_sync` > `webapi_bps_2026` > legacy `webapi_bps`).
    pub async fn fix_strategic_bps_duplicates(&self) -> SinResult<u64> {
        let rows = sqlx::query(
            "WITH dup_keys AS (
               SELECT indicator_id, ref_area_code, time_period
               FROM observations
               WHERE is_current = TRUE
                 AND indicator_id ~ '^bps\\.[a-z][a-z0-9_]+$'
                 AND indicator_id NOT IN ('bps.pendapatan-daerah-bps', 'bps.status-pekerjaan')
                 AND NOT (dimensions ? 'vervar_code')
                 AND NOT (dimensions ? 'turvar_code')
               GROUP BY 1, 2, 3
               HAVING COUNT(*) > 1
             )
             SELECT o.obs_id, o.indicator_id, o.ref_area_code, o.time_period,
                    COALESCE(o.dimensions->>'source_channel', '') AS source_channel,
                    o.valid_from
             FROM observations o
             JOIN dup_keys d
               ON d.indicator_id = o.indicator_id
              AND d.ref_area_code = o.ref_area_code
              AND d.time_period = o.time_period
             WHERE o.is_current = TRUE
               AND NOT (o.dimensions ? 'vervar_code')
               AND NOT (o.dimensions ? 'turvar_code')",
        )
        .fetch_all(self.pool())
        .await?;

        let mut groups: HashMap<(String, String, String), Vec<(u8, String, String)>> = HashMap::new();
        for r in rows {
            let obs_id: String = r.try_get("obs_id")?;
            let ind: String = r.try_get("indicator_id")?;
            let area: String = r.try_get("ref_area_code")?;
            let period: String = r.try_get("time_period")?;
            let chan: String = r.try_get("source_channel")?;
            let valid_from: chrono::DateTime<chrono::Utc> = r.try_get("valid_from")?;
            let prec = strategic_channel_precedence(&chan);
            groups
                .entry((ind, area, period))
                .or_default()
                .push((prec, valid_from.to_rfc3339(), obs_id));
        }

        let mut retire_ids: Vec<String> = Vec::new();
        for (_, mut items) in groups {
            if items.len() <= 1 {
                continue;
            }
            // Highest precedence first, then latest valid_from, then obs_id
            items.sort_by(|a, b| b.cmp(a));
            for (_, _, obs_id) in items.into_iter().skip(1) {
                retire_ids.push(obs_id);
            }
        }

        if retire_ids.is_empty() {
            return Ok(0);
        }

        let res = sqlx::query(
            "UPDATE observations
             SET is_current = FALSE, valid_to = now()
             WHERE obs_id = ANY($1::text[])",
        )
        .bind(&retire_ids)
        .execute(self.pool())
        .await?;
        Ok(res.rows_affected())
    }

    /// FIX-UNIT-01: Synchronize `observations.unit` with canonical `indicators.unit`.
    pub async fn fix_observation_unit_desync(&self) -> SinResult<u64> {
        let res = sqlx::query(
            "UPDATE observations AS o
             SET unit = i.unit
             FROM indicators AS i
             WHERE o.is_current = TRUE
               AND o.indicator_id = i.indicator_id
               AND NULLIF(btrim(i.unit), '') IS NOT NULL
               AND lower(btrim(COALESCE(o.unit, ''))) <> lower(btrim(i.unit))",
        )
        .execute(self.pool())
        .await?;
        Ok(res.rows_affected())
    }

    /// FIX-FLAG-01: Attach explicit epistemic `attributes.data_quality_flags` arrays onto upstream
    /// official rows with known statistical caveats (never deleting official data, always warning agents).
    pub async fn fix_upstream_anomaly_flags(&self) -> SinResult<u64> {
        let mut total = 0u64;

        // Helper SQL pattern: idempotently append flag string into JSONB array `attributes->'data_quality_flags'`
        // 1. Negative physical counts/production (e.g. bps.6104.v261 -0.2 / -0.4 Ton)
        let r1 = sqlx::query(
            "UPDATE observations AS o
             SET attributes = jsonb_set(
               COALESCE(o.attributes, '{}'::jsonb),
               '{data_quality_flags}',
               COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"upstream_negative_physical_value\"]'::jsonb,
               true
             )
             FROM indicators AS i
             WHERE o.is_current = TRUE
               AND o.indicator_id = i.indicator_id
               AND o.obs_value < 0
               AND lower(i.name) ~ '^(jumlah|luas|produksi|penduduk|banyaknya)'
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'upstream_negative_physical_value')",
        )
        .execute(self.pool())
        .await?;
        total += r1.rows_affected();

        // 2. Multi-measure mixed-unit BPS tables (e.g. bps.6104.v658 mixing tahun & ribu rupiah)
        let r2 = sqlx::query(
            "WITH mm AS (
               SELECT indicator_id
               FROM observations
               WHERE is_current = TRUE
                 AND indicator_id LIKE 'bps.%'
                 AND dimensions->>'turvar_label' ~ '\\([^()]+\\)\\s*$'
               GROUP BY 1
               HAVING COUNT(DISTINCT lower((regexp_match(dimensions->>'turvar_label', '\\(([^()]+)\\)\\s*$'))[1])) >= 2
             )
             UPDATE observations AS o
             SET attributes = jsonb_set(
               COALESCE(o.attributes, '{}'::jsonb),
               '{data_quality_flags}',
               COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"multi_measure_mixed_unit\"]'::jsonb,
               true
             )
             FROM mm
             WHERE o.is_current = TRUE
               AND o.indicator_id = mm.indicator_id
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'multi_measure_mixed_unit')",
        )
        .execute(self.pool())
        .await?;
        total += r2.rows_affected();

        // 3. Suspected carry-forward decimal flatlines (>= 4 years identical decimal, non-structural-constant)
        let r3 = sqlx::query(
            "WITH flat AS (
               SELECT o.indicator_id, o.ref_area_code,
                      COALESCE(o.dimensions->>'vervar_label','') AS vv,
                      COALESCE(o.dimensions->>'turvar_label','') AS tv
               FROM observations o
               JOIN indicators i ON i.indicator_id = o.indicator_id
               WHERE o.is_current = TRUE
                 AND o.obs_value IS NOT NULL AND o.obs_value <> 0
                 AND o.obs_value <> floor(o.obs_value)
                 AND lower(i.name) !~ '(panjang sungai|panjang tanggul|panjang jalan|panjang jaringan irigasi|luas wilayah|luas daerah irigasi|banyaknya desa|jumlah desa|jumlah kecamatan|marka jalan)'
               GROUP BY 1, 2, 3, 4
               HAVING COUNT(DISTINCT left(o.time_period, 4)) >= 4 AND COUNT(DISTINCT o.obs_value) = 1
             )
             UPDATE observations AS o
             SET attributes = jsonb_set(
               COALESCE(o.attributes, '{}'::jsonb),
               '{data_quality_flags}',
               COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"suspected_carry_forward_flatline\"]'::jsonb,
               true
             )
             FROM flat f
             WHERE o.is_current = TRUE
               AND o.indicator_id = f.indicator_id
               AND o.ref_area_code = f.ref_area_code
               AND COALESCE(o.dimensions->>'vervar_label','') = f.vv
               AND COALESCE(o.dimensions->>'turvar_label','') = f.tv
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'suspected_carry_forward_flatline')",
        )
        .execute(self.pool())
        .await?;
        total += r3.rows_affected();

        // 4. Unit-scale breaks >= 100x YoY on unambiguous 1-row-per-year series (deterministic across heap updates)
        let r4 = sqlx::query(
            "WITH ann_uniq AS (
               SELECT indicator_id, ref_area_code,
                      COALESCE(dimensions->>'vervar_label','') AS vv,
                      COALESCE(dimensions->>'turvar_label','') AS tv,
                      time_period,
                      MIN(obs_id) AS obs_id,
                      MIN(obs_value) AS obs_value
               FROM observations
               WHERE is_current = TRUE AND obs_value IS NOT NULL AND obs_value >= 1
                 AND time_period ~ '^(19|20)[0-9]{2}$'
               GROUP BY 1, 2, 3, 4, 5
               HAVING COUNT(*) = 1
             ),
             ann AS (
               SELECT obs_id, indicator_id, ref_area_code, vv, tv, time_period, obs_value,
                      LAG(obs_value) OVER (PARTITION BY indicator_id, ref_area_code, vv, tv ORDER BY time_period) AS prev_val,
                      LAG(time_period) OVER (PARTITION BY indicator_id, ref_area_code, vv, tv ORDER BY time_period) AS prev_p
               FROM ann_uniq
             ),
             jump_ids AS (
               SELECT obs_id FROM ann
               WHERE prev_val >= 1
                 AND (time_period::int - prev_p::int) = 1
                 AND (obs_value / prev_val >= 100 OR prev_val / obs_value >= 100)
             )
             UPDATE observations AS o
             SET attributes = jsonb_set(
               COALESCE(o.attributes, '{}'::jsonb),
               '{data_quality_flags}',
               COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) || '[\"unit_scale_break_100x\"]'::jsonb,
               true
             )
             FROM jump_ids j
             WHERE o.obs_id = j.obs_id
               AND NOT (COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? 'unit_scale_break_100x')",
        )
        .execute(self.pool())
        .await?;
        total += r4.rows_affected();

        // Also keep a clean helper reference to Map/json so callers can inspect structured payloads
        let _ = Map::<String, Value>::new();
        let _ = json!(total);
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_geo_code_leak_and_recovers_real_measure_or_text() {
        // Case 1: Sekretariat Daerah header typo `kode_provinsibitly/1datasetda = 61`, real measure `jumlah = 1`
        let dims_anjab = json!({
            "tahun": "2025",
            "jumlah": "1",
            "satuan": "dokumen",
            "kode_bps_kabupaten": "6104",
            "kode_provinsibitly/1datasetda": "61",
            "perangkat_daerah": "Kecamatan Anjongan"
        });
        assert!(value_matches_own_code_dimension(61.0, &dims_anjab));
        assert!(!value_matches_own_code_dimension(1.0, &dims_anjab));
        let cells = dims_to_cell_pairs(&dims_anjab);
        assert_eq!(
            pick_best_measure_from_cells(&cells, "dokumen", "Jumlah Dokumen Anjab ABK"),
            (Some(1.0), None)
        );

        // Case 2: Dinsos Klasifikasi Desa — `kode_kabupaten_kota = 6104` leaked, real value is text `Swadaya`
        let dims_desa = json!({
            "Klasifikasi": "Swadaya",
            "kode_provinsi": "61",
            "kode_kabupaten_kota": "6104",
            "kode_kecamatan": "6104100",
            "kode_desa_kelurahan": "6104100007"
        });
        assert!(value_matches_own_code_dimension(6104.0, &dims_desa));
        let cells_desa = dims_to_cell_pairs(&dims_desa);
        assert_eq!(
            pick_best_measure_from_cells(&cells_desa, "unit", "Klasifikasi Tingkat Perkembangan Desa"),
            (None, Some("Swadaya".to_string()))
        );
    }

    #[test]
    fn recovers_percentage_when_count_column_was_selected() {
        let dims_stunting = json!({
            "satuan": "persen",
            "persentase": "13,2",
            "jumlah_balita_pendek": "90",
            "jumlah_balita_yang_diukur_tinggi_badan": "683",
            "kode_bps_kabupaten": "6104"
        });
        assert_eq!(recover_percentage_from_dims(&dims_stunting), Some(13.2));
        let cells = dims_to_cell_pairs(&dims_stunting);
        assert_eq!(
            pick_best_measure_from_cells(&cells, "persen", "Persentase Balita Pendek"),
            (Some(13.2), None)
        );
    }

    #[test]
    fn ranks_strategic_channels_and_identifies_structural_constants() {
        assert!(strategic_channel_precedence("webapi_bps_live_sync") > strategic_channel_precedence("webapi_bps_2026"));
        assert!(strategic_channel_precedence("webapi_bps_2026") > strategic_channel_precedence("webapi_bps"));
        assert!(is_structural_constant_indicator("Panjang Sungai"));
        assert!(is_structural_constant_indicator("Banyaknya Desa/Kelurahan"));
        assert!(!is_structural_constant_indicator("Distribusi Persentase Penduduk Kabupaten Mempawah"));
    }
}
