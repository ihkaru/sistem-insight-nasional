use laravel::config::Section;
use laravel::container::Inject;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use sin_core::{
    CalendarQuery, CentralStore, DeckReactionInput, DiversityFocus, EntityLinkInput,
    ExecutorFilter, GovernanceTier, QueryFilter, SinError, SourceFormat, TimelineQuery, TodoQuery,
    analyze_data_diversity, load_calm_portal_report, load_epss_governance_report,
    load_growth_quality_report_live, load_mempawah_macro_targets_live,
    load_policy_brief_report_live, load_welfare_dashboard_report_live, query_calendar,
    query_timeline, query_todos,
};

use crate::http::handlers::data_api::build_next_page_url;
use crate::http::middleware::{SinAuthConfig, run_idempotent};
use crate::jobs::{IngestKind, IngestSourceJob};
use crate::services::SinRuntime;
use crate::services::editorial::{build_catalog_cards, load_compiled_article};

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

#[laravel::query]
pub struct TodoQueryParams {
    pub executor: Option<String>,
    #[default]
    pub ready: bool,
    pub wave: Option<String>,
    pub priority_tier: Option<String>,
    pub role: Option<String>,
    #[default]
    pub include_done: bool,
    #[default]
    pub include_deferred: bool,
}

#[laravel::query]
pub struct CalendarQueryParams {
    pub role: Option<String>,
    pub category: Option<String>,
    pub verification: Option<String>,
    pub window: Option<String>,
    #[default]
    pub needs_confirmation: bool,
}

#[laravel::query]
pub struct TimelineQueryParams {
    pub role: Option<String>,
    pub source: Option<String>,
    pub label: Option<String>,
    #[default]
    pub include_done: bool,
    #[default]
    pub needs_confirmation: bool,
    pub as_of: Option<String>,
}

#[laravel::query]
pub struct ObservationQueryParams {
    pub indicator: Option<String>,
    pub prefix: Option<String>,
    pub q: Option<String>,
    pub area: Option<String>,
    pub tier: Option<String>,
    pub period: Option<String>,
    pub period_from: Option<String>,
    pub period_to: Option<String>,
    pub collector: Option<String>,
    pub activity: Option<String>,
    pub run_id: Option<String>,
    pub status: Option<String>,
    pub dim_json: Option<String>,
    pub attr_json: Option<String>,
    pub facet_json: Option<String>,
    pub as_of: Option<String>,
    #[default]
    pub include_history: bool,
    #[default]
    pub exclude_flagged: bool,
    pub flag: Option<String>,
    pub cursor: Option<String>,
    #[default = 100]
    pub limit: i64,
    #[default = true]
    pub with_context: bool,
    #[default = true]
    pub with_quality: bool,
    /// Set `format=csv` (or `Accept: text/csv`) to download RFC 4180 CSV directly
    pub format: Option<String>,
}

#[laravel::query]
pub struct ContextQueryParams {
    pub indicator: Option<String>,
    pub area: Option<String>,
    #[default = 100]
    pub limit: i64,
}

#[laravel::query]
pub struct JurisdictionQueryParams {
    pub area: Option<String>,
    #[default = 100]
    pub limit: i64,
}

#[laravel::query]
pub struct QualityQueryParams {
    pub collector: Option<String>,
    pub epss: Option<String>,
}

#[laravel::query]
pub struct SearchQueryParams {
    pub q: Option<String>,
    pub tier: Option<String>,
    #[default = 20]
    pub limit: i64,
}

#[laravel::query]
pub struct GraphQueryParams {
    pub node: Option<String>,
    pub relation: Option<String>,
    #[default = 50]
    pub limit: i64,
}

#[laravel::query]
pub struct GeoQueryParams {
    pub parent: Option<String>,
    pub tier: Option<String>,
    #[default = 100]
    pub limit: i64,
}

#[laravel::query]
pub struct DiversityQueryParams {
    pub focus: Option<String>,
    #[default = true]
    pub with_db: bool,
}

#[laravel::query]
pub struct AnomaliesQueryParams {
    pub flag: Option<String>,
    pub area: Option<String>,
    pub indicator: Option<String>,
    #[default = 50]
    pub limit: i64,
}

