use laravel::config::Section;
use laravel::container::Inject;
use laravel::prelude::*;
use serde_json::{Value, json};
use sin_core::{
    ALLOWED_SELF_SERVICE_SCOPES, ApiKeyRegisterInput, ApiKeyVerification, SinError,
    TieredRateLimiter,
};

use crate::http::middleware::{SinAuthConfig, extract_presented_api_key};
use crate::services::SinRuntime;

type ApiResponse = (StatusCode, Json<Value>);

fn problem_json(status: StatusCode, code: &str, detail: impl Into<String>) -> ApiResponse {
    let msg = detail.into();
    (
        status,
        Json(json!({
            "type": format!("https://sin.dvlpid.my.id/api-docs#error-{}", code.to_lowercase()),
            "title": code,
            "status": status.as_u16(),
            "detail": msg,
            "error": true,
            "error_code": code,
            "message": msg,
        })),
    )
}

fn map_err(err: SinError) -> ApiResponse {
    match &err {
        SinError::Validation(_) => problem_json(StatusCode::BAD_REQUEST, "VALIDATION_ERROR", err.to_string()),
        SinError::NotFound(_) => problem_json(StatusCode::NOT_FOUND, "NOT_FOUND", err.to_string()),
        SinError::PolicyBlocked(_) => problem_json(StatusCode::FORBIDDEN, "POLICY_BLOCKED", err.to_string()),
        _ => problem_json(StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", err.to_string()),
    }
}

fn client_ip(request: &Request) -> String {
    request
        .header("x-forwarded-for")
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| request.header("x-real-ip").map(str::trim).filter(|s| !s.is_empty()))
        .unwrap_or("unknown")
        .to_string()
}

/// POST /api/v1/auth/keys/register — Public self-service API key registration (show-once plaintext, SHA-256 stored)
pub async fn register_key(runtime: Inject<SinRuntime>, request: Request) -> ApiResponse {
    let ip = client_ip(&request);
    let decision = TieredRateLimiter::global().check(&format!("keyreg:{ip}"), 10);
    if !decision.allowed {
        return problem_json(
            StatusCode::TOO_MANY_REQUESTS,
            "REGISTRATION_RATE_LIMITED",
            format!(
                "Batas registrasi API key sementara terlampaui (maks 10/menit per IP). Coba lagi dalam {} detik.",
                decision.retry_after_secs
            ),
        );
    }

    let Some(raw) = request.content() else {
        return problem_json(
            StatusCode::BAD_REQUEST,
            "MISSING_BODY",
            "Body JSON wajib dikirim (`app_name`, `organization`, `purpose`).",
        );
    };
    let input: ApiKeyRegisterInput = match serde_json::from_slice(raw) {
        Ok(v) => v,
        Err(e) => {
            return problem_json(
                StatusCode::BAD_REQUEST,
                "INVALID_JSON",
                format!("Format JSON registrasi tidak valid: {e}"),
            );
        }
    };

    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return map_err(err),
    };

    match store.register_api_key(&input).await {
        Ok(issued) => (
            StatusCode::CREATED,
            Json(json!({
                "api_key": issued.api_key,
                "warning": issued.warning,
                "metadata": issued.metadata,
                "allowed_scopes": ALLOWED_SELF_SERVICE_SCOPES,
                "usage_headers": {
                    "x_api_key": "X-API-Key: <api_key>",
                    "authorization": "Authorization: Bearer <api_key>"
                }
            })),
        ),
        Err(err) => map_err(err),
    }
}

