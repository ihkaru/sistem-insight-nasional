use argon2::password_hash::rand_core::{OsRng, RngCore};
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use chrono::{DateTime, Duration, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::api_guard::sha256_hex;
use crate::error::{SinError, SinResult};
use crate::models::assert_no_bnba_or_secret;
use crate::store::CentralStore;

pub const ALLOWED_USER_ROLES: &[&str] = &["developer", "operator", "super_admin"];
pub const ALLOWED_USER_STATUSES: &[&str] = &["active", "pending_approval", "suspended", "deactivated"];
pub const ALLOWED_INCIDENT_CATEGORIES: &[&str] = &[
    "key_leak",
    "quota_increase",
    "suspension_appeal",
    "password_recovery",
    "technical_issue",
];
pub const ALLOWED_INCIDENT_SEVERITIES: &[&str] = &["low", "normal", "high", "critical"];
pub const ALLOWED_INCIDENT_STATUSES: &[&str] = &["open", "in_review", "resolved", "rejected"];

pub const MAX_FAILED_LOGIN_ATTEMPTS: i32 = 5;
pub const LOGIN_LOCKOUT_MINUTES: i64 = 15;
pub const RECOVERY_TOKEN_TTL_MINUTES: i64 = 30;
pub const DEFAULT_MAX_API_KEYS: i32 = 5;

const COMMON_WEAK_PASSWORDS: &[&str] = &[
    "password123",
    "password1234",
    "1234567890",
    "123456789012",
    "qwertyuiop",
    "admin12345",
    "admin123456",
    "mempawah123",
    "indonesia123",
    "letmein12345",
    "welcome12345",
    "iloveyou123",
];

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AuthUserPublic {
    pub user_id: String,
    pub email: String,
    pub full_name: String,
    pub organization: String,
    pub role: String,
    pub status: String,
    pub email_verified: bool,
    pub max_api_keys: i32,
    pub failed_login_attempts: i32,
    pub locked_until: Option<String>,
    pub last_login_at: Option<String>,
    pub password_changed_at: String,
    pub suspend_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AuthSessionInfo {
    pub session_id: String,
    pub user_id: String,
    pub user_agent: Option<String>,
    pub ip_masked: Option<String>,
    pub created_at: String,
    pub last_seen_at: String,
    pub expires_at: String,
    pub is_current: bool,
}

#[derive(Debug, Clone)]
pub struct IssuedSession {
    pub raw_token: String,
    pub csrf_token: String,
    pub session: AuthSessionInfo,
    pub user: AuthUserPublic,
}

#[derive(Debug, Clone)]
pub struct VerifiedSession {
    pub session_id: String,
    pub csrf_token: String,
    pub expires_at: String,
    pub user: AuthUserPublic,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RegisterUserInput {
    pub email: String,
    pub full_name: String,
    pub organization: String,
    pub password: String,
    #[serde(default)]
    pub website: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ChangePasswordInput {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RecoveryTokenIssued {
    pub token_id: String,
    pub raw_token: String,
    pub purpose: String,
    pub expires_at: String,
    pub warning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AuditLogEntry {
    pub audit_id: String,
    pub actor_user_id: Option<String>,
    pub actor_role: String,
    pub action: String,
    pub target_type: String,
    pub target_id: Option<String>,
    pub outcome: String,
    pub ip_masked: Option<String>,
    pub detail: Value,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AuditLogInput {
    pub actor_user_id: Option<String>,
    pub actor_role: String,
    pub action: String,
    pub target_type: String,
    pub target_id: Option<String>,
    pub outcome: String,
    pub ip_raw: Option<String>,
    pub detail: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IncidentRecord {
    pub incident_id: String,
    pub user_id: Option<String>,
    pub reporter_email: Option<String>,
    pub key_id: Option<String>,
    pub category: String,
    pub severity: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub resolution_note: Option<String>,
    pub resolved_by: Option<String>,
    pub resolved_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CreateIncidentInput {
    pub category: String,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub key_id: Option<String>,
    #[serde(default)]
    pub reporter_email: Option<String>,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ResolveIncidentInput {
    pub status: String,
    #[serde(default)]
    pub resolution_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AdminUpdateUserInput {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub max_api_keys: Option<i32>,
    #[serde(default)]
    pub suspend_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AdminAuthOverview {
    pub total_users: i64,
    pub active_users: i64,
    pub pending_users: i64,
    pub suspended_users: i64,
    pub locked_users: i64,
    pub active_sessions: i64,
    pub total_keys: i64,
    pub active_keys: i64,
    pub rotating_keys: i64,
    pub revoked_keys: i64,
    pub open_incidents: i64,
    pub audit_events_24h: i64,
}

fn argon2_instance() -> SinResult<Argon2<'static>> {
    #[cfg(test)]
    let params = Params::new(4096, 1, 1, None)
        .map_err(|e| SinError::Io(std::io::Error::other(format!("gagal konfigurasi Argon2id uji: {e}"))))?;
    #[cfg(not(test))]
    let params = Params::new(19456, 2, 1, None)
        .map_err(|e| SinError::Io(std::io::Error::other(format!("gagal konfigurasi Argon2id OWASP: {e}"))))?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

/// Generates high-entropy URL-safe hex token via OS CSPRNG.
pub fn generate_opaque_token(num_bytes: usize) -> String {
    let mut buf = vec![0u8; num_bytes.max(16)];
    OsRng.fill_bytes(&mut buf);
    hex::encode(buf)
}

pub fn normalize_email(raw: &str) -> SinResult<String> {
    let email = raw.trim().to_ascii_lowercase();
    if email.len() < 5 || email.len() > 120 {
        return Err(SinError::Validation(
            "alamat email wajib 5–120 karakter".into(),
        ));
    }
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 || parts[0].is_empty() || !parts[1].contains('.') || email.contains(' ') {
        return Err(SinError::Validation("format alamat email tidak valid".into()));
    }
    if parts[1].starts_with('.') || parts[1].ends_with('.') {
        return Err(SinError::Validation("domain alamat email tidak valid".into()));
    }
    Ok(email)
}

/// NIST SP 800-63B password validation: length 10..=128, spaces & Unicode allowed,
/// blocks common weak passwords and email substring reuse (no arbitrary symbol rule).
pub fn validate_password_policy(password: &str, email: &str) -> SinResult<()> {
    let char_count = password.chars().count();
    if char_count < 10 {
        return Err(SinError::Validation(
            "kata sandi minimal 10 karakter (standar NIST SP 800-63B)".into(),
        ));
    }
    if char_count > 128 {
        return Err(SinError::Validation(
            "kata sandi maksimal 128 karakter".into(),
        ));
    }
    let lower = password.trim().to_ascii_lowercase();
    if COMMON_WEAK_PASSWORDS.contains(&lower.as_str()) {
        return Err(SinError::Validation(
            "kata sandi terlalu umum dan mudah ditebak; gunakan frasa unik minimal 10 karakter".into(),
        ));
    }
    if let Some(local) = email.split('@').next()
        && local.len() >= 4
        && lower.contains(&local.to_ascii_lowercase())
    {
        return Err(SinError::Validation(
            "kata sandi tidak boleh memuat nama pengguna dari alamat email Anda".into(),
        ));
    }
    Ok(())
}

pub fn hash_password(password: &str) -> SinResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon = argon2_instance()?;
    argon
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| SinError::Io(std::io::Error::other(format!("gagal melakukan hash kata sandi: {e}"))))
}

pub fn verify_password(password: &str, phc_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(phc_hash) else {
        return false;
    };
    let Ok(argon) = argon2_instance() else {
        return false;
    };
    argon.verify_password(password.as_bytes(), &parsed).is_ok()
}

/// Runs a constant-cost verification against a dummy hash when an email is not found
/// to prevent timing-based account enumeration.
pub fn dummy_password_verify(password: &str) {
    let dummy = "$argon2id$v=19$m=4096,t=1,p=1$c2ludGVzdHNhbHQxMjM0NQ$0123456789abcdef0123456789abcdef0123456789a";
    let _ = verify_password(password, dummy);
}

/// EA-02 safe IP masking for audit logs & session display.
pub fn mask_ip_for_audit(raw_ip: Option<&str>) -> Option<String> {
    let ip = raw_ip?.trim();
    if ip.is_empty() || ip.eq_ignore_ascii_case("unknown") {
        return None;
    }
    if let Ok(v4) = ip.parse::<std::net::Ipv4Addr>() {
        let o = v4.octets();
        return Some(format!("{}.{}.{}.0/24", o[0], o[1], o[2]));
    }
    if let Ok(v6) = ip.parse::<std::net::Ipv6Addr>() {
        let s = v6.segments();
        return Some(format!("{:x}:{:x}:{:x}::/48", s[0], s[1], s[2]));
    }
    Some("masked".to_string())
}

pub fn session_ttl_for_role(role: &str) -> (Duration, Duration) {
    if role == "super_admin" || role == "operator" {
        (Duration::hours(4), Duration::hours(12))
    } else {
        (Duration::hours(24), Duration::days(7))
    }
}

fn map_user_row(row: &sqlx::postgres::PgRow) -> SinResult<AuthUserPublic> {
    Ok(AuthUserPublic {
        user_id: row.try_get("user_id")?,
        email: row.try_get("email")?,
        full_name: row.try_get("full_name")?,
        organization: row.try_get("organization")?,
        role: row.try_get("role")?,
        status: row.try_get("status")?,
        email_verified: row.try_get("email_verified")?,
        max_api_keys: row.try_get("max_api_keys")?,
        failed_login_attempts: row.try_get("failed_login_attempts")?,
        locked_until: row.try_get("locked_until")?,
        last_login_at: row.try_get("last_login_at")?,
        password_changed_at: row.try_get("password_changed_at")?,
        suspend_reason: row.try_get("suspend_reason")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

fn map_incident_row(row: &sqlx::postgres::PgRow) -> SinResult<IncidentRecord> {
    Ok(IncidentRecord {
        incident_id: row.try_get("incident_id")?,
        user_id: row.try_get("user_id")?,
        reporter_email: row.try_get("reporter_email")?,
        key_id: row.try_get("key_id")?,
        category: row.try_get("category")?,
        severity: row.try_get("severity")?,
        title: row.try_get("title")?,
        description: row.try_get("description")?,
        status: row.try_get("status")?,
        resolution_note: row.try_get("resolution_note")?,
        resolved_by: row.try_get("resolved_by")?,
        resolved_at: row.try_get("resolved_at")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

fn parse_rfc3339_utc(raw: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

impl CentralStore {
    /// Writes an immutable audit event (EA-02: IP masked, caller must pass non-secret detail).
    pub async fn record_audit_log(&self, input: &AuditLogInput) {
        let audit_id = format!("aud_{}", Uuid::new_v4().simple());
        let now = Utc::now().to_rfc3339();
        let ip_masked = mask_ip_for_audit(input.ip_raw.as_deref());
        let _ = sqlx::query(
            "INSERT INTO auth_audit_logs (
                audit_id, actor_user_id, actor_role, action, target_type,
                target_id, outcome, ip_masked, detail, created_at
             ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)",
        )
        .bind(&audit_id)
        .bind(&input.actor_user_id)
        .bind(&input.actor_role)
        .bind(&input.action)
        .bind(&input.target_type)
        .bind(&input.target_id)
        .bind(&input.outcome)
        .bind(&ip_masked)
        .bind(&input.detail)
        .bind(&now)
        .execute(self.pool())
        .await;
    }

    pub async fn bootstrap_admin_user(
        &self,
        email: &str,
        password: &str,
        full_name: &str,
        organization: &str,
    ) -> SinResult<AuthUserPublic> {
        let norm_email = normalize_email(email)?;
        validate_password_policy(password, &norm_email)?;
        let existing = sqlx::query(
            "SELECT user_id, email, full_name, organization, role, status, email_verified,
                    max_api_keys, failed_login_attempts, locked_until, last_login_at,
                    password_changed_at, suspend_reason, created_at, updated_at
             FROM auth_users WHERE email = $1",
        )
        .bind(&norm_email)
        .fetch_optional(self.pool())
        .await?;

        if let Some(row) = existing {
            let user = map_user_row(&row)?;
            if user.role != "super_admin" || user.status != "active" {
                let now = Utc::now().to_rfc3339();
                sqlx::query(
                    "UPDATE auth_users SET role = 'super_admin', status = 'active', updated_at = $2
                     WHERE user_id = $1",
                )
                .bind(&user.user_id)
                .bind(&now)
                .execute(self.pool())
                .await?;
                return self.get_user_by_id(&user.user_id).await;
            }
            return Ok(user);
        }

        let user_id = format!("usr_{}", Uuid::new_v4().simple());
        let pw_hash = hash_password(password)?;
        let now = Utc::now().to_rfc3339();
        let name = if full_name.trim().is_empty() {
            "Administrator Sistem Insight Nasional"
        } else {
            full_name.trim()
        };
        let org = if organization.trim().is_empty() {
            "Hub BPS / Diskominfo"
        } else {
            organization.trim()
        };

        sqlx::query(
            "INSERT INTO auth_users (
                user_id, email, full_name, organization, role, status, password_hash,
                email_verified, max_api_keys, failed_login_attempts, password_changed_at,
                created_at, updated_at
             ) VALUES ($1,$2,$3,$4,'super_admin','active',$5,TRUE,25,0,$6,$6,$6)",
        )
        .bind(&user_id)
        .bind(&norm_email)
        .bind(name)
        .bind(org)
        .bind(&pw_hash)
        .bind(&now)
        .execute(self.pool())
        .await?;

        self.record_audit_log(&AuditLogInput {
            actor_user_id: Some(user_id.clone()),
            actor_role: "system".into(),
            action: "admin.bootstrap".into(),
            target_type: "user".into(),
            target_id: Some(user_id.clone()),
            outcome: "success".into(),
            ip_raw: None,
            detail: json!({ "organization": org }),
        })
        .await;

        self.get_user_by_id(&user_id).await
    }

    pub async fn register_user(
        &self,
        input: &RegisterUserInput,
        approval_required: bool,
        ip_raw: Option<&str>,
    ) -> SinResult<AuthUserPublic> {
        if let Some(hp) = input.website.as_deref()
            && !hp.trim().is_empty()
        {
            return Err(SinError::Validation(
                "permintaan registrasi ditolak oleh filter otomatis".into(),
            ));
        }

        let email = normalize_email(&input.email)?;
        let full_name = input.full_name.trim().to_string();
        let organization = input.organization.trim().to_string();
        if full_name.len() < 2 || full_name.len() > 100 {
            return Err(SinError::Validation(
                "nama lengkap wajib 2–100 karakter".into(),
            ));
        }
        if organization.len() < 2 || organization.len() > 120 {
            return Err(SinError::Validation(
                "nama instansi/organisasi wajib 2–120 karakter".into(),
            ));
        }
        validate_password_policy(&input.password, &email)?;
        assert_no_bnba_or_secret(
            &json!({ "full_name": full_name, "organization": organization }),
            "auth_register",
        )?;

        let exists: Option<String> =
            sqlx::query_scalar("SELECT user_id FROM auth_users WHERE email = $1")
                .bind(&email)
                .fetch_optional(self.pool())
                .await?;
        if exists.is_some() {
            return Err(SinError::Validation(
                "pendaftaran tidak dapat diproses dengan alamat email tersebut; coba masuk atau gunakan pemulihan sandi".into(),
            ));
        }

        let user_id = format!("usr_{}", Uuid::new_v4().simple());
        let pw_hash = hash_password(&input.password)?;
        let status = if approval_required {
            "pending_approval"
        } else {
            "active"
        };
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT INTO auth_users (
                user_id, email, full_name, organization, role, status, password_hash,
                email_verified, max_api_keys, failed_login_attempts, password_changed_at,
                created_at, updated_at
             ) VALUES ($1,$2,$3,$4,'developer',$5,$6,FALSE,$7,0,$8,$8,$8)",
        )
        .bind(&user_id)
        .bind(&email)
        .bind(&full_name)
        .bind(&organization)
        .bind(status)
        .bind(&pw_hash)
        .bind(DEFAULT_MAX_API_KEYS)
        .bind(&now)
        .execute(self.pool())
        .await?;

        self.record_audit_log(&AuditLogInput {
            actor_user_id: Some(user_id.clone()),
            actor_role: "developer".into(),
            action: "auth.register".into(),
            target_type: "user".into(),
            target_id: Some(user_id.clone()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({ "status": status, "organization": organization }),
        })
        .await;

        self.get_user_by_id(&user_id).await
    }

    pub async fn authenticate_user(
        &self,
        input: &LoginInput,
        user_agent: Option<&str>,
        ip_raw: Option<&str>,
    ) -> SinResult<IssuedSession> {
        let email = input.email.trim().to_ascii_lowercase();
        let row = sqlx::query(
            "SELECT user_id, email, full_name, organization, role, status, password_hash,
                    email_verified, max_api_keys, failed_login_attempts, locked_until,
                    last_login_at, password_changed_at, suspend_reason, created_at, updated_at
             FROM auth_users WHERE email = $1",
        )
        .bind(&email)
        .fetch_optional(self.pool())
        .await?;

        let Some(row) = row else {
            dummy_password_verify(&input.password);
            self.record_audit_log(&AuditLogInput {
                actor_user_id: None,
                actor_role: "anonymous".into(),
                action: "auth.login".into(),
                target_type: "session".into(),
                target_id: None,
                outcome: "denied_not_found".into(),
                ip_raw: ip_raw.map(ToString::to_string),
                detail: json!({}),
            })
            .await;
            return Err(SinError::PolicyBlocked(
                "Email atau kata sandi tidak valid.".into(),
            ));
        };

        let user = map_user_row(&row)?;
        let pw_hash: String = row.try_get("password_hash")?;
        let now = Utc::now();

        if let Some(ref lu) = user.locked_until
            && let Some(lock_dt) = parse_rfc3339_utc(lu)
            && lock_dt > now
        {
            self.record_audit_log(&AuditLogInput {
                actor_user_id: Some(user.user_id.clone()),
                actor_role: user.role.clone(),
                action: "auth.login".into(),
                target_type: "user".into(),
                target_id: Some(user.user_id.clone()),
                outcome: "denied_locked".into(),
                ip_raw: ip_raw.map(ToString::to_string),
                detail: json!({ "locked_until": lu }),
            })
            .await;
            return Err(SinError::PolicyBlocked(
                "Akun terkunci sementara karena beberapa kali gagal masuk. Coba lagi nanti atau hubungi administrator.".into(),
            ));
        }

        if !verify_password(&input.password, &pw_hash) {
            let attempts = user.failed_login_attempts + 1;
            let locked_until = if attempts >= MAX_FAILED_LOGIN_ATTEMPTS {
                Some((now + Duration::minutes(LOGIN_LOCKOUT_MINUTES)).to_rfc3339())
            } else {
                None
            };
            let _ = sqlx::query(
                "UPDATE auth_users
                 SET failed_login_attempts = $2, locked_until = $3, updated_at = $4
                 WHERE user_id = $1",
            )
            .bind(&user.user_id)
            .bind(attempts)
            .bind(&locked_until)
            .bind(now.to_rfc3339())
            .execute(self.pool())
            .await;
            self.record_audit_log(&AuditLogInput {
                actor_user_id: Some(user.user_id.clone()),
                actor_role: user.role.clone(),
                action: "auth.login".into(),
                target_type: "user".into(),
                target_id: Some(user.user_id.clone()),
                outcome: if locked_until.is_some() {
                    "denied_locked_triggered".into()
                } else {
                    "denied_bad_password".into()
                },
                ip_raw: ip_raw.map(ToString::to_string),
                detail: json!({ "failed_attempts": attempts }),
            })
            .await;
            return Err(SinError::PolicyBlocked(
                "Email atau kata sandi tidak valid.".into(),
            ));
        }

        if user.status != "active" {
            self.record_audit_log(&AuditLogInput {
                actor_user_id: Some(user.user_id.clone()),
                actor_role: user.role.clone(),
                action: "auth.login".into(),
                target_type: "user".into(),
                target_id: Some(user.user_id.clone()),
                outcome: format!("denied_{}", user.status),
                ip_raw: ip_raw.map(ToString::to_string),
                detail: json!({}),
            })
            .await;
            let msg = match user.status.as_str() {
                "pending_approval" => "Akun Anda sedang menunggu persetujuan administrator.",
                "suspended" => "Akun Anda sedang ditangguhkan. Anda dapat mengajukan banding lewat formulir insiden.",
                _ => "Akun ini tidak aktif. Hubungi administrator.",
            };
            return Err(SinError::PolicyBlocked(msg.into()));
        }

        let now_str = now.to_rfc3339();
        let _ = sqlx::query(
            "UPDATE auth_users
             SET failed_login_attempts = 0, locked_until = NULL, last_login_at = $2, updated_at = $2
             WHERE user_id = $1",
        )
        .bind(&user.user_id)
        .bind(&now_str)
        .execute(self.pool())
        .await;

        let issued = self
            .create_session_for_user(&user.user_id, &user.role, user_agent, ip_raw)
            .await?;

        self.record_audit_log(&AuditLogInput {
            actor_user_id: Some(user.user_id.clone()),
            actor_role: user.role.clone(),
            action: "auth.login".into(),
            target_type: "session".into(),
            target_id: Some(issued.session.session_id.clone()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({}),
        })
        .await;

        Ok(issued)
    }

    pub async fn create_session_for_user(
        &self,
        user_id: &str,
        role: &str,
        user_agent: Option<&str>,
        ip_raw: Option<&str>,
    ) -> SinResult<IssuedSession> {
        let raw_token = generate_opaque_token(32);
        let token_hash = sha256_hex(raw_token.as_bytes());
        let csrf_token = generate_opaque_token(24);
        let session_id = format!("ses_{}", Uuid::new_v4().simple());
        let now = Utc::now();
        let (_idle, abs_ttl) = session_ttl_for_role(role);
        let created_at = now.to_rfc3339();
        let expires_at = (now + abs_ttl).to_rfc3339();
        let ua_clean = user_agent
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(180).collect::<String>());
        let ip_masked = mask_ip_for_audit(ip_raw);

        sqlx::query(
            "INSERT INTO auth_sessions (
                session_id, user_id, token_hash, csrf_token, user_agent, ip_masked,
                created_at, last_seen_at, expires_at
             ) VALUES ($1,$2,$3,$4,$5,$6,$7,$7,$8)",
        )
        .bind(&session_id)
        .bind(user_id)
        .bind(&token_hash)
        .bind(&csrf_token)
        .bind(&ua_clean)
        .bind(&ip_masked)
        .bind(&created_at)
        .bind(&expires_at)
        .execute(self.pool())
        .await?;

        let user = self.get_user_by_id(user_id).await?;
        Ok(IssuedSession {
            raw_token,
            csrf_token,
            session: AuthSessionInfo {
                session_id,
                user_id: user_id.to_string(),
                user_agent: ua_clean,
                ip_masked,
                created_at: created_at.clone(),
                last_seen_at: created_at,
                expires_at,
                is_current: true,
            },
            user,
        })
    }

    pub async fn verify_session(&self, raw_token: &str) -> SinResult<Option<VerifiedSession>> {
        let trimmed = raw_token.trim();
        if trimmed.len() < 32 {
            return Ok(None);
        }
        let token_hash = sha256_hex(trimmed.as_bytes());
        let row = sqlx::query(
            "SELECT s.session_id, s.csrf_token, s.last_seen_at, s.expires_at, s.revoked_at,
                    u.user_id, u.email, u.full_name, u.organization, u.role, u.status,
                    u.email_verified, u.max_api_keys, u.failed_login_attempts, u.locked_until,
                    u.last_login_at, u.password_changed_at, u.suspend_reason,
                    u.created_at, u.updated_at
             FROM auth_sessions s
             JOIN auth_users u ON u.user_id = s.user_id
             WHERE s.token_hash = $1",
        )
        .bind(&token_hash)
        .fetch_optional(self.pool())
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };
        let session_id: String = row.try_get("session_id")?;
        let revoked_at: Option<String> = row.try_get("revoked_at")?;
        let expires_at: String = row.try_get("expires_at")?;
        let last_seen_at: String = row.try_get("last_seen_at")?;
        let user = map_user_row(&row)?;
        let now = Utc::now();

        if revoked_at.is_some() || user.status != "active" {
            return Ok(None);
        }
        let Some(exp_dt) = parse_rfc3339_utc(&expires_at) else {
            return Ok(None);
        };
        let (idle_ttl, _) = session_ttl_for_role(&user.role);
        if exp_dt <= now {
            let _ = self.revoke_session(&user.user_id, &session_id).await;
            return Ok(None);
        }
        if let Some(seen_dt) = parse_rfc3339_utc(&last_seen_at)
            && seen_dt + idle_ttl <= now
        {
            let _ = self.revoke_session(&user.user_id, &session_id).await;
            return Ok(None);
        }

        let _ = sqlx::query("UPDATE auth_sessions SET last_seen_at = $2 WHERE session_id = $1")
            .bind(&session_id)
            .bind(now.to_rfc3339())
            .execute(self.pool())
            .await;

        Ok(Some(VerifiedSession {
            session_id,
            csrf_token: row.try_get("csrf_token")?,
            expires_at,
            user,
        }))
    }

    pub async fn list_user_sessions(
        &self,
        user_id: &str,
        current_session_id: Option<&str>,
    ) -> SinResult<Vec<AuthSessionInfo>> {
        let now = Utc::now();
        let rows = sqlx::query(
            "SELECT session_id, user_id, user_agent, ip_masked, created_at, last_seen_at, expires_at
             FROM auth_sessions
             WHERE user_id = $1 AND revoked_at IS NULL
             ORDER BY last_seen_at DESC
             LIMIT 50",
        )
        .bind(user_id)
        .fetch_all(self.pool())
        .await?;

        let mut out = Vec::new();
        for r in rows {
            let exp: String = r.try_get("expires_at")?;
            if let Some(dt) = parse_rfc3339_utc(&exp)
                && dt <= now
            {
                continue;
            }
            let sid: String = r.try_get("session_id")?;
            out.push(AuthSessionInfo {
                is_current: current_session_id == Some(sid.as_str()),
                session_id: sid,
                user_id: r.try_get("user_id")?,
                user_agent: r.try_get("user_agent")?,
                ip_masked: r.try_get("ip_masked")?,
                created_at: r.try_get("created_at")?,
                last_seen_at: r.try_get("last_seen_at")?,
                expires_at: exp,
            });
        }
        Ok(out)
    }

    pub async fn revoke_session(&self, user_id: &str, session_id: &str) -> SinResult<bool> {
        let now = Utc::now().to_rfc3339();
        let res = sqlx::query(
            "UPDATE auth_sessions
             SET revoked_at = COALESCE(revoked_at, $3)
             WHERE session_id = $1 AND user_id = $2",
        )
        .bind(session_id)
        .bind(user_id)
        .bind(&now)
        .execute(self.pool())
        .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn revoke_all_user_sessions(&self, user_id: &str) -> SinResult<u64> {
        let now = Utc::now().to_rfc3339();
        let res = sqlx::query(
            "UPDATE auth_sessions
             SET revoked_at = COALESCE(revoked_at, $2)
             WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(user_id)
        .bind(&now)
        .execute(self.pool())
        .await?;
        Ok(res.rows_affected())
    }

    pub async fn get_user_by_id(&self, user_id: &str) -> SinResult<AuthUserPublic> {
        let row = sqlx::query(
            "SELECT user_id, email, full_name, organization, role, status, email_verified,
                    max_api_keys, failed_login_attempts, locked_until, last_login_at,
                    password_changed_at, suspend_reason, created_at, updated_at
             FROM auth_users WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_optional(self.pool())
        .await?
        .ok_or_else(|| SinError::NotFound(format!("pengguna `{user_id}` tidak ditemukan")))?;
        map_user_row(&row)
    }

    pub async fn change_password(
        &self,
        user_id: &str,
        current_password: &str,
        new_password: &str,
        ip_raw: Option<&str>,
    ) -> SinResult<()> {
        let row = sqlx::query("SELECT email, role, password_hash FROM auth_users WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(self.pool())
            .await?
            .ok_or_else(|| SinError::NotFound("akun tidak ditemukan".into()))?;
        let email: String = row.try_get("email")?;
        let role: String = row.try_get("role")?;
        let pw_hash: String = row.try_get("password_hash")?;

        if !verify_password(current_password, &pw_hash) {
            return Err(SinError::PolicyBlocked(
                "kata sandi saat ini tidak sesuai".into(),
            ));
        }
        validate_password_policy(new_password, &email)?;
        let new_hash = hash_password(new_password)?;
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "UPDATE auth_users
             SET password_hash = $2, password_changed_at = $3, updated_at = $3,
                 failed_login_attempts = 0, locked_until = NULL
             WHERE user_id = $1",
        )
        .bind(user_id)
        .bind(&new_hash)
        .bind(&now)
        .execute(self.pool())
        .await?;

        let revoked_sessions = self.revoke_all_user_sessions(user_id).await?;
        self.record_audit_log(&AuditLogInput {
            actor_user_id: Some(user_id.to_string()),
            actor_role: role,
            action: "auth.password_changed".into(),
            target_type: "user".into(),
            target_id: Some(user_id.to_string()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({ "revoked_sessions": revoked_sessions }),
        })
        .await;
        Ok(())
    }

    pub async fn create_recovery_token(
        &self,
        user_id: &str,
        purpose: &str,
        issued_by: Option<&str>,
    ) -> SinResult<RecoveryTokenIssued> {
        let _ = self.get_user_by_id(user_id).await?;
        let raw_token = format!("sinrec_{}", generate_opaque_token(24));
        let token_hash = sha256_hex(raw_token.as_bytes());
        let token_id = format!("rec_{}", Uuid::new_v4().simple());
        let now = Utc::now();
        let expires_at = (now + Duration::minutes(RECOVERY_TOKEN_TTL_MINUTES)).to_rfc3339();

        sqlx::query(
            "INSERT INTO auth_recovery_tokens (
                token_id, user_id, token_hash, purpose, issued_by, expires_at, created_at
             ) VALUES ($1,$2,$3,$4,$5,$6,$7)",
        )
        .bind(&token_id)
        .bind(user_id)
        .bind(&token_hash)
        .bind(purpose)
        .bind(issued_by)
        .bind(&expires_at)
        .bind(now.to_rfc3339())
        .execute(self.pool())
        .await?;

        self.record_audit_log(&AuditLogInput {
            actor_user_id: issued_by.map(ToString::to_string),
            actor_role: if issued_by.is_some() { "super_admin" } else { "system" }.into(),
            action: "auth.recovery_token_issued".into(),
            target_type: "user".into(),
            target_id: Some(user_id.to_string()),
            outcome: "success".into(),
            ip_raw: None,
            detail: json!({ "purpose": purpose, "ttl_minutes": RECOVERY_TOKEN_TTL_MINUTES }),
        })
        .await;

        Ok(RecoveryTokenIssued {
            token_id,
            raw_token,
            purpose: purpose.to_string(),
            expires_at,
            warning: "Kode pemulihan satu kali (berlaku 30 menit). Serahkan melalui saluran resmi terverifikasi.".into(),
        })
    }

    /// Creates a recovery ticket without disclosing whether the email exists (anti-enumeration).
    pub async fn request_password_reset_by_email(
        &self,
        raw_email: &str,
        ip_raw: Option<&str>,
    ) -> SinResult<()> {
        let email = raw_email.trim().to_ascii_lowercase();
        let found: Option<(String, String)> =
            sqlx::query_as("SELECT user_id, full_name FROM auth_users WHERE email = $1")
                .bind(&email)
                .fetch_optional(self.pool())
                .await?;
        if let Some((user_id, full_name)) = found {
            let _ = self
                .create_incident(
                    Some(&user_id),
                    &CreateIncidentInput {
                        category: "password_recovery".into(),
                        severity: Some("normal".into()),
                        key_id: None,
                        reporter_email: Some(email.clone()),
                        title: format!("Permintaan pemulihan sandi ({full_name})"),
                        description: "Pengguna meminta kode pemulihan kata sandi satu kali melalui halaman masuk.".into(),
                    },
                    ip_raw,
                )
                .await;
        }
        Ok(())
    }

    pub async fn confirm_password_reset(
        &self,
        raw_token: &str,
        new_password: &str,
        ip_raw: Option<&str>,
    ) -> SinResult<AuthUserPublic> {
        let trimmed = raw_token.trim();
        if !trimmed.starts_with("sinrec_") || trimmed.len() < 24 {
            return Err(SinError::Validation("format kode pemulihan tidak valid".into()));
        }
        let token_hash = sha256_hex(trimmed.as_bytes());
        let row = sqlx::query(
            "SELECT r.token_id, r.user_id, r.expires_at, r.used_at, u.email, u.role
             FROM auth_recovery_tokens r
             JOIN auth_users u ON u.user_id = r.user_id
             WHERE r.token_hash = $1",
        )
        .bind(&token_hash)
        .fetch_optional(self.pool())
        .await?
        .ok_or_else(|| SinError::PolicyBlocked("kode pemulihan tidak valid atau kedaluwarsa".into()))?;

        let token_id: String = row.try_get("token_id")?;
        let user_id: String = row.try_get("user_id")?;
        let expires_at: String = row.try_get("expires_at")?;
        let used_at: Option<String> = row.try_get("used_at")?;
        let email: String = row.try_get("email")?;
        let role: String = row.try_get("role")?;
        let now = Utc::now();

        if used_at.is_some() {
            return Err(SinError::PolicyBlocked("kode pemulihan sudah pernah digunakan".into()));
        }
        if let Some(dt) = parse_rfc3339_utc(&expires_at)
            && dt <= now
        {
            return Err(SinError::PolicyBlocked("kode pemulihan sudah kedaluwarsa".into()));
        }

        validate_password_policy(new_password, &email)?;
        let pw_hash = hash_password(new_password)?;
        let now_str = now.to_rfc3339();

        sqlx::query(
            "UPDATE auth_recovery_tokens SET used_at = $2 WHERE token_id = $1 AND used_at IS NULL",
        )
        .bind(&token_id)
        .bind(&now_str)
        .execute(self.pool())
        .await?;

        sqlx::query(
            "UPDATE auth_users
             SET password_hash = $2, password_changed_at = $3, updated_at = $3,
                 failed_login_attempts = 0, locked_until = NULL
             WHERE user_id = $1",
        )
        .bind(&user_id)
        .bind(&pw_hash)
        .bind(&now_str)
        .execute(self.pool())
        .await?;

        let revoked_sessions = self.revoke_all_user_sessions(&user_id).await?;
        self.record_audit_log(&AuditLogInput {
            actor_user_id: Some(user_id.clone()),
            actor_role: role,
            action: "auth.password_reset_confirmed".into(),
            target_type: "user".into(),
            target_id: Some(user_id.clone()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({ "revoked_sessions": revoked_sessions }),
        })
        .await;

        self.get_user_by_id(&user_id).await
    }

    pub async fn list_audit_logs(
        &self,
        action_filter: Option<&str>,
        actor_filter: Option<&str>,
        limit: i64,
    ) -> SinResult<Vec<AuditLogEntry>> {
        let rows = sqlx::query(
            "SELECT audit_id, actor_user_id, actor_role, action, target_type,
                    target_id, outcome, ip_masked, detail, created_at
             FROM auth_audit_logs
             WHERE ($1::text IS NULL OR action = $1)
               AND ($2::text IS NULL OR actor_user_id = $2)
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(action_filter.map(str::trim).filter(|s| !s.is_empty()))
        .bind(actor_filter.map(str::trim).filter(|s| !s.is_empty()))
        .bind(limit.clamp(1, 300))
        .fetch_all(self.pool())
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(AuditLogEntry {
                audit_id: r.try_get("audit_id")?,
                actor_user_id: r.try_get("actor_user_id")?,
                actor_role: r.try_get("actor_role")?,
                action: r.try_get("action")?,
                target_type: r.try_get("target_type")?,
                target_id: r.try_get("target_id")?,
                outcome: r.try_get("outcome")?,
                ip_masked: r.try_get("ip_masked")?,
                detail: r.try_get("detail")?,
                created_at: r.try_get("created_at")?,
            });
        }
        Ok(out)
    }

    pub async fn create_incident(
        &self,
        user_id: Option<&str>,
        input: &CreateIncidentInput,
        ip_raw: Option<&str>,
    ) -> SinResult<IncidentRecord> {
        let category = input.category.trim().to_ascii_lowercase();
        if !ALLOWED_INCIDENT_CATEGORIES.contains(&category.as_str()) {
            return Err(SinError::Validation(format!(
                "kategori insiden tidak sah; pilihan: {}",
                ALLOWED_INCIDENT_CATEGORIES.join(", ")
            )));
        }
        let severity = input
            .severity
            .as_deref()
            .unwrap_or("normal")
            .trim()
            .to_ascii_lowercase();
        if !ALLOWED_INCIDENT_SEVERITIES.contains(&severity.as_str()) {
            return Err(SinError::Validation("tingkat keparahan tidak sah".into()));
        }
        let title = input.title.trim().to_string();
        let description = input.description.trim().to_string();
        if title.len() < 4 || title.len() > 140 {
            return Err(SinError::Validation("judul laporan wajib 4–140 karakter".into()));
        }
        if description.len() < 10 || description.len() > 1500 {
            return Err(SinError::Validation(
                "uraian laporan wajib 10–1500 karakter".into(),
            ));
        }
        assert_no_bnba_or_secret(
            &json!({ "title": title, "description": description }),
            "auth_incident",
        )?;

        let reporter_email = input
            .reporter_email
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(normalize_email)
            .transpose()?;
        let key_id = input
            .key_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(80).collect::<String>());
        let incident_id = format!("inc_{}", Uuid::new_v4().simple());
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT INTO auth_incidents (
                incident_id, user_id, reporter_email, key_id, category, severity,
                title, description, status, created_at, updated_at
             ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,'open',$9,$9)",
        )
        .bind(&incident_id)
        .bind(user_id)
        .bind(&reporter_email)
        .bind(&key_id)
        .bind(&category)
        .bind(&severity)
        .bind(&title)
        .bind(&description)
        .bind(&now)
        .execute(self.pool())
        .await?;

        self.record_audit_log(&AuditLogInput {
            actor_user_id: user_id.map(ToString::to_string),
            actor_role: if user_id.is_some() { "developer" } else { "public" }.into(),
            action: "incident.created".into(),
            target_type: "incident".into(),
            target_id: Some(incident_id.clone()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({ "category": category, "severity": severity }),
        })
        .await;

        let row = sqlx::query("SELECT * FROM auth_incidents WHERE incident_id = $1")
            .bind(&incident_id)
            .fetch_one(self.pool())
            .await?;
        map_incident_row(&row)
    }

    pub async fn list_incidents(
        &self,
        user_id: Option<&str>,
        status: Option<&str>,
        limit: i64,
    ) -> SinResult<Vec<IncidentRecord>> {
        let rows = sqlx::query(
            "SELECT * FROM auth_incidents
             WHERE ($1::text IS NULL OR user_id = $1)
               AND ($2::text IS NULL OR status = $2)
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(user_id.map(str::trim).filter(|s| !s.is_empty()))
        .bind(status.map(str::trim).filter(|s| !s.is_empty() && *s != "all"))
        .bind(limit.clamp(1, 200))
        .fetch_all(self.pool())
        .await?;

        rows.iter().map(map_incident_row).collect()
    }

    pub async fn resolve_incident(
        &self,
        incident_id: &str,
        input: &ResolveIncidentInput,
        admin_actor_id: Option<&str>,
        ip_raw: Option<&str>,
    ) -> SinResult<IncidentRecord> {
        let status = input.status.trim().to_ascii_lowercase();
        if !ALLOWED_INCIDENT_STATUSES.contains(&status.as_str()) {
            return Err(SinError::Validation("status tiket tidak sah".into()));
        }
        let note = input
            .resolution_note
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(1000).collect::<String>());
        let now = Utc::now().to_rfc3339();
        let resolved_at = if matches!(status.as_str(), "resolved" | "rejected") {
            Some(now.clone())
        } else {
            None
        };
        let resolved_by = admin_actor_id.unwrap_or("admin_env").to_string();

        let res = sqlx::query(
            "UPDATE auth_incidents
             SET status = $2, resolution_note = COALESCE($3, resolution_note),
                 resolved_by = $4, resolved_at = COALESCE($5, resolved_at), updated_at = $6
             WHERE incident_id = $1",
        )
        .bind(incident_id)
        .bind(&status)
        .bind(&note)
        .bind(&resolved_by)
        .bind(&resolved_at)
        .bind(&now)
        .execute(self.pool())
        .await?;
        if res.rows_affected() == 0 {
            return Err(SinError::NotFound(format!("tiket `{incident_id}` tidak ditemukan")));
        }

        self.record_audit_log(&AuditLogInput {
            actor_user_id: admin_actor_id.map(ToString::to_string),
            actor_role: "super_admin".into(),
            action: "incident.updated".into(),
            target_type: "incident".into(),
            target_id: Some(incident_id.to_string()),
            outcome: status.clone(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({ "status": status }),
        })
        .await;

        let row = sqlx::query("SELECT * FROM auth_incidents WHERE incident_id = $1")
            .bind(incident_id)
            .fetch_one(self.pool())
            .await?;
        map_incident_row(&row)
    }

    pub async fn list_users_admin(
        &self,
        status: Option<&str>,
        q: Option<&str>,
        limit: i64,
    ) -> SinResult<Vec<AuthUserPublic>> {
        let q_like = q
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s.to_ascii_lowercase()));
        let rows = sqlx::query(
            "SELECT user_id, email, full_name, organization, role, status, email_verified,
                    max_api_keys, failed_login_attempts, locked_until, last_login_at,
                    password_changed_at, suspend_reason, created_at, updated_at
             FROM auth_users
             WHERE ($1::text IS NULL OR status = $1)
               AND ($2::text IS NULL OR lower(email) LIKE $2 OR lower(full_name) LIKE $2 OR lower(organization) LIKE $2)
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(status.map(str::trim).filter(|s| !s.is_empty() && *s != "all"))
        .bind(q_like)
        .bind(limit.clamp(1, 200))
        .fetch_all(self.pool())
        .await?;

        rows.iter().map(map_user_row).collect()
    }

    pub async fn admin_update_user(
        &self,
        user_id: &str,
        input: &AdminUpdateUserInput,
        admin_actor_id: Option<&str>,
        ip_raw: Option<&str>,
    ) -> SinResult<AuthUserPublic> {
        let current = self.get_user_by_id(user_id).await?;
        let new_status = match input.status.as_deref() {
            Some(s) => {
                let st = s.trim().to_ascii_lowercase();
                if !ALLOWED_USER_STATUSES.contains(&st.as_str()) {
                    return Err(SinError::Validation("status pengguna tidak sah".into()));
                }
                st
            }
            None => current.status.clone(),
        };
        let new_role = match input.role.as_deref() {
            Some(r) => {
                let rl = r.trim().to_ascii_lowercase();
                if !ALLOWED_USER_ROLES.contains(&rl.as_str()) {
                    return Err(SinError::Validation("peran pengguna tidak sah".into()));
                }
                rl
            }
            None => current.role.clone(),
        };
        let new_max = input.max_api_keys.unwrap_or(current.max_api_keys).clamp(0, 100);
        let reason = input
            .suspend_reason
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(300).collect::<String>());
        let final_reason = if matches!(new_status.as_str(), "suspended" | "deactivated") {
            reason.or(current.suspend_reason)
        } else {
            None
        };
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "UPDATE auth_users
             SET status = $2, role = $3, max_api_keys = $4, suspend_reason = $5, updated_at = $6
             WHERE user_id = $1",
        )
        .bind(user_id)
        .bind(&new_status)
        .bind(&new_role)
        .bind(new_max)
        .bind(&final_reason)
        .bind(&now)
        .execute(self.pool())
        .await?;

        let mut revoked_sessions = 0u64;
        if matches!(new_status.as_str(), "suspended" | "deactivated") {
            revoked_sessions = self.revoke_all_user_sessions(user_id).await?;
        }

        self.record_audit_log(&AuditLogInput {
            actor_user_id: admin_actor_id.map(ToString::to_string),
            actor_role: "super_admin".into(),
            action: "admin.user_updated".into(),
            target_type: "user".into(),
            target_id: Some(user_id.to_string()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({
                "status_from": current.status,
                "status_to": new_status,
                "role_to": new_role,
                "max_api_keys": new_max,
                "revoked_sessions": revoked_sessions
            }),
        })
        .await;

        self.get_user_by_id(user_id).await
    }

    pub async fn admin_unlock_user(
        &self,
        user_id: &str,
        admin_actor_id: Option<&str>,
        ip_raw: Option<&str>,
    ) -> SinResult<AuthUserPublic> {
        let now = Utc::now().to_rfc3339();
        let res = sqlx::query(
            "UPDATE auth_users
             SET failed_login_attempts = 0, locked_until = NULL, updated_at = $2
             WHERE user_id = $1",
        )
        .bind(user_id)
        .bind(&now)
        .execute(self.pool())
        .await?;
        if res.rows_affected() == 0 {
            return Err(SinError::NotFound("pengguna tidak ditemukan".into()));
        }
        self.record_audit_log(&AuditLogInput {
            actor_user_id: admin_actor_id.map(ToString::to_string),
            actor_role: "super_admin".into(),
            action: "admin.user_unlocked".into(),
            target_type: "user".into(),
            target_id: Some(user_id.to_string()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({}),
        })
        .await;
        self.get_user_by_id(user_id).await
    }

    pub async fn admin_auth_overview(&self) -> SinResult<AdminAuthOverview> {
        let now_str = Utc::now().to_rfc3339();
        let since_24h = (Utc::now() - Duration::hours(24)).to_rfc3339();
        let row = sqlx::query(
            "SELECT
                (SELECT COUNT(*) FROM auth_users) AS total_users,
                (SELECT COUNT(*) FROM auth_users WHERE status = 'active') AS active_users,
                (SELECT COUNT(*) FROM auth_users WHERE status = 'pending_approval') AS pending_users,
                (SELECT COUNT(*) FROM auth_users WHERE status = 'suspended') AS suspended_users,
                (SELECT COUNT(*) FROM auth_users WHERE locked_until IS NOT NULL AND locked_until > $1) AS locked_users,
                (SELECT COUNT(*) FROM auth_sessions WHERE revoked_at IS NULL AND expires_at > $1) AS active_sessions,
                (SELECT COUNT(*) FROM api_keys) AS total_keys,
                (SELECT COUNT(*) FROM api_keys WHERE status = 'active' AND revoked_at IS NULL) AS active_keys,
                (SELECT COUNT(*) FROM api_keys WHERE status = 'rotating' AND revoked_at IS NULL) AS rotating_keys,
                (SELECT COUNT(*) FROM api_keys WHERE status = 'revoked' OR revoked_at IS NOT NULL) AS revoked_keys,
                (SELECT COUNT(*) FROM auth_incidents WHERE status IN ('open', 'in_review')) AS open_incidents,
                (SELECT COUNT(*) FROM auth_audit_logs WHERE created_at >= $2) AS audit_events_24h",
        )
        .bind(&now_str)
        .bind(&since_24h)
        .fetch_one(self.pool())
        .await?;

        Ok(AdminAuthOverview {
            total_users: row.try_get("total_users")?,
            active_users: row.try_get("active_users")?,
            pending_users: row.try_get("pending_users")?,
            suspended_users: row.try_get("suspended_users")?,
            locked_users: row.try_get("locked_users")?,
            active_sessions: row.try_get("active_sessions")?,
            total_keys: row.try_get("total_keys")?,
            active_keys: row.try_get("active_keys")?,
            rotating_keys: row.try_get("rotating_keys")?,
            revoked_keys: row.try_get("revoked_keys")?,
            open_incidents: row.try_get("open_incidents")?,
            audit_events_24h: row.try_get("audit_events_24h")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nist_password_policy_and_email_validation_work() {
        assert!(normalize_email("  Peneliti@Untan.AC.ID ").unwrap() == "peneliti@untan.ac.id");
        assert!(normalize_email("bukan-email").is_err());
        assert!(normalize_email("a@b").is_err());

        assert!(validate_password_policy("data statistik mempawah 2026", "peneliti@untan.ac.id").is_ok());
        assert!(validate_password_policy("pendek", "peneliti@untan.ac.id").is_err());
        assert!(validate_password_policy("password123", "peneliti@untan.ac.id").is_err());
        assert!(validate_password_policy("my-peneliti-secret", "peneliti@untan.ac.id").is_err());
    }

    #[test]
    fn argon2id_hash_verify_and_ip_masking_work() {
        let h = hash_password("kopi mempawah pagi ini").expect("hash");
        assert!(h.starts_with("$argon2id$"));
        assert!(verify_password("kopi mempawah pagi ini", &h));
        assert!(!verify_password("salah sandi", &h));

        assert_eq!(mask_ip_for_audit(Some("103.10.22.47")).as_deref(), Some("103.10.22.0/24"));
        assert_eq!(mask_ip_for_audit(Some("2001:db8:abcd:1::42")).as_deref(), Some("2001:db8:abcd::/48"));
        assert_eq!(mask_ip_for_audit(Some("unknown")), None);
        assert!(generate_opaque_token(32).len() == 64);
    }
}
