use laravel::container::Inject;
use laravel::http::Request;
use laravel::prelude::*;
use serde_json::{Value, json};
use sin_core::{
    DocumentListFilter, GovernanceTier, IndicatorListFilter, SinError,
};

use crate::services::SinRuntime;

type ApiResponse = (StatusCode, Json<Value>);

fn sin_error_response(err: SinError) -> ApiResponse {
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

/// Build a proxy-safe relative `next_page` path preserving all existing query parameters and updating `cursor`.
pub fn build_next_page_url(request: &Request, next_cursor: &str) -> String {
    let path = request.path();
    let mut kept: Vec<String> = request
        .uri()
        .query()
        .unwrap_or("")
        .split('&')
        .filter(|pair| !pair.is_empty())
        .filter(|pair| {
            let key = pair.split('=').next().unwrap_or("");
            key != "cursor"
        })
        .map(ToOwned::to_owned)
        .collect();
    kept.push(format!("cursor={next_cursor}"));
    format!("{path}?{}", kept.join("&"))
}

/// Parse and strictly validate comma-separated `?include=` tokens (`old-coder-api` Gate 8).
fn parse_includes(raw: Option<&str>, allowed: &[&str]) -> Result<Vec<String>, SinError> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for part in s.split(',') {
        let token = part.trim().to_ascii_lowercase();
        if token.is_empty() {
            continue;
        }
        if !allowed.iter().any(|a| *a == token) {
            return Err(SinError::Validation(format!(
                "nilai parameter `include` tidak dikenal: `{token}` (diizinkan: {})",
                allowed.join(", ")
            )));
        }
        if !out.contains(&token) {
            out.push(token);
        }
    }
    Ok(out)
}

fn parse_optional_tier(raw: Option<&str>) -> Result<Option<GovernanceTier>, SinError> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        Some(v) => Ok(Some(GovernanceTier::parse(v)?)),
        None => Ok(None),
    }
}

#[laravel::query]
pub struct IndicatorListQueryParams {
    pub q: Option<String>,
    pub prefix: Option<String>,
    pub area: Option<String>,
    pub tier: Option<String>,
    pub collector: Option<String>,
    pub unit: Option<String>,
    /// Optional expensive fields (`include=stats`). Off by default for constant-cost reads.
    pub include: Option<String>,
    #[default = 50]
    pub limit: i64,
    pub cursor: Option<String>,
}

#[laravel::query]
pub struct IndicatorDetailQueryParams {
    /// Optional expensive fields (`include=sample`). Off by default.
    pub include: Option<String>,
}

#[laravel::query]
pub struct DocumentListQueryParams {
    pub q: Option<String>,
    pub doc_type: Option<String>,
    pub tier: Option<String>,
    pub area: Option<String>,
    pub collector: Option<String>,
    #[default = 50]
    pub limit: i64,
    pub cursor: Option<String>,
}

#[laravel::query]
pub struct DocumentDetailQueryParams {
    /// Optional expensive fields (`include=chunks`). Off by default.
    pub include: Option<String>,
    #[default = 50]
    pub chunk_limit: i64,
    pub chunk_cursor: Option<String>,
}

#[laravel::query]
pub struct CodelistQueryParams {
    pub codelist: Option<String>,
    pub q: Option<String>,
    #[default = 100]
    pub limit: i64,
    pub cursor: Option<String>,
}

#[laravel::query]
pub struct ActivityQueryParams {
    pub tier: Option<String>,
    pub collector: Option<String>,
    pub q: Option<String>,
    #[default = 100]
    pub limit: i64,
    pub cursor: Option<String>,
}

#[laravel::query]
pub struct ActorQueryParams {
    pub tier: Option<String>,
    pub role: Option<String>,
    pub q: Option<String>,
    #[default = 100]
    pub limit: i64,
    pub cursor: Option<String>,
}

#[laravel::query]
pub struct RunListQueryParams {
    pub status: Option<String>,
    pub collector: Option<String>,
    pub activity: Option<String>,
    #[default = 50]
    pub limit: i64,
    pub cursor: Option<String>,
}

#[laravel::query]
pub struct ArtifactListQueryParams {
    pub activity: Option<String>,
    pub collector: Option<String>,
    pub format: Option<String>,
    #[default = 50]
    pub limit: i64,
    pub cursor: Option<String>,
}

