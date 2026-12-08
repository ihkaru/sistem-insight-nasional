use laravel::config::Section;
use laravel::container::Inject;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;
use sin_core::{ApiKeyVerification, constant_time_eq};

use crate::services::SinRuntime;

/// Configuration section for API key authentication (`SIN_API_KEY`, `SIN_API_KEYS`, and `SIN_REVOKED_API_KEYS` killswitch).
/// Automatically read from environment variables (or test overrides via `.with_envs(...)`).
#[derive(Clone, Debug, Section)]
pub struct SinAuthConfig {
    #[env("SIN_API_KEY")]
    pub api_key: Option<String>,

    #[env("SIN_API_KEYS", separator = ",")]
    pub api_keys: Vec<String>,

    /// Emergency per-consumer killswitch (comma-separated keys revoked immediately without redeploying other keys).
    #[env("SIN_REVOKED_API_KEYS", separator = ",")]
    pub revoked_keys: Vec<String>,
}

impl SinAuthConfig {
    pub fn allowed_keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        if let Some(single) = self.api_key.as_deref() {
            let trimmed = single.trim();
            if !trimmed.is_empty() {
                keys.push(trimmed.to_string());
            }
        }
        for part in &self.api_keys {
            let trimmed = part.trim();
            if !trimmed.is_empty() && !keys.iter().any(|k| k == trimmed) {
                keys.push(trimmed.to_string());
            }
        }
        keys
    }

    pub fn is_revoked(&self, candidate: &str) -> bool {
        self.revoked_keys
            .iter()
            .map(|k| k.trim())
            .filter(|k| !k.is_empty())
            .any(|revoked| constant_time_eq(candidate.as_bytes(), revoked.as_bytes()))
    }

    pub fn is_enabled(&self) -> bool {
        !self.allowed_keys().is_empty()
    }

    pub fn is_admin_key(&self, candidate: &str) -> bool {
        !self.is_revoked(candidate)
            && self
                .allowed_keys()
                .iter()
                .any(|expected| constant_time_eq(candidate.as_bytes(), expected.as_bytes()))
    }
}

pub fn extract_presented_api_key(request: &Request) -> Option<String> {
    request
        .bearer_token()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            request
                .header("x-api-key")
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
        .map(ToString::to_string)
}

fn problem_response(
    status: StatusCode,
    error_code: &str,
    title: &str,
    detail: &str,
    instance: &str,
) -> Response {
    Response::new((
        status,
        Json(json!({
            "type": format!("https://sin.dvlpid.my.id/api-docs#error-{}", error_code.to_lowercase()),
            "title": title,
            "status": status.as_u16(),
            "detail": detail,
            "instance": instance,
            "error": true,
            "error_code": error_code,
            "message": detail,
        })),
    ))
    .with_header("content-type", "application/problem+json; charset=utf-8")
}

/// Protect `/api/v1/*` endpoints with `Authorization: Bearer <KEY>` or `X-API-Key: <KEY>`.
/// Accepts both administrator env keys (`SIN_API_KEY` / `SIN_API_KEYS`) and self-service
/// PostgreSQL-registered read-only keys (`sin_live_...`, SHA-256 hashed in `api_keys`).
/// Enforces RFC 9457 Problem Details errors and least-privilege write separation.
#[middleware]
pub async fn require_api_key(
    auth: Section<SinAuthConfig>,
    runtime: Inject<SinRuntime>,
    request: Request,
    next: Next,
) -> Response {
    let allowed = auth.allowed_keys();
    if allowed.is_empty() {
        return next.run(request).await;
    }

    let path = request.path().to_string();
    let method = request.method().as_str().to_string();
    let provided = extract_presented_api_key(&request);

    let Some(candidate) = provided else {
        return problem_response(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "API Key Diperlukan",
            "Kirim kunci lewat header `X-API-Key: sin_live_...` atau `Authorization: Bearer ...`. Belum punya kunci? Daftar mandiri gratis di /api-docs.",
            &path,
        );
    };

    if auth.is_revoked(&candidate) {
        return problem_response(
            StatusCode::FORBIDDEN,
            "REVOKED_API_KEY",
            "API Key Dicabut",
            "API key telah dicabut oleh administrator; buat atau gunakan kunci baru yang aktif di /api-docs.",
            &path,
        );
    }

    // 1. Admin / service env keys have full read + write access
    if auth.is_admin_key(&candidate) {
        return next.run(request).await;
    }

    // 2. Self-service PostgreSQL-registered API keys (`sin_live_...`)
    if let Ok(store) = runtime.store().await
        && let Ok(ver) = store.verify_api_key(&candidate).await
    {
        match ver {
            ApiKeyVerification::Active {
                key_id,
                scopes,
                ..
            } => {
                let is_write = !matches!(method.as_str(), "GET" | "HEAD" | "OPTIONS");
                let is_self_key_mgmt = path.ends_with("/auth/keys/rotate")
                    || path.ends_with("/auth/keys/revoke");
                let is_admin_only_path = path.ends_with("/auth/keys")
                    || (path.contains("/auth/keys/") && path.ends_with("/revoke") && !path.ends_with("/auth/keys/revoke"));
                let has_admin_scope = scopes.iter().any(|s| s == "write:admin");

                if (is_write && !is_self_key_mgmt && !has_admin_scope)
                    || (is_admin_only_path && !has_admin_scope)
                {
                    return problem_response(
                        StatusCode::FORBIDDEN,
                        "INSUFFICIENT_SCOPE",
                        "Izin Cakupan Tidak Mencukupi",
                        "Kunci registrasi mandiri bersifat baca-saja (read-only) untuk seluruh data statistik, progres, dokumen, & peta. Operasi tulis/ingesti hanya untuk kunci administrator.",
                        &path,
                    );
                }

                let resp = next.run(request).await;
                store.touch_api_key_usage(&key_id).await;
                return resp;
            }
            ApiKeyVerification::Revoked => {
                return problem_response(
                    StatusCode::FORBIDDEN,
                    "REVOKED_API_KEY",
                    "API Key Dicabut",
                    "API key ini sudah dicabut; silakan registrasi kunci baru di /api-docs.",
                    &path,
                );
            }
            ApiKeyVerification::Expired => {
                return problem_response(
                    StatusCode::UNAUTHORIZED,
                    "EXPIRED_API_KEY",
                    "API Key Kedaluwarsa",
                    "Masa berlaku API key telah habis; silakan daftar ulang atau rotasi kunci di /api-docs.",
                    &path,
                );
            }
            ApiKeyVerification::NotFound => {}
        }
    }

    problem_response(
        StatusCode::UNAUTHORIZED,
        "UNAUTHORIZED",
        "API Key Tidak Valid",
        "API key tidak dikenali; periksa header `X-API-Key` atau `Authorization: Bearer`, atau buat kunci baru di /api-docs.",
        &path,
    )
}