/// GET /api/v1/auth/keys/me — Inspect caller's own key metadata, scopes, & usage stats
pub async fn my_key(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    request: Request,
) -> ApiResponse {
    let Some(raw_key) = extract_presented_api_key(&request) else {
        return problem_json(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Sertakan `X-API-Key` atau `Authorization: Bearer` untuk melihat status kunci Anda.",
        );
    };
    if auth.is_admin_key(&raw_key) {
        return (
            StatusCode::OK,
            Json(json!({
                "key_type": "admin_env",
                "status": "active",
                "scopes": ["read:all", "write:admin"],
                "note": "Kunci administrator sistem penuh (baca + tulis/ingesti)."
            })),
        );
    }
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return map_err(err),
    };
    match store.verify_api_key(&raw_key).await {
        Ok(ApiKeyVerification::Active { key_id, .. }) => match store.get_api_key_metadata(&key_id).await {
            Ok(meta) => (StatusCode::OK, Json(json!({ "key_type": "self_service", "metadata": meta }))),
            Err(err) => map_err(err),
        },
        Ok(ApiKeyVerification::Revoked) => problem_json(StatusCode::FORBIDDEN, "REVOKED_API_KEY", "API key sudah dicabut."),
        Ok(ApiKeyVerification::Expired) => problem_json(StatusCode::UNAUTHORIZED, "EXPIRED_API_KEY", "API key sudah kedaluwarsa."),
        Ok(ApiKeyVerification::AccountSuspended) => problem_json(StatusCode::FORBIDDEN, "ACCOUNT_SUSPENDED", "Akun pemilik API key sedang ditangguhkan atau tidak aktif."),
        Ok(ApiKeyVerification::InvalidChecksum) => problem_json(StatusCode::UNAUTHORIZED, "INVALID_KEY_CHECKSUM", "Checksum CRC32 API key tidak valid."),
        Ok(ApiKeyVerification::NotFound) => problem_json(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", "API key tidak dikenali."),
        Err(err) => map_err(err),
    }
}

/// POST /api/v1/auth/keys/rotate — Rotate caller's own registered key (revokes old, issues fresh key once)
pub async fn rotate_my_key(runtime: Inject<SinRuntime>, request: Request) -> ApiResponse {
    let Some(raw_key) = extract_presented_api_key(&request) else {
        return problem_json(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", "API key aktif diperlukan untuk rotasi.");
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return map_err(err),
    };
    match store.verify_api_key(&raw_key).await {
        Ok(ApiKeyVerification::Active { key_id, .. }) => match store.rotate_api_key(&key_id).await {
            Ok(issued) => (StatusCode::CREATED, Json(json!(issued))),
            Err(err) => map_err(err),
        },
        _ => problem_json(
            StatusCode::BAD_REQUEST,
            "CANNOT_ROTATE_KEY",
            "Rotasi mandiri hanya berlaku untuk kunci registrasi aktif (`sin_live_...`).",
        ),
    }
}

/// POST /api/v1/auth/keys/revoke — Immediate self-service killswitch for caller's own key
pub async fn revoke_my_key(runtime: Inject<SinRuntime>, request: Request) -> ApiResponse {
    let Some(raw_key) = extract_presented_api_key(&request) else {
        return problem_json(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", "API key aktif diperlukan untuk pencabutan.");
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return map_err(err),
    };
    match store.verify_api_key(&raw_key).await {
        Ok(ApiKeyVerification::Active { key_id, .. }) => {
            match store.revoke_api_key(&key_id, "revoked_by_owner").await {
                Ok(meta) => (StatusCode::OK, Json(json!({ "revoked": true, "metadata": meta }))),
                Err(err) => map_err(err),
            }
        }
        _ => problem_json(
            StatusCode::BAD_REQUEST,
            "CANNOT_REVOKE_KEY",
            "Pencabutan mandiri hanya berlaku untuk kunci registrasi aktif (`sin_live_...`).",
        ),
    }
}

/// GET /api/v1/auth/keys — Admin-only listing of registered API keys (metadata only, zero secrets/emails)
pub async fn list_keys_admin(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return map_err(err),
    };
    match store.list_api_keys_metadata(100).await {
        Ok(items) => (StatusCode::OK, Json(json!({ "count": items.len(), "items": items }))),
        Err(err) => map_err(err),
    }
}

/// POST /api/v1/auth/keys/{key_id}/revoke — Admin emergency killswitch for any registered key
pub async fn revoke_key_admin(
    runtime: Inject<SinRuntime>,
    Params(key_id): Params<String>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return map_err(err),
    };
    match store.revoke_api_key(&key_id, "revoked_by_admin").await {
        Ok(meta) => (StatusCode::OK, Json(json!({ "revoked": true, "metadata": meta }))),
        Err(err) => map_err(err),
    }
}
