use laravel::config::Section;
use laravel::container::Inject;
use laravel::http::{Request, Response};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;
use sin_core::{AdminUpdateApiKeyInput, AdminUpdateUserInput, ResolveIncidentInput};

use crate::http::middleware::{
    SinAuthConfig, client_ip, map_sin_err_response, ok_json, problem_response_json,
    resolve_admin_actor,
};
use crate::services::SinRuntime;

#[laravel::query]
pub struct AdminListQuery {
    pub status: Option<String>,
    pub user_id: Option<String>,
    pub q: Option<String>,
    pub action: Option<String>,
    pub actor: Option<String>,
    pub limit: Option<i64>,
}

fn parse_body<T: for<'de> Deserialize<'de>>(request: &Request) -> Result<T, Response> {
    let Some(raw) = request.content() else {
        return Err(problem_response_json(
            StatusCode::BAD_REQUEST,
            "MISSING_BODY",
            "Body JSON Wajib",
            "Kirim payload JSON yang valid.",
            request.path(),
        ));
    };
    serde_json::from_slice(raw).map_err(|e| {
        problem_response_json(
            StatusCode::BAD_REQUEST,
            "INVALID_JSON",
            "Format JSON Tidak Valid",
            format!("Gagal membaca body JSON: {e}"),
            request.path(),
        )
    })
}

