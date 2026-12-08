use chrono::{Duration, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::api_guard::{constant_time_eq, sha256_hex};
use crate::error::{SinError, SinResult};
use crate::models::assert_no_bnba_or_secret;
use crate::store::CentralStore;

pub const API_KEY_PREFIX: &str = "sin_live_";
pub const DEFAULT_SELF_SERVICE_RATE_LIMIT: i32 = 120;
pub const DEFAULT_KEY_EXPIRY_DAYS: i64 = 365;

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
    /// Anti-bot honeypot field — must stay empty for legitimate requests.
    #[serde(default)]
    pub website: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ApiKeyMetadata {
    pub key_id: String,
    pub key_prefix: String,
    pub app_name: String,
    pub organization: String,
    pub purpose: String,
    pub scopes: Vec<String>,
    pub rate_limit_per_min: i32,
    pub status: String,
    pub request_count: i64,
    pub last_used_at: Option<String>,
    pub expires_at: Option<String>,
    pub revoked_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ApiKeyIssuedResponse {
    /// Plaintext secret key — displayed ONCE ONLY upon creation or rotation.
    pub api_key: String,
    pub warning: String,
    pub metadata: ApiKeyMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiKeyVerification {
    Active {
        key_id: String,
        key_prefix: String,
        app_name: String,
        scopes: Vec<String>,
        rate_limit_per_min: u32,
    },
    Revoked,
    Expired,
    NotFound,
}

/// Generates a 256-bit OS-CSPRNG prefixed API key (`sin_live_<64-hex>`),
/// returning `(raw_key, lookup_prefix, sha256_hash)`.
pub fn generate_prefixed_api_key() -> (String, String, String) {
    let mut entropy = [0u8; 32];
    entropy[..16].copy_from_slice(Uuid::new_v4().as_bytes());
    entropy[16..].copy_from_slice(Uuid::new_v4().as_bytes());
    let token_hex = hex::encode(entropy);
    let raw_key = format!("{API_KEY_PREFIX}{token_hex}");
    let lookup_prefix = raw_key.chars().take(17).collect::<String>(); // "sin_live_" + 8 hex chars
    let key_hash = sha256_hex(raw_key.as_bytes());
    (raw_key, lookup_prefix, key_hash)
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

pub fn validate_registration_input(input: &ApiKeyRegisterInput) -> SinResult<(String, String, String, Option<String>, Vec<String>, i64)> {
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

    // EA-02 PII / secret-pattern scan on public metadata fields
    assert_no_bnba_or_secret(
        &json!({
            "app_name": app_name,
            "organization": organization,
            "purpose": purpose,
        }),
        "api_key_register",
    )?;

    let scopes = normalize_self_service_scopes(&input.scopes)?;
    let days = input
        .expires_in_days
        .unwrap_or(DEFAULT_KEY_EXPIRY_DAYS)
        .clamp(7, 730);

    Ok((app_name, organization, purpose, contact_email, scopes, days))
}

fn parse_scopes_json(val: &Value) -> Vec<String> {
    val.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_else(|| vec!["read:all".to_string()])
}

impl CentralStore {
    pub async fn register_api_key(
        &self,
        input: &ApiKeyRegisterInput,
    ) -> SinResult<ApiKeyIssuedResponse> {
        let (app_name, organization, purpose, contact_email, scopes, days) =
            validate_registration_input(input)?;
        let (raw_key, key_prefix, key_hash) = generate_prefixed_api_key();
        let key_id = format!("key_{}", Uuid::new_v4().simple());
        let now = Utc::now();
        let created_at = now.to_rfc3339();
        let expires_at = (now + Duration::days(days)).to_rfc3339();
        let scopes_json = json!(scopes);

        sqlx::query(
            "INSERT INTO api_keys (
                key_id, key_prefix, key_hash, app_name, organization, purpose,
                contact_email, scopes, rate_limit_per_min, status, request_count,
                expires_at, created_at
             ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,'active',0,$10,$11)",
        )
        .bind(&key_id)
        .bind(&key_prefix)
        .bind(&key_hash)
        .bind(&app_name)
        .bind(&organization)
        .bind(&purpose)
        .bind(&contact_email)
        .bind(&scopes_json)
        .bind(DEFAULT_SELF_SERVICE_RATE_LIMIT)
        .bind(&expires_at)
        .bind(&created_at)
        .execute(self.pool())
        .await?;

        Ok(ApiKeyIssuedResponse {
            api_key: raw_key,
            warning: "Simpan API key ini sekarang juga — server hanya menyimpan hash SHA-256 dan tidak dapat menampilkan ulang kunci mentah ini.".into(),
            metadata: ApiKeyMetadata {
                key_id,
                key_prefix,
                app_name,
                organization,
                purpose,
                scopes,
                rate_limit_per_min: DEFAULT_SELF_SERVICE_RATE_LIMIT,
                status: "active".into(),
                request_count: 0,
                last_used_at: None,
                expires_at: Some(expires_at),
                revoked_at: None,
                created_at,
            },
        })
    }

    pub async fn verify_api_key(&self, raw_key: &str) -> SinResult<ApiKeyVerification> {
        let trimmed = raw_key.trim();
        if !trimmed.starts_with(API_KEY_PREFIX) || trimmed.len() < 32 {
            return Ok(ApiKeyVerification::NotFound);
        }
        let prefix: String = trimmed.chars().take(17).collect();
        let candidate_hash = sha256_hex(trimmed.as_bytes());

        let rows = sqlx::query(
            "SELECT key_id, key_prefix, key_hash, app_name, scopes, rate_limit_per_min,
                    status, expires_at, revoked_at
             FROM api_keys
             WHERE key_prefix = $1",
        )
        .bind(&prefix)
        .fetch_all(self.pool())
        .await?;

        for row in rows {
            let stored_hash: String = row.try_get("key_hash")?;
            if !constant_time_eq(candidate_hash.as_bytes(), stored_hash.as_bytes()) {
                continue;
            }
            let status: String = row.try_get("status")?;
            let revoked_at: Option<String> = row.try_get("revoked_at")?;
            if status != "active" || revoked_at.is_some() {
                return Ok(ApiKeyVerification::Revoked);
            }
            if let Some(exp) = row.try_get::<Option<String>, _>("expires_at")?
                && let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&exp)
                && dt.with_timezone(&Utc) < Utc::now()
            {
                return Ok(ApiKeyVerification::Expired);
            }
            let key_id: String = row.try_get("key_id")?;
            let key_prefix: String = row.try_get("key_prefix")?;
            let app_name: String = row.try_get("app_name")?;
            let scopes_val: Value = row.try_get("scopes")?;
            let limit: i32 = row.try_get("rate_limit_per_min")?;
            return Ok(ApiKeyVerification::Active {
                key_id,
                key_prefix,
                app_name,
                scopes: parse_scopes_json(&scopes_val),
                rate_limit_per_min: limit.max(10) as u32,
            });
        }

        Ok(ApiKeyVerification::NotFound)
    }

    pub async fn touch_api_key_usage(&self, key_id: &str) {
        let now = Utc::now().to_rfc3339();
        let _ = sqlx::query(
            "UPDATE api_keys
             SET request_count = request_count + 1, last_used_at = $2
             WHERE key_id = $1",
        )
        .bind(key_id)
        .bind(now)
        .execute(self.pool())
        .await;
    }

    pub async fn get_api_key_metadata(&self, key_id: &str) -> SinResult<ApiKeyMetadata> {
        let row = sqlx::query(
            "SELECT key_id, key_prefix, app_name, organization, purpose, scopes,
                    rate_limit_per_min, status, request_count, last_used_at,
                    expires_at, revoked_at, created_at
             FROM api_keys
             WHERE key_id = $1",
        )
        .bind(key_id)
        .fetch_optional(self.pool())
        .await?
        .ok_or_else(|| SinError::NotFound(format!("API key `{key_id}` tidak ditemukan")))?;

        let scopes_val: Value = row.try_get("scopes")?;
        Ok(ApiKeyMetadata {
            key_id: row.try_get("key_id")?,
            key_prefix: row.try_get("key_prefix")?,
            app_name: row.try_get("app_name")?,
            organization: row.try_get("organization")?,
            purpose: row.try_get("purpose")?,
            scopes: parse_scopes_json(&scopes_val),
            rate_limit_per_min: row.try_get("rate_limit_per_min")?,
            status: row.try_get("status")?,
            request_count: row.try_get("request_count")?,
            last_used_at: row.try_get("last_used_at")?,
            expires_at: row.try_get("expires_at")?,
            revoked_at: row.try_get("revoked_at")?,
            created_at: row.try_get("created_at")?,
        })
    }

    pub async fn revoke_api_key(&self, key_id: &str, reason: &str) -> SinResult<ApiKeyMetadata> {
        let now = Utc::now().to_rfc3339();
        let updated = sqlx::query(
            "UPDATE api_keys
             SET status = 'revoked', revoked_at = COALESCE(revoked_at, $2), revoke_reason = $3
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

    pub async fn rotate_api_key(&self, current_key_id: &str) -> SinResult<ApiKeyIssuedResponse> {
        let old = self.get_api_key_metadata(current_key_id).await?;
        let email: Option<String> =
            sqlx::query_scalar("SELECT contact_email FROM api_keys WHERE key_id = $1")
                .bind(current_key_id)
                .fetch_optional(self.pool())
                .await?
                .flatten();

        let _ = self
            .revoke_api_key(current_key_id, "rotated_by_owner")
            .await?;

        self.register_api_key(&ApiKeyRegisterInput {
            app_name: old.app_name,
            organization: old.organization,
            purpose: old.purpose,
            contact_email: email,
            scopes: old.scopes,
            expires_in_days: Some(DEFAULT_KEY_EXPIRY_DAYS),
            website: None,
        })
        .await
    }

    pub async fn list_api_keys_metadata(&self, limit: i64) -> SinResult<Vec<ApiKeyMetadata>> {
        let rows = sqlx::query(
            "SELECT key_id, key_prefix, app_name, organization, purpose, scopes,
                    rate_limit_per_min, status, request_count, last_used_at,
                    expires_at, revoked_at, created_at
             FROM api_keys
             ORDER BY created_at DESC
             LIMIT $1",
        )
        .bind(limit.clamp(1, 200))
        .fetch_all(self.pool())
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let scopes_val: Value = row.try_get("scopes")?;
            out.push(ApiKeyMetadata {
                key_id: row.try_get("key_id")?,
                key_prefix: row.try_get("key_prefix")?,
                app_name: row.try_get("app_name")?,
                organization: row.try_get("organization")?,
                purpose: row.try_get("purpose")?,
                scopes: parse_scopes_json(&scopes_val),
                rate_limit_per_min: row.try_get("rate_limit_per_min")?,
                status: row.try_get("status")?,
                request_count: row.try_get("request_count")?,
                last_used_at: row.try_get("last_used_at")?,
                expires_at: row.try_get("expires_at")?,
                revoked_at: row.try_get("revoked_at")?,
                created_at: row.try_get("created_at")?,
            });
        }
        Ok(out)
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
    fn generates_unique_high_entropy_prefixed_keys_and_hashes_deterministically() {
        let (k1, p1, h1) = generate_prefixed_api_key();
        let (k2, p2, h2) = generate_prefixed_api_key();
        assert!(k1.starts_with(API_KEY_PREFIX));
        assert_eq!(k1.len(), API_KEY_PREFIX.len() + 64);
        assert_eq!(p1.len(), 17);
        assert_eq!(h1.len(), 64);
        assert_ne!(k1, k2);
        assert_ne!(p1, p2);
        assert_ne!(h1, h2);
        assert_eq!(sha256_hex(k1.as_bytes()), h1);
    }

    #[test]
    fn registration_validator_blocks_admin_scope_honeypot_and_pii() {
        let ok = validate_registration_input(&ApiKeyRegisterInput {
            app_name: "Dashboard Riset Untan".into(),
            organization: "Fakultas Ekonomi Untan".into(),
            purpose: "Analisis pertumbuhan ekonomi dan kemiskinan Mempawah".into(),
            contact_email: Some("peneliti@untan.ac.id".into()),
            scopes: vec!["read:all".into()],
            expires_in_days: Some(180),
            website: None,
        })
        .expect("valid registration passes");
        assert_eq!(ok.4, vec!["read:all".to_string()]);
        assert_eq!(ok.5, 180);

        // Self-service cannot request write:admin
        assert!(
            validate_registration_input(&ApiKeyRegisterInput {
                app_name: "Bot".into(),
                organization: "Test Org".into(),
                purpose: "Trying to get admin access".into(),
                contact_email: None,
                scopes: vec!["write:admin".into()],
                expires_in_days: None,
                website: None,
            })
            .is_err()
        );

        // Honeypot rejects bots
        assert!(
            validate_registration_input(&ApiKeyRegisterInput {
                app_name: "Bot".into(),
                organization: "Spam Org".into(),
                purpose: "Automated scraping".into(),
                contact_email: None,
                scopes: vec![],
                expires_in_days: None,
                website: Some("https://spam.invalid".into()),
            })
            .is_err()
        );
    }
}
