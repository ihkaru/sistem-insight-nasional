use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;
use std::path::Path;
use std::time::Duration;

use calamine::{Data, Reader, Xlsx};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;

use crate::error::{SinError, SinResult};
use crate::external_sync::{ExternalPersistSpec, persist_external_observations};
use crate::ingest::IngestReport;
use crate::models::{
    ActorRecord, GovernanceTier, ObservationInput, SourceFormat, SourceWatermarkInput,
    ValidationCheckInput,
};
use crate::store::CentralStore;

pub const DTSEN_ACTIVITY_ID: &str = "act-external-dtsen-pemberdayaan-live";
pub const DTSEN_BASE_URL: &str = "https://dashboard-dtsen.pemberdayaan.go.id";
pub const DTSEN_WATERMARK_KEY: &str = "external:dtsen:pemberdayaan";

pub fn kalbar_bps_to_name(bps_4: &str) -> &'static str {
    match bps_4.trim() {
        "6101" => "Kab. Sambas",
        "6102" => "Kab. Bengkayang",
        "6103" => "Kab. Landak",
        "6104" => "Kab. Mempawah",
        "6105" => "Kab. Sanggau",
        "6106" => "Kab. Ketapang",
        "6107" => "Kab. Sintang",
        "6108" => "Kab. Kapuas Hulu",
        "6109" => "Kab. Sekadau",
        "6110" => "Kab. Melawi",
        "6111" => "Kab. Kayong Utara",
        "6112" => "Kab. Kubu Raya",
        "6171" => "Kota Pontianak",
        "6172" => "Kota Singkawang",
        _ => "Kab/Kota Kalbar",
    }
}

/// Official Kemendagri -> BPS 4-digit mapping for all 14 Kabupaten/Kota in Provinsi Kalimantan Barat (61).
pub fn kalbar_kemendagri_to_bps(kemendagri_4: &str) -> Option<&'static str> {
    match kemendagri_4.trim() {
        "6101" => Some("6101"), // Kab. Sambas
        "6102" => Some("6104"), // Kab. Mempawah
        "6103" => Some("6105"), // Kab. Sanggau
        "6104" => Some("6106"), // Kab. Ketapang
        "6105" => Some("6107"), // Kab. Sintang
        "6106" => Some("6108"), // Kab. Kapuas Hulu
        "6107" => Some("6102"), // Kab. Bengkayang
        "6108" => Some("6103"), // Kab. Landak
        "6109" => Some("6109"), // Kab. Sekadau
        "6110" => Some("6110"), // Kab. Melawi
        "6111" => Some("6111"), // Kab. Kayong Utara
        "6112" => Some("6112"), // Kab. Kubu Raya
        "6171" => Some("6171"), // Kota Pontianak
        "6172" => Some("6172"), // Kota Singkawang
        _ => None,
    }
}

/// Official Kemendagri -> BPS 7-digit mapping for all 9 Kecamatan in Kabupaten Mempawah (61.02 / 6104).
pub fn mempawah_kec_kemendagri_to_bps(kemendagri_6: &str) -> Option<&'static str> {
    match kemendagri_6.trim() {
        "610201" => Some("6104100"), // Mempawah Hilir
        "610206" => Some("6104120"), // Toho
        "610207" => Some("6104090"), // Sungai Pinyuh
        "610208" => Some("6104080"), // Jongkat
        "610212" => Some("6104110"), // Sungai Kunyit
        "610215" => Some("6104081"), // Segedong
        "610216" => Some("6104091"), // Anjongan
        "610217" => Some("6104121"), // Sadaniang
        "610218" => Some("6104101"), // Mempawah Timur
        _ => None,
    }
}

pub fn mempawah_kec_name_to_bps(name: &str) -> Option<&'static str> {
    match normalize_place_token(name).as_str() {
        "MEMPAWAHHILIR" => Some("6104100"),
        "TOHO" => Some("6104120"),
        "SUNGAIPINYUH" => Some("6104090"),
        "JONGKAT" | "SIANTAN" => Some("6104080"),
        "SUNGAIKUNYIT" => Some("6104110"),
        "SEGEDONG" => Some("6104081"),
        "ANJONGAN" | "ANJUNGAN" => Some("6104091"),
        "SADANIANG" => Some("6104121"),
        "MEMPAWAHTIMUR" => Some("6104101"),
        _ => None,
    }
}

/// Parse DTSEN `versi_data` token (e.g. `"5-1794222635"`) into `(version_label, updated_at_rfc3339, iso_month_period)`.
pub fn parse_dtsen_versi_data(raw: &str) -> (String, Option<String>, String) {
    let trimmed = raw.trim();
    let mut parts = trimmed.splitn(2, '-');
    let ver = parts.next().unwrap_or("5").trim().to_string();
    if let Some(ts_str) = parts.next() {
        if let Ok(ts) = ts_str.trim().parse::<i64>() {
            if let Some(dt) = DateTime::<Utc>::from_timestamp(ts, 0) {
                let rfc = dt.to_rfc3339();
                let ym = dt.format("%Y-%m").to_string();
                return (ver, Some(rfc), ym);
            }
        }
    }
    let fallback_ym = Utc::now().format("%Y-%m").to_string();
    (ver, None, fallback_ym)
}

fn normalize_place_token(raw: &str) -> String {
    let upper = raw.to_ascii_uppercase();
    let cleaned = upper
        .replace("KELURAHAN ", "")
        .replace("KEL. ", "")
        .replace("KEL ", "")
        .replace("DESA ", "")
        .replace("KECAMATAN ", "")
        .replace("KEC. ", "")
        .replace("KEC ", "");
    let token: String = cleaned
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if let Some(rest) = token.strip_prefix("SEI") {
        format!("SUNGAI{rest}")
    } else {
        token
    }
}

fn build_dtsen_client() -> SinResult<reqwest::Client> {
    // Apache + Phusion Passenger on dashboard-dtsen.pemberdayaan.go.id resets / returns 404 after ~4-5
    // reused keep-alive requests on the same TCP connection. Disabling idle pooling + forcing HTTP/1.1
    // with `Connection: close` guarantees 100% deterministic HTTP 200 across all filter & benchmark calls.
    reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; SIN-DtsenSync/1.0; +https://sin.dvlpid.my.id)")
        .http1_only()
        .pool_max_idle_per_host(0)
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| SinError::Http(format!("gagal inisialisasi HTTP client DTSEN: {e}")))
}

async fn fetch_dtsen_json(client: &reqwest::Client, url: &str) -> SinResult<(Value, Vec<u8>)> {
    let mut last_err = String::new();
    for attempt in 0..3u32 {
        if attempt > 0 {
            tokio::time::sleep(Duration::from_millis(400 * u64::from(attempt))).await;
        }
        match client
            .get(url)
            .header("Referer", format!("{DTSEN_BASE_URL}/"))
            .header("Accept", "application/json, */*")
            .header("Connection", "close")
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                    Ok(val) => return Ok((val, bytes.to_vec())),
                    Err(e) => last_err = format!("JSON parse gagal ({url}): {e}"),
                },
                Err(e) => last_err = format!("gagal baca body ({url}): {e}"),
            },
            Ok(resp) => {
                last_err = format!("HTTP {} untuk {url}", resp.status());
            }
            Err(e) => {
                last_err = format!("HTTP error ({url}): {e}");
            }
        }
    }
    Err(SinError::Http(last_err))
}

#[derive(Debug, Clone, Copy)]
struct DtsenXlsxColSpec {
    col_idx: usize,
    indicator_id: &'static str,
    indicator_name: &'static str,
    unit: &'static str,
    pillar: &'static str,
    additive: bool,
}

