use laravel::config::Section;
use laravel::container::Inject;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;
use sin_core::{
    ApiKeyVerification, TieredRateLimiter, constant_time_eq, ip_matches_allowlist,
    scope_allows_request,
};

use crate::services::SinRuntime;

/// Configuration section for API key authentication (`SIN_API_KEY`, `SIN_API_KEYS`, and `SIN_REVOKED_API_KEYS` killswitch).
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

fn caller_ip(request: &Request) -> String {
    let ip = request.ip();
    if ip.is_unspecified() {
        "unknown".to_string()
    } else {
        ip.to_string()
    }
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
/// Enforcement pipeline:
///   1. Env killswitch (`SIN_REVOKED_API_KEYS`)
///   2. Env admin key (`SIN_API_KEY` / `SIN_API_KEYS`)
///   3. PostgreSQL key v2/v1 verification (CRC32 checksum -> prefix -> constant-time SHA-256 -> cascade suspend -> expiry/grace)
///   4. Optional IP/CIDR allowlist
///   5. Per-key tiered rate limit (`rate_limit_per_min`)
///   6. Granular least-privilege scope evaluation
///   7. Warning header for rotating keys + non-PII telemetry update
#[middleware]
pub async fn require_api_key(
    auth: Section<SinAuthConfig>,
    runtime: Inject<SinRuntime>,
    request: Request,
    next: Next,
) -> Response {
    let allowed = auth.allowed_keys();
    let path = request.path().to_string();
    let method = request.method().as_str().to_string();
    let ip = caller_ip(&request);
    let provided = extract_presented_api_key(&request);

    if allowed.is_empty() && provided.is_none() {
        return next.run(request).await;
    }

    let Some(candidate) = provided else {
        return problem_response(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "API Key Diperlukan",
            "Kirim kunci lewat header `X-API-Key: sin_live_...` atau `Authorization: Bearer ...`. Daftar akun & kelola kunci di /akun.",
            &path,
        );
    };

    if auth.is_revoked(&candidate) {
        return problem_response(
            StatusCode::FORBIDDEN,
            "REVOKED_API_KEY",
            "API Key Dicabut",
            "API key telah dicabut oleh administrator; buat kunci baru yang aktif di /akun atau /api-docs.",
            &path,
        );
    }

    if auth.is_admin_key(&candidate) {
        return next.run(request).await;
    }

    if let Ok(store) = runtime.store().await
        && let Ok(ver) = store.verify_api_key(&candidate).await
    {
        match ver {
            ApiKeyVerification::Active {
                key_id,
                scopes,
                allowed_ips,
                rate_limit_per_min,
                status,
                grace_until,
                ..
            } => {
                if !ip_matches_allowlist(&ip, &allowed_ips) {
                    store
                        .record_api_key_event(&key_id, Some(&ip), Some("IP_NOT_ALLOWED"), false)
                        .await;
                    return problem_response(
                        StatusCode::FORBIDDEN,
                        "IP_NOT_ALLOWED",
                        "Alamat IP Tidak Diizinkan",
                        "Alamat IP pemanggil tidak berada dalam daftar allowlist kunci ini.",
                        &path,
                    );
                }

                let rl = TieredRateLimiter::global()
                    .check(&format!("apikey:{key_id}"), rate_limit_per_min);
                if !rl.allowed {
                    store
                        .record_api_key_event(&key_id, Some(&ip), Some("KEY_RATE_LIMITED"), true)
                        .await;
                    return problem_response(
                        StatusCode::TOO_MANY_REQUESTS,
                        "KEY_RATE_LIMITED",
                        "Kuota Kunci Terlampaui",
                        &format!(
                            "Batas laju kunci ({rate_limit_per_min}/menit) terlampaui. Coba lagi dalam {} detik.",
                            rl.retry_after_secs
                        ),
                        &path,
                    )
                    .with_header("x-ratelimit-limit", rl.limit.to_string())
                    .with_header("x-ratelimit-remaining", "0")
                    .with_header("x-ratelimit-reset", rl.reset_epoch_secs.to_string())
                    .with_header("retry-after", rl.retry_after_secs.to_string());
                }

                if !scope_allows_request(&scopes, &method, &path) {
                    store
                        .record_api_key_event(&key_id, Some(&ip), Some("INSUFFICIENT_SCOPE"), false)
                        .await;
                    return problem_response(
                        StatusCode::FORBIDDEN,
                        "INSUFFICIENT_SCOPE",
                        "Izin Cakupan Tidak Mencukupi",
                        "Cakupan (scope) API key Anda tidak mengizinkan operasi/endpoint ini. Atur atau buat kunci dengan cakupan yang sesuai di /akun.",
                        &path,
                    );
                }

                let mut resp = next.run(request).await;
                if status == "rotating" {
                    let warn_val = format!(
                        "rotating; grace_until={}",
                        grace_until.unwrap_or_else(|| "unknown".into())
                    );
                    resp = resp.with_header("x-sin-key-warning", warn_val);
                }
                resp = resp
                    .with_header("x-ratelimit-limit", rl.limit.to_string())
                    .with_header("x-ratelimit-remaining", rl.remaining.to_string())
                    .with_header("x-ratelimit-reset", rl.reset_epoch_secs.to_string());
                let err_code = if resp.status().is_client_error() || resp.status().is_server_error() {
                    Some(format!("HTTP_{}", resp.status().as_u16()))
                } else {
                    None
                };
                store
                    .record_api_key_event(&key_id, Some(&ip), err_code.as_deref(), false)
                    .await;
                return resp;
            }
            ApiKeyVerification::InvalidChecksum => {
                return problem_response(
                    StatusCode::UNAUTHORIZED,
                    "INVALID_KEY_CHECKSUM",
                    "Checksum API Key Tidak Valid",
                    "Struktur API key rusak atau salah ketik (checksum CRC32 gagal). Periksa di panel Diagnostik pada /akun.",
                    &path,
                );
            }
            ApiKeyVerification::AccountSuspended => {
                return problem_response(
                    StatusCode::FORBIDDEN,
                    "ACCOUNT_SUSPENDED",
                    "Akun Pemilik Ditangguhkan",
                    "Akun pemilik API key ini sedang ditangguhkan atau tidak aktif. Ajukan banding di /akun.",
                    &path,
                );
            }
            ApiKeyVerification::Revoked => {
                return problem_response(
                    StatusCode::FORBIDDEN,
                    "REVOKED_API_KEY",
                    "API Key Dicabut",
                    "API key ini sudah dicabut; buat kunci baru melalui /akun atau /api-docs.",
                    &path,
                );
            }
            ApiKeyVerification::Expired => {
                return problem_response(
                    StatusCode::UNAUTHORIZED,
                    "EXPIRED_API_KEY",
                    "API Key Kedaluwarsa",
                    "Masa berlaku API key atau jendela rotasi telah berakhir; rotasi atau buat kunci baru di /akun.",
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
        "API key tidak dikenali; periksa header `X-API-Key` atau `Authorization: Bearer`, atau buat kunci baru di /akun.",
        &path,
    )
}
