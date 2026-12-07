use serde_json::{Map, Value};
use sqlx::Row;

use crate::error::SinResult;
use crate::store::CentralStore;

/// Deterministic SDMX 3.0 canonical semantic facet extractor.
/// Normalizes statistical qualifiers scattered across `indicator_id`, `indicator_name`, `time_period`,
/// `unit`, and raw `dimensions` (`vervar_label`, `turvar_label`, `jenis_kelamin`, etc.) into a
/// uniform JSONB object stored at `observations.attributes.facets` (indexed by `idx_obs_facets_gin`),
/// without mutating raw `dimensions` or `series_key`.
pub fn extract_canonical_facets(
    indicator_id: &str,
    indicator_name: &str,
    time_period: &str,
    unit: &str,
    dimensions: &Value,
) -> Map<String, Value> {
    let mut facets = Map::new();

    let id_low = indicator_id.trim().to_ascii_lowercase();
    let name_low = indicator_name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    let period_low = time_period.trim().to_ascii_lowercase();
    let unit_low = unit.trim().to_ascii_lowercase();

    let vv_low = dimensions
        .get("vervar_label")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let tv_low = dimensions
        .get("turvar_label")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let jk_low = dimensions
        .get("jenis_kelamin")
        .or_else(|| dimensions.get("sex"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    let combined = format!("{id_low} | {name_low} | {tv_low} | {vv_low}");

    // 1. Frequency (daily | weekly | monthly | quarterly | semester | annual)
    let freq = if is_daily_period(&period_low) || name_low.contains("harian") {
        "daily"
    } else if is_weekly_period(&period_low) || name_low.contains("mingguan") {
        "weekly"
    } else if period_low.contains("triwulan")
        || period_low.contains("-q1")
        || period_low.contains("-q2")
        || period_low.contains("-q3")
        || period_low.contains("-q4")
        || period_low.contains("tw ")
        || name_low.contains("triwulan")
        || name_low.contains("kuartal")
    {
        "quarterly"
    } else if period_low.contains("semester") || name_low.contains("semester") {
        "semester"
    } else if is_monthly_period(&period_low) || name_low.contains("bulanan") {
        "monthly"
    } else {
        "annual"
    };
    facets.insert("frequency".into(), Value::String(freq.into()));

    // 2. Price basis (ADHB | ADHK) — unified across turvar_label, indicator_name, and indicator_id
    let has_adhb = combined.contains("harga berlaku")
        || combined.contains("adhb")
        || id_low.ends_with("_adhb");
    let has_adhk = combined.contains("harga konstan")
        || combined.contains("adhk")
        || id_low.ends_with("_adhk");
    if has_adhb && !has_adhk {
        facets.insert("price_basis".into(), Value::String("ADHB".into()));
    } else if has_adhk && !has_adhb {
        facets.insert("price_basis".into(), Value::String("ADHK".into()));
    } else if has_adhb && has_adhk {
        // When indicator_name mentions both, disambiguate from turvar_label / vervar_label
        if tv_low.contains("berlaku") || tv_low.contains("adhb") || vv_low.contains("berlaku") {
            facets.insert("price_basis".into(), Value::String("ADHB".into()));
        } else if tv_low.contains("konstan") || tv_low.contains("adhk") || vv_low.contains("konstan") {
            facets.insert("price_basis".into(), Value::String("ADHK".into()));
        }
    }

    // 3. Base year (2010 | 2000 | 2022 | 2018)
    let base_year = if combined.contains("seri 2010")
        || combined.contains("dasar 2010")
        || combined.contains("adhk 2010")
        || combined.contains("konstan 2010")
        || combined.contains("2010=100")
    {
        Some("2010")
    } else if combined.contains("seri 2000")
        || combined.contains("dasar 2000")
        || combined.contains("adhk 2000")
        || combined.contains("konstan 2000")
    {
        Some("2000")
    } else if combined.contains("2022=100") {
        Some("2022")
    } else if combined.contains("2018=100") {
        Some("2018")
    } else {
        None
    };
    if let Some(by) = base_year {
        facets.insert("base_year".into(), Value::String(by.into()));
    }

    // 4. Growth basis (yoy | qtq | ctc | mom)
    let growth_basis = if combined.contains("y-on-y")
        || combined.contains("y on y")
        || combined.contains("_yoy")
        || combined.contains(" yoy")
        || combined.contains("(yoy)")
    {
        Some("yoy")
    } else if combined.contains("q-to-q")
        || combined.contains("q to q")
        || combined.contains("_qtq")
        || combined.contains("(qtq)")
    {
        Some("qtq")
    } else if combined.contains("c-to-c")
        || combined.contains("c to c")
        || combined.contains("_ctc")
        || combined.contains("(ctc)")
        || tv_low.contains("kumulatif")
    {
        Some("ctc")
    } else if combined.contains("m-to-m")
        || combined.contains("m to m")
        || combined.contains("_mom")
        || combined.contains("(mom)")
    {
        Some("mom")
    } else {
        None
    };
    if let Some(gb) = growth_basis {
        facets.insert("growth_basis".into(), Value::String(gb.into()));
    }

    // 5. PDRB approach (lapangan_usaha | pengeluaran | total)
    let is_pdrb = name_low.contains("pdrb")
        || name_low.contains("produk domestik regional bruto")
        || id_low.contains("pdrb");
    if is_pdrb {
        let approach = if name_low.contains("lapangan usaha") {
            "lapangan_usaha"
        } else if name_low.contains("pengeluaran") || name_low.contains("penggunaan") {
            "pengeluaran"
        } else {
            "total"
        };
        facets.insert("pdrb_approach".into(), Value::String(approach.into()));
    }

    // 6. Measure type (growth_rate | distribution_share | per_capita | average_or_intensity | index | rate_pct | level)
    let measure_type = if growth_basis.is_some()
        || name_low.starts_with("laju ")
        || name_low.starts_with("pertumbuhan ")
        || name_low.contains("laju pertumbuhan")
        || name_low.starts_with("inflasi")
    {
        "growth_rate"
    } else if name_low.contains("distribusi")
        || name_low.contains("struktur ")
        || name_low.contains("komposisi")
        || name_low.contains("kontribusi")
        || name_low.contains("pangsa")
        || name_low.starts_with("persentase penduduk menurut")
        || name_low.starts_with("persentase luas")
        || name_low.contains("proporsi")
    {
        "distribution_share"
    } else if name_low.contains("per kapita") || name_low.contains("perkapita") {
        "per_capita"
    } else if matches!(unit_low.as_str(), "indeks" | "poin")
        || name_low.contains("indeks ")
        || name_low.contains("gini")
        || name_low.contains("ihk")
        || name_low.contains("nilai tukar petani")
    {
        "index"
    } else if name_low.contains("rata-rata")
        || name_low.contains("rata - rata")
        || name_low.contains("rerata")
        || name_low.contains("kepadatan")
        || name_low.contains("produktivitas")
        || name_low.contains("lama sekolah")
        || name_low.contains("harapan hidup")
        || name_low.starts_with("harga ")
        || (name_low.contains(" harga ") && !name_low.contains("dasar harga"))
        || name_low.starts_with("upah ")
        || name_low.contains("kurs ")
        || unit_low.contains("/pohon")
        || unit_low.contains("/ha")
        || unit_low.contains("/hektar")
        || unit_low.contains("/km")
        || unit_low.contains("/orang")
        || unit_low.contains("/kapita")
        || unit_low.contains("/hari")
        || unit_low.contains("/bulan")
    {
        "average_or_intensity"
    } else if matches!(unit_low.as_str(), "persen" | "%")
        || name_low.starts_with("persentase ")
        || name_low.starts_with("tingkat ")
        || name_low.starts_with("cakupan ")
        || name_low.contains("angka ketergantungan")
        || name_low.contains("dependency ratio")
        || name_low.contains("rasio ")
        || name_low.starts_with("rasio ")
        || name_low.contains("sex ratio")
        || name_low.contains("angka partisipasi")
        || name_low.contains("angka melek")
        || name_low.contains("prevalensi")
    {
        "rate_pct"
    } else {
        "level"
    };
    facets.insert("measure_type".into(), Value::String(measure_type.into()));

    // 7. Methodology series (LF_SP2020 | SP2010 | Seri_2010 | Seri_2000)
    let meth = if combined.contains("lf sp2020")
        || combined.contains("long form")
        || combined.contains("sp2020")
    {
        Some("LF_SP2020")
    } else if combined.contains("sp2010") || combined.contains("sensus penduduk 2010") {
        Some("SP2010")
    } else if base_year == Some("2010") {
        Some("Seri_2010")
    } else if base_year == Some("2000") {
        Some("Seri_2000")
    } else {
        None
    };
    if let Some(m) = meth {
        facets.insert("methodology_series".into(), Value::String(m.into()));
    }

    // 8. Sex disaggregation (L | P | total)
    let sex_facet = detect_sex_facet(&tv_low, &vv_low, &jk_low);
    if let Some(s) = sex_facet {
        facets.insert("sex".into(), Value::String(s.into()));
    }

    // 9. Urban/Rural disaggregation (perkotaan | perdesaan | total)
    let ur_facet = detect_urban_rural_facet(&tv_low, &vv_low);
    if let Some(u) = ur_facet {
        facets.insert("urban_rural".into(), Value::String(u.into()));
    }

    // 10. Domain tag for high-frequency market price & trade datasets
    if id_low.starts_with("sp2kp.")
        || name_low.contains("harga harian")
        || name_low.contains("harga eceran")
        || name_low.contains("pasar sebukit")
    {
        facets.insert("domain".into(), Value::String("market_price".into()));
    }

    facets
}

fn is_daily_period(period_low: &str) -> bool {
    // ISO YYYY-MM-DD format (exactly 10 chars like 2024-01-02 or 2026-12-07)
    let bytes = period_low.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && period_low[..4].chars().all(|c| c.is_ascii_digit())
        && period_low[5..7].chars().all(|c| c.is_ascii_digit())
        && period_low[8..10].chars().all(|c| c.is_ascii_digit())
}

fn is_weekly_period(period_low: &str) -> bool {
    // ISO YYYY-Www format (e.g. 2026-w49)
    let bytes = period_low.as_bytes();
    bytes.len() == 8
        && bytes[4] == b'-'
        && bytes[5] == b'w'
        && period_low[..4].chars().all(|c| c.is_ascii_digit())
        && period_low[6..8].chars().all(|c| c.is_ascii_digit())
}

fn is_monthly_period(period_low: &str) -> bool {
    for m in [
        "januari",
        "februari",
        "maret",
        "april",
        "mei",
        "juni",
        "juli",
        "agustus",
        "september",
        "oktober",
        "november",
        "desember",
        "january",
        "february",
        "march",
        "may",
        "june",
        "july",
        "august",
        "october",
        "december",
    ] {
        if period_low.contains(m) {
            return true;
        }
    }
    // ISO YYYY-MM format (exactly 7 chars like 2026-03)
    period_low.len() == 7
        && period_low.as_bytes()[4] == b'-'
        && period_low[..4].chars().all(|c| c.is_ascii_digit())
        && period_low[5..].chars().all(|c| c.is_ascii_digit())
}

fn detect_sex_facet(tv_low: &str, vv_low: &str, jk_low: &str) -> Option<&'static str> {
    for raw in [jk_low, tv_low, vv_low] {
        let s = raw.trim();
        if s.is_empty() {
            continue;
        }
        if matches!(
            s,
            "laki-laki + perempuan"
                | "laki-laki+perempuan"
                | "laki-laki dan perempuan"
                | "laki - laki + perempuan"
                | "laki - laki dan perempuan"
                | "l+p"
                | "l + p"
        ) {
            return Some("total");
        }
        if matches!(s, "laki-laki" | "laki - laki" | "laki laki" | "pria" | "l") {
            return Some("L");
        }
        if matches!(s, "perempuan" | "wanita" | "p") {
            return Some("P");
        }
    }
    None
}

fn detect_urban_rural_facet(tv_low: &str, vv_low: &str) -> Option<&'static str> {
    for raw in [tv_low, vv_low] {
        let s = raw.trim();
        if s.is_empty() {
            continue;
        }
        if matches!(
            s,
            "perkotaan + perdesaan"
                | "perkotaan+perdesaan"
                | "perkotaan dan perdesaan"
                | "kota + desa"
                | "kota dan desa"
        ) {
            return Some("total");
        }
        if matches!(s, "perkotaan" | "kota" | "urban") {
            return Some("perkotaan");
        }
        if matches!(s, "perdesaan" | "pedesaan" | "desa" | "rural") {
            return Some("perdesaan");
        }
    }
    None
}

