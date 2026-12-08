use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;
use sin_core::constant_time_eq;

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
}

/// Protect `/api/v1/*` endpoints with `Authorization: Bearer <SIN_API_KEY>` or `X-API-Key: <SIN_API_KEY>`.
/// Supports per-key emergency revocation (`SIN_REVOKED_API_KEYS`).
/// When neither `SIN_API_KEY` nor `SIN_API_KEYS` is configured (local dev/testing), requests pass through.
#[middleware]
pub async fn require_api_key(
    auth: Section<SinAuthConfig>,
    request: Request,
    next: Next,
) -> Response {
    let allowed = auth.allowed_keys();
    if allowed.is_empty() {
        return next.run(request).await;
    }

    let provided = request
        .bearer_token()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            request
                .header("x-api-key")
                .map(str::trim)
                .filter(|s| !s.is_empty())
        });

    if let Some(candidate) = provided
        && auth.is_revoked(candidate)
    {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error": true,
                "error_code": "REVOKED_API_KEY",
                "message": "API key telah dicabut oleh administrator; gunakan kunci baru yang aktif.",
            })),
        )
            .into_response();
    }

    let authorized = provided
        .map(|candidate| {
            allowed
                .iter()
                .any(|expected| constant_time_eq(candidate.as_bytes(), expected.as_bytes()))
        })
        .unwrap_or(false);

    if authorized {
        next.run(request).await
    } else {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "error": true,
                "error_code": "UNAUTHORIZED",
                "message": "API key tidak valid atau belum dikirim; setel dengan `sin config set --api-key ...` atau header `Authorization: Bearer <SIN_API_KEY>`",
            })),
        )
            .into_response()
    }
}
