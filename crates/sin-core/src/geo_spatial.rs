use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{SinError, SinResult};

const WILKERSTAT_DIR_REL: &str =
    "docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DesaWilkerstatMuatan {
    pub iddesa: String,
    pub wilkerstat_kk: i64,
    pub wilkerstat_btt: i64,
    pub wilkerstat_usaha: i64,
    pub sls_count: usize,
}

#[derive(Debug, Clone, Default)]
struct SlsMuatanRow {
    kk: i64,
    btt: i64,
    bttk: i64,
    bku: i64,
    usaha: i64,
}

pub struct MempawahSpatialIndex {
    pub desa_fc: Value,
    pub kec_fc: Value,
    pub sls_by_desa: HashMap<String, Value>,
    pub desa_muatan: HashMap<String, DesaWilkerstatMuatan>,
    pub total_sls_features: usize,
}

static SPATIAL_CACHE: OnceLock<MempawahSpatialIndex> = OnceLock::new();

pub fn mempawah_spatial_index(repo_root: &Path) -> SinResult<&'static MempawahSpatialIndex> {
    if let Some(idx) = SPATIAL_CACHE.get() {
        return Ok(idx);
    }
    let built = build_mempawah_spatial_index(repo_root)?;
    let _ = SPATIAL_CACHE.set(built);
    SPATIAL_CACHE.get().ok_or_else(|| SinError::Parse {
        format: "geojson_cache".into(),
        message: "gagal menginisialisasi cache indeks spasial Mempawah".into(),
    })
}

pub fn load_mempawah_desa_muatan(repo_root: &Path) -> HashMap<String, DesaWilkerstatMuatan> {
    if let Some(idx) = SPATIAL_CACHE.get() {
        return idx.desa_muatan.clone();
    }
    let (_, desa_map) = parse_wilkerstat_muatan_csv(repo_root);
    desa_map
}

