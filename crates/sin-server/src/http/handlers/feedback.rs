use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use laravel::container::Inject;
use laravel::prelude::*;
use serde_json::{Value, json};
use sin_core::{
    InsightFeedbackFilter, InsightFeedbackInput, InsightFeedbackResolveInput, SinError,
};

use crate::services::SinRuntime;

type ApiResponse = (StatusCode, Json<Value>);

const RATE_LIMIT_WINDOW: Duration = Duration::from_secs(15 * 60);
const RATE_LIMIT_MAX_REQUESTS: usize = 25;

static FEEDBACK_RATE_LIMITER: OnceLock<Mutex<HashMap<String, Vec<Instant>>>> = OnceLock::new();

fn check_rate_limit(client_key: &str) -> Result<(), ApiResponse> {
    let limiter = FEEDBACK_RATE_LIMITER.get_or_init(|| Mutex::new(HashMap::new()));
    let Ok(mut map) = limiter.lock() else {
        return Ok(());
    };
    let now = Instant::now();
    let entries = map.entry(client_key.to_string()).or_default();
    entries.retain(|ts| now.duration_since(*ts) < RATE_LIMIT_WINDOW);
    if entries.len() >= RATE_LIMIT_MAX_REQUESTS {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({
                "error": true,
                "message": "Terlalu banyak kiriman masukan dalam 15 menit terakhir. Silakan coba beberapa saat lagi.",
            })),
        ));
    }
    entries.push(now);
    Ok(())
}

fn error_response(err: SinError) -> ApiResponse {
    let status = match &err {
        SinError::Validation(_) => StatusCode::BAD_REQUEST,
        SinError::NotFound(_) => StatusCode::NOT_FOUND,
        SinError::PolicyBlocked(_) => StatusCode::FORBIDDEN,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (
        status,
        Json(json!({
            "error": true,
            "exit_code": err.exit_code(),
            "message": err.to_string(),
        })),
    )
}

#[laravel::query]
#[derive(Debug)]
pub struct FeedbackListQueryParams {
    pub slug: Option<String>,
    pub status: Option<String>,
    pub limit: Option<i64>,
}

/// POST /api/v1/public/feedback (public, rate-limited, EA-02 PII-guarded, zero login friction)
pub async fn store_public_feedback(runtime: Inject<SinRuntime>, request: Request) -> ApiResponse {
    let client_ip = request
        .header("x-forwarded-for")
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| request.header("x-real-ip").map(str::trim))
        .unwrap_or("unknown");

    if let Err(resp) = check_rate_limit(client_ip) {
        return resp;
    }

    let Some(raw) = request.content() else {
        return error_response(SinError::Validation(
            "body JSON wajib dikirim untuk masukan artikel".into(),
        ));
    };

    let input: InsightFeedbackInput = match serde_json::from_slice(raw) {
        Ok(val) => val,
        Err(e) => {
            return error_response(SinError::Validation(format!(
                "format JSON masukan tidak valid: {e}"
            )));
        }
    };

    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return error_response(err),
    };

    match store.record_insight_feedback(&input).await {
        Ok(saved) => (StatusCode::CREATED, Json(json!(saved))),
        Err(err) => error_response(err),
    }
}

/// GET /api/v1/feedback?slug=...&status=open|resolved|all&limit=50 (API-key protected for CLI & agents)
pub async fn list_feedback(
    runtime: Inject<SinRuntime>,
    Query(params): Query<FeedbackListQueryParams>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return error_response(err),
    };
    let filter = InsightFeedbackFilter {
        slug: params.slug,
        status: params.status,
        limit: params.limit,
    };
    match store.list_insight_feedback(&filter).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => error_response(err),
    }
}

/// PATCH /api/v1/feedback/{feedback_id} (API-key protected for CLI `sin feedback resolve`)
pub async fn resolve_feedback(
    runtime: Inject<SinRuntime>,
    Params(feedback_id): Params<String>,
    request: Request,
) -> ApiResponse {
    let input: InsightFeedbackResolveInput = match request.content() {
        Some(raw) if !raw.is_empty() => match serde_json::from_slice(raw) {
            Ok(val) => val,
            Err(e) => {
                return error_response(SinError::Validation(format!(
                    "payload pembaruan masukan tidak valid: {e}"
                )));
            }
        },
        _ => InsightFeedbackResolveInput::default(),
    };

    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return error_response(err),
    };
    match store.resolve_insight_feedback(&feedback_id, &input).await {
        Ok(updated) => (StatusCode::OK, Json(json!(updated))),
        Err(err) => error_response(err),
    }
}
