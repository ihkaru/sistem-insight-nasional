use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sin_core::{SinError, SinResult};

/// User-local persistent CLI configuration stored outside any Git repo (default `~/.config/sin/config.json`, mode 0600).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoredConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EffectiveConfig {
    pub config_path: String,
    pub mode: &'static str,
    pub base_url: Option<String>,
    pub base_url_source: &'static str,
    pub api_key_configured: bool,
    pub api_key_masked: Option<String>,
    pub api_key_source: &'static str,
    pub database_url_masked: String,
    pub database_url_source: &'static str,
    #[serde(skip_serializing)]
    pub raw_api_key: Option<String>,
    #[serde(skip_serializing)]
    pub raw_database_url: String,
}

pub const DEFAULT_POSTGRES_URL: &str = "postgres://sin_app:sin_dev@127.0.0.1:5432/sin_central";

pub fn resolve_config_path(override_path: Option<&Path>) -> PathBuf {
    if let Some(p) = override_path {
        return p.to_path_buf();
    }
    if let Ok(raw) = std::env::var("SIN_CONFIG_PATH")
        && !raw.trim().is_empty()
    {
        return PathBuf::from(raw.trim());
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        return PathBuf::from(xdg.trim()).join("sin").join("config.json");
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home)
            .join(".config")
            .join("sin")
            .join("config.json");
    }
    PathBuf::from(".sin-config.json")
}

pub fn load_stored_config(path: &Path) -> SinResult<StoredConfig> {
    if !path.is_file() {
        return Ok(StoredConfig::default());
    }
    let raw = fs::read_to_string(path)?;
    if raw.trim().is_empty() {
        return Ok(StoredConfig::default());
    }
    let cfg: StoredConfig = serde_json::from_str(&raw).map_err(|e| {
        SinError::Validation(format!(
            "berkas konfigurasi `{}` rusak atau bukan JSON valid: {e}",
            path.display()
        ))
    })?;
    Ok(cfg)
}

