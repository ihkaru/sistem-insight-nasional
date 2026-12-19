use laravel::container::Inject;
use laravel::http::{Request, Response};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;
use sin_core::{
    ALLOWED_SELF_SERVICE_SCOPES, ApiKeyRegisterInput, CentralStore, ChangePasswordInput,
    CreateIncidentInput, LoginInput, RegisterUserInput, TieredRateLimiter,
};

use crate::http::middleware::{
    SESSION_COOKIE_NAME, attach_session_cookies, clear_session_cookies, client_ip,
    map_sin_err_response, ok_json, problem_response_json, require_session_user,
    resolve_session_user, user_agent,
};
use crate::services::SinRuntime;

fn env_u32(name: &str, default: u32) -> u32 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(default)
}

fn registration_approval_required() -> bool {
    std::env::var("SIN_AUTH_REGISTRATION_MODE")
        .map(|s| s.trim().eq_ignore_ascii_case("approval_required"))
        .unwrap_or(false)
}

fn check_auth_ip_limit(bucket: &str, request: &Request) -> Result<(), Response> {
    let ip = client_ip(request);
    let limit = env_u32("SIN_RATE_LIMIT_AUTH_PER_MIN", 20);
    let decision = TieredRateLimiter::global().check(&format!("auth:{bucket}:{ip}"), limit);
    if !decision.allowed {
        return Err(problem_response_json(
            StatusCode::TOO_MANY_REQUESTS,
            "AUTH_RATE_LIMITED",
            "Terlalu Banyak Percobaan",
            format!(
                "Batas percobaan autentikasi ({limit}/menit per IP) terlampaui. Coba lagi dalam {} detik.",
                decision.retry_after_secs
            ),
            request.path(),
        )
        .with_header("retry-after", decision.retry_after_secs.to_string()));
    }
    Ok(())
}

