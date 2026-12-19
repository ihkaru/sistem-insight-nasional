use std::path::{Path, PathBuf};

use sin_core::{CentralStore, SinError, SinResult};
use tokio::sync::OnceCell;

/// Shared PostgreSQL-only runtime registered as a singleton in Laravel's DI container.
/// Uses lazy connection pooling (`OnceCell`) so lightweight metadata endpoints (`/up`, `/health`, `/todos`)
/// stay fast while all observation, provenance, quality, and ingestion endpoints talk directly to PostgreSQL JSONB.
#[derive(Debug)]
pub struct SinRuntime {
    database_url: String,
    store_cell: OnceCell<CentralStore>,
    pub repo_root: PathBuf,
    pub bronze_dir: PathBuf,
    pub database_driver: &'static str,
}

impl SinRuntime {
    pub async fn from_env() -> laravel::Result<Self> {
        let repo_root = resolve_repo_root();
        let bronze_dir = std::env::var("SIN_BRONZE_DIR")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| repo_root.join(".sin").join("bronze"));

        let database_url = std::env::var("SIN_DATABASE_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                std::env::var("TEST_DATABASE_URL")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            })
            .or_else(|| {
                std::env::var("DATABASE_URL")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or_else(|| {
                "postgres://sin_app:sin_dev@127.0.0.1:5432/sin_central".to_string()
            });

        Ok(Self {
            database_url,
            store_cell: OnceCell::new(),
            repo_root,
            bronze_dir,
            database_driver: "postgres",
        })
    }

    pub async fn store(&self) -> SinResult<&CentralStore> {
        self.store_cell
            .get_or_try_init(|| async {
                let store = CentralStore::connect(&self.database_url).await?;
                let registry_path = self
                    .repo_root
                    .join("docs/references/00-index/actor-registry.json");
                if registry_path.is_file() {
                    let _ = store.seed_actors_from_registry(&self.repo_root).await;
                }
                if let (Ok(email), Ok(password)) = (
                    std::env::var("SIN_ADMIN_EMAIL"),
                    std::env::var("SIN_ADMIN_PASSWORD"),
                ) && !email.trim().is_empty()
                    && !password.is_empty()
                {
                    let name = std::env::var("SIN_ADMIN_NAME")
                        .unwrap_or_else(|_| "Administrator Sistem Insight Nasional".into());
                    let org = std::env::var("SIN_ADMIN_ORG")
                        .unwrap_or_else(|_| "Hub BPS / Diskominfo".into());
                    if let Err(err) = store
                        .bootstrap_admin_user(&email, &password, &name, &org)
                        .await
                    {
                        tracing::warn!("Bootstrap admin dari env dilewati: {err}");
                    }
                }
                Ok(store)
            })
            .await
    }
}

pub fn map_sin_error(err: SinError) -> laravel::Error {
    laravel::Error::msg(err.to_string())
}

fn resolve_repo_root() -> PathBuf {
    if let Ok(raw) = std::env::var("SIN_REPO_ROOT")
        && !raw.trim().is_empty()
    {
        return PathBuf::from(raw);
    }

    if let Ok(cwd) = std::env::current_dir()
        && let Some(found) = walk_up_for_roadmap(&cwd)
    {
        return found;
    }

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if let Some(found) = walk_up_for_roadmap(&manifest_dir) {
        return found;
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn walk_up_for_roadmap(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start);
    while let Some(dir) = cur {
        if dir.join("docs/roadmap/roadmap.json").is_file() {
            return Some(dir.to_path_buf());
        }
        cur = dir.parent();
    }
    None
}
