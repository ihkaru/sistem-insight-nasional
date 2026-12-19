use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{admin_auth, api, api_keys, auth, data_api, feedback, geo_map, openapi};
use crate::http::middleware::{enforce_rate_limit, require_api_key};

pub fn routes(route: &mut Router) {
    // Tiered API rate limiting across all /api/v1/* endpoints (`X-RateLimit-*`, `Retry-After`)
    route.middleware(enforce_rate_limit).group(|route| {
        // Public liveness/metadata, OpenAPI 3.1 discovery, canonical taxonomy, & live PG dashboards
        route.get("/health", api::health);
        route.get("/openapi.json", openapi::openapi_spec);
        route.get("/taxonomy", api::taxonomy);
        route.get("/architecture", api::architecture);
        route.get("/governance", api::governance);
        route.get("/growth-quality", api::growth_quality);
        route.get("/welfare", api::welfare);
        route.get("/macro-targets", api::macro_targets);
        route.get("/policy-brief", api::policy_brief);
        // Public editorial articles & unified presentation sections JSON
        route.get("/articles", api::articles_list);
        route.get("/articles/{slug}", api::article_show);
        // Public cached Wilkerstat 2026_1 Mempawah GeoJSON endpoints (67 desa, 9 kec, O(1) SLS drill-down)
        route.get("/geo/mempawah/desa", geo_map::mempawah_desa);
        route.get("/geo/mempawah/kec", geo_map::mempawah_kec);
        route.get("/geo/mempawah/sls", geo_map::mempawah_sls);
        // Public self-service API key registration (legacy fast path, show-once plaintext, SHA-256 stored)
        route.post("/auth/keys/register", api_keys::register_key);
        // Public & session-managed developer identity, session, key lifecycle v2, diagnostics, & incident tickets
        route.post("/auth/register", auth::register);
        route.post("/auth/login", auth::login);
        route.post("/auth/logout", auth::logout);
        route.get("/auth/me", auth::me);
        route.get("/auth/sessions", auth::list_sessions);
        route.delete("/auth/sessions/{session_id}", auth::revoke_one_session);
        route.post("/auth/sessions/revoke-all", auth::revoke_all_sessions);
        route.post("/auth/password/change", auth::change_password);
        route.post("/auth/password-reset/request", auth::request_password_reset);
        route.post("/auth/password-reset/confirm", auth::confirm_password_reset);
        route.post("/auth/diagnose", auth::diagnose_key);
        route.get("/auth/account/keys", auth::list_account_keys);
        route.post("/auth/account/keys", auth::create_account_key);
        route.post("/auth/account/keys/{key_id}/rotate", auth::rotate_account_key);
        route.post("/auth/account/keys/{key_id}/revoke", auth::revoke_account_key);
        route.post("/auth/account/panic-revoke", auth::panic_revoke);
        route.get("/auth/incidents", auth::list_my_incidents);
        route.post("/auth/incidents", auth::create_incident);
        // Admin console API (accepts super_admin/operator session+CSRF OR env SIN_API_KEY)
        route.get("/admin/auth/overview", admin_auth::overview);
        route.get("/admin/auth/users", admin_auth::list_users);
        route.patch("/admin/auth/users/{user_id}", admin_auth::update_user);
        route.post("/admin/auth/users/{user_id}/unlock", admin_auth::unlock_user);
        route.post("/admin/auth/users/{user_id}/recovery-token", admin_auth::issue_recovery_token);
        route.post("/admin/auth/users/{user_id}/revoke-all", admin_auth::revoke_all_for_user);
        route.get("/admin/auth/keys", admin_auth::list_keys);
        route.patch("/admin/auth/keys/{key_id}", admin_auth::update_key);
        route.post("/admin/auth/keys/{key_id}/revoke", admin_auth::revoke_key);
        route.get("/admin/auth/incidents", admin_auth::list_incidents);
        route.patch("/admin/auth/incidents/{incident_id}", admin_auth::resolve_incident);
        route.get("/admin/auth/audit-logs", admin_auth::list_audit_logs);
        // Public rate-limited & EA-02 PII-guarded human confirmation/feedback endpoint
        route.post("/public/feedback", feedback::store_public_feedback);

        // Authenticated universal data access, discovery, provenance, quality, search, graph, geo, & ingest
        route.middleware(require_api_key).group(|route| {
            // Self-service & admin API key lifecycle management
            route.get("/auth/keys/me", api_keys::my_key);
            route.post("/auth/keys/rotate", api_keys::rotate_my_key);
            route.post("/auth/keys/revoke", api_keys::revoke_my_key);
            route.get("/auth/keys", api_keys::list_keys_admin);
            route.post("/auth/keys/{key_id}/revoke", api_keys::revoke_key_admin);

            route.get("/todos", api::todos);
            route.get("/calendar", api::calendar);
            route.get("/timeline", api::timeline);

            // Universal PostgreSQL Data Discovery & Cursor-Paginated Access (JSON & CSV)
            route.get("/indicators", data_api::list_indicators);
            route.get("/indicators/{indicator_id}", data_api::show_indicator);
            route.get("/observations", api::observations);
            route.get("/trace/{obs_id}", api::trace);
            route.get("/contexts", api::contexts_list);
            route.get("/jurisdictions", api::jurisdictions_list);
            route.get("/documents", data_api::list_documents);
            route.get("/documents/{doc_id}", data_api::show_document);
            route.get("/codelists", data_api::list_codelists);
            route.get("/activities", data_api::list_activities);
            route.get("/actors", data_api::list_actors);
            route.get("/runs", data_api::list_runs);
            route.get("/artifacts", data_api::list_artifacts);
            route.get("/artifacts/{artifact_id}", data_api::show_artifact);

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
    });

    route.fallback(async || {
        (
            StatusCode::NOT_FOUND,
            Json(json!({
                "error": true,
                "message": "endpoint tidak ditemukan; lihat /api-docs atau /api/v1/openapi.json",
            })),
        )
    });
}
