use laravel::cookie::{Cookie, SameSite};
use laravel::http::{Request, Response};
use laravel::prelude::*;
use serde_json::{Value, json};
use sin_core::{SinError, VerifiedSession, constant_time_eq};

use crate::http::middleware::api_key_auth::{SinAuthConfig, extract_presented_api_key};
use crate::services::SinRuntime;

pub const SESSION_COOKIE_NAME: &str = "sin_session";
pub const CSRF_COOKIE_NAME: &str = "sin_csrf";
pub const CSRF_HEADER_NAME: &str = "x-sin-csrf";

#[derive(Debug, Clone)]
pub enum AdminActor {
    EnvAdmin,
    SessionUser {
        user_id: String,
        role: String,
        email: String,
    },
}

impl AdminActor {
    pub fn actor_user_id(&self) -> Option<&str> {
        match self {
            AdminActor::EnvAdmin => None,
            AdminActor::SessionUser { user_id, .. } => Some(user_id.as_str()),
        }
    }

    pub fn is_super_admin(&self) -> bool {
        match self {
            AdminActor::EnvAdmin => true,
            AdminActor::SessionUser { role, .. } => role == "super_admin",
        }
    }
}

pub fn client_ip(request: &Request) -> String {
    let ip = request.ip();
    if ip.is_unspecified() {
        "unknown".to_string()
    } else {
        ip.to_string()
    }
}

pub fn user_agent(request: &Request) -> Option<String> {
    request
        .header("user-agent")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(180).collect())
}

pub fn cookies_should_be_secure(request: &Request) -> bool {
    if let Ok(raw) = std::env::var("SIN_COOKIE_SECURE") {
        let v = raw.trim().to_ascii_lowercase();
        if v == "true" || v == "1" {
            return true;
        }
        if v == "false" || v == "0" {
            return false;
        }
    }
    if std::env::var("APP_ENV")
        .map(|v| v.eq_ignore_ascii_case("production"))
        .unwrap_or(false)
    {
        return true;
    }
    if std::env::var("APP_URL")
        .map(|u| u.starts_with("https://"))
        .unwrap_or(false)
    {
        return true;
    }
    request
        .header("x-forwarded-proto")
        .map(|v| v.split(',').next().unwrap_or("").trim().eq_ignore_ascii_case("https"))
        .unwrap_or(false)
}

pub fn problem_response_json(
    status: StatusCode,
    error_code: &str,
    title: &str,
    detail: impl Into<String>,
    instance: &str,
) -> Response {
    let msg = detail.into();
    Response::new((
        status,
        Json(json!({
            "type": format!("https://sin.dvlpid.my.id/api-docs#error-{}", error_code.to_lowercase()),
            "title": title,
            "status": status.as_u16(),
            "detail": msg,
            "instance": instance,
            "error": true,
            "error_code": error_code,
            "message": msg,
        })),
    ))
    .with_header("content-type", "application/problem+json; charset=utf-8")
}

pub fn map_sin_err_response(err: SinError, instance: &str) -> Response {
    match &err {
        SinError::Validation(_) => problem_response_json(
            StatusCode::BAD_REQUEST,
            "VALIDATION_ERROR",
            "Validasi Gagal",
            err.to_string(),
            instance,
        ),
        SinError::NotFound(_) => problem_response_json(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "Tidak Ditemukan",
            err.to_string(),
            instance,
        ),
        SinError::PolicyBlocked(_) => problem_response_json(
            StatusCode::FORBIDDEN,
            "POLICY_BLOCKED",
            "Akses Ditolak",
            err.to_string(),
            instance,
        ),
        _ => problem_response_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_ERROR",
            "Kesalahan Server",
            err.to_string(),
            instance,
        ),
    }
}

pub fn ok_json(status: StatusCode, payload: Value) -> Response {
    Response::new((status, Json(payload)))
}

pub fn attach_session_cookies(
    response: Response,
    request: &Request,
    raw_session_token: &str,
    csrf_token: &str,
    role: &str,
) -> Response {
    use laravel::time::ToSpan;

    let secure = cookies_should_be_secure(request);
    let max_age = if role == "super_admin" || role == "operator" {
        12.hours()
    } else {
        7.days()
    };
    let session_cookie = Cookie::new(SESSION_COOKIE_NAME, raw_session_token.to_string())
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(max_age);
    let csrf_cookie = Cookie::new(CSRF_COOKIE_NAME, csrf_token.to_string())
        .path("/")
        .http_only(false)
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(max_age);
    response.with_cookie(session_cookie).with_cookie(csrf_cookie)
}