const DTSEN_XLSX_COLS: &[DtsenXlsxColSpec] = &[
    DtsenXlsxColSpec { col_idx: 4, indicator_id: "dtsen.desil1.keluarga", indicator_name: "Jumlah Keluarga Desil 1 (DTSEN)", unit: "keluarga", pillar: "demografi", additive: true },
    DtsenXlsxColSpec { col_idx: 5, indicator_id: "dtsen.desil1.penduduk", indicator_name: "Jumlah Penduduk Desil 1 (DTSEN)", unit: "orang", pillar: "demografi", additive: true },
    DtsenXlsxColSpec { col_idx: 6, indicator_id: "dtsen.desil1.disabilitas", indicator_name: "Jumlah Penduduk Disabilitas Desil 1 (DTSEN)", unit: "orang", pillar: "demografi", additive: true },
    DtsenXlsxColSpec { col_idx: 7, indicator_id: "dtsen.desil1.lansia", indicator_name: "Jumlah Penduduk Lansia Desil 1 (DTSEN)", unit: "orang", pillar: "demografi", additive: true },
    DtsenXlsxColSpec { col_idx: 8, indicator_id: "dtsen.desil1.belum_bantuan_pendidikan", indicator_name: "Siswa Desil 1 Belum Menerima Bantuan Pendidikan Dasar (DTSEN)", unit: "siswa", pillar: "beban_pengeluaran", additive: true },
    DtsenXlsxColSpec { col_idx: 9, indicator_id: "dtsen.desil1.belum_bantuan_kesehatan", indicator_name: "Individu Desil 1 Belum Menerima Bantuan Kesehatan Dasar (DTSEN)", unit: "orang", pillar: "beban_pengeluaran", additive: true },
    DtsenXlsxColSpec { col_idx: 10, indicator_id: "dtsen.desil1.belum_bansos_bersyarat", indicator_name: "Keluarga Desil 1 Memenuhi Syarat Belum Menerima Bansos Bersyarat (DTSEN)", unit: "keluarga", pillar: "beban_pengeluaran", additive: true },
    DtsenXlsxColSpec { col_idx: 11, indicator_id: "dtsen.desil1.belum_bantuan_pangan", indicator_name: "Keluarga Desil 1 Belum Menerima Bantuan Pangan (DTSEN)", unit: "keluarga", pillar: "beban_pengeluaran", additive: true },
    DtsenXlsxColSpec { col_idx: 12, indicator_id: "dtsen.desil1.rumah_kurang_layak", indicator_name: "Keluarga Desil 1 dengan Rumah Kurang Layak Huni (DTSEN)", unit: "keluarga", pillar: "beban_pengeluaran", additive: true },
    DtsenXlsxColSpec { col_idx: 13, indicator_id: "dtsen.desil1.konvergensi_0_program", indicator_name: "Keluarga Desil 1 Belum Mendapatkan Program Bantuan (DTSEN)", unit: "keluarga", pillar: "beban_pengeluaran", additive: true },
    DtsenXlsxColSpec { col_idx: 14, indicator_id: "dtsen.desil1.konvergensi_1_program", indicator_name: "Keluarga Desil 1 Mendapatkan 1 Program Bantuan (DTSEN)", unit: "keluarga", pillar: "beban_pengeluaran", additive: true },
    DtsenXlsxColSpec { col_idx: 15, indicator_id: "dtsen.desil1.konvergensi_2_program", indicator_name: "Keluarga Desil 1 Mendapatkan 2 Program Bantuan (DTSEN)", unit: "keluarga", pillar: "beban_pengeluaran", additive: true },
    DtsenXlsxColSpec { col_idx: 16, indicator_id: "dtsen.desil1.konvergensi_3_program", indicator_name: "Keluarga Desil 1 Mendapatkan 3 Program Bantuan (DTSEN)", unit: "keluarga", pillar: "beban_pengeluaran", additive: true },
    DtsenXlsxColSpec { col_idx: 17, indicator_id: "dtsen.desil1.usia_produktif_tidak_bekerja", indicator_name: "Usia Produktif Desil 1 Tidak Bekerja/Sekolah (DTSEN)", unit: "orang", pillar: "pendapatan", additive: true },
    DtsenXlsxColSpec { col_idx: 18, indicator_id: "dtsen.desil1.memiliki_usaha", indicator_name: "Keluarga Desil 1 Memiliki Usaha (DTSEN)", unit: "keluarga", pillar: "pendapatan", additive: true },
    DtsenXlsxColSpec { col_idx: 19, indicator_id: "dtsen.desil1.tidak_memiliki_ternak", indicator_name: "Keluarga Desil 1 Tidak Memiliki Ternak (DTSEN)", unit: "keluarga", pillar: "pendapatan", additive: true },
    DtsenXlsxColSpec { col_idx: 20, indicator_id: "dtsen.desil1.kerja_pertanian", indicator_name: "Individu Desil 1 Bekerja di Sektor Pertanian (DTSEN)", unit: "orang", pillar: "pendapatan", additive: true },
    DtsenXlsxColSpec { col_idx: 21, indicator_id: "dtsen.desil1.kerja_perikanan", indicator_name: "Individu Desil 1 Bekerja di Sektor Perikanan (DTSEN)", unit: "orang", pillar: "pendapatan", additive: true },
    DtsenXlsxColSpec { col_idx: 22, indicator_id: "dtsen.desil1.prioritas_wilayah", indicator_name: "Tingkat Prioritas Wilayah Kantong Kemiskinan Desa (DTSEN)", unit: "peringkat_prioritas", pillar: "kantong_kemiskinan", additive: false },
    DtsenXlsxColSpec { col_idx: 23, indicator_id: "dtsen.desil1.penduduk_desa", indicator_name: "Individu Desil 1 di Wilayah Desa (DTSEN)", unit: "orang", pillar: "kantong_kemiskinan", additive: true },
    DtsenXlsxColSpec { col_idx: 24, indicator_id: "dtsen.desil1.penduduk_kelurahan", indicator_name: "Individu Desil 1 di Wilayah Kelurahan (DTSEN)", unit: "orang", pillar: "kantong_kemiskinan", additive: true },
];

const DTSEN_FILTER_FLAGS: &[(&str, &str)] = &[
    ("air_minum", "Tanpa Air Minum Layak"),
    ("konvergensi", "Belum Menerima Konvergensi Penuh"),
    ("septic", "Tanpa Tangki Septik Layak"),
    ("bab", "Tanpa Fasilitas BAB Layak"),
    ("anak_tidak_sekolah", "Ada Anak Tidak Sekolah"),
    ("penerangan", "Penerangan Bukan Listrik"),
    ("disabilitas", "Keluarga dengan Disabilitas"),
    ("kerja_pertanian", "Bekerja di Sektor Pertanian"),
    ("kerja_jasa", "Bekerja di Sektor Jasa"),
    ("usaha", "Memiliki Usaha Mikro/Keluarga"),
    ("kerja_perikanan", "Bekerja di Sektor Perikanan"),
];

fn cell_str(cell: &Data) -> String {
    match cell {
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => f.to_string(),
        Data::Int(i) => i.to_string(),
        _ => String::new(),
    }
}

fn cell_f64(cell: &Data) -> Option<f64> {
    match cell {
        Data::Float(f) if f.is_finite() => Some(*f),
        Data::Int(i) => Some(*i as f64),
        Data::String(s) => s.trim().parse::<f64>().ok().filter(|v| v.is_finite()),
        _ => None,
    }
}

fn parse_priority_rank(raw: &str) -> Option<(f64, String)> {
    let trimmed = raw.trim();
    for ch in trimmed.chars() {
        if ('1'..='4').contains(&ch) {
            let n = (ch as u8 - b'0') as f64;
            return Some((n, format!("Prioritas {}", n as u8)));
        }
    }
    None
}