/// GET /api/v1/admin/auth/overview — Live admin console KPIs.
pub async fn overview(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    request: Request,
) -> Response {
    if let Err(r) = resolve_admin_actor(&runtime, &auth, &request, false).await {
        return r;
    }
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store.admin_auth_overview().await {
        Ok(ov) => ok_json(StatusCode::OK, json!(ov)),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// GET /api/v1/admin/auth/users — List registered accounts with filters.
pub async fn list_users(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Query(q): Query<AdminListQuery>,
    request: Request,
) -> Response {
    if let Err(r) = resolve_admin_actor(&runtime, &auth, &request, false).await {
        return r;
    }
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store
        .list_users_admin(q.status.as_deref(), q.q.as_deref(), q.limit.unwrap_or(100))
        .await
    {
        Ok(items) => ok_json(StatusCode::OK, json!({ "count": items.len(), "items": items })),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// PATCH /api/v1/admin/auth/users/{user_id} — Suspend/activate/role/quota update (cascades sessions).
pub async fn update_user(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Params(user_id): Params<String>,
    request: Request,
) -> Response {
    let actor = match resolve_admin_actor(&runtime, &auth, &request, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let input: AdminUpdateUserInput = match parse_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    match store
        .admin_update_user(&user_id, &input, actor.actor_user_id(), Some(&ip))
        .await
    {
        Ok(u) => ok_json(StatusCode::OK, json!(u)),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/admin/auth/users/{user_id}/unlock — Reset lockout counter.
pub async fn unlock_user(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Params(user_id): Params<String>,
    request: Request,
) -> Response {
    let actor = match resolve_admin_actor(&runtime, &auth, &request, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    match store
        .admin_unlock_user(&user_id, actor.actor_user_id(), Some(&ip))
        .await
    {
        Ok(u) => ok_json(StatusCode::OK, json!(u)),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/admin/auth/users/{user_id}/recovery-token — Issue single-use 30-min reset token.
pub async fn issue_recovery_token(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Params(user_id): Params<String>,
    request: Request,
) -> Response {
    let actor = match resolve_admin_actor(&runtime, &auth, &request, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store
        .create_recovery_token(&user_id, "admin_assisted_reset", actor.actor_user_id())
        .await
    {
        Ok(tok) => ok_json(StatusCode::CREATED, json!(tok)),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/admin/auth/users/{user_id}/revoke-all — Force revoke all keys & sessions of a user.
pub async fn revoke_all_for_user(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Params(user_id): Params<String>,
    request: Request,
) -> Response {
    let actor = match resolve_admin_actor(&runtime, &auth, &request, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    let keys = match store
        .revoke_all_user_api_keys(
            &user_id,
            "revoked_all_by_admin",
            actor.actor_user_id(),
            "super_admin",
            Some(&ip),
        )
        .await
    {
        Ok(n) => n,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let sessions = store.revoke_all_user_sessions(&user_id).await.unwrap_or(0);
    ok_json(
        StatusCode::OK,
        json!({ "user_id": user_id, "revoked_keys": keys, "revoked_sessions": sessions }),
    )
}

/// GET /api/v1/admin/auth/keys — Filtered list of all registered API keys (no plaintext).
pub async fn list_keys(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Query(q): Query<AdminListQuery>,
    request: Request,
) -> Response {
    if let Err(r) = resolve_admin_actor(&runtime, &auth, &request, false).await {
        return r;
    }
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store
        .list_api_keys_admin_filtered(
            q.status.as_deref(),
            q.user_id.as_deref(),
            q.q.as_deref(),
            q.limit.unwrap_or(100),
        )
        .await
    {
        Ok(items) => ok_json(StatusCode::OK, json!({ "count": items.len(), "items": items })),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// PATCH /api/v1/admin/auth/keys/{key_id} — Adjust key rate limit, scopes, IP allowlist, or expiry.
pub async fn update_key(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Params(key_id): Params<String>,
    request: Request,
) -> Response {
    let actor = match resolve_admin_actor(&runtime, &auth, &request, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let input: AdminUpdateApiKeyInput = match parse_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    match store
        .admin_update_api_key(&key_id, &input, actor.actor_user_id(), Some(&ip))
        .await
    {
        Ok(meta) => ok_json(StatusCode::OK, json!(meta)),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/admin/auth/keys/{key_id}/revoke — Emergency admin kill-switch.
pub async fn revoke_key(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Params(key_id): Params<String>,
    request: Request,
) -> Response {
    let actor = match resolve_admin_actor(&runtime, &auth, &request, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    match store
        .revoke_api_key_checked(
            &key_id,
            None,
            "revoked_by_admin",
            if actor.is_super_admin() { "super_admin" } else { "operator" },
            Some(&ip),
        )
        .await
    {
        Ok(meta) => ok_json(StatusCode::OK, json!({ "revoked": true, "metadata": meta })),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// GET /api/v1/admin/auth/incidents — List all incident/appeal/recovery tickets.
pub async fn list_incidents(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Query(q): Query<AdminListQuery>,
    request: Request,
) -> Response {
    if let Err(r) = resolve_admin_actor(&runtime, &auth, &request, false).await {
        return r;
    }
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store
        .list_incidents(None, q.status.as_deref(), q.limit.unwrap_or(100))
        .await
    {
        Ok(items) => ok_json(StatusCode::OK, json!({ "count": items.len(), "items": items })),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// PATCH /api/v1/admin/auth/incidents/{incident_id} — Triage/resolve/reject ticket.
pub async fn resolve_incident(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Params(incident_id): Params<String>,
    request: Request,
) -> Response {
    let actor = match resolve_admin_actor(&runtime, &auth, &request, true).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let input: ResolveIncidentInput = match parse_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    match store
        .resolve_incident(&incident_id, &input, actor.actor_user_id(), Some(&ip))
        .await
    {
        Ok(rec) => ok_json(StatusCode::OK, json!(rec)),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// GET /api/v1/admin/auth/audit-logs — Read immutable security audit trail.
pub async fn list_audit_logs(
    runtime: Inject<SinRuntime>,
    auth: Section<SinAuthConfig>,
    Query(q): Query<AdminListQuery>,
    request: Request,
) -> Response {
    if let Err(r) = resolve_admin_actor(&runtime, &auth, &request, false).await {
        return r;
    }
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store
        .list_audit_logs(
            q.action.as_deref(),
            q.actor.as_deref(),
            q.limit.unwrap_or(120),
        )
        .await
    {
        Ok(items) => ok_json(StatusCode::OK, json!({ "count": items.len(), "items": items })),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}
