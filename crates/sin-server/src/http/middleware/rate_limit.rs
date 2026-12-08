use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;
use sin_core::{TieredRateLimiter, sha256_hex};

fn env_u32(name: &str, default: u32) -> u32 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(default)
}

fn caller_fingerprint(request: &Request) -> String {
    if let Some(tok) = request
        .bearer_token()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| request.header("x-api-key").map(str::trim).filter(|s| !s.is_empty()))
    {
        let digest = sha256_hex(tok.as_bytes());
        return format!("key:{}", &digest[..16]);
    }
    let ip = request
        .header("x-forwarded-for")
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| request.header("x-real-ip").map(str::trim).filter(|s| !s.is_empty()))
        .unwrap_or("anon");
    format!("ip:{ip}")
}

/// Tiered API rate limiter (`old-coder-api` Gate 6):
/// - Read endpoints (`GET`/`HEAD`): default 300 req/min (`SIN_RATE_LIMIT_READ_PER_MIN`)
/// - Mutating/expensive endpoints (`POST`/`PATCH`/`PUT`/`DELETE`): default 30 req/min (`SIN_RATE_LIMIT_WRITE_PER_MIN`)
/// Emits `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`, and `Retry-After` on `429`.
#[middleware]
pub async fn enforce_rate_limit(request: Request, next: Next) -> Response {
    let method = request.method().as_str();
    let is_write = !matches!(method, "GET" | "HEAD" | "OPTIONS");
    let (tier_name, limit) = if is_write {
        ("write", env_u32("SIN_RATE_LIMIT_WRITE_PER_MIN", 30))
    } else {
        ("read", env_u32("SIN_RATE_LIMIT_READ_PER_MIN", 300))
    };

    let bucket_key = format!("{}:{tier_name}", caller_fingerprint(&request));
    let decision = TieredRateLimiter::global().check(&bucket_key, limit);

    if !decision.allowed {
        return Response::new((
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({
                "error": true,
                "error_code": "RATE_LIMITED",
                "message": format!(
                    "Batas permintaan API ({limit}/menit untuk kelas `{tier_name}`) terlampaui. Coba lagi setelah {} detik.",
                    decision.retry_after_secs
                ),
                "retry_after_seconds": decision.retry_after_secs,
            })),
        ))
        .with_header("x-ratelimit-limit", decision.limit.to_string())
        .with_header("x-ratelimit-remaining", "0")
        .with_header("x-ratelimit-reset", decision.reset_epoch_secs.to_string())
        .with_header("retry-after", decision.retry_after_secs.to_string());
    }

    next.run(request)
        .await
        .with_header("x-ratelimit-limit", decision.limit.to_string())
        .with_header("x-ratelimit-remaining", decision.remaining.to_string())
        .with_header("x-ratelimit-reset", decision.reset_epoch_secs.to_string())
}
