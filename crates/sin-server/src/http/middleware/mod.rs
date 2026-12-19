pub mod api_key_auth;
pub mod idempotency;
pub mod inertia;
pub mod rate_limit;
pub mod session_auth;

pub use api_key_auth::{SinAuthConfig, extract_presented_api_key, require_api_key};
pub use idempotency::run_idempotent;
pub use inertia::HandleInertiaRequests;
pub use rate_limit::enforce_rate_limit;
pub use session_auth::{
    AdminActor, CSRF_COOKIE_NAME, CSRF_HEADER_NAME, SESSION_COOKIE_NAME,
    attach_session_cookies, clear_session_cookies, client_ip, map_sin_err_response, ok_json,
    problem_response_json, require_session_user, resolve_admin_actor, resolve_session_user,
    user_agent, verify_csrf_for_session,
};
