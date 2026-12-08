use laravel::container::Inject;
use laravel::http::Response;
use laravel::prelude::*;
use serde_json::json;
use sin_core::mempawah_spatial_index;

use crate::services::SinRuntime;

#[laravel::query]
pub struct SlsGeoQuery {
    pub iddesa: Option<String>,
}

/// GET /api/v1/geo/mempawah/desa — 67 simplified Wilkerstat 2026_1 Desa/Kelurahan polygons + KK/usaha muatan.
pub async fn mempawah_desa(runtime: Inject<SinRuntime>) -> Response {
    match mempawah_spatial_index(&runtime.repo_root) {
        Ok(idx) => Response::new((StatusCode::OK, Json(idx.desa_fc.clone())))
            .with_header("cache-control", "public, max-age=86400"),
        Err(err) => Response::new((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": true, "message": err.to_string() })),
        )),
    }
}

/// GET /api/v1/geo/mempawah/kec — 9 simplified Wilkerstat 2026_1 Kecamatan boundaries.
pub async fn mempawah_kec(runtime: Inject<SinRuntime>) -> Response {
    match mempawah_spatial_index(&runtime.repo_root) {
        Ok(idx) => Response::new((StatusCode::OK, Json(idx.kec_fc.clone())))
            .with_header("cache-control", "public, max-age=86400"),
        Err(err) => Response::new((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": true, "message": err.to_string() })),
        )),
    }
}

/// GET /api/v1/geo/mempawah/sls?iddesa=6104101002 — O(1) on-demand Sub-SLS/RT polygons for one village.
pub async fn mempawah_sls(runtime: Inject<SinRuntime>, Query(query): Query<SlsGeoQuery>) -> Response {
    let raw = query.iddesa.unwrap_or_default();
    let code = raw.trim();
    if code.len() != 10 || !code.chars().all(|c| c.is_ascii_digit()) || !code.starts_with("6104") {
        return Response::new((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": true,
                "error_code": "INVALID_IDDESA",
                "message": "Parameter wajib `iddesa` harus berupa 10 digit kode BPS desa Mempawah (contoh: 6104101002).",
            })),
        ));
    }

    match mempawah_spatial_index(&runtime.repo_root) {
        Ok(idx) => match idx.sls_by_desa.get(code) {
            Some(fc) => Response::new((StatusCode::OK, Json(fc.clone())))
                .with_header("cache-control", "public, max-age=86400"),
            None => Response::new((
                StatusCode::NOT_FOUND,
                Json(json!({
                    "error": true,
                    "error_code": "DESA_NOT_FOUND",
                    "message": format!("Poligon SLS untuk kode desa `{code}` tidak ditemukan."),
                })),
            )),
        },
        Err(err) => Response::new((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": true, "message": err.to_string() })),
        )),
    }
}