#[derive(Debug, Deserialize)]
pub struct DispatchIngestPayload {
    pub kind: IngestKind,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub format: Option<SourceFormat>,
    #[serde(default)]
    pub activity_id: Option<String>,
    #[serde(default)]
    pub activity_name: Option<String>,
    #[serde(default)]
    pub collector_entity_id: Option<String>,
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub ref_area_code: Option<String>,
    #[serde(default)]
    pub indicator_id: Option<String>,
    #[serde(default)]
    pub indicator_name: Option<String>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub executor_mode: Option<String>,
    #[serde(default)]
    pub dry_run: bool,
    /// Set `async_mode: true` to enqueue onto `laravel::queue` (`queue:work`), or `false` to execute immediately.
    #[serde(default)]
    pub async_mode: bool,
}

/// GET /api/v1/health
pub async fn health(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "sin-server",
        "framework": "laravel-rust",
        "framework_version": laravel::VERSION,
        "database_driver": runtime.database_driver,
        "storage_engine": "postgresql-16-unified-v2",
        "capabilities": [
            "sdmx-jsonb-gin",
            "bitemporal-as-of",
            "survey-uncertainty-rse-ci",
            "geo-temporal",
            "fulltext-tsvector",
            "entity-graph",
            "w3c-prov-o",
            "agent-ready-doctor",
            "universal-keyset-pagination",
            "tiered-rate-limiting",
            "idempotency-key",
            "openapi-3.1"
        ],
        "openapi_url": "/api/v1/openapi.json",
        "auth_required": auth.is_enabled(),
        "privacy_zone": "zona-2-agregat-tanpa-bnba",
    }))
}

/// GET /api/v1/taxonomy — Public SSoT portal roles, filter taxonomies, and verdicts
pub async fn taxonomy() -> Json<Value> {
    Json(json!(sin_core::canonical_taxonomies()))
}