pub fn save_stored_config(path: &Path, cfg: &StoredConfig) -> SinResult<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let body = serde_json::to_string_pretty(cfg)? + "\n";
    fs::write(path, body)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn normalize_base_url(raw: &str) -> SinResult<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(SinError::Validation(format!(
            "`base_url` harus diawali `http://` atau `https://`, diterima: `{raw}`"
        )));
    }
    if trimmed.len() <= "https://".len() {
        return Err(SinError::Validation(
            "`base_url` tidak boleh kosong setelah skema URL".into(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn normalize_database_url_opt(raw: &str) -> SinResult<String> {
    let trimmed = raw.trim();
    if !(trimmed.starts_with("postgres://") || trimmed.starts_with("postgresql://")) {
        return Err(SinError::Validation(format!(
            "`database_url` hanya mendukung PostgreSQL (`postgres://...` atau `postgresql://...`), diterima: `{trimmed}`"
        )));
    }
    Ok(trimmed.to_string())
}

pub fn read_secret_from_stdin() -> SinResult<String> {
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf)?;
    let trimmed = buf.trim().to_string();
    if trimmed.is_empty() {
        return Err(SinError::Validation(
            "stdin kosong: berikan API key melalui pipe saat memakai `--api-key-stdin`".into(),
        ));
    }
    Ok(trimmed)
}

pub fn mask_secret(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 8 {
        return "********".to_string();
    }
    let prefix: String = chars.iter().take(4).collect();
    let suffix: String = chars.iter().skip(chars.len() - 4).collect();
    format!("{prefix}****{suffix}")
}

pub fn mask_database_url(url: &str) -> String {
    let Some(scheme_end) = url.find("://") else {
        return url.to_string();
    };
    let rest = &url[scheme_end + 3..];
    let Some(at_pos) = rest.find('@') else {
        return url.to_string();
    };
    let creds = &rest[..at_pos];
    let after_at = &rest[at_pos + 1..];
    if let Some(colon_pos) = creds.find(':') {
        let user = &creds[..colon_pos];
        format!("{}://{user}:****@{after_at}", &url[..scheme_end])
    } else {
        url.to_string()
    }
}

/// Resolve effective runtime configuration with precedence: CLI flag > Env var > Stored config file > Default.
pub fn resolve_effective_config(
    config_path: &Path,
    flag_base_url: Option<&str>,
    flag_api_key: Option<&str>,
    flag_database_url: Option<&str>,
    force_local: bool,
) -> SinResult<EffectiveConfig> {
    let stored = load_stored_config(config_path)?;

    let env_base = std::env::var("SIN_BASE_URL")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let env_key = std::env::var("SIN_API_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let env_db = std::env::var("SIN_DATABASE_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            std::env::var("DATABASE_URL")
                .ok()
                .filter(|s| !s.trim().is_empty())
        });

    let (base_url, base_url_source) = if force_local {
        (None, "forced_local")
    } else if let Some(v) = flag_base_url.filter(|s| !s.trim().is_empty()) {
        (Some(normalize_base_url(v)?), "flag")
    } else if let Some(v) = env_base {
        (Some(normalize_base_url(&v)?), "env")
    } else if let Some(v) = stored.base_url.as_deref().filter(|s| !s.trim().is_empty()) {
        (Some(normalize_base_url(v)?), "config_file")
    } else {
        (None, "unset")
    };

    let (raw_api_key, api_key_source) = if let Some(v) = flag_api_key.filter(|s| !s.trim().is_empty())
    {
        (Some(v.trim().to_string()), "flag")
    } else if let Some(v) = env_key {
        (Some(v.trim().to_string()), "env")
    } else if let Some(v) = stored.api_key.as_deref().filter(|s| !s.trim().is_empty()) {
        (Some(v.trim().to_string()), "config_file")
    } else {
        (None, "unset")
    };

    let (raw_database_url, database_url_source) =
        if let Some(v) = flag_database_url.filter(|s| !s.trim().is_empty()) {
            (v.trim().to_string(), "flag")
        } else if let Some(v) = env_db {
            (v.trim().to_string(), "env")
        } else if let Some(v) = stored
            .database_url
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            (v.trim().to_string(), "config_file")
        } else {
            (DEFAULT_POSTGRES_URL.to_string(), "default")
        };

    let mode = if base_url.is_some() {
        "remote_api"
    } else {
        "direct_postgres"
    };

    Ok(EffectiveConfig {
        config_path: config_path.display().to_string(),
        mode,
        base_url,
        base_url_source,
        api_key_configured: raw_api_key.is_some(),
        api_key_masked: raw_api_key.as_deref().map(mask_secret),
        api_key_source,
        database_url_masked: mask_database_url(&raw_database_url),
        database_url_source,
        raw_api_key,
        raw_database_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_secrets_and_postgres_passwords_cleanly() {
        assert_eq!(mask_secret("short"), "********");
        assert_eq!(mask_secret("sin_live_12345678abcd"), "sin_****abcd");
        assert_eq!(
            mask_database_url("postgres://sin_app:supersecret@db.internal:5432/sin_central"),
            "postgres://sin_app:****@db.internal:5432/sin_central"
        );
    }

    #[test]
    fn validates_and_persists_config_roundtrip() {
        let tmp = std::env::temp_dir().join(format!(
            "sin_cfg_test_{}.json",
            std::process::id()
        ));
        let _ = fs::remove_file(&tmp);

        let cfg = StoredConfig {
            base_url: Some(normalize_base_url("https://sin.mempawah.example///").unwrap()),
            api_key: Some("sin_live_secret_9999".into()),
            database_url: None,
        };
        assert_eq!(cfg.base_url.as_deref(), Some("https://sin.mempawah.example"));

        save_stored_config(&tmp, &cfg).unwrap();
        let loaded = load_stored_config(&tmp).unwrap();
        assert_eq!(loaded, cfg);

        let eff = resolve_effective_config(&tmp, None, None, None, false).unwrap();
        assert_eq!(eff.mode, "remote_api");
        assert_eq!(eff.base_url_source, "config_file");
        assert!(eff.api_key_configured);
        assert_eq!(eff.api_key_masked.as_deref(), Some("sin_****9999"));

        // Flag overrides config file
        let eff_override = resolve_effective_config(
            &tmp,
            Some("http://127.0.0.1:8000"),
            Some("sin_flag_key_4321"),
            None,
            false,
        )
        .unwrap();
        assert_eq!(eff_override.base_url.as_deref(), Some("http://127.0.0.1:8000"));
        assert_eq!(eff_override.base_url_source, "flag");
        assert_eq!(eff_override.api_key_masked.as_deref(), Some("sin_****4321"));

        // --local disables remote API mode
        let eff_local = resolve_effective_config(&tmp, None, None, None, true).unwrap();
        assert_eq!(eff_local.mode, "direct_postgres");
        assert!(eff_local.base_url.is_none());

        let _ = fs::remove_file(&tmp);
    }
}