/// GET /api/v1/indicators
pub async fn list_indicators(
    runtime: Inject<SinRuntime>,
    Query(params): Query<IndicatorListQueryParams>,
    request: Request,
) -> ApiResponse {
    let tier = match parse_optional_tier(params.tier.as_deref()) {
        Ok(t) => t,
        Err(e) => return sin_error_response(e),
    };
    let includes = match parse_includes(params.include.as_deref(), &["stats"]) {
        Ok(v) => v,
        Err(e) => return sin_error_response(e),
    };
    let filter = IndicatorListFilter {
        q: params.q,
        prefix: params.prefix,
        area: params.area,
        tier,
        collector: params.collector,
        unit: params.unit,
        include_stats: includes.iter().any(|x| x == "stats"),
        limit: params.limit.clamp(1, 200),
        cursor: params.cursor,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.list_indicators(&filter).await {
        Ok(mut res) => {
            if let Some(ref cur) = res.next_cursor {
                res.next_page = Some(build_next_page_url(&request, cur));
            }
            (StatusCode::OK, Json(json!(res)))
        }
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/indicators/{indicator_id}
pub async fn show_indicator(
    runtime: Inject<SinRuntime>,
    Params(indicator_id): Params<String>,
    Query(params): Query<IndicatorDetailQueryParams>,
) -> ApiResponse {
    let includes = match parse_includes(params.include.as_deref(), &["sample"]) {
        Ok(v) => v,
        Err(e) => return sin_error_response(e),
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .get_indicator_detail(&indicator_id, includes.iter().any(|x| x == "sample"))
        .await
    {
        Ok(detail) => (StatusCode::OK, Json(json!(detail))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/documents
pub async fn list_documents(
    runtime: Inject<SinRuntime>,
    Query(params): Query<DocumentListQueryParams>,
    request: Request,
) -> ApiResponse {
    let tier = match parse_optional_tier(params.tier.as_deref()) {
        Ok(t) => t,
        Err(e) => return sin_error_response(e),
    };
    let filter = DocumentListFilter {
        q: params.q,
        doc_type: params.doc_type,
        tier,
        area: params.area,
        collector: params.collector,
        limit: params.limit.clamp(1, 200),
        cursor: params.cursor,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.list_documents(&filter).await {
        Ok(mut res) => {
            if let Some(ref cur) = res.next_cursor {
                res.next_page = Some(build_next_page_url(&request, cur));
            }
            (StatusCode::OK, Json(json!(res)))
        }
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/documents/{doc_id}
pub async fn show_document(
    runtime: Inject<SinRuntime>,
    Params(doc_id): Params<String>,
    Query(params): Query<DocumentDetailQueryParams>,
) -> ApiResponse {
    let includes = match parse_includes(params.include.as_deref(), &["chunks"]) {
        Ok(v) => v,
        Err(e) => return sin_error_response(e),
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .get_document_detail(
            &doc_id,
            includes.iter().any(|x| x == "chunks"),
            params.chunk_limit.clamp(1, 200),
            params.chunk_cursor.as_deref(),
        )
        .await
    {
        Ok(detail) => (StatusCode::OK, Json(json!(detail))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/codelists
pub async fn list_codelists(
    runtime: Inject<SinRuntime>,
    Query(params): Query<CodelistQueryParams>,
    request: Request,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .list_codelists(
            params.codelist.as_deref(),
            params.q.as_deref(),
            params.limit.clamp(1, 500),
            params.cursor.as_deref(),
        )
        .await
    {
        Ok(mut res) => {
            if let Some(ref cur) = res.next_cursor {
                res.next_page = Some(build_next_page_url(&request, cur));
            }
            (StatusCode::OK, Json(json!(res)))
        }
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/activities
pub async fn list_activities(
    runtime: Inject<SinRuntime>,
    Query(params): Query<ActivityQueryParams>,
    request: Request,
) -> ApiResponse {
    let tier = match parse_optional_tier(params.tier.as_deref()) {
        Ok(t) => t,
        Err(e) => return sin_error_response(e),
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .list_activities(
            tier,
            params.collector.as_deref(),
            params.q.as_deref(),
            params.limit.clamp(1, 200),
            params.cursor.as_deref(),
        )
        .await
    {
        Ok(mut res) => {
            if let Some(ref cur) = res.next_cursor {
                res.next_page = Some(build_next_page_url(&request, cur));
            }
            (StatusCode::OK, Json(json!(res)))
        }
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/actors
pub async fn list_actors(
    runtime: Inject<SinRuntime>,
    Query(params): Query<ActorQueryParams>,
    request: Request,
) -> ApiResponse {
    let tier = match parse_optional_tier(params.tier.as_deref()) {
        Ok(t) => t,
        Err(e) => return sin_error_response(e),
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .list_actors(
            tier,
            params.role.as_deref(),
            params.q.as_deref(),
            params.limit.clamp(1, 200),
            params.cursor.as_deref(),
        )
        .await
    {
        Ok(mut res) => {
            if let Some(ref cur) = res.next_cursor {
                res.next_page = Some(build_next_page_url(&request, cur));
            }
            (StatusCode::OK, Json(json!(res)))
        }
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/runs
pub async fn list_runs(
    runtime: Inject<SinRuntime>,
    Query(params): Query<RunListQueryParams>,
    request: Request,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .list_runs(
            params.status.as_deref(),
            params.collector.as_deref(),
            params.activity.as_deref(),
            params.limit.clamp(1, 200),
            params.cursor.as_deref(),
        )
        .await
    {
        Ok(mut res) => {
            if let Some(ref cur) = res.next_cursor {
                res.next_page = Some(build_next_page_url(&request, cur));
            }
            (StatusCode::OK, Json(json!(res)))
        }
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/artifacts
pub async fn list_artifacts(
    runtime: Inject<SinRuntime>,
    Query(params): Query<ArtifactListQueryParams>,
    request: Request,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .list_artifacts(
            params.activity.as_deref(),
            params.collector.as_deref(),
            params.format.as_deref(),
            params.limit.clamp(1, 200),
            params.cursor.as_deref(),
        )
        .await
    {
        Ok(mut res) => {
            if let Some(ref cur) = res.next_cursor {
                res.next_page = Some(build_next_page_url(&request, cur));
            }
            (StatusCode::OK, Json(json!(res)))
        }
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/artifacts/{artifact_id}
pub async fn show_artifact(
    runtime: Inject<SinRuntime>,
    Params(artifact_id): Params<String>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.get_artifact_detail(&artifact_id).await {
        Ok(art) => (StatusCode::OK, Json(json!(art))),
        Err(err) => sin_error_response(err),
    }
}
