use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::Path;

use calamine::{Data, Reader, Xlsx};
use serde_json::json;

use crate::error::{SinError, SinResult};
use crate::external_sync::{
    ExternalPersistSpec, build_external_client, persist_external_observations, sha256_hex_digest,
};
use crate::ingest::IngestReport;
use crate::models::{
    ActorRecord, GovernanceTier, ObservationInput, SourceFormat, ValidationCheckInput,
};
use crate::store::CentralStore;

pub const COMMODITY_ACTIVITY_ID: &str = "act-external-wb-commodities-live";
pub const WB_COMMODITY_PAGE_URL: &str = "https://www.worldbank.org/en/research/commodity-markets";
pub const WB_PINK_SHEET_FALLBACK_URL: &str = "https://thedocs.worldbank.org/en/doc/74e8be41ceb20fa0da750cda2f6b9e4e-0050012026/related/CMO-Historical-Data-Monthly.xlsx";

#[derive(Debug, Clone, Copy)]
struct CommoditySpec {
    header_prefix: &'static str,
    indicator_id: &'static str,
    indicator_name: &'static str,
    unit: &'static str,
    local_relevance: &'static str,
}

const COMMODITY_SPECS: &[CommoditySpec] = &[
    CommoditySpec {
        header_prefix: "palm oil",
        indicator_id: "comm.palm_oil_usd_mt",
        indicator_name: "Harga Minyak Sawit Mentah (CPO / Palm Oil Global, World Bank)",
        unit: "USD/mt",
        local_relevance: "Pendapatan pekebun sawit Kalbar/Mempawah & DBH Sawit",
    },
    CommoditySpec {
        header_prefix: "aluminum",
        indicator_id: "comm.aluminum_usd_mt",
        indicator_name: "Harga Aluminium Global (LME / World Bank Pink Sheet)",
        unit: "USD/mt",
        local_relevance: "Prospek hilirisasi bauksit & smelter alumina SGAR Mempawah",
    },
    CommoditySpec {
        header_prefix: "crude oil, brent",
        indicator_id: "comm.brent_crude_usd_bbl",
        indicator_name: "Harga Minyak Mentah Brent Global (World Bank Pink Sheet)",
        unit: "USD/bbl",
        local_relevance: "Beban subsidi energi APBN & biaya bahan bakar melaut nelayan",
    },
    CommoditySpec {
        header_prefix: "rubber, tsr20",
        indicator_id: "comm.rubber_tsr20_usd_kg",
        indicator_name: "Harga Karet Alam TSR20 Global (World Bank Pink Sheet)",
        unit: "USD/kg",
        local_relevance: "Pendapatan petani karet rakyat Kalimantan Barat & Mempawah",
    },
    CommoditySpec {
        header_prefix: "rice, thai 5%",
        indicator_id: "comm.rice_thai_5pct_usd_mt",
        indicator_name: "Harga Beras Acuan Global Thai 5% (World Bank Pink Sheet)",
        unit: "USD/mt",
        local_relevance: "Sinyal dini tekanan harga beras lokal (Pasar Sebukit Rama SP2KP)",
    },
    CommoditySpec {
        header_prefix: "urea",
        indicator_id: "comm.urea_usd_mt",
        indicator_name: "Harga Pupuk Urea Global (World Bank Pink Sheet)",
        unit: "USD/mt",
        local_relevance: "Biaya produksi petani padi sawah Mempawah & beban subsidi pupuk",
    },
    CommoditySpec {
        header_prefix: "coal, australian",
        indicator_id: "comm.coal_aus_usd_mt",
        indicator_name: "Harga Batu Bara Acuan Australia (World Bank Pink Sheet)",
        unit: "USD/mt",
        local_relevance: "Penerimaan PNBP ekspor mineral & ruang fiskal APBN nasional",
    },
    CommoditySpec {
        header_prefix: "nickel",
        indicator_id: "comm.nickel_usd_mt",
        indicator_name: "Harga Nikel Global (World Bank Pink Sheet)",
        unit: "USD/mt",
        local_relevance: "Kinerja ekspor hilirisasi mineral Indonesia",
    },
    CommoditySpec {
        header_prefix: "gold",
        indicator_id: "comm.gold_usd_toz",
        indicator_name: "Harga Emas Global (World Bank Pink Sheet)",
        unit: "USD/troy_oz",
        local_relevance: "Indikator sentimen lindung nilai & tekanan inflasi emas perhiasan",
    },
];

/// Convert World Bank Pink Sheet period token (`2026M11`) into canonical ISO month (`2026-11`).
pub fn parse_pink_sheet_month(raw: &str) -> Option<(i32, String)> {
    let s = raw.trim();
    if s.len() != 7 {
        return None;
    }
    let bytes = s.as_bytes();
    if bytes[4] != b'M' && bytes[4] != b'm' {
        return None;
    }
    let year: i32 = s[0..4].parse().ok()?;
    let month: u32 = s[5..7].parse().ok()?;
    if !(1960..=2100).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    Some((year, format!("{year:04}-{month:02}")))
}

