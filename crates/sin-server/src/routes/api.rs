use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api;

pub fn routes(route: &mut Router) {
    route.get("/health", api::health);
    route.get("/todos", api::todos);
    route.get("/observations", api::observations);
    route.get("/trace/{obs_id}", api::trace);
    route.get("/quality", api::quality);
    route.post("/ingest/dispatch", api::dispatch_ingest);
    route.get("/deck/reactions", api::list_deck_reactions);
    route.post("/deck/reactions", api::store_deck_reaction);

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