async fn load_mempawah_village_lookup(
    store: Option<&CentralStore>,
    repo_root: &Path,
) -> HashMap<(String, String), String> {
    let mut map: HashMap<(String, String), String> = HashMap::new();
    if let Some(st) = store {
        if let Ok(rows) = sqlx::query(
            "SELECT d.bps_code, k.name AS kec, d.name AS desa
             FROM geo_units d
             JOIN geo_units k ON d.parent_geo_id = k.geo_id
             WHERE d.tier = 'desa'",
        )
        .fetch_all(st.pool())
        .await
        {
            for r in rows {
                if let (Ok(code), Ok(kec), Ok(desa)) = (
                    r.try_get::<String, _>("bps_code"),
                    r.try_get::<String, _>("kec"),
                    r.try_get::<String, _>("desa"),
                ) {
                    let nk = normalize_place_token(&kec);
                    let nd = normalize_place_token(&desa);
                    map.insert((nk.clone(), nd.clone()), code.clone());
                    if nk == "JONGKAT" {
                        map.insert(("SIANTAN".into(), nd.clone()), code.clone());
                    } else if nk == "SIANTAN" {
                        map.insert(("JONGKAT".into(), nd), code);
                    }
                }
            }
        }
    }

    // Merge official 67-village Kemendagri <-> BPS crosswalk from repo JSON (works offline & enriches Kemendagri names)
    let xwalk_path = repo_root
        .join("docs/references/04-desa-kelurahan/61.02-mempawah/master-kode-wilayah-10digit.json");
    if let Ok(raw) = std::fs::read_to_string(xwalk_path) {
        if let Ok(doc) = serde_json::from_str::<Value>(&raw) {
            if let Some(rows) = doc.get("crosswalk_67_villages").and_then(Value::as_array) {
                for item in rows {
                    let code = item
                        .get("bps_code")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim();
                    if code.len() != 10 {
                        continue;
                    }
                    for (kec_key, desa_key) in [
                        ("kemendagri_kec", "kemendagri_desa"),
                        ("bps_kec", "bps_desa"),
                    ] {
                        let kec_raw = item.get(kec_key).and_then(Value::as_str).unwrap_or("").trim();
                        let desa_raw = item.get(desa_key).and_then(Value::as_str).unwrap_or("").trim();
                        let nk = normalize_place_token(kec_raw);
                        let nd = normalize_place_token(desa_raw);
                        if !nk.is_empty() && !nd.is_empty() {
                            map.entry((nk.clone(), nd.clone())).or_insert_with(|| code.to_string());
                            if nk == "SIANTAN" {
                                map.entry(("JONGKAT".into(), nd)).or_insert_with(|| code.to_string());
                            } else if nk == "JONGKAT" {
                                map.entry(("SIANTAN".into(), nd)).or_insert_with(|| code.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

/// Pure in-memory parser for `data_desil1_kab_mempawah.xlsx` (67 villages -> 21 indicators + exact kecamatan & kab rollups).
pub fn parse_dtsen_mempawah_xlsx(
    bytes: &[u8],
    village_lookup: &HashMap<(String, String), String>,
    time_period: &str,
    versi_data: &str,
    updated_at: Option<&str>,
) -> SinResult<(Vec<ObservationInput>, usize, usize)> {
    let mut wb: Xlsx<Cursor<&[u8]>> =
        calamine::open_workbook_from_rs::<Xlsx<_>, _>(Cursor::new(bytes)).map_err(|e| {
            SinError::Parse {
                format: "dtsen_xlsx".into(),
                message: e.to_string(),
            }
        })?;
    let range = wb
        .worksheet_range("Data Desil 1")
        .or_else(|_| {
            let names = wb.sheet_names();
            let first = names.first().cloned().unwrap_or_default();
            wb.worksheet_range(&first)
        })
        .map_err(|e| SinError::Parse {
            format: "dtsen_xlsx".into(),
            message: format!("sheet Data Desil 1 tidak ditemukan: {e}"),
        })?;

    let mut obs: Vec<ObservationInput> = Vec::new();
    let mut kec_sums: BTreeMap<(String, String, &'static str), f64> = BTreeMap::new();
    let mut kab_sums: BTreeMap<&'static str, f64> = BTreeMap::new();
    let mut villages_matched = 0usize;
    let mut villages_unmatched = 0usize;

    for row in range.rows().skip(2) {
        if row.len() < 25 {
            continue;
        }
        let kec_name = cell_str(&row[2]);
        let desa_name = cell_str(&row[3]);
        if kec_name.is_empty() || desa_name.is_empty() {
            continue;
        }
        let nk = normalize_place_token(&kec_name);
        let nd = normalize_place_token(&desa_name);
        let Some(desa_bps_code) = village_lookup.get(&(nk, nd)).cloned() else {
            villages_unmatched += 1;
            continue;
        };
        let Some(kec_bps_code) = mempawah_kec_name_to_bps(&kec_name) else {
            villages_unmatched += 1;
            continue;
        };
        villages_matched += 1;

        for spec in DTSEN_XLSX_COLS {
            let (val_opt, text_opt) = if spec.indicator_id == "dtsen.desil1.prioritas_wilayah" {
                match parse_priority_rank(&cell_str(&row[spec.col_idx])) {
                    Some((rank, lbl)) => (Some(rank), Some(lbl)),
                    None => (None, None),
                }
            } else {
                (cell_f64(&row[spec.col_idx]), None)
            };
            let Some(v) = val_opt else {
                continue;
            };
            if spec.additive {
                *kec_sums
                    .entry((kec_bps_code.to_string(), kec_name.clone(), spec.indicator_id))
                    .or_insert(0.0) += v;
                *kab_sums.entry(spec.indicator_id).or_insert(0.0) += v;
            }
            obs.push(ObservationInput {
                indicator_id: spec.indicator_id.to_string(),
                indicator_name: spec.indicator_name.to_string(),
                ref_area_code: desa_bps_code.clone(),
                ref_area_tier: GovernanceTier::Desa,
                time_period: time_period.to_string(),
                obs_value: Some(v),
                obs_value_text: text_opt,
                unit: spec.unit.to_string(),
                obs_status: Some("final".to_string()),
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: json!({
                    "dtsen_pillar": spec.pillar,
                    "desil": "1",
                    "kecamatan": kec_name,
                    "desa": desa_name,
                    "source_channel": "dtsen_pemberdayaan_xlsx_live",
                }),
                attributes: json!({
                    "verification": "data-publik",
                    "sumber_resmi": "Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1 (Agregat Desa)",
                    "dtsen_versi_data": versi_data,
                    "dtsen_updated_at": updated_at,
                }),
            });
        }
    }

    // Emit exact mathematically rolled-up Kecamatan (9) and Kabupaten Mempawah (6104) observations
    let spec_by_id: HashMap<&'static str, &DtsenXlsxColSpec> =
        DTSEN_XLSX_COLS.iter().map(|s| (s.indicator_id, s)).collect();
    for ((kec_code, kec_name, ind_id), total) in kec_sums {
        let spec = spec_by_id[ind_id];
        obs.push(ObservationInput {
            indicator_id: spec.indicator_id.to_string(),
            indicator_name: spec.indicator_name.to_string(),
            ref_area_code: kec_code,
            ref_area_tier: GovernanceTier::Kecamatan,
            time_period: time_period.to_string(),
            obs_value: Some(total),
            obs_value_text: None,
            unit: spec.unit.to_string(),
            obs_status: Some("final".to_string()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "dtsen_pillar": spec.pillar,
                "desil": "1",
                "kecamatan": kec_name,
                "source_channel": "dtsen_pemberdayaan_xlsx_rollup",
            }),
            attributes: json!({
                "verification": "data-publik",
                "sumber_resmi": "Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1 (Agregat Kecamatan)",
                "dtsen_versi_data": versi_data,
                "dtsen_updated_at": updated_at,
            }),
        });
    }
    for (ind_id, total) in kab_sums {
        let spec = spec_by_id[ind_id];
        obs.push(ObservationInput {
            indicator_id: spec.indicator_id.to_string(),
            indicator_name: spec.indicator_name.to_string(),
            ref_area_code: "6104".to_string(),
            ref_area_tier: GovernanceTier::Kabkot,
            time_period: time_period.to_string(),
            obs_value: Some(total),
            obs_value_text: None,
            unit: spec.unit.to_string(),
            obs_status: Some("final".to_string()),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "dtsen_pillar": spec.pillar,
                "desil": "1",
                "source_channel": "dtsen_pemberdayaan_live",
            }),
            attributes: json!({
                "verification": "data-publik",
                "sumber_resmi": "Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1 (Agregat Kabupaten)",
                "dtsen_versi_data": versi_data,
                "dtsen_updated_at": updated_at,
            }),
        });
    }

    Ok((obs, villages_matched, villages_unmatched))
}

fn push_desil1_summary_obs(
    out: &mut BTreeMap<(String, String, String, String), ObservationInput>,
    area_code: &str,
    tier: GovernanceTier,
    time_period: &str,
    versi_data: &str,
    updated_at: Option<&str>,
    ind_id: &str,
    ind_name: &str,
    unit: &str,
    pillar: &str,
    value: f64,
    extra_dim_key: &str,
) {
    let key = (
        ind_id.to_string(),
        area_code.to_string(),
        time_period.to_string(),
        extra_dim_key.to_string(),
    );
    out.entry(key).or_insert_with(|| ObservationInput {
        indicator_id: ind_id.to_string(),
        indicator_name: ind_name.to_string(),
        ref_area_code: area_code.to_string(),
        ref_area_tier: tier,
        time_period: time_period.to_string(),
        obs_value: Some(value),
        obs_value_text: None,
        unit: unit.to_string(),
        obs_status: Some("final".to_string()),
        rse_pct: None,
        ci_lower: None,
        ci_upper: None,
        sample_n: None,
        reliability_grade: None,
        dimensions: json!({
            "dtsen_pillar": pillar,
            "desil": "1",
            "source_channel": "dtsen_pemberdayaan_live",
        }),
        attributes: json!({
            "verification": "data-publik",
            "sumber_resmi": "Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1",
            "dtsen_versi_data": versi_data,
            "dtsen_updated_at": updated_at,
        }),
    });
}

/// Live auto-sync for Kemenko Pemberdayaan Masyarakat DTSEN Desil 1 Public Aggregate Dashboard:
/// 1. Checks lightweight `/api/download_count` for `versi_data` (e.g. `5-1794222635`).
///    Skips download automatically when `versi_data` is unchanged (unless `force=true`).
/// 2. Downloads official 67-desa Mempawah XLSX (`/api/download_data?kode_prov=61&kode_kab=6102`) ->
///    21 indicators across 67 Desa/Kel + 9 Kecamatan + Kab. Mempawah (`6104`).
/// 3. Queries all 11 vulnerability filter dimensions (`/api/desil1?kode_prov=61&kode_kab=6102&{flag}=1`)
///    for Kab. Mempawah + 9 Kecamatan.
/// 4. Queries Nasional (`0000`), Prov. Kalbar (`6100`), and 14 Kab/Kota Kalbar benchmarks.
pub async fn sync_dtsen_live(
    store: Option<&CentralStore>,
    repo_root: &Path,
    force: bool,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let client = build_dtsen_client()?;

    // 1. Lightweight version & cutoff sensor
    let count_url = format!("{DTSEN_BASE_URL}/api/download_count?kode_prov=61&kode_kab=6102");
    let (count_json, _) = fetch_dtsen_json(&client, &count_url).await?;
    let versi_data = count_json
        .get("versi_data")
        .and_then(Value::as_str)
        .unwrap_or("5-unknown")
        .to_string();
    let total_baris_desa = count_json
        .get("total_baris")
        .and_then(Value::as_i64)
        .unwrap_or(67);
    let (dtsen_ver, updated_at, time_period) = parse_dtsen_versi_data(&versi_data);

    // Zero-waste incremental skip if upstream `versi_data` hasn't changed since last sync
    if !force && !dry_run {
        if let Some(st) = store {
            if let Ok(Some(prev)) = st.get_source_watermark(DTSEN_WATERMARK_KEY).await {
                if prev.upstream_etag.as_deref() == Some(versi_data.as_str()) && prev.records_count > 0 {
                    let _ = st
                        .upsert_source_watermark(&SourceWatermarkInput {
                            source_key: DTSEN_WATERMARK_KEY.into(),
                            source_family: "dtsen_pemberdayaan".into(),
                            source_name: format!("Dashboard DTSEN Desil 1 Versi {dtsen_ver} (67 Desa Mempawah + 14 Kab/Kota Kalbar + Nasional)"),
                            source_uri: count_url.clone(),
                            collector_entity_id: "nat-kemenko-pm".into(),
                            tier: GovernanceTier::Nasional,
                            check_method: "dtsen_versi_data_timestamp".into(),
                            upstream_last_modified: updated_at.clone(),
                            upstream_etag: Some(versi_data.clone()),
                            content_sha256: prev.content_sha256.clone(),
                            latest_data_period: Some(time_period.clone()),
                            records_count: prev.records_count,
                            check_status: "unchanged".into(),
                            changed: false,
                            ingested: false,
                            last_error: None,
                            metadata: json!({
                                "lifecycle_class": "live_periodic",
                                "max_stale_days": 35,
                                "dtsen_versi_data": versi_data,
                                "dtsen_updated_at": updated_at,
                                "skipped_unchanged": true,
                            }),
                        })
                        .await;
                    return Ok(IngestReport {
                        dry_run: false,
                        source_uri: count_url,
                        source_format: SourceFormat::ApiJson.as_str().to_string(),
                        sha256: prev.content_sha256.unwrap_or_default(),
                        byte_size: 0,
                        tier: GovernanceTier::Nasional.as_str().to_string(),
                        collector_entity_id: "nat-kemenko-pm".into(),
                        artifact_id: None,
                        run_id: None,
                        observations_parsed: 0,
                        observations_inserted: 0,
                        observations_revised: 0,
                        observations_unchanged: prev.records_count as usize,
                        observations_rejected: 0,
                        documents_stored: 0,
                        chunks_stored: 0,
                        validation_checks: vec![ValidationCheckInput {
                            gsbpm_phase: "4.1 Create Frame & Monitor Releases".into(),
                            epss_indicator_code: Some("20201".into()),
                            rule_name: "dtsen_versi_data_unchanged_skip".into(),
                            passed: true,
                            rows_checked: prev.records_count,
                            rows_failed: 0,
                            detail: json!({
                                "versi_data": versi_data,
                                "updated_at": updated_at,
                                "action": "skipped_identical_version",
                            }),
                        }],
                        sample_obs_ids: Vec::new(),
                        next_actions: vec!["Gunakan `--force` untuk menarik ulang versi DTSEN yang sama.".into()],
                    });
                }
            }
        }
    }

    let mut hasher = Sha256::new();
    let mut total_bytes = 0i64;
    let mut deduped: BTreeMap<(String, String, String, String), ObservationInput> = BTreeMap::new();

    // 2. Download 67-village Mempawah XLSX (all 21 columns + 9 kec + kab rollup)
    let xlsx_url = format!("{DTSEN_BASE_URL}/api/download_data?kode_prov=61&kode_kab=6102&v={versi_data}");
    let xlsx_resp = client
        .get(&xlsx_url)
        .header("Referer", format!("{DTSEN_BASE_URL}/"))
        .header("Connection", "close")
        .send()
        .await
        .map_err(|e| SinError::Http(format!("gagal mengunduh XLSX DTSEN Mempawah: {e}")))?;
    if !xlsx_resp.status().is_success() {
        return Err(SinError::Http(format!(
            "XLSX DTSEN Mempawah mengembalikan HTTP {}",
            xlsx_resp.status()
        )));
    }
    let xlsx_bytes = xlsx_resp
        .bytes()
        .await
        .map_err(|e| SinError::Http(format!("gagal membaca body XLSX DTSEN: {e}")))?;
    total_bytes += xlsx_bytes.len() as i64;
    hasher.update(&xlsx_bytes);

    let village_lookup = load_mempawah_village_lookup(store, repo_root).await;
    let (xlsx_obs, villages_matched, villages_unmatched) = parse_dtsen_mempawah_xlsx(
        &xlsx_bytes,
        &village_lookup,
        &time_period,
        &versi_data,
        updated_at.as_deref(),
    )?;
    for o in xlsx_obs {
        let key = (
            o.indicator_id.clone(),
            o.ref_area_code.clone(),
            o.time_period.clone(),
            String::new(),
        );
        deduped.insert(key, o);
    }

    // 3. Query all 11 vulnerability filter dimensions for Mempawah (6104) & 9 Kecamatan
    let mut filter_obs_count = 0usize;
    let mut filter_flags_succeeded = 0usize;
    for &(flag, flag_label) in DTSEN_FILTER_FLAGS {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let u = format!("{DTSEN_BASE_URL}/api/desil1?kode_prov=61&kode_kab=6102&{flag}=1");
        if let Ok((val, bytes)) = fetch_dtsen_json(&client, &u).await {
            filter_flags_succeeded += 1;
            total_bytes += bytes.len() as i64;
            hasher.update(&bytes);
            if let Some(nas) = val.get("nasional").and_then(Value::as_object) {
                for (field, ind_id, ind_name, unit) in [
                    ("total_keluarga", "dtsen.desil1.kerentanan_keluarga", "Keluarga Desil 1 Menurut Dimensi Kerentanan (DTSEN)", "keluarga"),
                    ("total_individu", "dtsen.desil1.kerentanan_penduduk", "Penduduk Desil 1 Menurut Dimensi Kerentanan (DTSEN)", "orang"),
                ] {
                    if let Some(n) = nas.get(field).and_then(Value::as_f64) {
                        let o = ObservationInput {
                            indicator_id: ind_id.into(),
                            indicator_name: ind_name.into(),
                            ref_area_code: "6104".into(),
                            ref_area_tier: GovernanceTier::Kabkot,
                            time_period: time_period.clone(),
                            obs_value: Some(n),
                            obs_value_text: None,
                            unit: unit.into(),
                            obs_status: Some("final".into()),
                            rse_pct: None,
                            ci_lower: None,
                            ci_upper: None,
                            sample_n: None,
                            reliability_grade: None,
                            dimensions: json!({
                                "dtsen_pillar": "kerentanan_filter",
                                "desil": "1",
                                "kerentanan": flag,
                                "kerentanan_label": flag_label,
                                "source_channel": "dtsen_pemberdayaan_filter_live",
                            }),
                            attributes: json!({
                                "verification": "data-publik",
                                "sumber_resmi": "Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1 (Filter Kerentanan)",
                                "dtsen_versi_data": versi_data,
                                "dtsen_updated_at": updated_at,
                            }),
                        };
                        deduped.insert((o.indicator_id.clone(), o.ref_area_code.clone(), o.time_period.clone(), flag.to_string()), o);
                        filter_obs_count += 1;
                    }
                }
            }
            // Per-kecamatan breakdown for each vulnerability dimension
            for (arr_key, val_key, ind_id, ind_name, unit) in [
                ("top_keluarga", "total_keluarga", "dtsen.desil1.kerentanan_keluarga", "Keluarga Desil 1 Menurut Dimensi Kerentanan (DTSEN)", "keluarga"),
                ("top_individu", "total_individu", "dtsen.desil1.kerentanan_penduduk", "Penduduk Desil 1 Menurut Dimensi Kerentanan (DTSEN)", "orang"),
            ] {
                if let Some(arr) = val.get(arr_key).and_then(Value::as_array) {
                    for item in arr {
                        let kw = item.get("kode_wilayah").and_then(Value::as_str).unwrap_or("");
                        let nw = item.get("nama_wilayah").and_then(Value::as_str).unwrap_or("");
                        let Some(bps_kec) = mempawah_kec_kemendagri_to_bps(kw) else {
                            continue;
                        };
                        let Some(n) = item.get(val_key).and_then(Value::as_f64) else {
                            continue;
                        };
                        let o = ObservationInput {
                            indicator_id: ind_id.into(),
                            indicator_name: ind_name.into(),
                            ref_area_code: bps_kec.into(),
                            ref_area_tier: GovernanceTier::Kecamatan,
                            time_period: time_period.clone(),
                            obs_value: Some(n),
                            obs_value_text: None,
                            unit: unit.into(),
                            obs_status: Some("final".into()),
                            rse_pct: None,
                            ci_lower: None,
                            ci_upper: None,
                            sample_n: None,
                            reliability_grade: None,
                            dimensions: json!({
                                "dtsen_pillar": "kerentanan_filter",
                                "desil": "1",
                                "kerentanan": flag,
                                "kerentanan_label": flag_label,
                                "kecamatan": nw,
                                "source_channel": "dtsen_pemberdayaan_filter_live",
                            }),
                            attributes: json!({
                                "verification": "data-publik",
                                "sumber_resmi": "Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1 (Filter Kerentanan Kecamatan)",
                                "dtsen_versi_data": versi_data,
                                "dtsen_updated_at": updated_at,
                            }),
                        };
                        deduped.insert((o.indicator_id.clone(), o.ref_area_code.clone(), o.time_period.clone(), flag.to_string()), o);
                        filter_obs_count += 1;
                    }
                }
            }
        }
    }

    // 4. Nasional (0000), Prov. Kalbar (6100), & 14 Kab/Kota Kalbar benchmarks
    let mut kalbar_kab_matched: std::collections::BTreeSet<&'static str> = std::collections::BTreeSet::new();
    for (url, scope_area, scope_tier, is_kalbar) in [
        (format!("{DTSEN_BASE_URL}/api/desil1"), "0000", GovernanceTier::Nasional, false),
        (format!("{DTSEN_BASE_URL}/api/desil1?kode_prov=61"), "6100", GovernanceTier::Provinsi, true),
    ] {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if let Ok((val, bytes)) = fetch_dtsen_json(&client, &url).await {
            total_bytes += bytes.len() as i64;
            hasher.update(&bytes);
            if let Some(nas) = val.get("nasional").and_then(Value::as_object) {
                for (field, ind_id, ind_name, unit) in [
                    ("total_keluarga", "dtsen.desil1.keluarga", "Jumlah Keluarga Desil 1 (DTSEN)", "keluarga"),
                    ("total_individu", "dtsen.desil1.penduduk", "Jumlah Penduduk Desil 1 (DTSEN)", "orang"),
                    ("total_lansia", "dtsen.desil1.lansia", "Jumlah Penduduk Lansia Desil 1 (DTSEN)", "orang"),
                    ("total_disabilitas", "dtsen.desil1.disabilitas", "Jumlah Penduduk Disabilitas Desil 1 (DTSEN)", "orang"),
                ] {
                    if let Some(n) = nas.get(field).and_then(Value::as_f64) {
                        push_desil1_summary_obs(&mut deduped, scope_area, scope_tier, &time_period, &versi_data, updated_at.as_deref(), ind_id, ind_name, unit, "demografi", n, "");
                    }
                }
            }
            if is_kalbar {
                for (arr_key, val_key, ind_id, ind_name, unit) in [
                    ("top_keluarga", "total_keluarga", "dtsen.desil1.keluarga", "Jumlah Keluarga Desil 1 (DTSEN)", "keluarga"),
                    ("top_individu", "total_individu", "dtsen.desil1.penduduk", "Jumlah Penduduk Desil 1 (DTSEN)", "orang"),
                    ("top_lansia", "total_lansia", "dtsen.desil1.lansia", "Jumlah Penduduk Lansia Desil 1 (DTSEN)", "orang"),
                    ("top_disabilitas", "total_disabilitas", "dtsen.desil1.disabilitas", "Jumlah Penduduk Disabilitas Desil 1 (DTSEN)", "orang"),
                ] {
                    if let Some(arr) = val.get(arr_key).and_then(Value::as_array) {
                        for item in arr {
                            let kw = item.get("kode_wilayah").and_then(Value::as_str).unwrap_or("");
                            let Some(bps_kab) = kalbar_kemendagri_to_bps(kw) else {
                                continue;
                            };
                            if let Some(n) = item.get(val_key).and_then(Value::as_f64) {
                                kalbar_kab_matched.insert(bps_kab);
                                push_desil1_summary_obs(&mut deduped, bps_kab, GovernanceTier::Kabkot, &time_period, &versi_data, updated_at.as_deref(), ind_id, ind_name, unit, "demografi", n, "");
                            }
                        }
                    }
                }
            }
        }
    }

    let observations: Vec<ObservationInput> = deduped.into_values().collect();
    if observations.is_empty() {
        return Err(SinError::Parse {
            format: "dtsen_sync".into(),
            message: "0 observasi DTSEN berhasil diparsing".into(),
        });
    }

    let sha256 = format!("{:x}", hasher.finalize());
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "dtsen_desil1_completeness_and_privacy".into(),
        passed: villages_matched >= 67
            && villages_unmatched == 0
            && filter_flags_succeeded == DTSEN_FILTER_FLAGS.len()
            && kalbar_kab_matched.len() >= 14,
        rows_checked: observations.len() as i64,
        rows_failed: villages_unmatched as i64,
        detail: json!({
            "versi_data": versi_data,
            "updated_at": updated_at,
            "time_period": time_period,
            "total_baris_desa_api": total_baris_desa,
            "villages_matched": villages_matched,
            "villages_unmatched": villages_unmatched,
            "filter_flags_succeeded": filter_flags_succeeded,
            "filter_obs_count": filter_obs_count,
            "kalbar_kab_matched": kalbar_kab_matched.len(),
            "privacy_guarantee": "agregat_publik_nol_bnba_nol_pii",
        }),
    }];

    let spec = ExternalPersistSpec {
        activity_id: DTSEN_ACTIVITY_ID,
        activity_name: "Sinkronisasi Otomatis Dashboard DTSEN Desil 1 (Kemenko Pemberdayaan Masyarakat)",
        arc_schedule: "Sensor harian 07:45 WIB via versi_data (tarik otomatis saat versi/timestamp berubah)",
        actor: ActorRecord {
            entity_id: "nat-kemenko-pm".into(),
            display_name: "Kementerian Koordinator Bidang Pemberdayaan Masyarakat (Dashboard DTSEN)".into(),
            tier: "nasional".into(),
            role: "koordinator_pemberdayaan_dtsen".into(),
        },
        tier: GovernanceTier::Nasional,
        source_format: SourceFormat::Excel,
        source_uri: &xlsx_url,
        sha256: &sha256,
        byte_size: total_bytes,
        ingestor_name: "external_dtsen_pemberdayaan_sync",
        artifact_metadata: json!({
            "versi_data": versi_data,
            "dtsen_version": dtsen_ver,
            "updated_at": updated_at,
            "villages_matched": villages_matched,
            "filter_flags": DTSEN_FILTER_FLAGS.len(),
        }),
        watermark_key: DTSEN_WATERMARK_KEY,
        watermark_family: "dtsen_pemberdayaan",
        watermark_name: "Dashboard DTSEN Desil 1 — 67 Desa/Kel Mempawah, 11 Kerentanan, & 14 Kab/Kota Kalbar",
        check_method: "dtsen_versi_data_timestamp",
        lifecycle_class: "live_periodic",
        max_stale_days: 45,
        next_action: "sin sync dtsen",
    };

    let report = persist_external_observations(store, repo_root, &spec, observations, checks, dry_run).await?;

    // Persist exact `upstream_etag = versi_data` so subsequent scheduled runs skip zero-waste when unchanged
    if !dry_run {
        if let Some(st) = store {
            let _ = st
                .upsert_source_watermark(&SourceWatermarkInput {
                    source_key: DTSEN_WATERMARK_KEY.into(),
                    source_family: "dtsen_pemberdayaan".into(),
                    source_name: format!("Dashboard DTSEN Desil 1 Versi {dtsen_ver} (67 Desa Mempawah + 14 Kab/Kota Kalbar + Nasional)"),
                    source_uri: xlsx_url,
                    collector_entity_id: "nat-kemenko-pm".into(),
                    tier: GovernanceTier::Nasional,
                    check_method: "dtsen_versi_data_timestamp".into(),
                    upstream_last_modified: updated_at.clone(),
                    upstream_etag: Some(versi_data.clone()),
                    content_sha256: Some(sha256),
                    latest_data_period: Some(time_period),
                    records_count: report.observations_parsed as i64,
                    check_status: if report.observations_inserted + report.observations_revised > 0 { "updated" } else { "unchanged" }.into(),
                    changed: report.observations_inserted + report.observations_revised > 0,
                    ingested: true,
                    last_error: None,
                    metadata: json!({
                        "lifecycle_class": "live_periodic",
                        "max_stale_days": 45,
                        "dtsen_versi_data": versi_data,
                        "dtsen_updated_at": updated_at,
                        "villages_matched": villages_matched,
                    }),
                })
                .await;
        }
    }

    Ok(report)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DtsenMetricHighlight {
    pub id: String,
    pub label: String,
    pub value: i64,
    pub unit: String,
    pub share_pct: Option<f64>,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DtsenKecamatanRow {
    pub bps_code: String,
    pub kecamatan: String,
    pub keluarga: i64,
    pub penduduk: i64,
    pub belum_program: i64,
    pub rtlh: i64,
    pub tanpa_air_minum: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DtsenConvergenceTier {
    pub id: String,
    pub label: String,
    pub keluarga: i64,
    pub share_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DtsenKalbarRankRow {
    pub rank: usize,
    pub bps_code: String,
    pub nama_kabkot: String,
    pub keluarga: i64,
    pub penduduk: i64,
    pub is_mempawah: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DtsenPriorityVillageRow {
    pub bps_code: String,
    pub kecamatan: String,
    pub desa: String,
    pub prioritas: String,
    pub keluarga: i64,
    pub penduduk: i64,
    pub belum_program: i64,
    pub rtlh: i64,
    #[serde(default)]
    pub belum_pangan: i64,
    #[serde(default)]
    pub belum_pkh: i64,
    #[serde(default)]
    pub usia_produktif_nganggur: i64,
    #[serde(default)]
    pub memiliki_usaha: i64,
    #[serde(default)]
    pub wilkerstat_kk: i64,
    #[serde(default)]
    pub sls_count: usize,
    #[serde(default)]
    pub desil1_rate_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DtsenMempawahLive {
    pub versi_data: String,
    pub updated_date: String,
    pub period: String,
    pub total_keluarga_mempawah: i64,
    pub total_penduduk_mempawah: i64,
    pub total_lansia_mempawah: i64,
    pub total_disabilitas_mempawah: i64,
    #[serde(default)]
    pub penduduk_desa: i64,
    #[serde(default)]
    pub penduduk_kelurahan: i64,
    pub total_keluarga_kalbar: Option<i64>,
    pub total_keluarga_nasional: Option<i64>,
    #[serde(default)]
    pub mempawah_kalbar_rank: Option<usize>,
    pub villages_covered: usize,
    #[serde(default)]
    pub convergence_ladder: Vec<DtsenConvergenceTier>,
    #[serde(default)]
    pub livelihood_highlights: Vec<DtsenMetricHighlight>,
    pub vulnerability_highlights: Vec<DtsenMetricHighlight>,
    #[serde(default)]
    pub kalbar_ranking: Vec<DtsenKalbarRankRow>,
    pub kecamatan_rows: Vec<DtsenKecamatanRow>,
    pub priority_villages: Vec<DtsenPriorityVillageRow>,
    #[serde(default)]
    pub all_villages: Vec<DtsenPriorityVillageRow>,
}

/// Live PostgreSQL query hydrating DTSEN Desil 1 panel on `/kesejahteraan` (`INV-PG-FIRST`, zero hardcoded numbers).
pub async fn query_dtsen_mempawah_live(store: &CentralStore) -> SinResult<Option<DtsenMempawahLive>> {
    let head = sqlx::query(
        "SELECT time_period,
                MAX(attributes->>'dtsen_versi_data') AS versi_data,
                MAX(attributes->>'dtsen_updated_at') AS updated_at,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.keluarga') AS kk_mpw,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.penduduk') AS pdd_mpw,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.lansia') AS lns_mpw,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.disabilitas') AS dis_mpw,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.penduduk_desa') AS pdd_desa,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.penduduk_kelurahan') AS pdd_kel,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.konvergensi_0_program') AS konv_0,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.konvergensi_1_program') AS konv_1,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.konvergensi_2_program') AS konv_2,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6104' AND indicator_id = 'dtsen.desil1.konvergensi_3_program') AS konv_3,
                MAX(obs_value) FILTER (WHERE ref_area_code = '6100' AND indicator_id = 'dtsen.desil1.keluarga') AS kk_kalbar,
                MAX(obs_value) FILTER (WHERE ref_area_code = '0000' AND indicator_id = 'dtsen.desil1.keluarga') AS kk_nas,
                COUNT(DISTINCT ref_area_code) FILTER (WHERE ref_area_tier = 'desa' AND indicator_id = 'dtsen.desil1.keluarga') AS desa_cnt
         FROM observations
         WHERE is_current = TRUE
           AND indicator_id LIKE 'dtsen.desil1.%'
         GROUP BY time_period
         ORDER BY time_period DESC
         LIMIT 1",
    )
    .fetch_optional(store.pool())
    .await?;

    let Some(h) = head else {
        return Ok(None);
    };
    let kk_mpw: f64 = h.try_get::<Option<f64>, _>("kk_mpw")?.unwrap_or(0.0);
    if kk_mpw <= 0.0 {
        return Ok(None);
    }
    let period: String = h.try_get("time_period")?;
    let versi_data: String = h.try_get::<Option<String>, _>("versi_data")?.unwrap_or_else(|| "5".into());
    let updated_raw: String = h.try_get::<Option<String>, _>("updated_at")?.unwrap_or_else(|| period.clone());
    let updated_date = updated_raw.chars().take(10).collect::<String>();
    let total_kk = kk_mpw.round() as i64;
    let total_pdd = h.try_get::<Option<f64>, _>("pdd_mpw")?.unwrap_or(0.0).round() as i64;
    let total_lns = h.try_get::<Option<f64>, _>("lns_mpw")?.unwrap_or(0.0).round() as i64;
    let total_dis = h.try_get::<Option<f64>, _>("dis_mpw")?.unwrap_or(0.0).round() as i64;
    let penduduk_desa = h.try_get::<Option<f64>, _>("pdd_desa")?.unwrap_or(0.0).round() as i64;
    let penduduk_kelurahan = h.try_get::<Option<f64>, _>("pdd_kel")?.unwrap_or(0.0).round() as i64;
    let kk_kalbar = h.try_get::<Option<f64>, _>("kk_kalbar")?.map(|v| v.round() as i64);
    let kk_nas = h.try_get::<Option<f64>, _>("kk_nas")?.map(|v| v.round() as i64);
    let desa_cnt = h.try_get::<i64, _>("desa_cnt").unwrap_or(0) as usize;

    let pct_kk = |n: i64| -> f64 {
        if total_kk > 0 {
            ((n as f64 / total_kk as f64) * 1000.0).round() / 10.0
        } else {
            0.0
        }
    };
    let convergence_ladder = vec![
        ("prog-0", "Belum Terima Program (0 Program)", h.try_get::<Option<f64>, _>("konv_0")?.unwrap_or(0.0).round() as i64),
        ("prog-1", "Baru 1 Program Bantuan", h.try_get::<Option<f64>, _>("konv_1")?.unwrap_or(0.0).round() as i64),
        ("prog-2", "Menerima 2 Program Bantuan", h.try_get::<Option<f64>, _>("konv_2")?.unwrap_or(0.0).round() as i64),
        ("prog-3", "Menerima 3+ Program Bantuan", h.try_get::<Option<f64>, _>("konv_3")?.unwrap_or(0.0).round() as i64),
    ]
    .into_iter()
    .map(|(id, label, keluarga)| DtsenConvergenceTier {
        id: id.into(),
        label: label.into(),
        keluarga,
        share_pct: pct_kk(keluarga),
    })
    .collect();

    // 1. Key vulnerability, service-gap, education & livelihood highlights for Mempawah (6104)
    let gap_rows = sqlx::query(
        "SELECT indicator_id, COALESCE(dimensions->>'kerentanan', '') AS kflag,
                COALESCE(dimensions->>'kerentanan_label', '') AS klabel, obs_value, unit
         FROM observations
         WHERE is_current = TRUE
           AND ref_area_code = '6104'
           AND time_period = $1
           AND obs_value IS NOT NULL
           AND (
             indicator_id IN (
               'dtsen.desil1.belum_bantuan_pendidikan',
               'dtsen.desil1.belum_bantuan_kesehatan',
               'dtsen.desil1.belum_bansos_bersyarat',
               'dtsen.desil1.belum_bantuan_pangan',
               'dtsen.desil1.rumah_kurang_layak',
               'dtsen.desil1.konvergensi_0_program',
               'dtsen.desil1.usia_produktif_tidak_bekerja',
               'dtsen.desil1.memiliki_usaha',
               'dtsen.desil1.tidak_memiliki_ternak'
             )
             OR (indicator_id = 'dtsen.desil1.kerentanan_keluarga'
                 AND dimensions->>'kerentanan' IN (
                   'air_minum','konvergensi','septic','bab','anak_tidak_sekolah','penerangan',
                   'kerja_pertanian','kerja_jasa','kerja_perikanan'
                 ))
           )",
    )
    .bind(&period)
    .fetch_all(store.pool())
    .await?;

    let mut highlights: Vec<DtsenMetricHighlight> = Vec::new();
    let mut livelihood_highlights: Vec<DtsenMetricHighlight> = Vec::new();
    for r in gap_rows {
        let ind: String = r.try_get("indicator_id")?;
        let kflag: String = r.try_get("kflag")?;
        let klabel: String = r.try_get("klabel")?;
        let val = r.try_get::<f64, _>("obs_value")?.round() as i64;
        let unit: String = r.try_get("unit")?;
        let is_livelihood = matches!(
            (ind.as_str(), kflag.as_str()),
            ("dtsen.desil1.usia_produktif_tidak_bekerja", _)
                | ("dtsen.desil1.memiliki_usaha", _)
                | ("dtsen.desil1.tidak_memiliki_ternak", _)
                | ("dtsen.desil1.kerentanan_keluarga", "kerja_pertanian" | "kerja_jasa" | "kerja_perikanan")
        );
        let (id, label, cat) = if ind == "dtsen.desil1.kerentanan_keluarga" {
            let cat = if is_livelihood { "Mata Pencaharian" } else { "Kerentanan Dasar" };
            (format!("filter-{kflag}"), klabel, cat.to_string())
        } else {
            let (lbl, cat) = match ind.as_str() {
                "dtsen.desil1.belum_bantuan_pendidikan" => ("Siswa Belum Terima Bantuan Pendidikan", "Beban Pengeluaran"),
                "dtsen.desil1.belum_bantuan_kesehatan" => ("Belum Terima Bantuan Kesehatan Dasar", "Beban Pengeluaran"),
                "dtsen.desil1.belum_bansos_bersyarat" => ("Memenuhi Syarat Belum Terima PKH", "Beban Pengeluaran"),
                "dtsen.desil1.belum_bantuan_pangan" => ("Belum Terima Bantuan Pangan", "Beban Pengeluaran"),
                "dtsen.desil1.rumah_kurang_layak" => ("Rumah Kurang Layak Huni (RTLH)", "Beban Pengeluaran"),
                "dtsen.desil1.konvergensi_0_program" => ("Belum Menerima 1 Pun Program Bantuan", "Celah Bantuan"),
                "dtsen.desil1.usia_produktif_tidak_bekerja" => ("Usia Produktif Tidak Bekerja/Sekolah", "Ketenagakerjaan"),
                "dtsen.desil1.memiliki_usaha" => ("Keluarga Desil 1 Punya Usaha Mikro", "Kewirausahaan"),
                "dtsen.desil1.tidak_memiliki_ternak" => ("Keluarga Belum Memiliki Aset Ternak", "Aset Produktif"),
                _ => (ind.as_str(), "DTSEN"),
            };
            (ind.replace('.', "-"), lbl.to_string(), cat.to_string())
        };
        let share_pct = if unit == "keluarga" && total_kk > 0 {
            Some(((val as f64 / total_kk as f64) * 1000.0).round() / 10.0)
        } else if unit == "orang" && total_pdd > 0 {
            Some(((val as f64 / total_pdd as f64) * 1000.0).round() / 10.0)
        } else {
            None
        };
        let item = DtsenMetricHighlight {
            id,
            label,
            value: val,
            unit,
            share_pct,
            category: cat,
        };
        if is_livelihood {
            livelihood_highlights.push(item);
        } else {
            highlights.push(item);
        }
    }
    highlights.sort_by(|a, b| b.value.cmp(&a.value));
    livelihood_highlights.sort_by(|a, b| b.value.cmp(&a.value));

    // 1b. 14 Kab/Kota Kalbar ranking (Desil 1 Keluarga & Penduduk)
    let kalbar_q = sqlx::query(
        "SELECT ref_area_code,
                COALESCE(MAX(obs_value) FILTER (WHERE indicator_id = 'dtsen.desil1.keluarga'), 0) AS kk,
                COALESCE(MAX(obs_value) FILTER (WHERE indicator_id = 'dtsen.desil1.penduduk'), 0) AS pdd
         FROM observations
         WHERE is_current = TRUE
           AND ref_area_tier = 'kabkot'
           AND ref_area_code LIKE '61%'
           AND time_period = $1
           AND indicator_id IN ('dtsen.desil1.keluarga', 'dtsen.desil1.penduduk')
         GROUP BY ref_area_code
         ORDER BY kk DESC",
    )
    .bind(&period)
    .fetch_all(store.pool())
    .await
    .unwrap_or_default();

    let mut kalbar_ranking = Vec::new();
    let mut mempawah_kalbar_rank = None;
    for (idx, r) in kalbar_q.into_iter().enumerate() {
        let code: String = r.try_get("ref_area_code")?;
        let kk = r.try_get::<f64, _>("kk")?.round() as i64;
        let pdd = r.try_get::<f64, _>("pdd")?.round() as i64;
        let is_mpw = code == "6104";
        if is_mpw {
            mempawah_kalbar_rank = Some(idx + 1);
        }
        kalbar_ranking.push(DtsenKalbarRankRow {
            rank: idx + 1,
            nama_kabkot: kalbar_bps_to_name(&code).to_string(),
            bps_code: code,
            keluarga: kk,
            penduduk: pdd,
            is_mempawah: is_mpw,
        });
    }

    // 2. 9 Kecamatan Mempawah rollup
    let kec_q = sqlx::query(
        "SELECT o.ref_area_code,
                COALESCE(MAX(g.name), MAX(o.dimensions->>'kecamatan'), o.ref_area_code) AS kec_name,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.keluarga'), 0) AS kk,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.penduduk'), 0) AS pdd,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.konvergensi_0_program'), 0) AS p0,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.rumah_kurang_layak'), 0) AS rtlh,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.kerentanan_keluarga' AND o.dimensions->>'kerentanan' = 'air_minum'), 0) AS air
         FROM observations o
         LEFT JOIN geo_units g ON g.bps_code = o.ref_area_code
         WHERE o.is_current = TRUE
           AND o.ref_area_tier = 'kecamatan'
           AND o.time_period = $1
           AND o.indicator_id LIKE 'dtsen.desil1.%'
         GROUP BY o.ref_area_code
         ORDER BY kk DESC",
    )
    .bind(&period)
    .fetch_all(store.pool())
    .await?;

    let mut kecamatan_rows = Vec::new();
    for r in kec_q {
        kecamatan_rows.push(DtsenKecamatanRow {
            bps_code: r.try_get("ref_area_code")?,
            kecamatan: r.try_get("kec_name")?,
            keluarga: r.try_get::<f64, _>("kk")?.round() as i64,
            penduduk: r.try_get::<f64, _>("pdd")?.round() as i64,
            belum_program: r.try_get::<f64, _>("p0")?.round() as i64,
            rtlh: r.try_get::<f64, _>("rtlh")?.round() as i64,
            tanpa_air_minum: r.try_get::<f64, _>("air")?.round() as i64,
        });
    }

    // 3. All 67 villages ordered by Prioritas 1..4 then highest Desil 1 keluarga
    let desa_q = sqlx::query(
        "SELECT o.ref_area_code,
                COALESCE(MAX(o.dimensions->>'kecamatan'), '') AS kec_name,
                COALESCE(MAX(o.dimensions->>'desa'), o.ref_area_code) AS desa_name,
                COALESCE(MIN(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.prioritas_wilayah'), 4) AS prio_num,
                COALESCE(MAX(o.obs_value_text) FILTER (WHERE o.indicator_id = 'dtsen.desil1.prioritas_wilayah'), 'Prioritas 4') AS prio_lbl,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.keluarga'), 0) AS kk,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.penduduk'), 0) AS pdd,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.konvergensi_0_program'), 0) AS p0,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.rumah_kurang_layak'), 0) AS rtlh,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.belum_bantuan_pangan'), 0) AS bpangan,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.belum_bansos_bersyarat'), 0) AS bpkh,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.usia_produktif_tidak_bekerja'), 0) AS nganggur,
                COALESCE(MAX(o.obs_value) FILTER (WHERE o.indicator_id = 'dtsen.desil1.memiliki_usaha'), 0) AS usaha
         FROM observations o
         WHERE o.is_current = TRUE
           AND o.ref_area_tier = 'desa'
           AND o.time_period = $1
           AND o.indicator_id LIKE 'dtsen.desil1.%'
         GROUP BY o.ref_area_code
         ORDER BY prio_num ASC, kk DESC",
    )
    .bind(&period)
    .fetch_all(store.pool())
    .await?;

    let mut all_villages = Vec::new();
    for r in desa_q {
        all_villages.push(DtsenPriorityVillageRow {
            bps_code: r.try_get("ref_area_code")?,
            kecamatan: r.try_get("kec_name")?,
            desa: r.try_get("desa_name")?,
            prioritas: r.try_get("prio_lbl")?,
            keluarga: r.try_get::<f64, _>("kk")?.round() as i64,
            penduduk: r.try_get::<f64, _>("pdd")?.round() as i64,
            belum_program: r.try_get::<f64, _>("p0")?.round() as i64,
            rtlh: r.try_get::<f64, _>("rtlh")?.round() as i64,
            belum_pangan: r.try_get::<f64, _>("bpangan")?.round() as i64,
            belum_pkh: r.try_get::<f64, _>("bpkh")?.round() as i64,
            usia_produktif_nganggur: r.try_get::<f64, _>("nganggur")?.round() as i64,
            memiliki_usaha: r.try_get::<f64, _>("usaha")?.round() as i64,
            wilkerstat_kk: 0,
            sls_count: 0,
            desil1_rate_pct: None,
        });
    }
    let priority_villages: Vec<DtsenPriorityVillageRow> =
        all_villages.iter().take(12).cloned().collect();

    Ok(Some(DtsenMempawahLive {
        versi_data,
        updated_date,
        period,
        total_keluarga_mempawah: total_kk,
        total_penduduk_mempawah: total_pdd,
        total_lansia_mempawah: total_lns,
        total_disabilitas_mempawah: total_dis,
        penduduk_desa,
        penduduk_kelurahan,
        total_keluarga_kalbar: kk_kalbar,
        total_keluarga_nasional: kk_nas,
        mempawah_kalbar_rank,
        villages_covered: desa_cnt,
        convergence_ladder,
        livelihood_highlights,
        vulnerability_highlights: highlights,
        kalbar_ranking,
        kecamatan_rows,
        priority_villages,
        all_villages,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dtsen_versi_data_and_kalbar_kemendagri_bps_mapping_cleanly() {
        let (ver, rfc, ym) = parse_dtsen_versi_data("5-1794222635");
        assert_eq!(ver, "5");
        assert_eq!(ym, "2026-11");
        assert!(rfc.unwrap().starts_with("2026-11-09T11:10:35"));

        assert_eq!(kalbar_kemendagri_to_bps("6102"), Some("6104")); // Mempawah
        assert_eq!(kalbar_kemendagri_to_bps("6107"), Some("6102")); // Bengkayang
        assert_eq!(kalbar_kemendagri_to_bps("6171"), Some("6171")); // Kota Pontianak
        assert_eq!(mempawah_kec_kemendagri_to_bps("610208"), Some("6104080")); // Jongkat
        assert_eq!(mempawah_kec_kemendagri_to_bps("610217"), Some("6104121")); // Sadaniang
        assert_eq!(parse_priority_rank("Prioritas 1"), Some((1.0, "Prioritas 1".into())));
    }
}
