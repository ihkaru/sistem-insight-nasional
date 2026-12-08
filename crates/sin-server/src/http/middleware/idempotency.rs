use std::future::Future;

use laravel::http::{Request, Response};
use laravel::prelude::*;
use serde_json::{Value, json};
use sin_core::{IdempotencyBegin, IdempotencyStore, sha256_hex};

/// Optional `Idempotency-Key` guard for mutating endpoints (`old-coder-api` Gate 5).
/// - No `Idempotency-Key` header: executes directly (backward compatible, zero friction).
/// - Same key + same payload: replays exact stored HTTP status & JSON body with `Idempotency-Replayed: true`.
/// - Same key + different payload: rejects with `409 Conflict` (`IDEMPOTENCY_KEY_CONFLICT`).
/// - Concurrent duplicate while in-flight: rejects with `409 Conflict` (`IDEMPOTENCY_IN_FLIGHT`).
pub async fn run_idempotent<F, Fut>(
    request: &Request,
    route_scope: &str,
    action: F,
) -> Response
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = (StatusCode, Json<Value>)>,
{
    let Some(raw_key) = request
        .header("idempotency-key")
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        let (status, body) = action().await;
        return Response::new((status, body));
    };

    if raw_key.len() > 128 {
        return Response::new((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": true,
                "error_code": "INVALID_IDEMPOTENCY_KEY",
                "message": "Header `Idempotency-Key` maksimal 128 karakter.",
            })),
        ));
    }

    let caller = request
        .bearer_token()
        .or_else(|| request.header("x-api-key"))
        .map(|s| sha256_hex(s.trim().as_bytes())[..12].to_string())
        .unwrap_or_else(|| "anon".to_string());
    let scoped_key = format!("{route_scope}:{caller}:{raw_key}");
    let body_hash = sha256_hex(request.content().map_or(&[] as &[u8], |v| v.as_ref()));

    let store = IdempotencyStore::global();
    match store.begin(&scoped_key, &body_hash) {
        IdempotencyBegin::Replay { status_code, body } => {
            let status = StatusCode::from_u16(status_code).unwrap_or(StatusCode::OK);
            Response::new((status, Json(body)))
                .with_header("idempotency-replayed", "true")
                .with_header("idempotency-key", raw_key)
        }
        IdempotencyBegin::ConflictBodyMismatch => Response::new((
            StatusCode::CONFLICT,
            Json(json!({
                "error": true,
                "error_code": "IDEMPOTENCY_KEY_CONFLICT",
                "message": "Header `Idempotency-Key` sudah dipakai untuk payload berbeda. Gunakan kunci baru.",
            })),
        )),
        IdempotencyBegin::ConflictInFlight => Response::new((
            StatusCode::CONFLICT,
            Json(json!({
                "error": true,
                "error_code": "IDEMPOTENCY_IN_FLIGHT",
                "message": "Permintaan dengan `Idempotency-Key` ini masih diproses; coba ulang beberapa saat lagi.",
            })),
        )),
        IdempotencyBegin::Proceed => {
            let (status, Json(body)) = action().await;
            if status.is_server_error() {
                store.abort(&scoped_key);
            } else {
                store.complete(&scoped_key, &body_hash, status.as_u16(), body.clone());
            }
            Response::new((status, Json(body))).with_header("idempotency-key", raw_key)
        }
    }
}
