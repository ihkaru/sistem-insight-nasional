use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{api, feedback};
use crate::http::middleware::require_api_key;

pub fn routes(route: &mut Router) {
    // Public liveness/metadata & canonical taxonomy + CALM SSoT endpoints
    route.get("/health", api::health);
    route.get("/taxonomy", api::taxonomy);
    route.get("/architecture", api::architecture);
    route.get("/growth-quality", api::growth_quality);
    route.get("/welfare", api::welfare);
    route.get("/policy-brief", api::policy_brief);
    // Public rate-limited & EA-02 PII-guarded human confirmation/feedback endpoint
    route.post("/public/feedback", feedback::store_public_feedback);

    // Authenticated data, provenance, quality, roadmap, search, graph, geo, and ingestion endpoints
    route.middleware(require_api_key).group(|route| {
        route.get("/todos", api::todos);
        route.get("/calendar", api::calendar);
        route.get("/timeline", api::timeline);
        route.get("/observations", api::observations);
        route.get("/trace/{obs_id}", api::trace);
        route.get("/quality", api::quality);
        route.get("/diversity", api::diversity);
        route.get("/db/health", api::db_health);
        route.get("/db/sanity", api::db_sanity);
        route.get("/db/tables", api::db_tables);
        route.get("/doctor", api::doctor);
        route.post("/doctor/fix", api::doctor_fix);
        route.get("/anomalies", api::anomalies);
        route.get("/sources/freshness", api::sources_freshness);
        route.get("/sources/completeness", api::sources_completeness);
        route.post("/sources/check", api::sources_check);
        route.get("/search", api::search);
        route.get("/graph", api::graph_query);
        route.post("/graph/links", api::graph_link_store);
        route.get("/geo", api::geo_list);
        route.post("/ingest/dispatch", api::dispatch_ingest);
        route.get("/deck/reactions", api::list_deck_reactions);
        route.post("/deck/reactions", api::store_deck_reaction);
        route.get("/feedback", feedback::list_feedback);
        route.patch("/feedback/{feedback_id}", feedback::resolve_feedback);
    });

    route.fallback(async || {
        (
            StatusCode::NOT_FOUND,
            Json(json!({
                "error": true,
                "message": "endpoint tidak ditemukan; lihat /api/v1/health",
            })),
        )
    });
}