fn parse_wilkerstat_muatan_csv(
    repo_root: &Path,
) -> (HashMap<String, SlsMuatanRow>, HashMap<String, DesaWilkerstatMuatan>) {
    let mut sls_map: HashMap<String, SlsMuatanRow> = HashMap::new();
    let mut desa_map: HashMap<String, DesaWilkerstatMuatan> = HashMap::new();
    let path = repo_root.join(WILKERSTAT_DIR_REL).join("6104_muatan.csv");
    let Ok(mut rdr) = csv::ReaderBuilder::new().flexible(true).from_path(&path) else {
        return (sls_map, desa_map);
    };
    let headers: Vec<String> = rdr
        .headers()
        .map(|h| {
            h.iter()
                .map(|s| s.trim_start_matches('\u{feff}').trim().to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();
    let idx = |name: &str| headers.iter().position(|h| h == name);
    let i_sub = idx("idsubsls_261");
    let i_sls = idx("idsls");
    let i_kk = idx("kk");
    let i_btt = idx("btt");
    let i_bttk = idx("bttk");
    let i_bku = idx("bku");
    let i_usaha = idx("usaha");

    let parse_i64 = |rec: &csv::StringRecord, pos: Option<usize>| -> i64 {
        pos.and_then(|p| rec.get(p))
            .map(str::trim)
            .and_then(|s| s.parse::<f64>().ok())
            .map(|v| v.round() as i64)
            .unwrap_or(0)
    };

    for rec in rdr.records().flatten() {
        let idsubsls = i_sub.and_then(|p| rec.get(p)).unwrap_or("").trim().to_string();
        let idsls = i_sls.and_then(|p| rec.get(p)).unwrap_or("").trim().to_string();
        if idsls.len() < 10 {
            continue;
        }
        let iddesa = idsls[..10].to_string();
        let row = SlsMuatanRow {
            kk: parse_i64(&rec, i_kk),
            btt: parse_i64(&rec, i_btt),
            bttk: parse_i64(&rec, i_bttk),
            bku: parse_i64(&rec, i_bku),
            usaha: parse_i64(&rec, i_usaha),
        };
        let entry = desa_map
            .entry(iddesa.clone())
            .or_insert_with(|| DesaWilkerstatMuatan {
                iddesa,
                ..Default::default()
            });
        entry.wilkerstat_kk += row.kk;
        entry.wilkerstat_btt += row.btt;
        entry.wilkerstat_usaha += row.usaha;
        entry.sls_count += 1;

        if !idsubsls.is_empty() {
            sls_map.insert(idsubsls, row.clone());
        }
        sls_map.entry(idsls).or_insert(row);
    }

    (sls_map, desa_map)
}

fn round5(v: f64) -> f64 {
    (v * 100_000.0).round() / 100_000.0
}

fn sq_seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let mut x = a[0];
    let mut y = a[1];
    let mut dx = b[0] - x;
    let mut dy = b[1] - y;
    if dx != 0.0 || dy != 0.0 {
        let t = ((p[0] - x) * dx + (p[1] - y) * dy) / (dx * dx + dy * dy);
        if t > 1.0 {
            x = b[0];
            y = b[1];
        } else if t > 0.0 {
            x += dx * t;
            y += dy * t;
        }
    }
    dx = p[0] - x;
    dy = p[1] - y;
    dx * dx + dy * dy
}

fn rdp_simplify(pts: &[[f64; 2]], sq_tol: f64) -> Vec<[f64; 2]> {
    if pts.len() <= 4 {
        return pts.to_vec();
    }
    let mut keep = vec![false; pts.len()];
    keep[0] = true;
    keep[pts.len() - 1] = true;
    let mut stack = vec![(0usize, pts.len() - 1)];
    while let Some((first, last)) = stack.pop() {
        let mut max_sq = 0.0f64;
        let mut max_idx = first;
        for i in (first + 1)..last {
            let d = sq_seg_dist(pts[i], pts[first], pts[last]);
            if d > max_sq {
                max_sq = d;
                max_idx = i;
            }
        }
        if max_sq > sq_tol && max_idx > first && max_idx < last {
            keep[max_idx] = true;
            stack.push((first, max_idx));
            stack.push((max_idx, last));
        }
    }
    pts.iter()
        .enumerate()
        .filter_map(|(i, p)| if keep[i] { Some(*p) } else { None })
        .collect()
}

fn simplify_ring(raw: &Value, sq_tol: f64, bbox: &mut [f64; 4]) -> Value {
    let Some(arr) = raw.as_array() else {
        return Value::Array(Vec::new());
    };
    let mut pts: Vec<[f64; 2]> = Vec::with_capacity(arr.len());
    for pair in arr {
        if let Some(p) = pair.as_array() {
            if p.len() >= 2 {
                if let (Some(x), Some(y)) = (p[0].as_f64(), p[1].as_f64()) {
                    if x < bbox[0] { bbox[0] = x; }
                    if y < bbox[1] { bbox[1] = y; }
                    if x > bbox[2] { bbox[2] = x; }
                    if y > bbox[3] { bbox[3] = y; }
                    pts.push([round5(x), round5(y)]);
                }
            }
        }
    }
    let mut simp = if pts.len() > 6 && sq_tol > 0.0 {
        let mut out = rdp_simplify(&pts, sq_tol);
        if out.len() < 4 {
            out = pts;
        }
        out
    } else {
        pts
    };
    if let (Some(first), Some(last)) = (simp.first().copied(), simp.last().copied()) {
        if first != last {
            simp.push(first);
        }
    }
    Value::Array(simp.into_iter().map(|[x, y]| json!([x, y])).collect())
}

fn simplify_geometry(geom: &Value, tol_deg: f64) -> (Value, [f64; 4]) {
    let mut bbox = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    let gtype = geom.get("type").and_then(Value::as_str).unwrap_or("");
    let coords = geom.get("coordinates").unwrap_or(&Value::Null);
    let sq_tol = tol_deg * tol_deg;

    let new_coords = match gtype {
        "Polygon" => {
            let rings = coords
                .as_array()
                .map(|rs| rs.iter().map(|r| simplify_ring(r, sq_tol, &mut bbox)).collect())
                .unwrap_or_default();
            Value::Array(rings)
        }
        "MultiPolygon" => {
            let polys = coords
                .as_array()
                .map(|ps| {
                    ps.iter()
                        .map(|poly| {
                            let rings = poly
                                .as_array()
                                .map(|rs| rs.iter().map(|r| simplify_ring(r, sq_tol, &mut bbox)).collect())
                                .unwrap_or_default();
                            Value::Array(rings)
                        })
                        .collect()
                })
                .unwrap_or_default();
            Value::Array(polys)
        }
        _ => coords.clone(),
    };

    let clean_bbox = if bbox[0].is_finite() {
        [round5(bbox[0]), round5(bbox[1]), round5(bbox[2]), round5(bbox[3])]
    } else {
        [108.59969, 0.00803, 109.37141, 0.69013]
    };

    (json!({ "type": gtype, "coordinates": new_coords }), clean_bbox)
}

fn normalize_kec_name(kdkec: &str, raw_name: &str) -> String {
    match kdkec.trim() {
        "080" => "JONGKAT".into(),
        "081" => "SEGEDONG".into(),
        "090" => "SUNGAI PINYUH".into(),
        "091" => "ANJONGAN".into(),
        "100" => "MEMPAWAH HILIR".into(),
        "101" => "MEMPAWAH TIMUR".into(),
        "110" => "SUNGAI KUNYIT".into(),
        "120" => "TOHO".into(),
        "121" => "SADANIANG".into(),
        _ => raw_name.trim().to_string(),
    }
}

pub fn build_mempawah_spatial_index(repo_root: &Path) -> SinResult<MempawahSpatialIndex> {
    let dir = repo_root.join(WILKERSTAT_DIR_REL);
    let (sls_muatan, desa_muatan) = parse_wilkerstat_muatan_csv(repo_root);

    // 1. 67 Desa/Kelurahan simplified polygons (~13m tolerance)
    let desa_raw = fs::read_to_string(dir.join("Final_Desa_202616104.geojson")).map_err(|e| {
        SinError::NotFound(format!("Final_Desa_202616104.geojson tidak ditemukan: {e}"))
    })?;
    let desa_doc: Value = serde_json::from_str(&desa_raw).map_err(|e| SinError::Parse {
        format: "geojson_desa".into(),
        message: e.to_string(),
    })?;
    let mut desa_features = Vec::new();
    if let Some(arr) = desa_doc.get("features").and_then(Value::as_array) {
        for f in arr {
            let props = f.get("properties").and_then(Value::as_object);
            let iddesa = props
                .and_then(|p| p.get("iddesa"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if iddesa.len() != 10 {
                continue;
            }
            let kdkec = props
                .and_then(|p| p.get("kdkec"))
                .and_then(Value::as_str)
                .unwrap_or(&iddesa[4..7]);
            let nmkec_raw = props
                .and_then(|p| p.get("nmkec"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let nmdesa = props
                .and_then(|p| p.get("nmdesa"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let (geom, bbox) = simplify_geometry(f.get("geometry").unwrap_or(&Value::Null), 0.00012);
            let mu = desa_muatan.get(&iddesa);
            desa_features.push(json!({
                "type": "Feature",
                "id": iddesa,
                "geometry": geom,
                "properties": {
                    "iddesa": iddesa,
                    "idkec": &iddesa[..7],
                    "nmdesa": nmdesa,
                    "nmkec": normalize_kec_name(kdkec, nmkec_raw),
                    "wilkerstat_kk": mu.map(|m| m.wilkerstat_kk).unwrap_or(0),
                    "wilkerstat_usaha": mu.map(|m| m.wilkerstat_usaha).unwrap_or(0),
                    "sls_count": mu.map(|m| m.sls_count).unwrap_or(0),
                    "bbox": bbox,
                }
            }));
        }
    }
    let desa_fc = json!({
        "type": "FeatureCollection",
        "metadata": {
            "source": "BPS Kab. Mempawah — Wilkerstat 2026_1 (Final_Desa_202616104 + 6104_muatan)",
            "count": desa_features.len(),
            "bbox": [108.59969, 0.00803, 109.37141, 0.69013],
        },
        "features": desa_features,
    });

    // 2. 9 Kecamatan simplified boundaries
    let kec_raw = fs::read_to_string(dir.join("Final_Kec_202616104.geojson")).map_err(|e| {
        SinError::NotFound(format!("Final_Kec_202616104.geojson tidak ditemukan: {e}"))
    })?;
    let kec_doc: Value = serde_json::from_str(&kec_raw).map_err(|e| SinError::Parse {
        format: "geojson_kec".into(),
        message: e.to_string(),
    })?;
    let mut kec_features = Vec::new();
    if let Some(arr) = kec_doc.get("features").and_then(Value::as_array) {
        for f in arr {
            let props = f.get("properties").and_then(Value::as_object);
            let idkec = props
                .and_then(|p| p.get("idkec"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let kdkec = props
                .and_then(|p| p.get("kdkec"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let nmkec_raw = props
                .and_then(|p| p.get("nmkec"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let (geom, bbox) = simplify_geometry(f.get("geometry").unwrap_or(&Value::Null), 0.00015);
            kec_features.push(json!({
                "type": "Feature",
                "id": idkec,
                "geometry": geom,
                "properties": {
                    "idkec": idkec,
                    "nmkec": normalize_kec_name(kdkec, nmkec_raw),
                    "bbox": bbox,
                }
            }));
        }
    }
    let kec_fc = json!({
        "type": "FeatureCollection",
        "metadata": {
            "source": "BPS Kab. Mempawah — Wilkerstat 2026_1 (Final_Kec_202616104)",
            "count": kec_features.len(),
        },
        "features": kec_features,
    });

    // 3. 1,333 Sub-SLS / RT / RW polygons indexed O(1) by 10-digit iddesa
    let sls_raw = fs::read_to_string(dir.join("Final_SLS_202616104.geojson")).map_err(|e| {
        SinError::NotFound(format!("Final_SLS_202616104.geojson tidak ditemukan: {e}"))
    })?;
    let sls_doc: Value = serde_json::from_str(&sls_raw).map_err(|e| SinError::Parse {
        format: "geojson_sls".into(),
        message: e.to_string(),
    })?;
    let mut grouped: HashMap<String, Vec<Value>> = HashMap::new();
    let mut total_sls = 0usize;
    if let Some(arr) = sls_doc.get("features").and_then(Value::as_array) {
        for f in arr {
            let props = f.get("properties").and_then(Value::as_object);
            let idsls = props
                .and_then(|p| p.get("idsls"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if idsls.len() < 10 {
                continue;
            }
            let iddesa = idsls[..10].to_string();
            let idsubsls = props
                .and_then(|p| p.get("idsubsls"))
                .and_then(Value::as_str)
                .unwrap_or(idsls)
                .trim();
            let kdkec = &iddesa[4..7];
            let nmkec_raw = props
                .and_then(|p| p.get("nmkec"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let nmdesa = props
                .and_then(|p| p.get("nmdesa"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let nmsls = props
                .and_then(|p| p.get("nmsls"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let mu = sls_muatan
                .get(idsubsls)
                .or_else(|| sls_muatan.get(idsls));
            let (geom, _) = simplify_geometry(f.get("geometry").unwrap_or(&Value::Null), 0.00004);
            grouped.entry(iddesa.clone()).or_default().push(json!({
                "type": "Feature",
                "id": idsubsls,
                "geometry": geom,
                "properties": {
                    "idsubsls": idsubsls,
                    "idsls": idsls,
                    "iddesa": iddesa,
                    "nmdesa": nmdesa,
                    "nmkec": normalize_kec_name(kdkec, nmkec_raw),
                    "nmsls": nmsls,
                    "kk": mu.map(|m| m.kk).unwrap_or(0),
                    "btt": mu.map(|m| m.btt).unwrap_or(0),
                    "bttk": mu.map(|m| m.bttk).unwrap_or(0),
                    "bku": mu.map(|m| m.bku).unwrap_or(0),
                    "usaha": mu.map(|m| m.usaha).unwrap_or(0),
                }
            }));
            total_sls += 1;
        }
    }

    let mut sls_by_desa = HashMap::with_capacity(grouped.len());
    for (iddesa, feats) in grouped {
        let count = feats.len();
        let sum_kk: i64 = feats
            .iter()
            .filter_map(|f| f["properties"]["kk"].as_i64())
            .sum();
        let sum_usaha: i64 = feats
            .iter()
            .filter_map(|f| f["properties"]["usaha"].as_i64())
            .sum();
        sls_by_desa.insert(
            iddesa.clone(),
            json!({
                "type": "FeatureCollection",
                "metadata": {
                    "iddesa": iddesa,
                    "sls_count": count,
                    "total_kk_wilkerstat": sum_kk,
                    "total_usaha_wilkerstat": sum_usaha,
                    "source": "BPS Kab. Mempawah — Wilkerstat 2026_1 (Final_SLS_202616104 + 6104_muatan)",
                    "methodological_note": "Batas SLS/RT menampilkan kepadatan KK & usaha Wilkerstat 2026 sebagai panduan lokasi permukiman; angka Desil 1 DTSEN adalah agregat tingkat Desa/Kelurahan dan tidak dibagi rata ke tingkat RT.",
                },
                "features": feats,
            }),
        );
    }

    Ok(MempawahSpatialIndex {
        desa_fc,
        kec_fc,
        sls_by_desa,
        desa_muatan,
        total_sls_features: total_sls,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn builds_complete_67_desa_9_kec_1333_sls_index_with_segedong_fix_and_muatan() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..");
        let idx = build_mempawah_spatial_index(&root).expect("spatial index builds");
        assert_eq!(idx.desa_fc["features"].as_array().unwrap().len(), 67);
        assert_eq!(idx.kec_fc["features"].as_array().unwrap().len(), 9);
        assert_eq!(idx.sls_by_desa.len(), 67);
        assert_eq!(idx.total_sls_features, 1333);

        let total_kk: i64 = idx.desa_muatan.values().map(|m| m.wilkerstat_kk).sum();
        assert_eq!(total_kk, 73_640);

        // Verify Segedong (081) Sungai Purun Besar 6-SLS anomaly normalized to SEGEDONG
        let spb = &idx.sls_by_desa["6104081003"];
        for f in spb["features"].as_array().unwrap() {
            assert_eq!(f["properties"]["nmkec"].as_str(), Some("SEGEDONG"));
        }

        // Verify Sungai Bakau Kecil (6104101002) has exact 38 sub-SLS and 1,623 KK
        let sbk = &idx.sls_by_desa["6104101002"];
        assert_eq!(sbk["metadata"]["sls_count"].as_u64(), Some(38));
        assert_eq!(sbk["metadata"]["total_kk_wilkerstat"].as_i64(), Some(1623));
    }
}