fn parse_json_body<T: for<'de> Deserialize<'de>>(request: &Request) -> Result<T, Response> {
    let Some(raw) = request.content() else {
        return Err(problem_response_json(
            StatusCode::BAD_REQUEST,
            "MISSING_BODY",
            "Body JSON Wajib",
            "Kirim payload JSON yang valid pada body permintaan.",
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

/// POST /api/v1/auth/register — Create developer account (Argon2id + NIST SP 800-63B).
pub async fn register(runtime: Inject<SinRuntime>, request: Request) -> Response {
    if let Err(r) = check_auth_ip_limit("register", &request) {
        return r;
    }
    let input: RegisterUserInput = match parse_json_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    let approval_req = registration_approval_required();
    let user = match store.register_user(&input, approval_req, Some(&ip)).await {
        Ok(u) => u,
        Err(e) => return map_sin_err_response(e, request.path()),
    };

    if approval_req {
        return ok_json(
            StatusCode::CREATED,
            json!({
                "user": user,
                "authenticated": false,
                "message": "Pendaftaran diterima dan menunggu persetujuan administrator.",
            }),
        );
    }

    let ua = user_agent(&request);
    match store
        .create_session_for_user(&user.user_id, &user.role, ua.as_deref(), Some(&ip))
        .await
    {
        Ok(issued) => attach_session_cookies(
            ok_json(
                StatusCode::CREATED,
                json!({
                    "authenticated": true,
                    "user": issued.user,
                    "session": issued.session,
                    "csrf_token": issued.csrf_token,
                    "allowed_scopes": ALLOWED_SELF_SERVICE_SCOPES,
                }),
            ),
            &request,
            &issued.raw_token,
            &issued.csrf_token,
            &issued.user.role,
        ),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/auth/login — Authenticate with email/password, rotate session, set HttpOnly + CSRF cookies.
pub async fn login(runtime: Inject<SinRuntime>, request: Request) -> Response {
    if let Err(r) = check_auth_ip_limit("login", &request) {
        return r;
    }
    let input: LoginInput = match parse_json_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    let ua = user_agent(&request);
    match store.authenticate_user(&input, ua.as_deref(), Some(&ip)).await {
        Ok(issued) => attach_session_cookies(
            ok_json(
                StatusCode::OK,
                json!({
                    "authenticated": true,
                    "user": issued.user,
                    "session": issued.session,
                    "csrf_token": issued.csrf_token,
                    "allowed_scopes": ALLOWED_SELF_SERVICE_SCOPES,
                }),
            ),
            &request,
            &issued.raw_token,
            &issued.csrf_token,
            &issued.user.role,
        ),
        Err(e) => problem_response_json(
            StatusCode::UNAUTHORIZED,
            "LOGIN_FAILED",
            "Gagal Masuk",
            e.to_string(),
            request.path(),
        ),
    }
}

/// POST /api/v1/auth/logout — Revoke current server-side session & clear cookies.
pub async fn logout(runtime: Inject<SinRuntime>, request: Request) -> Response {
    if let Ok(Some(session)) = resolve_session_user(&runtime, &request).await
        && let Ok(store) = runtime.store().await
    {
        let _ = store
            .revoke_session(&session.user.user_id, &session.session_id)
            .await;
    } else if request.cookie(SESSION_COOKIE_NAME).is_some() {
        // Always clear cookies even if token already expired/revoked.
    }
    clear_session_cookies(
        ok_json(StatusCode::OK, json!({ "logged_out": true })),
        &request,
    )
}

/// GET /api/v1/auth/me — Safe current session probe (returns `{ authenticated: false }` when logged out).
pub async fn me(runtime: Inject<SinRuntime>, request: Request) -> Response {
    match resolve_session_user(&runtime, &request).await {
        Ok(Some(session)) => ok_json(
            StatusCode::OK,
            json!({
                "authenticated": true,
                "user": session.user,
                "session_id": session.session_id,
                "expires_at": session.expires_at,
                "csrf_token": session.csrf_token,
                "allowed_scopes": ALLOWED_SELF_SERVICE_SCOPES,
            }),
        ),
        Ok(None) => ok_json(
            StatusCode::OK,
            json!({
                "authenticated": false,
                "allowed_scopes": ALLOWED_SELF_SERVICE_SCOPES,
                "registration_mode": if registration_approval_required() { "approval_required" } else { "open" },
            }),
        ),
        Err(_) => ok_json(
            StatusCode::OK,
            json!({
                "authenticated": false,
                "allowed_scopes": ALLOWED_SELF_SERVICE_SCOPES,
                "db_unavailable": true,
            }),
        ),
    }
}

/// GET /api/v1/auth/sessions — List active server-side sessions for current user.
pub async fn list_sessions(runtime: Inject<SinRuntime>, request: Request) -> Response {
    let session = match require_session_user(&runtime, &request, false).await {
        Ok(s) => s,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store
        .list_user_sessions(&session.user.user_id, Some(&session.session_id))
        .await
    {
        Ok(items) => ok_json(StatusCode::OK, json!({ "count": items.len(), "items": items })),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// DELETE /api/v1/auth/sessions/{session_id} — Revoke one active session owned by caller.
pub async fn revoke_one_session(
    runtime: Inject<SinRuntime>,
    Params(session_id): Params<String>,
    request: Request,
) -> Response {
    let session = match require_session_user(&runtime, &request, true).await {
        Ok(s) => s,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store.revoke_session(&session.user.user_id, &session_id).await {
        Ok(true) => {
            let resp = ok_json(StatusCode::OK, json!({ "revoked": true, "session_id": session_id }));
            if session_id == session.session_id {
                clear_session_cookies(resp, &request)
            } else {
                resp
            }
        }
        Ok(false) => problem_response_json(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "Sesi Tidak Ditemukan",
            "Sesi tidak ditemukan atau bukan milik akun Anda.",
            request.path(),
        ),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/auth/sessions/revoke-all — Log out from all devices.
pub async fn revoke_all_sessions(runtime: Inject<SinRuntime>, request: Request) -> Response {
    let session = match require_session_user(&runtime, &request, true).await {
        Ok(s) => s,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store.revoke_all_user_sessions(&session.user.user_id).await {
        Ok(count) => clear_session_cookies(
            ok_json(StatusCode::OK, json!({ "revoked_sessions": count })),
            &request,
        ),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/auth/password/change — Rotate password & invalidate all previous sessions.
pub async fn change_password(runtime: Inject<SinRuntime>, request: Request) -> Response {
    let session = match require_session_user(&runtime, &request, true).await {
        Ok(s) => s,
        Err(r) => return r,
    };
    let input: ChangePasswordInput = match parse_json_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    if let Err(e) = store
        .change_password(
            &session.user.user_id,
            &input.current_password,
            &input.new_password,
            Some(&ip),
        )
        .await
    {
        return map_sin_err_response(e, request.path());
    }
    let ua = user_agent(&request);
    match store
        .create_session_for_user(
            &session.user.user_id,
            &session.user.role,
            ua.as_deref(),
            Some(&ip),
        )
        .await
    {
        Ok(issued) => attach_session_cookies(
            ok_json(
                StatusCode::OK,
                json!({
                    "changed": true,
                    "csrf_token": issued.csrf_token,
                    "message": "Kata sandi berhasil diperbarui dan semua sesi perangkat lain telah dicabut.",
                }),
            ),
            &request,
            &issued.raw_token,
            &issued.csrf_token,
            &issued.user.role,
        ),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

#[derive(Deserialize)]
struct ResetRequestPayload {
    email: String,
}

#[derive(Deserialize)]
struct ResetConfirmPayload {
    token: String,
    new_password: String,
}

/// POST /api/v1/auth/password-reset/request — Anti-enumeration reset request (creates ticket for admin-assisted code).
pub async fn request_password_reset(runtime: Inject<SinRuntime>, request: Request) -> Response {
    if let Err(r) = check_auth_ip_limit("reset_req", &request) {
        return r;
    }
    let payload: ResetRequestPayload = match parse_json_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    if let Ok(store) = runtime.store().await {
        let ip = client_ip(&request);
        let _ = store
            .request_password_reset_by_email(&payload.email, Some(&ip))
            .await;
    }
    ok_json(
        StatusCode::OK,
        json!({
            "accepted": true,
            "message": "Jika email terdaftar, permintaan kode pemulihan satu kali telah dicatat pada antrean administrator.",
        }),
    )
}

/// POST /api/v1/auth/password-reset/confirm — Consume single-use recovery token & set new password.
pub async fn confirm_password_reset(runtime: Inject<SinRuntime>, request: Request) -> Response {
    if let Err(r) = check_auth_ip_limit("reset_confirm", &request) {
        return r;
    }
    let payload: ResetConfirmPayload = match parse_json_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    match store
        .confirm_password_reset(&payload.token, &payload.new_password, Some(&ip))
        .await
    {
        Ok(_) => ok_json(
            StatusCode::OK,
            json!({
                "reset": true,
                "message": "Kata sandi berhasil dipulihkan. Seluruh sesi lama dicabut; silakan masuk kembali.",
            }),
        ),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

#[derive(Deserialize)]
struct DiagnosePayload {
    api_key: String,
}

/// POST /api/v1/auth/diagnose — Format + CRC32 check (works offline) and live DB status check.
pub async fn diagnose_key(runtime: Inject<SinRuntime>, request: Request) -> Response {
    if let Err(r) = check_auth_ip_limit("diagnose", &request) {
        return r;
    }
    let payload: DiagnosePayload = match parse_json_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    if let Ok(store) = runtime.store().await {
        match store.diagnose_api_key(&payload.api_key).await {
            Ok(rep) => return ok_json(StatusCode::OK, json!(rep)),
            Err(e) => return map_sin_err_response(e, request.path()),
        }
    }
    let offline = CentralStore::diagnose_format_offline(&payload.api_key);
    ok_json(StatusCode::OK, json!(offline))
}

/// GET /api/v1/auth/account/keys — List API keys owned by logged-in developer.
pub async fn list_account_keys(runtime: Inject<SinRuntime>, request: Request) -> Response {
    let session = match require_session_user(&runtime, &request, false).await {
        Ok(s) => s,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store.list_user_api_keys(&session.user.user_id).await {
        Ok(items) => ok_json(
            StatusCode::OK,
            json!({
                "count": items.len(),
                "max_api_keys": session.user.max_api_keys,
                "items": items,
            }),
        ),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/auth/account/keys — Issue new scoped API key v2 owned by logged-in developer.
pub async fn create_account_key(runtime: Inject<SinRuntime>, request: Request) -> Response {
    let session = match require_session_user(&runtime, &request, true).await {
        Ok(s) => s,
        Err(r) => return r,
    };
    let input: ApiKeyRegisterInput = match parse_json_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    match store
        .create_user_api_key(&session.user.user_id, &input, Some(&ip))
        .await
    {
        Ok(issued) => ok_json(StatusCode::CREATED, json!(issued)),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

#[derive(Deserialize, Default)]
struct RotatePayload {
    #[serde(default)]
    grace_hours: i64,
}

/// POST /api/v1/auth/account/keys/{key_id}/rotate — Zero-downtime rotation by key_id with grace period.
pub async fn rotate_account_key(
    runtime: Inject<SinRuntime>,
    Params(key_id): Params<String>,
    request: Request,
) -> Response {
    let session = match require_session_user(&runtime, &request, true).await {
        Ok(s) => s,
        Err(r) => return r,
    };
    let grace_hours = request
        .content()
        .and_then(|raw| serde_json::from_slice::<RotatePayload>(raw).ok())
        .map(|p| p.grace_hours)
        .unwrap_or(24);
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    match store
        .rotate_api_key_with_grace(
            &key_id,
            Some(&session.user.user_id),
            grace_hours,
            &session.user.role,
            Some(&ip),
        )
        .await
    {
        Ok(issued) => ok_json(StatusCode::CREATED, json!(issued)),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/auth/account/keys/{key_id}/revoke — Immediate owner revocation.
pub async fn revoke_account_key(
    runtime: Inject<SinRuntime>,
    Params(key_id): Params<String>,
    request: Request,
) -> Response {
    let session = match require_session_user(&runtime, &request, true).await {
        Ok(s) => s,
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
            Some(&session.user.user_id),
            "revoked_by_owner",
            &session.user.role,
            Some(&ip),
        )
        .await
    {
        Ok(meta) => ok_json(StatusCode::OK, json!({ "revoked": true, "metadata": meta })),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/auth/account/panic-revoke — Emergency kill-switch revoking ALL keys & sessions.
pub async fn panic_revoke(runtime: Inject<SinRuntime>, request: Request) -> Response {
    let session = match require_session_user(&runtime, &request, true).await {
        Ok(s) => s,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    let revoked_keys = match store
        .revoke_all_user_api_keys(
            &session.user.user_id,
            "panic_revoke_by_owner",
            Some(&session.user.user_id),
            &session.user.role,
            Some(&ip),
        )
        .await
    {
        Ok(n) => n,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let revoked_sessions = store
        .revoke_all_user_sessions(&session.user.user_id)
        .await
        .unwrap_or(0);
    clear_session_cookies(
        ok_json(
            StatusCode::OK,
            json!({
                "revoked_keys": revoked_keys,
                "revoked_sessions": revoked_sessions,
                "message": "Seluruh API key dan sesi aktif telah dicabut seketika.",
            }),
        ),
        &request,
    )
}

/// GET /api/v1/auth/incidents — List incident tickets submitted by current user.
pub async fn list_my_incidents(runtime: Inject<SinRuntime>, request: Request) -> Response {
    let session = match require_session_user(&runtime, &request, false).await {
        Ok(s) => s,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    match store
        .list_incidents(Some(&session.user.user_id), None, 50)
        .await
    {
        Ok(items) => ok_json(StatusCode::OK, json!({ "count": items.len(), "items": items })),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}

/// POST /api/v1/auth/incidents — Submit key leak report, quota request, or suspension appeal.
pub async fn create_incident(runtime: Inject<SinRuntime>, request: Request) -> Response {
    if let Err(r) = check_auth_ip_limit("incident", &request) {
        return r;
    }
    let session_opt = resolve_session_user(&runtime, &request)
        .await
        .ok()
        .flatten();
    if let Some(ref s) = session_opt
        && let Err(r) = crate::http::middleware::verify_csrf_for_session(&request, s)
    {
        return r;
    }
    let input: CreateIncidentInput = match parse_json_body(&request) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let store = match runtime.store().await {
        Ok(s) => s,
        Err(e) => return map_sin_err_response(e, request.path()),
    };
    let ip = client_ip(&request);
    let uid = session_opt.as_ref().map(|s| s.user.user_id.as_str());
    match store.create_incident(uid, &input, Some(&ip)).await {
        Ok(rec) => ok_json(StatusCode::CREATED, json!(rec)),
        Err(e) => map_sin_err_response(e, request.path()),
    }
}