impl CentralStore {
    /// `FIX-FACET-01`: Idempotently backfill `attributes.facets` across all active observations
    /// missing canonical SDMX 3.0 semantic facets (`price_basis`, `base_year`, `growth_basis`,
    /// `frequency`, `pdrb_approach`, `measure_type`, `methodology_series`, `sex`, `urban_rural`).
    /// Processes in fast 10,000-row chunks; zero-cost no-op once 100% populated.
    pub async fn backfill_canonical_facets(&self) -> SinResult<u64> {
        let pool = self.pool();
        let mut total_updated = 0u64;

        loop {
            let rows = sqlx::query(
                "SELECT o.obs_id, o.indicator_id, COALESCE(i.name, o.indicator_name) AS name,
                        o.time_period, COALESCE(o.unit, i.unit, '') AS unit, o.dimensions,
                        o.attributes->'facets' AS cur_facets
                 FROM observations o
                 LEFT JOIN indicators i ON i.indicator_id = o.indicator_id
                 WHERE o.is_current = TRUE
                   AND (
                        NOT (COALESCE(o.attributes, '{}'::jsonb) ? 'facets')
                        OR (
                            COALESCE(o.attributes->'facets'->>'measure_type', '') = 'level'
                            AND (
                                COALESCE(i.name, o.indicator_name) ~* '(rata.?rata|rerata|kepadatan|produktivitas|lama sekolah|harapan hidup|^harga |upah |kurs |angka ketergantungan|dependency ratio|rasio|sex ratio|angka partisipasi|angka melek|prevalensi|kontribusi|pangsa)'
                                OR COALESCE(o.unit, i.unit, '') ~* '/(pohon|ha|hektar|km|orang|kapita|hari|bulan)'
                            )
                        )
                        OR (
                            COALESCE(o.attributes->'facets'->>'measure_type', '') = 'rate_pct'
                            AND COALESCE(i.name, o.indicator_name) ~* '^(persentase penduduk menurut|persentase luas)'
                        )
                   )
                 LIMIT 10000",
            )
            .fetch_all(pool)
            .await?;

            if rows.is_empty() {
                break;
            }

            let mut ids: Vec<String> = Vec::with_capacity(rows.len());
            let mut facets_json: Vec<Value> = Vec::with_capacity(rows.len());
            for r in rows {
                let oid: String = r.try_get("obs_id")?;
                let ind_id: String = r.try_get("indicator_id")?;
                let name: String = r.try_get("name")?;
                let period: String = r.try_get("time_period")?;
                let unit: String = r.try_get("unit")?;
                let dims: Value = r.try_get("dimensions")?;
                let cur_facets: Option<Value> = r.try_get("cur_facets")?;
                let f = Value::Object(extract_canonical_facets(&ind_id, &name, &period, &unit, &dims));
                if cur_facets.as_ref() == Some(&f) {
                    continue;
                }
                ids.push(oid);
                facets_json.push(f);
            }
            if ids.is_empty() {
                break;
            }

            let res = sqlx::query(
                "UPDATE observations AS o
                 SET attributes = jsonb_set(COALESCE(o.attributes, '{}'::jsonb), '{facets}', v.facets, true)
                 FROM UNNEST($1::text[], $2::jsonb[]) AS v(obs_id, facets)
                 WHERE o.obs_id = v.obs_id",
            )
            .bind(&ids)
            .bind(&facets_json)
            .execute(pool)
            .await?;

            let affected = res.rows_affected();
            total_updated += affected;
            if affected == 0 {
                break;
            }
        }

        Ok(total_updated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_uniform_facets_across_all_three_pdrb_persistence_patterns() {
        // Pattern 1: ADHB/ADHK inside dimensions.turvar_label (bps.6100.v443)
        let f1 = extract_canonical_facets(
            "bps.6100.v443",
            "[Seri 2010] Produk Domestik Regional Bruto (PDRB) Triwulanan Menurut Kabupaten/Kota",
            "2026 Triwulan I",
            "Miliar Rupiah",
            &json!({"vervar_label": "Mempawah", "turvar_label": "Atas Dasar Harga Konstan"}),
        );
        assert_eq!(f1["price_basis"], "ADHK");
        assert_eq!(f1["base_year"], "2010");
        assert_eq!(f1["frequency"], "quarterly");
        assert_eq!(f1["pdrb_approach"], "total");
        assert_eq!(f1["measure_type"], "level");
        assert_eq!(f1["methodology_series"], "Seri_2010");

        // Pattern 2: ADHK & y-on-y only inside indicator_name (bps.6104.v650 & v656)
        let f2 = extract_canonical_facets(
            "bps.6104.v650",
            "Produk Domestik Regional Bruto (PDRB) Triwulanan Atas Dasar Harga Konstan (2010=100) Menurut Lapangan Usaha",
            "2026 Triwulan I",
            "Milyar Rupiah",
            &json!({"vervar_label": "PDRB", "turvar_label": "Tidak Ada"}),
        );
        assert_eq!(f2["price_basis"], "ADHK");
        assert_eq!(f2["base_year"], "2010");
        assert_eq!(f2["frequency"], "quarterly");
        assert_eq!(f2["pdrb_approach"], "lapangan_usaha");

        let f3 = extract_canonical_facets(
            "bps.6104.v656",
            "Laju Pertumbuhan (y-on-y) Produk Domestik Regional Bruto (PDRB) Triwulanan Menurut Lapangan Usaha",
            "2026 Triwulan I",
            "Persen",
            &json!({"vervar_label": "PDRB", "turvar_label": "Tidak Ada"}),
        );
        assert_eq!(f3["growth_basis"], "yoy");
        assert_eq!(f3["measure_type"], "growth_rate");
        assert_eq!(f3["frequency"], "quarterly");

        // Pattern 3: Canonical strategic series (bps.pdrb_adhb & bps.ipm)
        let f4 = extract_canonical_facets(
            "bps.pdrb_adhb",
            "PDRB Atas Dasar Harga Berlaku (ADHB)",
            "2024",
            "Miliar Rupiah",
            &json!({}),
        );
        assert_eq!(f4["price_basis"], "ADHB");
        assert_eq!(f4["frequency"], "annual");
        assert_eq!(f4["measure_type"], "level");

        // Gender & LF SP2020 methodology facets
        let f5 = extract_canonical_facets(
            "bps.6100.v164",
            "Indeks Pembangunan Manusia Menurut Gender (Umur Harapan Hidup Hasil Long Form SP2020)",
            "2024",
            "Indeks",
            &json!({"vervar_label": "Mempawah", "turvar_label": "Perempuan"}),
        );
        assert_eq!(f5["sex"], "P");
        assert_eq!(f5["methodology_series"], "LF_SP2020");
        assert_eq!(f5["measure_type"], "index");

        // Non-additive ratios, averages/intensities, & regional distribution shares must never misclassify as additive `level`
        let f6 = extract_canonical_facets(
            "bps.6104.v238",
            "Angka Ketergantungan Menurut Jenis Kelamin",
            "2024",
            "Persen",
            &json!({"turvar_label": "Laki-laki"}),
        );
        assert_eq!(f6["measure_type"], "rate_pct");

        let f7 = extract_canonical_facets(
            "bps.6104.v260",
            "Rata-rata Produksi Buah-buahan",
            "2017",
            "Kuintal/Pohon",
            &json!({}),
        );
        assert_eq!(f7["measure_type"], "average_or_intensity");

        let f8 = extract_canonical_facets(
            "bps.6100.v99",
            "Persentase Penduduk Menurut Kabupaten/Kota",
            "2024",
            "Persen",
            &json!({}),
        );
        assert_eq!(f8["measure_type"], "distribution_share");

        let f9 = extract_canonical_facets(
            "sp2kp.harga_harian.beras_medium",
            "Harga Harian Beras Medium Pasar Sebukit Rama Mempawah",
            "2024-01-02",
            "Rp/Kg",
            &json!({"kategori": "Beras"}),
        );
        assert_eq!(f9["frequency"], "daily");
        assert_eq!(f9["measure_type"], "average_or_intensity");
        assert_eq!(f9["domain"], "market_price");

        let f10 = extract_canonical_facets(
            "bps.iph_mingguan",
            "Indeks Perkembangan Harga Mingguan",
            "2026-W49",
            "Persen",
            &json!({}),
        );
        assert_eq!(f10["frequency"], "weekly");
    }
}
