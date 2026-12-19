use clap::Subcommand;
use serde_json::json;
use sin_core::{AdminUpdateUserInput, CentralStore, SinError, SinResult};

use crate::config::read_secret_from_stdin;

#[derive(Subcommand)]
pub enum AuthCommands {
    /// Bootstrap akun super_admin secara idempoten (kata sandi via stdin atau SIN_ADMIN_PASSWORD).
    BootstrapAdmin {
        #[arg(long)]
        email: String,
        #[arg(long, default_value = "Administrator Sistem Insight Nasional")]
        name: String,
        #[arg(long, default_value = "Hub BPS / Diskominfo")]
        org: String,
        /// Baca kata sandi dengan aman dari stdin (dianjurkan agar tidak masuk history shell).
        #[arg(long)]
        password_stdin: bool,
        /// Nama variabel lingkungan sumber kata sandi (default: SIN_ADMIN_PASSWORD).
        #[arg(long, default_value = "SIN_ADMIN_PASSWORD")]
        password_env: String,
    },
    /// Daftar akun pengembang & administrator terdaftar di PostgreSQL.
    ListUsers {
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        q: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    /// Tangguhkan akun pengguna (otomatis mencabut seluruh sesi & memblokir seluruh API key).
    SuspendUser {
        user_id: String,
        #[arg(long, default_value = "Ditangguhkan oleh administrator melalui CLI")]
        reason: String,
    },
    /// Aktifkan kembali akun yang ditangguhkan / menunggu persetujuan.
    UnsuspendUser {
        user_id: String,
    },
    /// Terbitkan kode pemulihan kata sandi satu kali (TTL 30 menit, SHA-256).
    RecoveryCode {
        user_id: String,
    },
    /// Tampilkan jejak audit keamanan imutabel terbaru (`auth_audit_logs`).
    Audit {
        #[arg(long)]
        action: Option<String>,
        #[arg(long)]
        actor: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    /// Diagnosis struktur & checksum CRC32 API key (bekerja luring, maupun cek status live PostgreSQL).
    Diagnose {
        api_key: String,
        /// Cek hanya format & CRC32 secara luring tanpa koneksi database.
        #[arg(long)]
        offline: bool,
    },
}

pub async fn run_auth_command(
    action: AuthCommands,
    database_url: &str,
    json_mode: bool,
) -> SinResult<()> {
    match action {
        AuthCommands::BootstrapAdmin {
            email,
            name,
            org,
            password_stdin,
            password_env,
        } => {
            let password = if password_stdin {
                read_secret_from_stdin()?
            } else {
                std::env::var(&password_env).map_err(|_| {
                    SinError::Validation(format!(
                        "kata sandi tidak ditemukan; gunakan --password-stdin atau atur env `{password_env}`"
                    ))
                })?
            };
            let store = CentralStore::connect(database_url).await?;
            let user = store
                .bootstrap_admin_user(&email, &password, &name, &org)
                .await?;
            if json_mode {
                println!("{}", serde_json::to_string_pretty(&user)?);
            } else {
                println!(
                    "OK super_admin siap: {} ({}) [user_id={}]",
                    user.email, user.organization, user.user_id
                );
            }
        }
        AuthCommands::ListUsers { status, q, limit } => {
            let store = CentralStore::connect(database_url).await?;
            let items = store
                .list_users_admin(status.as_deref(), q.as_deref(), limit)
                .await?;
            if json_mode {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({ "count": items.len(), "items": items }))?
                );
            } else {
                println!("Akun terdaftar: {}", items.len());
                for u in items {
                    println!(
                        "  - {} | {} | role={} | status={} | max_keys={}",
                        u.user_id, u.email, u.role, u.status, u.max_api_keys
                    );
                }
            }
        }
        AuthCommands::SuspendUser { user_id, reason } => {
            let store = CentralStore::connect(database_url).await?;
            let u = store
                .admin_update_user(
                    &user_id,
                    &AdminUpdateUserInput {
                        status: Some("suspended".into()),
                        role: None,
                        max_api_keys: None,
                        suspend_reason: Some(reason),
                    },
                    None,
                    None,
                )
                .await?;
            if json_mode {
                println!("{}", serde_json::to_string_pretty(&u)?);
            } else {
                println!("OK akun {} ({}) ditangguhkan; seluruh sesi dicabut & API key terblokir.", u.user_id, u.email);
            }
        }
        AuthCommands::UnsuspendUser { user_id } => {
            let store = CentralStore::connect(database_url).await?;
            let u = store
                .admin_update_user(
                    &user_id,
                    &AdminUpdateUserInput {
                        status: Some("active".into()),
                        role: None,
                        max_api_keys: None,
                        suspend_reason: None,
                    },
                    None,
                    None,
                )
                .await?;
            if json_mode {
                println!("{}", serde_json::to_string_pretty(&u)?);
            } else {
                println!("OK akun {} ({}) aktif kembali.", u.user_id, u.email);
            }
        }
        AuthCommands::RecoveryCode { user_id } => {
            let store = CentralStore::connect(database_url).await?;
            let tok = store
                .create_recovery_token(&user_id, "cli_admin_reset", None)
                .await?;
            if json_mode {
                println!("{}", serde_json::to_string_pretty(&tok)?);
            } else {
                println!("Kode pemulihan satu kali (berlaku s.d. {}):", tok.expires_at);
                println!("  {}", tok.raw_token);
                println!("  {}", tok.warning);
            }
        }
        AuthCommands::Audit {
            action,
            actor,
            limit,
        } => {
            let store = CentralStore::connect(database_url).await?;
            let items = store
                .list_audit_logs(action.as_deref(), actor.as_deref(), limit)
                .await?;
            if json_mode {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({ "count": items.len(), "items": items }))?
                );
            } else {
                println!("Audit log keamanan: {} entri", items.len());
                for a in items {
                    println!(
                        "  - [{}] {} | role={} | action={} | outcome={} | target={}:{}",
                        a.created_at,
                        a.audit_id,
                        a.actor_role,
                        a.action,
                        a.outcome,
                        a.target_type,
                        a.target_id.as_deref().unwrap_or("-")
                    );
                }
            }
        }
        AuthCommands::Diagnose { api_key, offline } => {
            let rep = if offline {
                CentralStore::diagnose_format_offline(&api_key)
            } else {
                match CentralStore::connect(database_url).await {
                    Ok(store) => store.diagnose_api_key(&api_key).await?,
                    Err(_) => CentralStore::diagnose_format_offline(&api_key),
                }
            };
            if json_mode {
                println!("{}", serde_json::to_string_pretty(&rep)?);
            } else {
                println!(
                    "Diagnosis API Key: status={} | format={} | checksum_ok={}",
                    rep.status, rep.format_version, rep.checksum_ok
                );
                for h in rep.hints {
                    println!("  - {h}");
                }
            }
        }
    }
    Ok(())
}
