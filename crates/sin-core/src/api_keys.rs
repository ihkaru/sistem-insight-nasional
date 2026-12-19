use std::net::Ipv4Addr;

use argon2::password_hash::rand_core::{OsRng, RngCore};
use chrono::{DateTime, Duration, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::api_guard::{constant_time_eq, sha256_hex};
use crate::auth::{AuditLogInput, mask_ip_for_audit};
use crate::error::{SinError, SinResult};
use crate::models::assert_no_bnba_or_secret;
use crate::store::CentralStore;

pub const API_KEY_PREFIX: &str = "sin_live_";
pub const DEFAULT_SELF_SERVICE_RATE_LIMIT: i32 = 120;
pub const DEFAULT_KEY_EXPIRY_DAYS: i64 = 365;
pub const MAX_GRACE_HOURS: i64 = 168;

pub const ALLOWED_SELF_SERVICE_SCOPES: &[&str] = &[
    "read:all",
    "read:observations",
    "read:dashboards",
    "read:progress",
    "read:geo",
    "read:documents",
    "read:articles",
];

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ApiKeyRegisterInput {
    pub app_name: String,
    pub organization: String,
    pub purpose: String,
    #[serde(default)]
    pub contact_email: Option<String>,
    #[serde(default)]
    pub scopes: Vec<String>,
    #[serde(default)]
    pub expires_in_days: Option<i64>,
    #[serde(default)]
    pub allowed_ips: Vec<String>,
    /// Anti-bot honeypot field; must stay empty for legitimate requests.
    #[serde(default)]
    pub website: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AdminUpdateApiKeyInput {
    #[serde(default)]
    pub rate_limit_per_min: Option<i32>,
    #[serde(default)]
    pub scopes: Option<Vec<String>>,
    #[serde(default)]
    pub allowed_ips: Option<Vec<String>>,
    #[serde(default)]
    pub expires_in_days: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ApiKeyMetadata {
    pub key_id: String,
    pub key_prefix: String,
    pub user_id: Option<String>,
    pub owner_email: Option<String>,
    pub owner_name: Option<String>,
    pub app_name: String,
    pub organization: String,
    pub purpose: String,
    pub scopes: Vec<String>,
    pub allowed_ips: Vec<String>,
    pub rate_limit_per_min: i32,
    pub status: String,
    pub request_count: i64,
    pub error_count: i64,
    pub rate_limit_hits: i64,
    pub last_used_at: Option<String>,
    pub last_used_ip: Option<String>,
    pub last_error_code: Option<String>,
    pub grace_until: Option<String>,
    pub rotated_from_key_id: Option<String>,
    pub expires_at: Option<String>,
    pub revoked_at: Option<String>,
    pub revoke_reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ApiKeyIssuedResponse {
    /// Plaintext secret key; displayed ONCE ONLY upon creation or rotation.
    pub api_key: String,
    pub warning: String,
    pub metadata: ApiKeyMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_key: Option<ApiKeyMetadata>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiKeyFormatCheck {
    ValidV2 {
        lookup_prefix: String,
        checksum: String,
    },
    ValidLegacyV1 {
        lookup_prefix: String,
    },
    InvalidPrefix,
    InvalidLength,
    InvalidChecksum {
        expected: String,
        got: String,
    },
    Malformed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiKeyVerification {
    Active {
        key_id: String,
        key_prefix: String,
        user_id: Option<String>,
        app_name: String,
        scopes: Vec<String>,
        allowed_ips: Vec<String>,
        rate_limit_per_min: u32,
        status: String,
        grace_until: Option<String>,
    },
    Revoked,
    Expired,
    AccountSuspended,
    InvalidChecksum,
    NotFound,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KeyDiagnosisReport {
    pub format_valid: bool,
    pub format_version: String,
    pub checksum_ok: bool,
    pub lookup_prefix: Option<String>,
    pub status: String,
    pub hints: Vec<String>,
    pub metadata: Option<ApiKeyMetadata>,
}

fn crc32_hex(input: &str) -> String {
    format!("{:08x}", crc32fast::hash(input.as_bytes()))
}

fn is_lower_hex(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Generates a v2 structured API key: `sin_live_<8hex_lookup>_<48hex_csprng>_<8hex_crc32>`.
/// Returns `(raw_key, lookup_prefix, sha256_hash)`.
pub fn generate_prefixed_api_key() -> (String, String, String) {
    let mut lookup_bytes = [0u8; 4];
    let mut secret_bytes = [0u8; 24];
    OsRng.fill_bytes(&mut lookup_bytes);
    OsRng.fill_bytes(&mut secret_bytes);
    let lookup_hex = hex::encode(lookup_bytes);
    let secret_hex = hex::encode(secret_bytes);
    let body = format!("{API_KEY_PREFIX}{lookup_hex}_{secret_hex}");
    let checksum = crc32_hex(&body);
    let raw_key = format!("{body}_{checksum}");
    let lookup_prefix = format!("{API_KEY_PREFIX}{lookup_hex}");
    let key_hash = sha256_hex(raw_key.as_bytes());
    (raw_key, lookup_prefix, key_hash)
}

/// Validates key format & CRC32 checksum in O(1) before querying PostgreSQL.
/// Accepts both v2 (`sin_live_<8hex>_<48hex>_<8hex>`) and legacy v1 (`sin_live_<64hex>`).
pub fn validate_key_format(raw_key: &str) -> ApiKeyFormatCheck {
    let trimmed = raw_key.trim();
    if !trimmed.starts_with(API_KEY_PREFIX) {
        return ApiKeyFormatCheck::InvalidPrefix;
    }
    let rest = &trimmed[API_KEY_PREFIX.len()..];
    if rest.contains('_') {
        let parts: Vec<&str> = rest.split('_').collect();
        if parts.len() != 3 {
            return ApiKeyFormatCheck::Malformed;
        }
        let (lookup, secret, checksum) = (parts[0], parts[1], parts[2]);
        if lookup.len() != 8 || secret.len() != 48 || checksum.len() != 8 {
            return ApiKeyFormatCheck::InvalidLength;
        }
        if !is_lower_hex(lookup) || !is_lower_hex(secret) || !is_lower_hex(checksum) {
            return ApiKeyFormatCheck::Malformed;
        }
        let body = format!("{API_KEY_PREFIX}{lookup}_{secret}");
        let expected = crc32_hex(&body);
        let got = checksum.to_ascii_lowercase();
        if !constant_time_eq(expected.as_bytes(), got.as_bytes()) {
            return ApiKeyFormatCheck::InvalidChecksum { expected, got };
        }
        ApiKeyFormatCheck::ValidV2 {
            lookup_prefix: format!("{API_KEY_PREFIX}{lookup}"),
            checksum: got,
        }
    } else {
        if rest.len() != 64 {
            return ApiKeyFormatCheck::InvalidLength;
        }
        if !is_lower_hex(rest) {
            return ApiKeyFormatCheck::Malformed;
        }
        ApiKeyFormatCheck::ValidLegacyV1 {
            lookup_prefix: trimmed.chars().take(17).collect(),
        }
    }
}

pub fn normalize_allowed_ips(ips: &[String]) -> SinResult<Vec<String>> {
    let mut out = Vec::new();
    for raw in ips {
        let entry = raw.trim().to_string();
        if entry.is_empty() {
            continue;
        }
        if let Some((ip_part, prefix_part)) = entry.split_once('/') {
            let _: Ipv4Addr = ip_part.parse().map_err(|_| {
                SinError::Validation(format!("entri CIDR IP allowlist tidak valid: `{entry}`"))
            })?;
            let bits: u8 = prefix_part.parse().map_err(|_| {
                SinError::Validation(format!("prefix CIDR IP allowlist tidak valid: `{entry}`"))
            })?;
            if bits > 32 {
                return Err(SinError::Validation(format!(
                    "prefix CIDR IPv4 harus 0–32: `{entry}`"
                )));
            }
        } else if entry.parse::<std::net::IpAddr>().is_err() {
            return Err(SinError::Validation(format!(
                "alamat IP allowlist tidak valid: `{entry}`"
            )));
        }
        if !out.contains(&entry) {
            out.push(entry);
        }
    }
    if out.len() > 32 {
        return Err(SinError::Validation("maksimal 32 entri IP allowlist per kunci".into()));
    }
    Ok(out)
}

pub fn ip_matches_allowlist(client_ip: &str, allowed_ips: &[String]) -> bool {
    if allowed_ips.is_empty() {
        return true;
    }
    let ip = client_ip.trim();
    if ip.is_empty() || ip.eq_ignore_ascii_case("unknown") {
        return false;
    }
    let parsed_v4 = ip.parse::<Ipv4Addr>().ok();
    for rule in allowed_ips {
        let r = rule.trim();
        if r == ip {
            return true;
        }
        if let (Some(addr), Some((net_s, bits_s))) = (parsed_v4, r.split_once('/'))
            && let (Ok(net), Ok(bits)) = (net_s.parse::<Ipv4Addr>(), bits_s.parse::<u8>())
            && bits <= 32
        {
            let mask = if bits == 0 {
                0u32
            } else {
                !0u32 << (32 - bits)
            };
            if (u32::from(addr) & mask) == (u32::from(net) & mask) {
                return true;
            }
        }
    }
    false
}

/// Evaluates granular least-privilege scopes for API routes.
pub fn scope_allows_request(scopes: &[String], method: &str, path: &str) -> bool {
    let is_write = !matches!(method, "GET" | "HEAD" | "OPTIONS");
    let has = |s: &str| scopes.iter().any(|x| x == s);
    let has_admin = has("write:admin");

    if path.ends_with("/auth/keys/me")
        || path.ends_with("/auth/keys/rotate")
        || path.ends_with("/auth/keys/revoke")
    {
        return true;
    }
    let is_legacy_admin_keys = path.ends_with("/auth/keys")
        || (path.contains("/auth/keys/") && path.ends_with("/revoke"));
    if is_legacy_admin_keys || path.contains("/admin/auth") {
        return has_admin;
    }
    if is_write {
        return has_admin;
    }
    if has_admin || has("read:all") {
        return true;
    }

    let p = path.strip_prefix("/api/v1").unwrap_or(path);
    let matches_any = |prefixes: &[&str]| prefixes.iter().any(|pre| p.starts_with(pre));

    if matches_any(&[
        "/observations",
        "/indicators",
        "/trace",
        "/contexts",
        "/codelists",
        "/activities",
        "/actors",
        "/runs",
        "/artifacts",
    ]) {
        return has("read:observations");
    }
    if matches_any(&[
        "/growth-quality",
        "/welfare",
        "/macro-targets",
        "/policy-brief",
        "/governance",
        "/quality",
        "/diversity",
        "/db/",
        "/doctor",
        "/anomalies",
        "/sources/",
    ]) {
        return has("read:dashboards");
    }
    if matches_any(&[
        "/todos",
        "/calendar",
        "/timeline",
        "/jurisdictions",
        "/taxonomy",
        "/architecture",
    ]) {
        return has("read:progress");
    }
    if matches_any(&["/geo"]) {
        return has("read:geo");
    }
    if matches_any(&["/documents", "/search", "/graph"]) {
        return has("read:documents");
    }
    if matches_any(&["/articles"]) {
        return has("read:articles");
    }
    if matches_any(&["/deck/reactions", "/feedback"]) {
        return has_admin;
    }

    true
}

pub fn normalize_self_service_scopes(requested: &[String]) -> SinResult<Vec<String>> {
    if requested.is_empty() {
        return Ok(vec!["read:all".to_string()]);
    }
    let mut out = Vec::new();
    for raw in requested {
        let s = raw.trim().to_lowercase();
        if s.is_empty() {
            continue;
        }
        if !ALLOWED_SELF_SERVICE_SCOPES.contains(&s.as_str()) {
            return Err(SinError::Validation(format!(
                "cakupan (scope) `{s}` tidak diizinkan untuk registrasi mandiri; pilihan sah: {}",
                ALLOWED_SELF_SERVICE_SCOPES.join(", ")
            )));
        }
        if !out.contains(&s) {
            out.push(s);
        }
    }
    if out.is_empty() {
        out.push("read:all".to_string());
    }
    Ok(out)
}

#[allow(clippy::type_complexity)]
pub fn validate_registration_input(
    input: &ApiKeyRegisterInput,
) -> SinResult<(String, String, String, Option<String>, Vec<String>, Vec<String>, i64)> {
    if let Some(hp) = input.website.as_deref()
        && !hp.trim().is_empty()
    {
        return Err(SinError::Validation(
            "permintaan registrasi ditolak oleh filter otomatis".into(),
        ));
    }

    let app_name = input.app_name.trim().to_string();
    let organization = input.organization.trim().to_string();
    let purpose = input.purpose.trim().to_string();

    if app_name.len() < 2 || app_name.len() > 80 {
        return Err(SinError::Validation(
            "nama aplikasi (`app_name`) wajib 2–80 karakter".into(),
        ));
    }
    if organization.len() < 2 || organization.len() > 100 {
        return Err(SinError::Validation(
            "nama instansi/organisasi (`organization`) wajib 2–100 karakter".into(),
        ));
    }
    if purpose.len() < 5 || purpose.len() > 300 {
        return Err(SinError::Validation(
            "tujuan penggunaan (`purpose`) wajib 5–300 karakter".into(),
        ));
    }

    let contact_email = input
        .contact_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    if let Some(ref em) = contact_email
        && (!em.contains('@') || em.len() > 120)
    {
        return Err(SinError::Validation(
            "format `contact_email` tidak valid".into(),
        ));
    }

    assert_no_bnba_or_secret(
        &json!({
            "app_name": app_name,
            "organization": organization,
            "purpose": purpose,
        }),
        "api_key_register",
    )?;

    let scopes = normalize_self_service_scopes(&input.scopes)?;
    let allowed_ips = normalize_allowed_ips(&input.allowed_ips)?;
    let days = input
        .expires_in_days
        .unwrap_or(DEFAULT_KEY_EXPIRY_DAYS)
        .clamp(7, 730);

    Ok((app_name, organization, purpose, contact_email, scopes, allowed_ips, days))
}

fn parse_string_array_json(val: &Value, default_all: bool) -> Vec<String> {
    val.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_else(|| {
            if default_all {
                vec!["read:all".to_string()]
            } else {
                Vec::new()
            }
        })
}

fn parse_rfc3339_utc(raw: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

fn map_api_key_row(row: &sqlx::postgres::PgRow, include_owner: bool) -> SinResult<ApiKeyMetadata> {
    let scopes_val: Value = row.try_get("scopes")?;
    let ips_val: Value = row.try_get("allowed_ips")?;
    let owner_email = if include_owner {
        row.try_get("owner_email").ok().flatten()
    } else {
        None
    };
    let owner_name = if include_owner {
        row.try_get("owner_name").ok().flatten()
    } else {
        None
    };
    Ok(ApiKeyMetadata {
        key_id: row.try_get("key_id")?,
        key_prefix: row.try_get("key_prefix")?,
        user_id: row.try_get("user_id")?,
        owner_email,
        owner_name,
        app_name: row.try_get("app_name")?,
        organization: row.try_get("organization")?,
        purpose: row.try_get("purpose")?,
        scopes: parse_string_array_json(&scopes_val, true),
        allowed_ips: parse_string_array_json(&ips_val, false),
        rate_limit_per_min: row.try_get("rate_limit_per_min")?,
        status: row.try_get("status")?,
        request_count: row.try_get("request_count")?,
        error_count: row.try_get("error_count")?,
        rate_limit_hits: row.try_get("rate_limit_hits")?,
        last_used_at: row.try_get("last_used_at")?,
        last_used_ip: row.try_get("last_used_ip")?,
        last_error_code: row.try_get("last_error_code")?,
        grace_until: row.try_get("grace_until")?,
        rotated_from_key_id: row.try_get("rotated_from_key_id")?,
        expires_at: row.try_get("expires_at")?,
        revoked_at: row.try_get("revoked_at")?,
        revoke_reason: row.try_get("revoke_reason")?,
        created_at: row.try_get("created_at")?,
    })
}

const SELECT_API_KEY_COLS: &str =
    "k.key_id, k.key_prefix, k.user_id, k.app_name, k.organization, k.purpose, k.scopes,
     k.allowed_ips, k.rate_limit_per_min, k.status, k.request_count, k.error_count,
     k.rate_limit_hits, k.last_used_at, k.last_used_ip, k.last_error_code, k.grace_until,
     k.rotated_from_key_id, k.expires_at, k.revoked_at, k.revoke_reason, k.created_at";

impl CentralStore {
    pub async fn register_api_key(
        &self,
        input: &ApiKeyRegisterInput,
    ) -> SinResult<ApiKeyIssuedResponse> {
        self.insert_api_key_internal(input, None, None, DEFAULT_SELF_SERVICE_RATE_LIMIT)
            .await
    }

    pub async fn create_user_api_key(
        &self,
        user_id: &str,
        input: &ApiKeyRegisterInput,
        ip_raw: Option<&str>,
    ) -> SinResult<ApiKeyIssuedResponse> {
        let user = self.get_user_by_id(user_id).await?;
        if user.status != "active" {
            return Err(SinError::PolicyBlocked(
                "hanya akun aktif yang dapat menerbitkan API key baru".into(),
            ));
        }
        let active_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM api_keys
             WHERE user_id = $1 AND status IN ('active', 'rotating') AND revoked_at IS NULL",
        )
        .bind(user_id)
        .fetch_one(self.pool())
        .await?;
        if active_count >= user.max_api_keys as i64 {
            return Err(SinError::PolicyBlocked(format!(
                "kuota API key aktif telah mencapai batas ({}/{}). Cabut kunci lama atau ajukan kenaikan kuota.",
                active_count, user.max_api_keys
            )));
        }

        let mut enriched = input.clone();
        if enriched.contact_email.as_deref().unwrap_or("").trim().is_empty() {
            enriched.contact_email = Some(user.email.clone());
        }
        let issued = self
            .insert_api_key_internal(&enriched, Some(user_id), None, DEFAULT_SELF_SERVICE_RATE_LIMIT)
            .await?;

        self.record_audit_log(&AuditLogInput {
            actor_user_id: Some(user_id.to_string()),
            actor_role: user.role,
            action: "api_key.created".into(),
            target_type: "api_key".into(),
            target_id: Some(issued.metadata.key_id.clone()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({ "prefix": issued.metadata.key_prefix, "scopes": issued.metadata.scopes }),
        })
        .await;

        Ok(issued)
    }

    async fn insert_api_key_internal(
        &self,
        input: &ApiKeyRegisterInput,
        user_id: Option<&str>,
        rotated_from: Option<&str>,
        rate_limit_per_min: i32,
    ) -> SinResult<ApiKeyIssuedResponse> {
        let (app_name, organization, purpose, contact_email, scopes, allowed_ips, days) =
            validate_registration_input(input)?;
        let (raw_key, key_prefix, key_hash) = generate_prefixed_api_key();
        let checksum = raw_key.rsplit('_').next().map(ToString::to_string);
        let key_id = format!("key_{}", Uuid::new_v4().simple());
        let now = Utc::now();
        let created_at = now.to_rfc3339();
        let expires_at = (now + Duration::days(days)).to_rfc3339();

        sqlx::query(
            "INSERT INTO api_keys (
                key_id, key_prefix, key_hash, key_checksum, user_id, rotated_from_key_id,
                app_name, organization, purpose, contact_email, scopes, allowed_ips,
                rate_limit_per_min, status, request_count, error_count, rate_limit_hits,
                expires_at, created_at
             ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,'active',0,0,0,$14,$15)",
        )
        .bind(&key_id)
        .bind(&key_prefix)
        .bind(&key_hash)
        .bind(&checksum)
        .bind(user_id)
        .bind(rotated_from)
        .bind(&app_name)
        .bind(&organization)
        .bind(&purpose)
        .bind(&contact_email)
        .bind(json!(scopes))
        .bind(json!(allowed_ips))
        .bind(rate_limit_per_min.clamp(10, 10000))
        .bind(&expires_at)
        .bind(&created_at)
        .execute(self.pool())
        .await?;

        let metadata = self.get_api_key_metadata(&key_id).await?;
        Ok(ApiKeyIssuedResponse {
            api_key: raw_key,
            warning: "Simpan API key ini sekarang juga; server hanya menyimpan hash SHA-256 dan tidak dapat menampilkan ulang kunci mentah ini.".into(),
            metadata,
            previous_key: None,
        })
    }

    pub async fn verify_api_key(&self, raw_key: &str) -> SinResult<ApiKeyVerification> {
        let trimmed = raw_key.trim();
        let lookup_prefix = match validate_key_format(trimmed) {
            ApiKeyFormatCheck::ValidV2 { lookup_prefix, .. } => lookup_prefix,
            ApiKeyFormatCheck::ValidLegacyV1 { lookup_prefix } => lookup_prefix,
            ApiKeyFormatCheck::InvalidChecksum { .. } => return Ok(ApiKeyVerification::InvalidChecksum),
            _ => return Ok(ApiKeyVerification::NotFound),
        };
        let candidate_hash = sha256_hex(trimmed.as_bytes());
        let now = Utc::now();

        let rows = sqlx::query(
            "SELECT k.key_id, k.key_prefix, k.key_hash, k.user_id, k.app_name, k.scopes,
                    k.allowed_ips, k.rate_limit_per_min, k.status, k.grace_until,
                    k.expires_at, k.revoked_at, u.status AS owner_status
             FROM api_keys k
             LEFT JOIN auth_users u ON u.user_id = k.user_id
             WHERE k.key_prefix = $1",
        )
        .bind(&lookup_prefix)
        .fetch_all(self.pool())
        .await?;

        for row in rows {
            let stored_hash: String = row.try_get("key_hash")?;
            if !constant_time_eq(candidate_hash.as_bytes(), stored_hash.as_bytes()) {
                continue;
            }
            let status: String = row.try_get("status")?;
            let revoked_at: Option<String> = row.try_get("revoked_at")?;
            let owner_status: Option<String> = row.try_get("owner_status")?;
            let grace_until: Option<String> = row.try_get("grace_until")?;

            if let Some(ref os) = owner_status
                && os != "active"
            {
                return Ok(ApiKeyVerification::AccountSuspended);
            }
            if revoked_at.is_some() || status == "revoked" {
                return Ok(ApiKeyVerification::Revoked);
            }
            if status == "rotating" {
                if let Some(ref gu) = grace_until
                    && let Some(dt) = parse_rfc3339_utc(gu)
                    && dt <= now
                {
                    return Ok(ApiKeyVerification::Expired);
                }
            } else if status != "active" {
                return Ok(ApiKeyVerification::Revoked);
            }
            if let Some(exp) = row.try_get::<Option<String>, _>("expires_at")?
                && let Some(dt) = parse_rfc3339_utc(&exp)
                && dt < now
            {
                return Ok(ApiKeyVerification::Expired);
            }

            let scopes_val: Value = row.try_get("scopes")?;
            let ips_val: Value = row.try_get("allowed_ips")?;
            let limit: i32 = row.try_get("rate_limit_per_min")?;
            return Ok(ApiKeyVerification::Active {
                key_id: row.try_get("key_id")?,
                key_prefix: row.try_get("key_prefix")?,
                user_id: row.try_get("user_id")?,
                app_name: row.try_get("app_name")?,
                scopes: parse_string_array_json(&scopes_val, true),
                allowed_ips: parse_string_array_json(&ips_val, false),
                rate_limit_per_min: limit.max(10) as u32,
                status,
                grace_until,
            });
        }

        Ok(ApiKeyVerification::NotFound)
    }

    pub async fn touch_api_key_usage(&self, key_id: &str) {
        self.record_api_key_event(key_id, None, None, false).await;
    }

    pub async fn record_api_key_event(
        &self,
        key_id: &str,
        ip_raw: Option<&str>,
        error_code: Option<&str>,
        rate_limited: bool,
    ) {
        let now = Utc::now().to_rfc3339();
        let ip_masked = mask_ip_for_audit(ip_raw);
        let err_inc: i64 = if error_code.is_some() { 1 } else { 0 };
        let rl_inc: i64 = if rate_limited { 1 } else { 0 };
        let _ = sqlx::query(
            "UPDATE api_keys
             SET request_count = request_count + 1,
                 error_count = error_count + $2,
                 rate_limit_hits = rate_limit_hits + $3,
                 last_used_at = $4,
                 last_used_ip = COALESCE($5, last_used_ip),
                 last_error_code = COALESCE($6, last_error_code)
             WHERE key_id = $1",
        )
        .bind(key_id)
        .bind(err_inc)
        .bind(rl_inc)
        .bind(&now)
        .bind(&ip_masked)
        .bind(error_code)
        .execute(self.pool())
        .await;
    }

    pub async fn get_api_key_metadata(&self, key_id: &str) -> SinResult<ApiKeyMetadata> {
        let sql = format!(
            "SELECT {SELECT_API_KEY_COLS}, u.email AS owner_email, u.full_name AS owner_name
             FROM api_keys k
             LEFT JOIN auth_users u ON u.user_id = k.user_id
             WHERE k.key_id = $1"
        );
        let row = sqlx::query(&sql)
            .bind(key_id)
            .fetch_optional(self.pool())
            .await?
            .ok_or_else(|| SinError::NotFound(format!("API key `{key_id}` tidak ditemukan")))?;
        map_api_key_row(&row, true)
    }

    pub async fn list_user_api_keys(&self, user_id: &str) -> SinResult<Vec<ApiKeyMetadata>> {
        let sql = format!(
            "SELECT {SELECT_API_KEY_COLS}
             FROM api_keys k
             WHERE k.user_id = $1
             ORDER BY k.created_at DESC
             LIMIT 100"
        );
        let rows = sqlx::query(&sql)
            .bind(user_id)
            .fetch_all(self.pool())
            .await?;
        rows.iter().map(|r| map_api_key_row(r, false)).collect()
    }

    pub async fn revoke_api_key(&self, key_id: &str, reason: &str) -> SinResult<ApiKeyMetadata> {
        let now = Utc::now().to_rfc3339();
        let updated = sqlx::query(
            "UPDATE api_keys
             SET status = 'revoked', revoked_at = COALESCE(revoked_at, $2),
                 grace_until = NULL, revoke_reason = $3
             WHERE key_id = $1",
        )
        .bind(key_id)
        .bind(&now)
        .bind(reason)
        .execute(self.pool())
        .await?;

        if updated.rows_affected() == 0 {
            return Err(SinError::NotFound(format!(
                "API key `{key_id}` tidak ditemukan"
            )));
        }
        self.get_api_key_metadata(key_id).await
    }

    pub async fn revoke_api_key_checked(
        &self,
        key_id: &str,
        owner_user_id: Option<&str>,
        reason: &str,
        actor_role: &str,
        ip_raw: Option<&str>,
    ) -> SinResult<ApiKeyMetadata> {
        let existing = self.get_api_key_metadata(key_id).await?;
        if let Some(uid) = owner_user_id
            && existing.user_id.as_deref() != Some(uid)
        {
            return Err(SinError::PolicyBlocked(
                "Anda tidak memiliki izin mencabut API key ini.".into(),
            ));
        }
        let meta = self.revoke_api_key(key_id, reason).await?;
        self.record_audit_log(&AuditLogInput {
            actor_user_id: owner_user_id.map(ToString::to_string),
            actor_role: actor_role.to_string(),
            action: "api_key.revoked".into(),
            target_type: "api_key".into(),
            target_id: Some(key_id.to_string()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({ "prefix": meta.key_prefix, "reason": reason }),
        })
        .await;
        Ok(meta)
    }

    pub async fn revoke_all_user_api_keys(
        &self,
        user_id: &str,
        reason: &str,
        actor_user_id: Option<&str>,
        actor_role: &str,
        ip_raw: Option<&str>,
    ) -> SinResult<u64> {
        let now = Utc::now().to_rfc3339();
        let res = sqlx::query(
            "UPDATE api_keys
             SET status = 'revoked', revoked_at = COALESCE(revoked_at, $2),
                 grace_until = NULL, revoke_reason = $3
             WHERE user_id = $1 AND status IN ('active', 'rotating') AND revoked_at IS NULL",
        )
        .bind(user_id)
        .bind(&now)
        .bind(reason)
        .execute(self.pool())
        .await?;

        self.record_audit_log(&AuditLogInput {
            actor_user_id: actor_user_id.map(ToString::to_string),
            actor_role: actor_role.to_string(),
            action: "api_key.panic_revoke_all".into(),
            target_type: "user".into(),
            target_id: Some(user_id.to_string()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({ "revoked_keys": res.rows_affected(), "reason": reason }),
        })
        .await;
        Ok(res.rows_affected())
    }

    pub async fn rotate_api_key(&self, current_key_id: &str) -> SinResult<ApiKeyIssuedResponse> {
        self.rotate_api_key_with_grace(current_key_id, None, 0, "developer", None)
            .await
    }

    /// Zero-downtime rotation with configurable grace period (0..=168 hours).
    pub async fn rotate_api_key_with_grace(
        &self,
        current_key_id: &str,
        owner_user_id: Option<&str>,
        grace_hours: i64,
        actor_role: &str,
        ip_raw: Option<&str>,
    ) -> SinResult<ApiKeyIssuedResponse> {
        let old = self.get_api_key_metadata(current_key_id).await?;
        if let Some(uid) = owner_user_id
            && old.user_id.as_deref() != Some(uid)
        {
            return Err(SinError::PolicyBlocked(
                "Anda tidak memiliki izin merotasi API key ini.".into(),
            ));
        }
        if old.status == "revoked" || old.revoked_at.is_some() {
            return Err(SinError::Validation(
                "API key yang sudah dicabut tidak dapat dirotasi.".into(),
            ));
        }

        let email: Option<String> =
            sqlx::query_scalar("SELECT contact_email FROM api_keys WHERE key_id = $1")
                .bind(current_key_id)
                .fetch_optional(self.pool())
                .await?
                .flatten();

        let clamped_grace = grace_hours.clamp(0, MAX_GRACE_HOURS);
        let prev_meta = if clamped_grace == 0 {
            self.revoke_api_key(current_key_id, "rotated_immediate").await?
        } else {
            let grace_until = (Utc::now() + Duration::hours(clamped_grace)).to_rfc3339();
            sqlx::query(
                "UPDATE api_keys SET status = 'rotating', grace_until = $2 WHERE key_id = $1",
            )
            .bind(current_key_id)
            .bind(&grace_until)
            .execute(self.pool())
            .await?;
            self.get_api_key_metadata(current_key_id).await?
        };

        let mut issued = self
            .insert_api_key_internal(
                &ApiKeyRegisterInput {
                    app_name: old.app_name,
                    organization: old.organization,
                    purpose: old.purpose,
                    contact_email: email,
                    scopes: old.scopes,
                    expires_in_days: Some(DEFAULT_KEY_EXPIRY_DAYS),
                    allowed_ips: old.allowed_ips,
                    website: None,
                },
                old.user_id.as_deref(),
                Some(current_key_id),
                old.rate_limit_per_min,
            )
            .await?;

        self.record_audit_log(&AuditLogInput {
            actor_user_id: owner_user_id.map(ToString::to_string),
            actor_role: actor_role.to_string(),
            action: "api_key.rotated".into(),
            target_type: "api_key".into(),
            target_id: Some(issued.metadata.key_id.clone()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({
                "old_key_id": current_key_id,
                "grace_hours": clamped_grace,
                "new_prefix": issued.metadata.key_prefix
            }),
        })
        .await;

        issued.previous_key = Some(prev_meta);
        Ok(issued)
    }

    pub async fn admin_update_api_key(
        &self,
        key_id: &str,
        input: &AdminUpdateApiKeyInput,
        admin_actor_id: Option<&str>,
        ip_raw: Option<&str>,
    ) -> SinResult<ApiKeyMetadata> {
        let current = self.get_api_key_metadata(key_id).await?;
        let new_limit = input
            .rate_limit_per_min
            .unwrap_or(current.rate_limit_per_min)
            .clamp(10, 10000);
        let new_scopes = match input.scopes {
            Some(ref s) => normalize_self_service_scopes(s)?,
            None => current.scopes.clone(),
        };
        let new_ips = match input.allowed_ips {
            Some(ref ips) => normalize_allowed_ips(ips)?,
            None => current.allowed_ips.clone(),
        };
        let new_expires = match input.expires_in_days {
            Some(days) => Some((Utc::now() + Duration::days(days.clamp(1, 730))).to_rfc3339()),
            None => current.expires_at.clone(),
        };

        sqlx::query(
            "UPDATE api_keys
             SET rate_limit_per_min = $2, scopes = $3, allowed_ips = $4, expires_at = $5
             WHERE key_id = $1",
        )
        .bind(key_id)
        .bind(new_limit)
        .bind(json!(new_scopes))
        .bind(json!(new_ips))
        .bind(&new_expires)
        .execute(self.pool())
        .await?;

        self.record_audit_log(&AuditLogInput {
            actor_user_id: admin_actor_id.map(ToString::to_string),
            actor_role: "super_admin".into(),
            action: "admin.api_key_updated".into(),
            target_type: "api_key".into(),
            target_id: Some(key_id.to_string()),
            outcome: "success".into(),
            ip_raw: ip_raw.map(ToString::to_string),
            detail: json!({ "rate_limit_per_min": new_limit, "scopes": new_scopes, "allowed_ips_count": new_ips.len() }),
        })
        .await;

        self.get_api_key_metadata(key_id).await
    }

    pub async fn list_api_keys_metadata(&self, limit: i64) -> SinResult<Vec<ApiKeyMetadata>> {
        self.list_api_keys_admin_filtered(None, None, None, limit)
            .await
    }

    pub async fn list_api_keys_admin_filtered(
        &self,
        status: Option<&str>,
        user_id: Option<&str>,
        q: Option<&str>,
        limit: i64,
    ) -> SinResult<Vec<ApiKeyMetadata>> {
        let q_like = q
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s.to_ascii_lowercase()));
        let sql = format!(
            "SELECT {SELECT_API_KEY_COLS}, u.email AS owner_email, u.full_name AS owner_name
             FROM api_keys k
             LEFT JOIN auth_users u ON u.user_id = k.user_id
             WHERE ($1::text IS NULL OR k.status = $1)
               AND ($2::text IS NULL OR k.user_id = $2)
               AND ($3::text IS NULL OR lower(k.app_name) LIKE $3 OR lower(k.organization) LIKE $3 OR lower(k.key_prefix) LIKE $3)
             ORDER BY k.created_at DESC
             LIMIT $4"
        );
        let rows = sqlx::query(&sql)
            .bind(status.map(str::trim).filter(|s| !s.is_empty() && *s != "all"))
            .bind(user_id.map(str::trim).filter(|s| !s.is_empty()))
            .bind(q_like)
            .bind(limit.clamp(1, 200))
            .fetch_all(self.pool())
            .await?;
        rows.iter().map(|r| map_api_key_row(r, true)).collect()
    }

    pub fn diagnose_format_offline(raw_key: &str) -> KeyDiagnosisReport {
        match validate_key_format(raw_key) {
            ApiKeyFormatCheck::ValidV2 { lookup_prefix, .. } => KeyDiagnosisReport {
                format_valid: true,
                format_version: "v2_crc32".into(),
                checksum_ok: true,
                lookup_prefix: Some(lookup_prefix),
                status: "format_ok".into(),
                hints: vec!["Struktur API key v2 dan checksum CRC32 valid.".into()],
                metadata: None,
            },
            ApiKeyFormatCheck::ValidLegacyV1 { lookup_prefix } => KeyDiagnosisReport {
                format_valid: true,
                format_version: "v1_legacy".into(),
                checksum_ok: true,
                lookup_prefix: Some(lookup_prefix),
                status: "format_ok".into(),
                hints: vec!["Format API key v1 (legacy) valid; disarankan rotasi ke format v2 ber-checksum CRC32.".into()],
                metadata: None,
            },
            ApiKeyFormatCheck::InvalidPrefix => KeyDiagnosisReport {
                format_valid: false,
                format_version: "unknown".into(),
                checksum_ok: false,
                lookup_prefix: None,
                status: "invalid_prefix".into(),
                hints: vec!["API key resmi wajib diawali `sin_live_`.".into()],
                metadata: None,
            },
            ApiKeyFormatCheck::InvalidLength => KeyDiagnosisReport {
                format_valid: false,
                format_version: "unknown".into(),
                checksum_ok: false,
                lookup_prefix: None,
                status: "invalid_length".into(),
                hints: vec!["Panjang kunci tidak sesuai (kemungkinan terpotong saat salin-tempel).".into()],
                metadata: None,
            },
            ApiKeyFormatCheck::InvalidChecksum { .. } => KeyDiagnosisReport {
                format_valid: false,
                format_version: "v2_crc32".into(),
                checksum_ok: false,
                lookup_prefix: None,
                status: "invalid_checksum".into(),
                hints: vec!["Checksum CRC32 tidak cocok; periksa salah ketik atau karakter yang hilang.".into()],
                metadata: None,
            },
            ApiKeyFormatCheck::Malformed => KeyDiagnosisReport {
                format_valid: false,
                format_version: "unknown".into(),
                checksum_ok: false,
                lookup_prefix: None,
                status: "malformed".into(),
                hints: vec!["Terdapat karakter tidak sah di luar format heksadesimal `sin_live_`.".into()],
                metadata: None,
            },
        }
    }

    pub async fn diagnose_api_key(&self, raw_key: &str) -> SinResult<KeyDiagnosisReport> {
        let mut rep = Self::diagnose_format_offline(raw_key);
        if !rep.format_valid {
            return Ok(rep);
        }
        match self.verify_api_key(raw_key).await? {
            ApiKeyVerification::Active {
                key_id,
                status,
                grace_until,
                ..
            } => {
                let meta = self.get_api_key_metadata(&key_id).await.ok();
                rep.status = status.clone();
                if status == "rotating" {
                    rep.hints.push(format!(
                        "Kunci sedang dalam jendela rotasi (grace period hingga {}). Segera ganti klien ke kunci baru.",
                        grace_until.unwrap_or_else(|| "-".into())
                    ));
                } else {
                    rep.hints.push("Kunci aktif dan siap digunakan di header `X-API-Key` atau `Authorization: Bearer`.".into());
                }
                rep.metadata = meta;
            }
            ApiKeyVerification::Revoked => {
                rep.status = "revoked".into();
                rep.hints.push("Kunci telah dicabut; buat kunci baru melalui /akun atau /api-docs.".into());
            }
            ApiKeyVerification::Expired => {
                rep.status = "expired".into();
                rep.hints.push("Masa berlaku kunci atau grace period rotasi telah berakhir.".into());
            }
            ApiKeyVerification::AccountSuspended => {
                rep.status = "account_suspended".into();
                rep.hints.push("Akun pemilik kunci sedang ditangguhkan; ajukan banding lewat portal /akun.".into());
            }
            ApiKeyVerification::InvalidChecksum => {
                rep.status = "invalid_checksum".into();
                rep.checksum_ok = false;
            }
            ApiKeyVerification::NotFound => {
                rep.status = "not_found".into();
                rep.hints.push("Format valid tetapi kunci tidak terdaftar pada basis data server ini.".into());
            }
        }
        Ok(rep)
    }

    pub async fn list_expert_contexts(
        &self,
        indicator_id: Option<&str>,
        ref_area_code: Option<&str>,
        limit: i64,
    ) -> SinResult<Vec<crate::ExpertContextRecord>> {
        let rows = sqlx::query(
            "SELECT context_id, indicator_id, ref_area_code, time_period,
                    evidence_label, author_role, summary, source_ref, created_at
             FROM expert_contexts
             WHERE ($1::text IS NULL OR indicator_id = $1)
               AND ($2::text IS NULL OR ref_area_code = $2)
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(indicator_id)
        .bind(ref_area_code)
        .bind(limit.clamp(1, 200))
        .fetch_all(self.pool())
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(crate::ExpertContextRecord {
                context_id: r.try_get("context_id")?,
                indicator_id: r.try_get("indicator_id")?,
                ref_area_code: r.try_get("ref_area_code")?,
                time_period: r.try_get("time_period")?,
                evidence_label: r.try_get("evidence_label")?,
                author_role: r.try_get("author_role")?,
                summary: r.try_get("summary")?,
                source_ref: r.try_get("source_ref")?,
                created_at: r.try_get("created_at")?,
            });
        }
        Ok(out)
    }

    pub async fn list_authority_jurisdictions(
        &self,
        ref_area_code: Option<&str>,
        limit: i64,
    ) -> SinResult<Vec<Value>> {
        let rows = sqlx::query(
            "SELECT assignment_id, satker_entity_id, bps_domain_code, ref_area_code,
                    ref_area_name, jurisdiction_role, valid_from, valid_to,
                    legal_basis, verification, notes, updated_at
             FROM authority_jurisdictions
             WHERE ($1::text IS NULL OR ref_area_code = $1)
             ORDER BY ref_area_code ASC, valid_from DESC
             LIMIT $2",
        )
        .bind(ref_area_code)
        .bind(limit.clamp(1, 200))
        .fetch_all(self.pool())
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(json!({
                "assignment_id": r.try_get::<String, _>("assignment_id")?,
                "satker_entity_id": r.try_get::<String, _>("satker_entity_id")?,
                "bps_domain_code": r.try_get::<String, _>("bps_domain_code")?,
                "ref_area_code": r.try_get::<String, _>("ref_area_code")?,
                "ref_area_name": r.try_get::<String, _>("ref_area_name")?,
                "jurisdiction_role": r.try_get::<String, _>("jurisdiction_role")?,
                "valid_from": r.try_get::<String, _>("valid_from")?,
                "valid_to": r.try_get::<Option<String>, _>("valid_to")?,
                "legal_basis": r.try_get::<Option<String>, _>("legal_basis")?,
                "verification": r.try_get::<String, _>("verification")?,
                "notes": r.try_get::<Option<String>, _>("notes")?,
                "updated_at": r.try_get::<String, _>("updated_at")?,
            }));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_v2_crc32_keys_and_validates_legacy_v1() {
        let (k1, p1, h1) = generate_prefixed_api_key();
        let (k2, p2, h2) = generate_prefixed_api_key();
        assert!(k1.starts_with(API_KEY_PREFIX));
        assert_eq!(p1.len(), 17);
        assert_eq!(h1.len(), 64);
        assert_ne!(k1, k2);
        assert_ne!(p1, p2);
        assert_ne!(h1, h2);
        assert!(matches!(validate_key_format(&k1), ApiKeyFormatCheck::ValidV2 { .. }));

        let last = if k1.ends_with('0') { '1' } else { '0' };
        let corrupted = format!("{}{last}", &k1[..k1.len() - 1]);
        assert!(matches!(
            validate_key_format(&corrupted),
            ApiKeyFormatCheck::InvalidChecksum { .. }
        ));

        let legacy = format!("{API_KEY_PREFIX}{}", "a".repeat(64));
        assert!(matches!(
            validate_key_format(&legacy),
            ApiKeyFormatCheck::ValidLegacyV1 { .. }
        ));
    }

    #[test]
    fn enforces_granular_scopes_and_ip_allowlist() {
        let obs_only = vec!["read:observations".to_string()];
        assert!(scope_allows_request(&obs_only, "GET", "/api/v1/observations"));
        assert!(!scope_allows_request(&obs_only, "GET", "/api/v1/documents"));
        assert!(!scope_allows_request(&obs_only, "POST", "/api/v1/ingest/dispatch"));
        assert!(!scope_allows_request(&obs_only, "GET", "/api/v1/auth/keys"));
        assert!(scope_allows_request(&obs_only, "POST", "/api/v1/auth/keys/rotate"));

        let ips = normalize_allowed_ips(&["10.20.0.0/16".into(), "203.0.113.5".into()]).unwrap();
        assert!(ip_matches_allowlist("10.20.4.9", &ips));
        assert!(ip_matches_allowlist("203.0.113.5", &ips));
        assert!(!ip_matches_allowlist("198.51.100.7", &ips));
        assert!(ip_matches_allowlist("198.51.100.7", &[]));
    }

    #[test]
    fn registration_validator_blocks_admin_scope_honeypot_and_bad_cidr() {
        let ok = validate_registration_input(&ApiKeyRegisterInput {
            app_name: "Dashboard Riset Untan".into(),
            organization: "Fakultas Ekonomi Untan".into(),
            purpose: "Analisis pertumbuhan ekonomi dan kemiskinan Mempawah".into(),
            contact_email: Some("peneliti@untan.ac.id".into()),
            scopes: vec!["read:all".into()],
            expires_in_days: Some(180),
            allowed_ips: vec!["10.0.0.0/24".into()],
            website: None,
        })
        .expect("valid registration passes");
        assert_eq!(ok.4, vec!["read:all".to_string()]);
        assert_eq!(ok.6, 180);

        assert!(
            validate_registration_input(&ApiKeyRegisterInput {
                app_name: "Bot".into(),
                organization: "Test Org".into(),
                purpose: "Trying to get admin access".into(),
                contact_email: None,
                scopes: vec!["write:admin".into()],
                expires_in_days: None,
                allowed_ips: vec![],
                website: None,
            })
            .is_err()
        );
        assert!(normalize_allowed_ips(&["10.0.0.1/99".into()]).is_err());
    }
}
