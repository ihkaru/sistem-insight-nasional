use std::path::{Path, PathBuf};

use sin_core::{CentralStore, SinError};

/// Shared runtime service registered as a singleton in Laravel's DI container.
/// Accessible from HTTP handlers, queued jobs, scheduled tasks, and console commands via `Inject<SinRuntime>`.
#[derive(Debug)]
pub struct SinRuntime {
    pub store: CentralStore,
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

        let is_testing = std::env::var("APP_ENV")
            .map(|v| v.eq_ignore_ascii_case("testing"))
            .unwrap_or(false);

        let database_url = std::env::var("SIN_DATABASE_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                if is_testing {
                    Some("sqlite::memory:".to_string())
                } else {
                    std::env::var("DATABASE_URL")
                        .ok()
                        .filter(|s| !s.trim().is_empty())
                }
            })
            .unwrap_or_else(|| {
                let default_db = repo_root.join(".sin").join("central.sqlite");
                format!("sqlite://{}", default_db.display())
            });

        ensure_sqlite_parent_dir(&database_url);

        let store = CentralStore::connect(&database_url)
            .await
            .map_err(map_sin_error)?;

        let registry_path = repo_root.join("docs/references/00-index/actor-registry.json");
        if registry_path.is_file() {
            let _ = store.seed_actors_from_registry(&repo_root).await;
        }

        let database_driver = if store.is_postgres() {
            "postgres"
        } else {
            "sqlite"
        };

        Ok(Self {
            store,
            repo_root,
            bronze_dir,
            database_driver,
        })
    }
}

pub fn map_sin_error(err: SinError) -> laravel::Error {
    laravel::Error::msg(err.to_string())
}

fn ensure_sqlite_parent_dir(database_url: &str) {
    if let Some(raw_path) = database_url.strip_prefix("sqlite://") {
        if raw_path == ":memory:" || raw_path.starts_with(":memory:") {
            return;
        }
        let clean = raw_path.split('?').next().unwrap_or(raw_path);
        if let Some(parent) = Path::new(clean).parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(parent);
        }
    }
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
