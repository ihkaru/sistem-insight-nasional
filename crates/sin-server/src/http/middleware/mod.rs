pub mod api_key_auth;
pub mod inertia;

pub use api_key_auth::{SinAuthConfig, require_api_key};
pub use inertia::HandleInertiaRequests;