/// GET /api/v1/architecture — Public FINOS CALM SSoT models, flows, controls, and diagram URLs
pub async fn architecture(runtime: Inject<SinRuntime>) -> ApiResponse {
    match load_calm_portal_report(&runtime.repo_root) {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/governance — NIST OSCAL 1.1.3 38-Indicator EPSS x UU 28/2026 x Budget Gate Evaluator
pub async fn governance(runtime: Inject<SinRuntime>) -> ApiResponse {
    match load_epss_governance_report(&runtime.repo_root) {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/growth-quality — Public Pemantau Kualitas Pertumbuhan Ekonomi (PostgreSQL-First: Indonesia Nasional & Mempawah)
pub async fn growth_quality(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = runtime.store().await.ok();
    match load_growth_quality_report_live(&runtime.repo_root, store).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/welfare — Public Dashboard 5+1 Kesejahteraan Warga SSoT JSON (live PG SP2KP overlay)
pub async fn welfare(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = runtime.store().await.ok();
    match load_welfare_dashboard_report_live(&runtime.repo_root, store).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/policy-brief — Public Decision-First Policy Prescriptions & 9-Slide Deck JSON (PostgreSQL-First)
pub async fn policy_brief(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = runtime.store().await.ok();
    match load_policy_brief_report_live(&runtime.repo_root, store).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/macro-targets — Mempawah 6-Indicator Macro Target Trajectory (2015–2030, PostgreSQL-First)
pub async fn macro_targets(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = runtime.store().await.ok();
    match load_mempawah_macro_targets_live(&runtime.repo_root, store).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/articles — Full Catalog of Curated Statistical Articles & Presentation Decks
pub async fn articles_list(runtime: Inject<SinRuntime>) -> ApiResponse {
    let counts = match runtime.store().await {
        Ok(st) => st.feedback_counts_by_slug().await.unwrap_or_default(),
        Err(_) => std::collections::HashMap::new(),
    };
    let items = build_catalog_cards(&runtime.repo_root, &counts);
    (
        StatusCode::OK,
        Json(json!({
            "count": items.len(),
            "items": items,
        })),
    )
}

/// GET /api/v1/articles/{slug} — Compiled Article with Charts, ToC, Structured Sections & Slides
pub async fn article_show(
    runtime: Inject<SinRuntime>,
    Params(slug): Params<String>,
) -> ApiResponse {
    let counts = match runtime.store().await {
        Ok(st) => st.feedback_counts_by_slug().await.unwrap_or_default(),
        Err(_) => std::collections::HashMap::new(),
    };
    let count = *counts.get(&slug).unwrap_or(&0);
    match load_compiled_article(&runtime.repo_root, &slug, count) {
        Some(compiled) => (StatusCode::OK, Json(json!(compiled))),
        None => sin_error_response(SinError::NotFound(format!(
            "artikel `{slug}` tidak ditemukan di katalog editorial"
        ))),
    }
}

/// GET /api/v1/contexts — EA-04 Qualitative Expert Contexts paired with statistical series
pub async fn contexts_list(
    runtime: Inject<SinRuntime>,
    Query(params): Query<ContextQueryParams>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .list_expert_contexts(params.indicator.as_deref(), params.area.as_deref(), params.limit)
        .await
    {
        Ok(items) => (StatusCode::OK, Json(json!({ "count": items.len(), "items": items }))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/jurisdictions — Bitemporal Satker <-> Wilayah Authority Jurisdictions
pub async fn jurisdictions_list(
    runtime: Inject<SinRuntime>,
    Query(params): Query<JurisdictionQueryParams>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .list_authority_jurisdictions(params.area.as_deref(), params.limit)
        .await
    {
        Ok(items) => (StatusCode::OK, Json(json!({ "count": items.len(), "items": items }))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/todos
pub async fn todos(
    runtime: Inject<SinRuntime>,
    Query(params): Query<TodoQueryParams>,
) -> ApiResponse {
    let executor = match params.executor.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match ExecutorFilter::parse(raw) {
            Ok(val) => val,
            Err(e) => return sin_error_response(e),
        },
        _ => ExecutorFilter::All,
    };

    let query = TodoQuery {
        executor,
        ready_only: params.ready,
        wave: params.wave,
        priority_tier: params.priority_tier,
        role: params.role,
        include_done: params.include_done,
        include_deferred: params.include_deferred,
    };

    match query_todos(&runtime.repo_root, &query) {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/calendar
pub async fn calendar(
    runtime: Inject<SinRuntime>,
    Query(params): Query<CalendarQueryParams>,
) -> ApiResponse {
    let query = CalendarQuery {
        role: params.role,
        category: params.category,
        verification: params.verification,
        window: params.window,
        needs_confirmation_only: params.needs_confirmation,
    };

    match query_calendar(&runtime.repo_root, &query) {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/timeline
pub async fn timeline(
    runtime: Inject<SinRuntime>,
    Query(params): Query<TimelineQueryParams>,
) -> ApiResponse {
    let query = TimelineQuery {
        role: params.role,
        source: params.source,
        label: params.label,
        include_done: params.include_done,
        needs_confirmation_only: params.needs_confirmation,
        as_of: params.as_of,
    };

    match query_timeline(&runtime.repo_root, &query) {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/observations — Supports JSON (default) and RFC 4180 CSV (`?format=csv` or `Accept: text/csv`)
pub async fn observations(
    runtime: Inject<SinRuntime>,
    Query(params): Query<ObservationQueryParams>,
    request: Request,
) -> laravel::http::Response {
    let wants_csv = params
        .format
        .as_deref()
        .is_some_and(|f| f.eq_ignore_ascii_case("csv"))
        || request
            .header("accept")
            .is_some_and(|a| a.to_ascii_lowercase().contains("text/csv"));

    let tier = match params.tier.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match GovernanceTier::parse(raw) {
            Ok(t) => Some(t),
            Err(e) => return sin_error_response(e).into_response(),
        },
        _ => None,
    };

    let dimension_filter = match params.dim_json.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match serde_json::from_str::<Value>(raw) {
            Ok(v) if v.is_object() => Some(v),
            Ok(_) => {
                return sin_error_response(SinError::Validation(
                    "parameter `dim_json` harus berupa objek JSON (mis. {\"komoditas\":\"Padi\"})".into(),
                ))
                .into_response();
            }
            Err(e) => {
                return sin_error_response(SinError::Validation(format!(
                    "parameter `dim_json` bukan JSON valid: {e}"
                )))
                .into_response();
            }
        },
        _ => None,
    };

    let attribute_filter = match params.attr_json.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match serde_json::from_str::<Value>(raw) {
            Ok(v) if v.is_object() => Some(v),
            Ok(_) => {
                return sin_error_response(SinError::Validation(
                    "parameter `attr_json` harus berupa objek JSON".into(),
                ))
                .into_response();
            }
            Err(e) => {
                return sin_error_response(SinError::Validation(format!(
                    "parameter `attr_json` bukan JSON valid: {e}"
                )))
                .into_response();
            }
        },
        _ => None,
    };

    let facet_filter = match params.facet_json.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match serde_json::from_str::<Value>(raw) {
            Ok(v) if v.is_object() => Some(v),
            Ok(_) => {
                return sin_error_response(SinError::Validation(
                    "parameter `facet_json` harus berupa objek JSON".into(),
                ))
                .into_response();
            }
            Err(e) => {
                return sin_error_response(SinError::Validation(format!(
                    "parameter `facet_json` bukan JSON valid: {e}"
                )))
                .into_response();
            }
        },
        _ => None,
    };

    let filter = QueryFilter {
        indicator_id: params.indicator,
        indicator_prefix: params.prefix,
        search_q: params.q,
        ref_area_code: params.area,
        ref_area_tier: tier,
        time_period: params.period,
        period_from: params.period_from,
        period_to: params.period_to,
        collector_entity_id: params.collector,
        activity_id: params.activity,
        run_id: params.run_id,
        obs_status: params.status,
        dimension_filter,
        attribute_filter,
        facet_filter,
        as_of: params.as_of,
        include_history: params.include_history,
        exclude_flagged: params.exclude_flagged,
        quality_flag: params.flag,
        cursor: params.cursor,
        limit: params.limit.clamp(1, 500),
        with_context: params.with_context,
        with_quality: params.with_quality,
    };

    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err).into_response(),
    };
    match store.query_observations(&filter).await {
        Ok(mut result) => {
            if wants_csv {
                match CentralStore::format_observations_csv(&result.observations) {
                    Ok(csv_body) => {
                        let mut resp = laravel::http::Response::new((StatusCode::OK, csv_body))
                            .with_header("content-type", "text/csv; charset=utf-8")
                            .with_header(
                                "content-disposition",
                                "attachment; filename=\"sin-observations.csv\"",
                            );
                        if let Some(ref cur) = result.next_cursor {
                            resp = resp.with_header("x-next-cursor", cur.clone());
                        }
                        return resp;
                    }
                    Err(err) => return sin_error_response(err).into_response(),
                }
            }
            if let Some(ref cur) = result.next_cursor {
                result.next_page = Some(build_next_page_url(&request, cur));
            }
            (StatusCode::OK, Json(json!(result))).into_response()
        }
        Err(err) => sin_error_response(err).into_response(),
    }
}

/// GET /api/v1/trace/{obs_id}
pub async fn trace(runtime: Inject<SinRuntime>, Params(obs_id): Params<String>) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.trace_observation(&obs_id).await {
        Ok(trace) => (StatusCode::OK, Json(json!(trace))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/quality
pub async fn quality(
    runtime: Inject<SinRuntime>,
    Query(params): Query<QualityQueryParams>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .quality_report(params.collector.as_deref(), params.epss.as_deref())
        .await
    {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// POST /api/v1/ingest/dispatch (supports optional `Idempotency-Key` header)
pub async fn dispatch_ingest(runtime: Inject<SinRuntime>, request: Request) -> laravel::http::Response {
    run_idempotent(&request, "ingest_dispatch", || async {
        let raw = match request.content() {
            Some(text) => text,
            None => {
                return sin_error_response(SinError::Validation(
                    "body JSON wajib dikirim untuk /api/v1/ingest/dispatch".into(),
                ));
            }
        };
        let payload: DispatchIngestPayload = match serde_json::from_slice(raw) {
            Ok(val) => val,
            Err(e) => {
                return sin_error_response(SinError::Validation(format!(
                    "payload JSON tidak valid: {e}"
                )));
            }
        };

        let tier = match payload.tier.as_deref() {
            Some(raw_tier) if !raw_tier.trim().is_empty() => match GovernanceTier::parse(raw_tier) {
                Ok(t) => t,
                Err(e) => return sin_error_response(e),
            },
            _ => GovernanceTier::Kabkot,
        };

        let base = IngestSourceJob::snapshot();
        let job = IngestSourceJob {
            kind: payload.kind,
            source: payload.source,
            format: payload.format,
            activity_id: payload.activity_id.unwrap_or(base.activity_id),
            activity_name: payload.activity_name.unwrap_or(base.activity_name),
            collector_entity_id: payload
                .collector_entity_id
                .unwrap_or(base.collector_entity_id),
            tier,
            ref_area_code: payload.ref_area_code.unwrap_or(base.ref_area_code),
            indicator_id: payload.indicator_id.unwrap_or(base.indicator_id),
            indicator_name: payload.indicator_name.unwrap_or(base.indicator_name),
            unit: payload.unit.unwrap_or(base.unit),
            executor_mode: payload.executor_mode.unwrap_or_else(|| "api_hybrid".into()),
            dry_run: payload.dry_run,
        };

        if payload.async_mode {
            match job.dispatch().await {
                Ok(job_id) => (
                    StatusCode::ACCEPTED,
                    Json(json!({
                        "queued": true,
                        "queue": "ingest",
                        "job_id": job_id.to_string(),
                    })),
                ),
                Err(err) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({
                        "error": true,
                        "message": format!("gagal mendorong job ke antrean: {err}"),
                    })),
                ),
            }
        } else {
            match job.execute(&runtime).await {
                Ok(report) => (StatusCode::OK, Json(json!(report))),
                Err(err) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({
                        "error": true,
                        "message": err.to_string(),
                    })),
                ),
            }
        }
    })
    .await
}

/// GET /api/v1/deck/reactions
pub async fn list_deck_reactions(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.list_deck_reactions().await {
        Ok(items) => (
            StatusCode::OK,
            Json(json!({
                "count": items.len(),
                "reactions": items,
            })),
        ),
        Err(err) => sin_error_response(err),
    }
}

/// POST /api/v1/deck/reactions (supports optional `Idempotency-Key` header)
pub async fn store_deck_reaction(
    runtime: Inject<SinRuntime>,
    request: Request,
) -> laravel::http::Response {
    run_idempotent(&request, "deck_reactions", || async {
        let raw = match request.content() {
            Some(text) => text,
            None => {
                return sin_error_response(SinError::Validation(
                    "body JSON wajib dikirim untuk /api/v1/deck/reactions".into(),
                ));
            }
        };
        let input: DeckReactionInput = match serde_json::from_slice(raw) {
            Ok(val) => val,
            Err(e) => {
                return sin_error_response(SinError::Validation(format!(
                    "payload reaksi deck tidak valid: {e}"
                )));
            }
        };

        let store = match runtime.store().await {
            Ok(s) => s,
            Err(err) => return sin_error_response(err),
        };
        match store.record_deck_reaction(&input).await {
            Ok(saved) => (StatusCode::CREATED, Json(json!(saved))),
            Err(err) => sin_error_response(err),
        }
    })
    .await
}

/// GET /api/v1/search?q=...
pub async fn search(
    runtime: Inject<SinRuntime>,
    Query(params): Query<SearchQueryParams>,
) -> ApiResponse {
    let Some(q) = params.q.as_deref().filter(|s| !s.trim().is_empty()) else {
        return sin_error_response(SinError::Validation(
            "parameter `q` wajib diisi untuk pencarian Full-Text".into(),
        ));
    };
    let tier = match params.tier.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match GovernanceTier::parse(raw) {
            Ok(t) => Some(t),
            Err(e) => return sin_error_response(e),
        },
        _ => None,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.search_knowledge(q, tier, params.limit).await {
        Ok(res) => (StatusCode::OK, Json(json!(res))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/graph?node=...&relation=...
pub async fn graph_query(
    runtime: Inject<SinRuntime>,
    Query(params): Query<GraphQueryParams>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .query_entity_graph(
            params.node.as_deref(),
            params.relation.as_deref(),
            params.limit,
        )
        .await
    {
        Ok(res) => (StatusCode::OK, Json(json!(res))),
        Err(err) => sin_error_response(err),
    }
}

/// POST /api/v1/graph/links (supports optional `Idempotency-Key` header)
pub async fn graph_link_store(
    runtime: Inject<SinRuntime>,
    request: Request,
) -> laravel::http::Response {
    run_idempotent(&request, "graph_links", || async {
        let raw = match request.content() {
            Some(text) => text,
            None => {
                return sin_error_response(SinError::Validation(
                    "body JSON wajib dikirim untuk /api/v1/graph/links".into(),
                ));
            }
        };
        let input: EntityLinkInput = match serde_json::from_slice(raw) {
            Ok(val) => val,
            Err(e) => {
                return sin_error_response(SinError::Validation(format!(
                    "payload entity link tidak valid: {e}"
                )));
            }
        };
        let store = match runtime.store().await {
            Ok(s) => s,
            Err(err) => return sin_error_response(err),
        };
        match store.upsert_entity_link(&input).await {
            Ok(saved) => (StatusCode::CREATED, Json(json!(saved))),
            Err(err) => sin_error_response(err),
        }
    })
    .await
}

/// GET /api/v1/geo?parent=...&tier=...
pub async fn geo_list(
    runtime: Inject<SinRuntime>,
    Query(params): Query<GeoQueryParams>,
) -> ApiResponse {
    let tier = match params.tier.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match GovernanceTier::parse(raw) {
            Ok(t) => Some(t),
            Err(e) => return sin_error_response(e),
        },
        _ => None,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .list_geo_units(params.parent.as_deref(), tier, params.limit)
        .await
    {
        Ok(units) => (
            StatusCode::OK,
            Json(json!({
                "count": units.len(),
                "geo_units": units,
            })),
        ),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/diversity?focus=all|rpjmd|opd|dssd|desa|sources|db&with_db=true
pub async fn diversity(
    runtime: Inject<SinRuntime>,
    Query(params): Query<DiversityQueryParams>,
) -> ApiResponse {
    let focus = params
        .focus
        .as_deref()
        .map(DiversityFocus::parse)
        .unwrap_or(DiversityFocus::All);
    let db_snap = if params.with_db {
        match runtime.store().await {
            Ok(store) => store.database_diversity_snapshot().await.ok(),
            Err(_) => None,
        }
    } else {
        None
    };

    match analyze_data_diversity(&runtime.repo_root, focus, db_snap) {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

#[laravel::query]
#[derive(Debug)]
pub struct DbTablesQueryParams {
    #[serde(default = "default_db_preview_limit")]
    pub limit: i64,
}

fn default_db_preview_limit() -> i64 {
    3
}

/// GET /api/v1/db/health
pub async fn db_health(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.db_health_report().await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/db/sanity
pub async fn db_sanity(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.db_sanity_check().await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

    /// GET /api/v1/db/tables?limit=3
pub async fn db_tables(
    runtime: Inject<SinRuntime>,
    Query(params): Query<DbTablesQueryParams>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.db_tables_preview(params.limit).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

#[laravel::query]
#[derive(Debug)]
pub struct SourcesFreshnessQueryParams {
    pub family: Option<String>,
    pub status: Option<String>,
    #[serde(default = "default_sources_limit")]
    pub limit: i64,
}

fn default_sources_limit() -> i64 {
    200
}

#[laravel::query]
#[derive(Debug)]
pub struct SourcesCheckQueryParams {
    #[serde(default = "default_check_family")]
    pub family: String,
}

fn default_check_family() -> String {
    "all".to_string()
}

/// GET /api/v1/sources/freshness?family=...&status=...&limit=200
pub async fn sources_freshness(
    runtime: Inject<SinRuntime>,
    Query(params): Query<SourcesFreshnessQueryParams>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .sources_freshness_report(
            params.family.as_deref(),
            params.status.as_deref(),
            params.limit,
        )
        .await
    {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/sources/completeness
pub async fn sources_completeness(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.sources_completeness_report(&runtime.repo_root).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// POST /api/v1/sources/check?family=all|bps|bps_webapi_6100|ckan|djpk|dssd|snapshot|docs
pub async fn sources_check(
    runtime: Inject<SinRuntime>,
    Query(params): Query<SourcesCheckQueryParams>,
) -> ApiResponse {
    let store = runtime.store().await.ok();
    let bps_key = std::env::var("BPS_WEBAPI_KEY").ok();
    match sin_core::check_sources_last_update(
        store,
        &runtime.repo_root,
        &params.family,
        bps_key.as_deref(),
    )
    .await
    {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/doctor — Deterministic 14-point Agent-Readiness & Data Integrity Doctor.
pub async fn doctor(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.agent_readiness_doctor(&runtime.repo_root).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// POST /api/v1/doctor/fix — Execute deterministic, idempotent auto-remediation & post-check.
pub async fn doctor_fix(runtime: Inject<SinRuntime>) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store.doctor_auto_fix(&runtime.repo_root).await {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}

/// GET /api/v1/anomalies — Actionable source-quality anomaly triage breakdown & sample rows.
pub async fn anomalies(
    runtime: Inject<SinRuntime>,
    Query(params): Query<AnomaliesQueryParams>,
) -> ApiResponse {
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(err) => return sin_error_response(err),
    };
    match store
        .query_anomaly_triage(
            params.flag.as_deref(),
            params.area.as_deref(),
            params.indicator.as_deref(),
            params.limit,
        )
        .await
    {
        Ok(report) => (StatusCode::OK, Json(json!(report))),
        Err(err) => sin_error_response(err),
    }
}