/// Extract latest `CMO-Historical-Data-Monthly.xlsx` URL directly from World Bank Commodity Markets HTML.
pub fn discover_pink_sheet_url(html: &str) -> Option<String> {
    let marker = "CMO-Historical-Data-Monthly.xlsx";
    let pos = html.find(marker)?;
    let prefix = &html[..pos + marker.len()];
    let start = prefix.rfind("https://thedocs.worldbank.org/")?;
    let candidate = &prefix[start..];
    if candidate.contains('"') || candidate.contains('\'') || candidate.contains(' ') {
        return None;
    }
    Some(candidate.to_string())
}

fn cell_as_f64(cell: &Data) -> Option<f64> {
    match cell {
        Data::Float(f) if f.is_finite() => Some(*f),
        Data::Int(i) => Some(*i as f64),
        Data::String(s) => s.trim().parse::<f64>().ok().filter(|v| v.is_finite()),
        _ => None,
    }
}

fn cell_as_str(cell: &Data) -> String {
    match cell {
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => f.to_string(),
        Data::Int(i) => i.to_string(),
        _ => String::new(),
    }
}

/// Pure in-memory `calamine` parser for World Bank Pink Sheet `"Monthly Prices"` worksheet.
pub fn parse_pink_sheet_xlsx(bytes: &[u8], min_year: i32) -> SinResult<(Vec<ObservationInput>, String)> {
    let mut wb: Xlsx<Cursor<&[u8]>> =
        calamine::open_workbook_from_rs::<Xlsx<_>, _>(Cursor::new(bytes)).map_err(|e| {
            SinError::Parse {
                format: "wb_pink_sheet_xlsx".into(),
                message: e.to_string(),
            }
        })?;
    let range = wb
        .worksheet_range("Monthly Prices")
        .map_err(|e| SinError::Parse {
            format: "wb_pink_sheet_xlsx".into(),
            message: format!("sheet Monthly Prices tidak ditemukan: {e}"),
        })?;

    let mut header_row_idx: Option<usize> = None;
    let mut updated_note = String::new();
    let mut col_map: Vec<(usize, &'static CommoditySpec)> = Vec::new();

    for (r_idx, row) in range.rows().enumerate().take(12) {
        let first = row.first().map(cell_as_str).unwrap_or_default();
        if first.to_ascii_lowercase().starts_with("updated on") {
            updated_note = first;
        }
        let mut matched_here = Vec::new();
        for (c_idx, cell) in row.iter().enumerate() {
            let txt = cell_as_str(cell).to_ascii_lowercase();
            if txt.is_empty() {
                continue;
            }
            for spec in COMMODITY_SPECS {
                let exact_match = if spec.header_prefix == "urea" || spec.header_prefix == "gold" || spec.header_prefix == "palm oil" || spec.header_prefix == "aluminum" || spec.header_prefix == "nickel" {
                    txt == spec.header_prefix
                } else {
                    txt.starts_with(spec.header_prefix)
                };
                if exact_match && !matched_here.iter().any(|(_, s): &(usize, &CommoditySpec)| s.indicator_id == spec.indicator_id) {
                    matched_here.push((c_idx, spec));
                }
            }
        }
        if matched_here.len() >= 5 {
            header_row_idx = Some(r_idx);
            col_map = matched_here;
            break;
        }
    }

    let Some(h_idx) = header_row_idx else {
        return Err(SinError::Parse {
            format: "wb_pink_sheet_xlsx".into(),
            message: "baris header komoditas World Bank Pink Sheet tidak ditemukan".into(),
        });
    };

    let mut deduped: BTreeMap<(String, String), ObservationInput> = BTreeMap::new();
    for row in range.rows().skip(h_idx + 1) {
        let Some(period_cell) = row.first() else {
            continue;
        };
        let Some((year, iso_month)) = parse_pink_sheet_month(&cell_as_str(period_cell)) else {
            continue;
        };
        if year < min_year {
            continue;
        }
        for &(c_idx, spec) in &col_map {
            let Some(val) = row.get(c_idx).and_then(cell_as_f64) else {
                continue;
            };
            let obs = ObservationInput {
                indicator_id: spec.indicator_id.to_string(),
                indicator_name: spec.indicator_name.to_string(),
                ref_area_code: "0000".to_string(),
                ref_area_tier: GovernanceTier::Nasional,
                time_period: iso_month.clone(),
                obs_value: Some((val * 100.0).round() / 100.0),
                obs_value_text: None,
                unit: spec.unit.to_string(),
                obs_status: Some("final".to_string()),
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: json!({
                    "commodity": spec.header_prefix,
                    "frequency": "monthly",
                    "source_channel": "worldbank_pink_sheet_live",
                }),
                attributes: json!({
                    "verification": "data-publik",
                    "sumber_resmi": "World Bank Commodity Markets (The Pink Sheet)",
                    "local_relevance": spec.local_relevance,
                    "pink_sheet_updated": updated_note,
                }),
            };
            deduped.insert((obs.indicator_id.clone(), obs.time_period.clone()), obs);
        }
    }

    Ok((deduped.into_values().collect(), updated_note))
}

/// Live auto-sync for World Bank Commodity Markets Pink Sheet (CPO, Aluminum, Brent, Rubber, Rice, Urea, Coal, Nickel, Gold).
pub async fn sync_commodities_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    from_year: i32,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let client = build_external_client("SIN-ExternalCommoditySync/1.0", 35)?;
    let eff_from = from_year.clamp(1990, 2030);

    // Dynamically discover latest Pink Sheet XLSX URL from World Bank page, falling back to verified 2026 URL
    let xlsx_url = match client.get(WB_COMMODITY_PAGE_URL).send().await {
        Ok(r) if r.status().is_success() => r
            .text()
            .await
            .ok()
            .and_then(|html| discover_pink_sheet_url(&html))
            .unwrap_or_else(|| WB_PINK_SHEET_FALLBACK_URL.to_string()),
        _ => WB_PINK_SHEET_FALLBACK_URL.to_string(),
    };

    let resp = client
        .get(&xlsx_url)
        .send()
        .await
        .map_err(|e| SinError::Http(format!("gagal mengunduh World Bank Pink Sheet: {e}")))?;
    if !resp.status().is_success() {
        return Err(SinError::Http(format!(
            "World Bank Pink Sheet mengembalikan HTTP {}",
            resp.status()
        )));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| SinError::Http(format!("gagal membaca body Pink Sheet XLSX: {e}")))?;
    let sha256 = sha256_hex_digest(&bytes);
    let byte_size = bytes.len() as i64;

    let (observations, updated_note) = parse_pink_sheet_xlsx(&bytes, eff_from)?;
    if observations.is_empty() {
        return Err(SinError::Parse {
            format: "wb_pink_sheet_xlsx".into(),
            message: "0 observasi komoditas berhasil diparsing".into(),
        });
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "wb_pink_sheet_commodities_completeness".into(),
        passed: observations.len() >= 100,
        rows_checked: observations.len() as i64,
        rows_failed: 0,
        detail: json!({
            "xlsx_url": xlsx_url,
            "updated_note": updated_note,
            "from_year": eff_from,
            "commodities_targeted": COMMODITY_SPECS.len(),
        }),
    }];

    let spec = ExternalPersistSpec {
        activity_id: COMMODITY_ACTIVITY_ID,
        activity_name: "Sinkronisasi Otomatis Harga Komoditas Global (World Bank Pink Sheet)",
        arc_schedule: "Bulanan (setiap Rabu ke-1 pukul 10:30 WIB setelah rilis awal bulan World Bank)",
        actor: ActorRecord {
            entity_id: "int-worldbank".into(),
            display_name: "World Bank Open Data & Commodity Markets".into(),
            tier: "nasional".into(),
            role: "sumber_referensi_internasional".into(),
        },
        tier: GovernanceTier::Nasional,
        source_format: SourceFormat::Excel,
        source_uri: &xlsx_url,
        sha256: &sha256,
        byte_size,
        ingestor_name: "external_wb_pink_sheet_sync",
        artifact_metadata: json!({
            "updated_note": updated_note,
            "from_year": eff_from,
            "commodities": COMMODITY_SPECS.iter().map(|s| s.indicator_id).collect::<Vec<_>>(),
        }),
        watermark_key: "external:commodities:wb_pink_sheet",
        watermark_family: "wb_pink_sheet",
        watermark_name: "World Bank Pink Sheet — CPO, Aluminium, Brent, Karet, Beras, Urea, Batu Bara, Nikel, Emas",
        check_method: "xlsx_sha256_monthly",
        lifecycle_class: "live_periodic",
        max_stale_days: 40,
        next_action: "sin sync commodities",
    };

    persist_external_observations(store, repo_root, &spec, observations, checks, dry_run).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pink_sheet_month_and_discovers_url_cleanly() {
        assert_eq!(parse_pink_sheet_month("2026M11"), Some((2026, "2026-11".into())));
        assert_eq!(parse_pink_sheet_month("1960M01"), Some((1960, "1960-01".into())));
        assert_eq!(parse_pink_sheet_month("2026M13"), None);
        assert_eq!(parse_pink_sheet_month("Total"), None);

        let html = r#"<a href="https://thedocs.worldbank.org/en/doc/abc123-0050012026/related/CMO-Historical-Data-Monthly.xlsx">Monthly</a>"#;
        assert_eq!(
            discover_pink_sheet_url(html).as_deref(),
            Some("https://thedocs.worldbank.org/en/doc/abc123-0050012026/related/CMO-Historical-Data-Monthly.xlsx")
        );
    }
}