pub fn clear_session_cookies(response: Response, request: &Request) -> Response {
    let secure = cookies_should_be_secure(request);
    let session_cookie = Cookie::new(SESSION_COOKIE_NAME, "")
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure);
    let csrf_cookie = Cookie::new(CSRF_COOKIE_NAME, "")
        .path("/")
        .http_only(false)
        .same_site(SameSite::Lax)
        .secure(secure);
    response
        .without_cookie(session_cookie)
        .without_cookie(csrf_cookie)
}

pub async fn resolve_session_user(
    runtime: &SinRuntime,
    request: &Request,
) -> Result<Option<VerifiedSession>, Response> {
    let path = request.path().to_string();
    let Some(token) = request.cookie(SESSION_COOKIE_NAME) else {
        return Ok(None);
    };
    if token.trim().is_empty() {
        return Ok(None);
    }
    let store = runtime
        .store()
        .await
        .map_err(|e| map_sin_err_response(e, &path))?;
    store
        .verify_session(&token)
        .await
        .map_err(|e| map_sin_err_response(e, &path))
}

pub fn verify_csrf_for_session(request: &Request, session: &VerifiedSession) -> Result<(), Response> {
    let method = request.method().as_str();
    if matches!(method, "GET" | "HEAD" | "OPTIONS") {
        return Ok(());
    }
    let path = request.path().to_string();
    let header_token = request
        .header(CSRF_HEADER_NAME)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let Some(provided) = header_token else {
        return Err(problem_response_json(
            StatusCode::FORBIDDEN,
            "CSRF_MISSING",
            "Token CSRF Diperlukan",
            "Sertakan header `X-SIN-CSRF` yang sesuai dengan sesi aktif Anda.",
            &path,
        ));
    };
    if !constant_time_eq(provided.as_bytes(), session.csrf_token.as_bytes()) {
        return Err(problem_response_json(
            StatusCode::FORBIDDEN,
            "CSRF_INVALID",
            "Token CSRF Tidak Valid",
            "Token CSRF tidak cocok dengan sesi aktif; muat ulang halaman dan coba lagi.",
            &path,
        ));
    }
    Ok(())
}

pub async fn require_session_user(
    runtime: &SinRuntime,
    request: &Request,
    check_csrf: bool,
) -> Result<VerifiedSession, Response> {
    let path = request.path().to_string();
    let Some(session) = resolve_session_user(runtime, request).await? else {
        return Err(problem_response_json(
            StatusCode::UNAUTHORIZED,
            "SESSION_REQUIRED",
            "Sesi Masuk Diperlukan",
            "Silakan masuk terlebih dahulu di /akun untuk mengakses fitur ini.",
            &path,
        ));
    };
    if check_csrf {
        verify_csrf_for_session(request, &session)?;
    }
    Ok(session)
}

/// Authorizes admin endpoints via either env `SIN_API_KEY` or an active `super_admin`/`operator` session.
pub async fn resolve_admin_actor(
    runtime: &SinRuntime,
    auth: &SinAuthConfig,
    request: &Request,
    require_super_admin: bool,
) -> Result<AdminActor, Response> {
    let path = request.path().to_string();

    if let Some(raw_key) = extract_presented_api_key(request)
        && auth.is_admin_key(&raw_key)
    {
        return Ok(AdminActor::EnvAdmin);
    }

    if let Some(session) = resolve_session_user(runtime, request).await? {
        verify_csrf_for_session(request, &session)?;
        let role = session.user.role.as_str();
        let allowed = if require_super_admin {
            role == "super_admin"
        } else {
            role == "super_admin" || role == "operator"
        };
        if !allowed {
            return Err(problem_response_json(
                StatusCode::FORBIDDEN,
                "ADMIN_REQUIRED",
                "Akses Administrator Diperlukan",
                "Operasi ini memerlukan peran administrator sistem (`super_admin`).",
                &path,
            ));
        }
        return Ok(AdminActor::SessionUser {
            user_id: session.user.user_id,
            role: session.user.role,
            email: session.user.email,
        });
    }

    Err(problem_response_json(
        StatusCode::UNAUTHORIZED,
        "ADMIN_AUTH_REQUIRED",
        "Autentikasi Administrator Diperlukan",
        "Masuk sebagai administrator di /akun atau kirim kunci `SIN_API_KEY` pada header `X-API-Key`.",
        &path,
    ))
}
