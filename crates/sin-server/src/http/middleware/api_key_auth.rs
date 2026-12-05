use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;

/// Configuration section for API key authentication (`SIN_API_KEY` and comma-separated `SIN_API_KEYS`).
/// Automatically read from environment variables (or test overrides via `.with_envs(...)`).
#[derive(Clone, Debug, Section)]
pub struct SinAuthConfig {
    #[env("SIN_API_KEY")]
    pub api_key: Option<String>,

    #[env("SIN_API_KEYS", separator = ",")]
    pub api_keys: Vec<String>,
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

    pub fn is_enabled(&self) -> bool {
        !self.allowed_keys().is_empty()
    }
}

/// Constant-time byte comparison to prevent timing side-channel leaks on API keys.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Protect `/api/v1/*` endpoints with `Authorization: Bearer <SIN_API_KEY>` or `X-API-Key: <SIN_API_KEY>`.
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
