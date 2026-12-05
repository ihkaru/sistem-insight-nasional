use std::collections::HashMap;
use std::path::Path;

use chrono::Utc;
use serde_json::Value;
use sqlx::any::AnyPoolOptions;
use sqlx::{AnyPool, Row};
use uuid::Uuid;

use crate::error::{SinError, SinResult};
use crate::models::{
    ActorRecord, DataClassification, DeckReactionInput, DeckReactionRecord, EpssQualitySummary,
    ExpertContextInput, ExpertContextRecord, GovernanceTier, IngestionRunRecord, ObservationInput,
    ObservationRecord, ProvenanceTrace, QualityReport, QueryFilter, QueryResult, RawArtifactRecord,
    SourceFormat, StatisticalActivityInput, ValidationCheckInput, ValidationCheckRecord,
    assert_no_bnba_or_secret,
};

/// Central persistence layer backing both CLI (SQLite local) and Backend (PostgreSQL Coolify)
/// with one identical SDMX+ / GSBPM / W3C PROV-O schema.
#[derive(Debug, Clone)]
pub struct CentralStore {
    pool: AnyPool,
    is_postgres: bool,
}

const PORTABLE_DDL: &[&str] = &[
    r#"CREATE TABLE IF NOT EXISTS actors (
        entity_id TEXT PRIMARY KEY,
        display_name TEXT NOT NULL,
        tier TEXT NOT NULL,
        role TEXT NOT NULL,
        updated_at TEXT NOT NULL
    )"#,
    r#"CREATE TABLE IF NOT EXISTS statistical_activities (
        activity_id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        collector_entity_id TEXT NOT NULL,
        tier TEXT NOT NULL,
        romantik_code TEXT,
        arc_schedule TEXT,
        gsbpm_scope TEXT NOT NULL,
        created_at TEXT NOT NULL
    )"#,
    r#"CREATE TABLE IF NOT EXISTS raw_artifacts (
        artifact_id TEXT PRIMARY KEY,
        activity_id TEXT NOT NULL,
        collector_entity_id TEXT NOT NULL,
        tier TEXT NOT NULL,
        source_format TEXT NOT NULL,
        source_uri TEXT NOT NULL,
        sha256 TEXT NOT NULL,
        byte_size BIGINT NOT NULL,
        collected_at TEXT NOT NULL,
        fetched_at TEXT NOT NULL,
        classification TEXT NOT NULL,
        metadata_json TEXT NOT NULL
    )"#,
    r#"CREATE TABLE IF NOT EXISTS indicators (
        indicator_id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        sdsn_code TEXT,
        unit TEXT NOT NULL,
        higher_is_better INTEGER
    )"#,
    r#"CREATE TABLE IF NOT EXISTS codelists (
        codelist_id TEXT NOT NULL,
        code TEXT NOT NULL,
        label TEXT NOT NULL,
        parent_code TEXT,
        valid_from TEXT,
        valid_to TEXT,
        PRIMARY KEY (codelist_id, code)
    )"#,
    r#"CREATE TABLE IF NOT EXISTS ingestion_runs (
        run_id TEXT PRIMARY KEY,
        artifact_id TEXT NOT NULL,
        executor_mode TEXT NOT NULL,
        ingestor_name TEXT NOT NULL,
        skill_version TEXT,
        git_commit TEXT,
        started_at TEXT NOT NULL,
        finished_at TEXT,
        status TEXT NOT NULL,
        rows_ingested BIGINT NOT NULL,
        rows_rejected BIGINT NOT NULL
    )"#,
    r#"CREATE TABLE IF NOT EXISTS observations (
        obs_id TEXT PRIMARY KEY,
        ingestion_run_id TEXT NOT NULL,
        indicator_id TEXT NOT NULL,
        indicator_name TEXT NOT NULL,
        ref_area_code TEXT NOT NULL,
        ref_area_tier TEXT NOT NULL,
        time_period TEXT NOT NULL,
        obs_value DOUBLE PRECISION,
        obs_value_text TEXT,
        unit TEXT NOT NULL,
        dimensions_json TEXT NOT NULL,
        attributes_json TEXT NOT NULL,
        created_at TEXT NOT NULL
    )"#,
    r#"CREATE TABLE IF NOT EXISTS validation_checks (
        check_id TEXT PRIMARY KEY,
        run_id TEXT NOT NULL,
        gsbpm_phase TEXT NOT NULL,
        epss_indicator_code TEXT,
        rule_name TEXT NOT NULL,
        passed INTEGER NOT NULL,
        rows_checked BIGINT NOT NULL,
        rows_failed BIGINT NOT NULL,
        error_rate DOUBLE PRECISION NOT NULL,
        detail_json TEXT NOT NULL,
        checked_at TEXT NOT NULL
    )"#,
    r#"CREATE TABLE IF NOT EXISTS expert_contexts (
        context_id TEXT PRIMARY KEY,
        indicator_id TEXT,
        ref_area_code TEXT,
        time_period TEXT,
        evidence_label TEXT NOT NULL,
        author_role TEXT NOT NULL,
        summary TEXT NOT NULL,
        source_ref TEXT NOT NULL,
        created_at TEXT NOT NULL
    )"#,
    r#"CREATE TABLE IF NOT EXISTS insight_citations (
        citation_id TEXT PRIMARY KEY,
        publication_id TEXT NOT NULL,
        publication_type TEXT NOT NULL,
        obs_id TEXT NOT NULL,
        context_id TEXT,
        created_at TEXT NOT NULL
    )"#,
    r#"CREATE TABLE IF NOT EXISTS deck_reactions (
        reaction_id TEXT PRIMARY KEY,
        role TEXT NOT NULL,
        forum TEXT NOT NULL,
        makes_sense TEXT NOT NULL,
        useful TEXT NOT NULL,
        requested_addition TEXT,
        created_at TEXT NOT NULL
    )"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_ind_area_time ON observations (indicator_id, ref_area_code, time_period)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_run ON observations (ingestion_run_id)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_val_run ON validation_checks (run_id)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_val_epss ON validation_checks (epss_indicator_code)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_ctx_ind_area ON expert_contexts (indicator_id, ref_area_code)"#,
];

impl CentralStore {
    pub async fn connect(database_url: &str) -> SinResult<Self> {
        sqlx::any::install_default_drivers();

        let normalized = normalize_database_url(database_url)?;
        let is_postgres =
            normalized.starts_with("postgres://") || normalized.starts_with("postgresql://");

        // Ensure SQLite file parent directory exists when using file-backed SQLite.
        if let Some(file_path) = sqlite_file_path(&normalized) {
            if let Some(parent) = file_path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)?;
                }
            }
            if !file_path.exists() {
                std::fs::OpenOptions::new()
                    .create(true)
                    .write(true)
                    .open(&file_path)?;
            }
        }

        let max_conns = if normalized.contains(":memory:") { 1 } else { 8 };
        let pool = AnyPoolOptions::new()
            .max_connections(max_conns)
            .connect(&normalized)
            .await?;

        let store = Self { pool, is_postgres };
        store.init_schema().await?;
        Ok(store)
    }

    pub fn is_postgres(&self) -> bool {
        self.is_postgres
    }

    async fn init_schema(&self) -> SinResult<()> {
        for ddl in PORTABLE_DDL {
            sqlx::query(ddl).execute(&self.pool).await?;
        }
        if self.is_postgres {
            // Functional JSONB GIN index for ultra-fast flexible SDMX+ dimension slicing on PostgreSQL.
            let _ = sqlx::query(
                "CREATE INDEX IF NOT EXISTS idx_obs_dimensions_gin ON observations USING gin ((dimensions_json::jsonb))",
            )
            .execute(&self.pool)
            .await;
        }
        Ok(())
    }

    pub async fn upsert_actor(&self, actor: &ActorRecord) -> SinResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO actors (entity_id, display_name, tier, role, updated_at)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (entity_id) DO UPDATE SET
               display_name = EXCLUDED.display_name,
               tier = EXCLUDED.tier,
               role = EXCLUDED.role,
               updated_at = EXCLUDED.updated_at",
        )
        .bind(&actor.entity_id)
        .bind(&actor.display_name)
        .bind(&actor.tier)
        .bind(&actor.role)
        .bind(&now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn seed_actors_from_registry(&self, repo_root: &Path) -> SinResult<usize> {
        let path = repo_root.join("docs/references/00-index/actor-registry.json");
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return Ok(0);
        };
        let v: Value = serde_json::from_str(&raw)?;
        let Some(actors) = v.get("actors").and_then(Value::as_array) else {
            return Ok(0);
        };
        let mut count = 0usize;
        for a in actors {
            let Some(entity_id) = a.get("entity_id").and_then(Value::as_str) else {
                continue;
            };
            let display_name = a
                .get("current_name")
                .or_else(|| a.get("display_name"))
                .and_then(Value::as_str)
                .unwrap_or(entity_id);
            let tier = a
                .get("tier")
                .or_else(|| a.get("level"))
                .and_then(Value::as_str)
                .unwrap_or("kabkot");
            let role = a
                .get("role")
                .or_else(|| a.get("category"))
                .and_then(Value::as_str)
                .unwrap_or("instansi");
            self.upsert_actor(&ActorRecord {
                entity_id: entity_id.to_string(),
                display_name: display_name.to_string(),
                tier: tier.to_string(),
                role: role.to_string(),
            })
            .await?;
            count += 1;
        }
        Ok(count)
    }

    pub async fn upsert_activity(&self, act: &StatisticalActivityInput) -> SinResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO statistical_activities
             (activity_id, name, collector_entity_id, tier, romantik_code, arc_schedule, gsbpm_scope, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (activity_id) DO UPDATE SET
               name = EXCLUDED.name,
               collector_entity_id = EXCLUDED.collector_entity_id,
               tier = EXCLUDED.tier,
               romantik_code = EXCLUDED.romantik_code,
               arc_schedule = EXCLUDED.arc_schedule,
               gsbpm_scope = EXCLUDED.gsbpm_scope",
        )
        .bind(&act.activity_id)
        .bind(&act.name)
        .bind(&act.collector_entity_id)
        .bind(act.tier.as_str())
        .bind(&act.romantik_code)
        .bind(&act.arc_schedule)
        .bind(&act.gsbpm_scope)
        .bind(&now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn register_raw_artifact(
        &self,
        activity_id: &str,
        collector_entity_id: &str,
        tier: GovernanceTier,
        source_format: SourceFormat,
        source_uri: &str,
        sha256: &str,
        byte_size: i64,
        collected_at: &str,
        classification: DataClassification,
        metadata: &Value,
    ) -> SinResult<RawArtifactRecord> {
        assert_no_bnba_or_secret(metadata, "raw_artifact.metadata")?;
        if classification == DataClassification::Tertutup {
            return Err(SinError::PolicyBlocked(
                "artefak berklasifikasi TERTUTUP tidak boleh masuk database sentral Zona 2; proses hanya di Enklave Zona 1 (EA-02)".into(),
            ));
        }

        let artifact_id = format!("art-{}", Uuid::new_v4());
        let fetched_at = Utc::now().to_rfc3339();
        let meta_str = serde_json::to_string(metadata)?;

        sqlx::query(
            "INSERT INTO raw_artifacts
             (artifact_id, activity_id, collector_entity_id, tier, source_format, source_uri, sha256, byte_size, collected_at, fetched_at, classification, metadata_json)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(&artifact_id)
        .bind(activity_id)
        .bind(collector_entity_id)
        .bind(tier.as_str())
        .bind(source_format.as_str())
        .bind(source_uri)
        .bind(sha256)
        .bind(byte_size)
        .bind(collected_at)
        .bind(&fetched_at)
        .bind(classification.as_str())
        .bind(&meta_str)
        .execute(&self.pool)
        .await?;

        Ok(RawArtifactRecord {
            artifact_id,
            activity_id: activity_id.to_string(),
            collector_entity_id: collector_entity_id.to_string(),
            tier: tier.as_str().to_string(),
            source_format: source_format.as_str().to_string(),
            source_uri: source_uri.to_string(),
            sha256: sha256.to_string(),
            byte_size,
            collected_at: collected_at.to_string(),
            fetched_at,
            classification: classification.as_str().to_string(),
            metadata_json: metadata.clone(),
        })
    }

    pub async fn start_ingestion_run(
        &self,
        artifact_id: &str,
        executor_mode: &str,
        ingestor_name: &str,
        skill_version: Option<&str>,
        git_commit: Option<&str>,
    ) -> SinResult<IngestionRunRecord> {
        let run_id = format!("run-{}", Uuid::new_v4());
        let started_at = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO ingestion_runs
             (run_id, artifact_id, executor_mode, ingestor_name, skill_version, git_commit, started_at, finished_at, status, rows_ingested, rows_rejected)
             VALUES ($1, $2, $3, $4, $5, $6, $7, NULL, 'running', 0, 0)",
        )
        .bind(&run_id)
        .bind(artifact_id)
        .bind(executor_mode)
        .bind(ingestor_name)
        .bind(skill_version)
        .bind(git_commit)
        .bind(&started_at)
        .execute(&self.pool)
        .await?;

        Ok(IngestionRunRecord {
            run_id,
            artifact_id: artifact_id.to_string(),
            executor_mode: executor_mode.to_string(),
            ingestor_name: ingestor_name.to_string(),
            skill_version: skill_version.map(ToOwned::to_owned),
            git_commit: git_commit.map(ToOwned::to_owned),
            started_at,
            finished_at: None,
            status: "running".to_string(),
            rows_ingested: 0,
            rows_rejected: 0,
        })
    }

    pub async fn finish_ingestion_run(
        &self,
        run_id: &str,
        status: &str,
        rows_ingested: i64,
        rows_rejected: i64,
    ) -> SinResult<()> {
        let finished_at = Utc::now().to_rfc3339();
        sqlx::query(
            "UPDATE ingestion_runs
             SET finished_at = $1, status = $2, rows_ingested = $3, rows_rejected = $4
             WHERE run_id = $5",
        )
        .bind(&finished_at)
        .bind(status)
        .bind(rows_ingested)
        .bind(rows_rejected)
        .bind(run_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn insert_observations(
        &self,
        run_id: &str,
        observations: &[ObservationInput],
    ) -> SinResult<Vec<String>> {
        let mut ids = Vec::with_capacity(observations.len());
        let now = Utc::now().to_rfc3339();
        let mut seen_indicators = std::collections::HashSet::new();

        // Validate privacy & secrets across the full batch before opening DB transaction
        for obs in observations {
            assert_no_bnba_or_secret(&obs.dimensions, "observation.dimensions")?;
            assert_no_bnba_or_secret(&obs.attributes, "observation.attributes")?;
        }

        let mut tx = self.pool.begin().await?;
        for obs in observations {
            let obs_id = format!("obs-{}", Uuid::new_v4());
            let dim_str = serde_json::to_string(&obs.dimensions)?;
            let attr_str = serde_json::to_string(&obs.attributes)?;

            if seen_indicators.insert(obs.indicator_id.as_str()) {
                sqlx::query(
                    "INSERT INTO indicators (indicator_id, name, sdsn_code, unit, higher_is_better)
                     VALUES ($1, $2, NULL, $3, NULL)
                     ON CONFLICT (indicator_id) DO UPDATE SET name = EXCLUDED.name, unit = EXCLUDED.unit",
                )
                .bind(&obs.indicator_id)
                .bind(&obs.indicator_name)
                .bind(&obs.unit)
                .execute(&mut *tx)
                .await?;
            }

            sqlx::query(
                "INSERT INTO observations
                 (obs_id, ingestion_run_id, indicator_id, indicator_name, ref_area_code, ref_area_tier, time_period, obs_value, obs_value_text, unit, dimensions_json, attributes_json, created_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
            )
            .bind(&obs_id)
            .bind(run_id)
            .bind(&obs.indicator_id)
            .bind(&obs.indicator_name)
            .bind(&obs.ref_area_code)
            .bind(obs.ref_area_tier.as_str())
            .bind(&obs.time_period)
            .bind(obs.obs_value)
            .bind(&obs.obs_value_text)
            .bind(&obs.unit)
            .bind(&dim_str)
            .bind(&attr_str)
            .bind(&now)
            .execute(&mut *tx)
            .await?;

            ids.push(obs_id);
        }
        tx.commit().await?;
        Ok(ids)
    }

    pub async fn record_validation_check(
        &self,
        run_id: &str,
        check: &ValidationCheckInput,
    ) -> SinResult<ValidationCheckRecord> {
        let check_id = format!("chk-{}", Uuid::new_v4());
        let checked_at = Utc::now().to_rfc3339();
        let error_rate = if check.rows_checked > 0 {
            (check.rows_failed as f64) / (check.rows_checked as f64)
        } else {
            0.0
        };
        let detail_str = serde_json::to_string(&check.detail)?;

        sqlx::query(
            "INSERT INTO validation_checks
             (check_id, run_id, gsbpm_phase, epss_indicator_code, rule_name, passed, rows_checked, rows_failed, error_rate, detail_json, checked_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(&check_id)
        .bind(run_id)
        .bind(&check.gsbpm_phase)
        .bind(&check.epss_indicator_code)
        .bind(&check.rule_name)
        .bind(if check.passed { 1i32 } else { 0i32 })
        .bind(check.rows_checked)
        .bind(check.rows_failed)
        .bind(error_rate)
        .bind(&detail_str)
        .bind(&checked_at)
        .execute(&self.pool)
        .await?;

        Ok(ValidationCheckRecord {
            check_id,
            run_id: run_id.to_string(),
            gsbpm_phase: check.gsbpm_phase.clone(),
            epss_indicator_code: check.epss_indicator_code.clone(),
            rule_name: check.rule_name.clone(),
            passed: check.passed,
            rows_checked: check.rows_checked,
            rows_failed: check.rows_failed,
            error_rate,
            detail: check.detail.clone(),
            checked_at,
        })
    }

    pub async fn add_expert_context(
        &self,
        ctx: &ExpertContextInput,
    ) -> SinResult<ExpertContextRecord> {
        let context_id = format!("ctx-{}", Uuid::new_v4());
        let created_at = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO expert_contexts
             (context_id, indicator_id, ref_area_code, time_period, evidence_label, author_role, summary, source_ref, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(&context_id)
        .bind(&ctx.indicator_id)
        .bind(&ctx.ref_area_code)
        .bind(&ctx.time_period)
        .bind(&ctx.evidence_label)
        .bind(&ctx.author_role)
        .bind(&ctx.summary)
        .bind(&ctx.source_ref)
        .bind(&created_at)
        .execute(&self.pool)
        .await?;

        Ok(ExpertContextRecord {
            context_id,
            indicator_id: ctx.indicator_id.clone(),
            ref_area_code: ctx.ref_area_code.clone(),
            time_period: ctx.time_period.clone(),
            evidence_label: ctx.evidence_label.clone(),
            author_role: ctx.author_role.clone(),
            summary: ctx.summary.clone(),
            source_ref: ctx.source_ref.clone(),
            created_at,
        })
    }

    pub async fn query_observations(&self, filter: &QueryFilter) -> SinResult<QueryResult> {
        let rows = sqlx::query(
            "SELECT o.obs_id, o.ingestion_run_id, o.indicator_id, o.indicator_name,
                    o.ref_area_code, o.ref_area_tier, o.time_period,
                    o.obs_value, o.obs_value_text, o.unit, o.dimensions_json, o.attributes_json,
                    a.collector_entity_id, a.source_format, a.sha256
             FROM observations o
             JOIN ingestion_runs r ON r.run_id = o.ingestion_run_id
             JOIN raw_artifacts a ON a.artifact_id = r.artifact_id
             WHERE ($1 IS NULL OR o.indicator_id = $1)
               AND ($2 IS NULL OR o.ref_area_code = $2)
               AND ($3 IS NULL OR o.ref_area_tier = $3)
               AND ($4 IS NULL OR o.time_period = $4)
               AND ($5 IS NULL OR a.collector_entity_id = $5)
             ORDER BY o.indicator_id ASC, o.time_period DESC, o.ref_area_code ASC
             LIMIT $6",
        )
        .bind(&filter.indicator_id)
        .bind(&filter.ref_area_code)
        .bind(filter.ref_area_tier.map(|t| t.as_str().to_string()))
        .bind(&filter.time_period)
        .bind(&filter.collector_entity_id)
        .bind(filter.limit.clamp(1, 5000))
        .fetch_all(&self.pool)
        .await?;

        let mut observations = Vec::with_capacity(rows.len());
        let mut run_ids = Vec::new();
        for r in rows {
            let dim_str: String = r.try_get("dimensions_json")?;
            let attr_str: String = r.try_get("attributes_json")?;
            let run_id: String = r.try_get("ingestion_run_id")?;
            if !run_ids.contains(&run_id) {
                run_ids.push(run_id.clone());
            }
            observations.push(ObservationRecord {
                obs_id: r.try_get("obs_id")?,
                ingestion_run_id: run_id,
                indicator_id: r.try_get("indicator_id")?,
                indicator_name: r.try_get("indicator_name")?,
                ref_area_code: r.try_get("ref_area_code")?,
                ref_area_tier: r.try_get("ref_area_tier")?,
                time_period: r.try_get("time_period")?,
                obs_value: r.try_get("obs_value")?,
                obs_value_text: r.try_get("obs_value_text")?,
                unit: r.try_get("unit")?,
                dimensions: serde_json::from_str(&dim_str).unwrap_or(Value::Null),
                attributes: serde_json::from_str(&attr_str).unwrap_or(Value::Null),
                collector_entity_id: r.try_get("collector_entity_id")?,
                source_format: r.try_get("source_format")?,
                artifact_sha256: r.try_get("sha256")?,
            });
        }

        let expert_contexts = if filter.with_context {
            self.load_contexts(
                filter.indicator_id.as_deref(),
                filter.ref_area_code.as_deref(),
            )
            .await?
        } else {
            Vec::new()
        };

        let mut validation_checks = Vec::new();
        if filter.with_quality {
            for rid in &run_ids {
                validation_checks.extend(self.load_checks_for_run(rid).await?);
            }
        }

        let mut next_actions = Vec::new();
        if let Some(first) = observations.first() {
            next_actions.push(format!(
                "Lacak silsilah sumber hingga pengumpul data: sin trace {} --json",
                first.obs_id
            ));
        } else {
            next_actions.push(
                "Belum ada observasi yang cocok; jalankan `sin ingest snapshot` untuk memuat data publik Mempawah".into(),
            );
        }

        Ok(QueryResult {
            count: observations.len(),
            observations,
            expert_contexts,
            validation_checks,
            next_actions,
        })
    }

    pub async fn trace_observation(&self, obs_id: &str) -> SinResult<ProvenanceTrace> {
        let row = sqlx::query(
            "SELECT o.obs_id, o.ingestion_run_id, o.indicator_id, o.indicator_name,
                    o.ref_area_code, o.ref_area_tier, o.time_period,
                    o.obs_value, o.obs_value_text, o.unit, o.dimensions_json, o.attributes_json,
                    r.artifact_id, r.executor_mode, r.ingestor_name, r.skill_version, r.git_commit,
                    r.started_at, r.finished_at, r.status, r.rows_ingested, r.rows_rejected,
                    a.activity_id, a.collector_entity_id, a.tier AS art_tier, a.source_format,
                    a.source_uri, a.sha256, a.byte_size, a.collected_at, a.fetched_at,
                    a.classification, a.metadata_json,
                    act.name AS activity_name,
                    ac.display_name AS collector_display_name, ac.tier AS collector_tier
             FROM observations o
             JOIN ingestion_runs r ON r.run_id = o.ingestion_run_id
             JOIN raw_artifacts a ON a.artifact_id = r.artifact_id
             LEFT JOIN statistical_activities act ON act.activity_id = a.activity_id
             LEFT JOIN actors ac ON ac.entity_id = a.collector_entity_id
             WHERE o.obs_id = $1",
        )
        .bind(obs_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| SinError::NotFound(format!("observasi `{obs_id}` tidak ditemukan")))?;

        let run_id: String = row.try_get("ingestion_run_id")?;
        let indicator_id: String = row.try_get("indicator_id")?;
        let ref_area_code: String = row.try_get("ref_area_code")?;
        let collector_entity_id: String = row.try_get("collector_entity_id")?;
        let dim_str: String = row.try_get("dimensions_json")?;
        let attr_str: String = row.try_get("attributes_json")?;
        let meta_str: String = row.try_get("metadata_json")?;

        let observation = ObservationRecord {
            obs_id: row.try_get("obs_id")?,
            ingestion_run_id: run_id.clone(),
            indicator_id: indicator_id.clone(),
            indicator_name: row.try_get("indicator_name")?,
            ref_area_code: ref_area_code.clone(),
            ref_area_tier: row.try_get("ref_area_tier")?,
            time_period: row.try_get("time_period")?,
            obs_value: row.try_get("obs_value")?,
            obs_value_text: row.try_get("obs_value_text")?,
            unit: row.try_get("unit")?,
            dimensions: serde_json::from_str(&dim_str).unwrap_or(Value::Null),
            attributes: serde_json::from_str(&attr_str).unwrap_or(Value::Null),
            collector_entity_id: collector_entity_id.clone(),
            source_format: row.try_get("source_format")?,
            artifact_sha256: row.try_get("sha256")?,
        };

        let ingestion_run = IngestionRunRecord {
            run_id: run_id.clone(),
            artifact_id: row.try_get("artifact_id")?,
            executor_mode: row.try_get("executor_mode")?,
            ingestor_name: row.try_get("ingestor_name")?,
            skill_version: row.try_get("skill_version")?,
            git_commit: row.try_get("git_commit")?,
            started_at: row.try_get("started_at")?,
            finished_at: row.try_get("finished_at")?,
            status: row.try_get("status")?,
            rows_ingested: row.try_get("rows_ingested")?,
            rows_rejected: row.try_get("rows_rejected")?,
        };

        let raw_artifact = RawArtifactRecord {
            artifact_id: ingestion_run.artifact_id.clone(),
            activity_id: row.try_get("activity_id")?,
            collector_entity_id: collector_entity_id.clone(),
            tier: row.try_get("art_tier")?,
            source_format: observation.source_format.clone(),
            source_uri: row.try_get("source_uri")?,
            sha256: observation.artifact_sha256.clone(),
            byte_size: row.try_get("byte_size")?,
            collected_at: row.try_get("collected_at")?,
            fetched_at: row.try_get("fetched_at")?,
            classification: row.try_get("classification")?,
            metadata_json: serde_json::from_str(&meta_str).unwrap_or(Value::Null),
        };

        let activity_name: String = row
            .try_get::<Option<String>, _>("activity_name")?
            .unwrap_or_else(|| raw_artifact.activity_id.clone());
        let collector_display_name: String = row
            .try_get::<Option<String>, _>("collector_display_name")?
            .unwrap_or_else(|| collector_entity_id.clone());
        let collector_tier: String = row
            .try_get::<Option<String>, _>("collector_tier")?
            .unwrap_or_else(|| raw_artifact.tier.clone());

        let validation_checks = self.load_checks_for_run(&run_id).await?;
        let expert_contexts = self
            .load_contexts(Some(&indicator_id), Some(&ref_area_code))
            .await?;

        Ok(ProvenanceTrace {
            observation,
            ingestion_run,
            raw_artifact,
            activity_name,
            collector_entity_id,
            collector_display_name,
            collector_tier,
            validation_checks,
            expert_contexts,
        })
    }

    pub async fn quality_report(
        &self,
        collector_entity_id: Option<&str>,
        epss_code: Option<&str>,
    ) -> SinResult<QualityReport> {
        let total_runs: i64 = sqlx::query("SELECT COUNT(*) AS c FROM ingestion_runs")
            .fetch_one(&self.pool)
            .await?
            .try_get("c")?;
        let total_observations: i64 = sqlx::query("SELECT COUNT(*) AS c FROM observations")
            .fetch_one(&self.pool)
            .await?
            .try_get("c")?;

        let rows = sqlx::query(
            "SELECT v.check_id, v.run_id, v.gsbpm_phase, v.epss_indicator_code, v.rule_name,
                    v.passed, v.rows_checked, v.rows_failed, v.error_rate, v.detail_json, v.checked_at
             FROM validation_checks v
             JOIN ingestion_runs r ON r.run_id = v.run_id
             JOIN raw_artifacts a ON a.artifact_id = r.artifact_id
             WHERE ($1 IS NULL OR a.collector_entity_id = $1)
               AND ($2 IS NULL OR v.epss_indicator_code = $2)
             ORDER BY v.checked_at DESC",
        )
        .bind(collector_entity_id)
        .bind(epss_code)
        .fetch_all(&self.pool)
        .await?;

        let mut total_checks = 0i64;
        let mut passed_checks = 0i64;
        let mut by_epss: HashMap<String, EpssQualitySummary> = HashMap::new();
        let mut recent_failures = Vec::new();

        for r in rows {
            total_checks += 1;
            let passed = r.try_get::<i32, _>("passed")? != 0;
            if passed {
                passed_checks += 1;
            }
            let rows_checked: i64 = r.try_get("rows_checked")?;
            let rows_failed: i64 = r.try_get("rows_failed")?;
            let epss: Option<String> = r.try_get("epss_indicator_code")?;
            let key = epss.clone().unwrap_or_else(|| "UNMAPPED".to_string());

            let entry = by_epss.entry(key.clone()).or_insert(EpssQualitySummary {
                epss_indicator_code: key,
                checks_total: 0,
                checks_passed: 0,
                pass_rate: 0.0,
                rows_checked: 0,
                rows_failed: 0,
            });
            entry.checks_total += 1;
            if passed {
                entry.checks_passed += 1;
            }
            entry.rows_checked += rows_checked;
            entry.rows_failed += rows_failed;

            if !passed && recent_failures.len() < 20 {
                let detail_str: String = r.try_get("detail_json")?;
                recent_failures.push(ValidationCheckRecord {
                    check_id: r.try_get("check_id")?,
                    run_id: r.try_get("run_id")?,
                    gsbpm_phase: r.try_get("gsbpm_phase")?,
                    epss_indicator_code: epss,
                    rule_name: r.try_get("rule_name")?,
                    passed,
                    rows_checked,
                    rows_failed,
                    error_rate: r.try_get("error_rate")?,
                    detail: serde_json::from_str(&detail_str).unwrap_or(Value::Null),
                    checked_at: r.try_get("checked_at")?,
                });
            }
        }

        let mut by_epss_indicator: Vec<EpssQualitySummary> = by_epss
            .into_values()
            .map(|mut s| {
                s.pass_rate = if s.checks_total > 0 {
                    (s.checks_passed as f64) / (s.checks_total as f64)
                } else {
                    1.0
                };
                s
            })
            .collect();
        by_epss_indicator.sort_by(|a, b| a.epss_indicator_code.cmp(&b.epss_indicator_code));

        let overall_pass_rate = if total_checks > 0 {
            (passed_checks as f64) / (total_checks as f64)
        } else {
            1.0
        };

        let mut next_actions = Vec::new();
        if !recent_failures.is_empty() {
            next_actions.push(format!(
                "Terdapat {} pemeriksaan validasi gagal; jadikan temuan ini sebagai bahan perbaikan hulu OPD & bukti pembinaan EPSS",
                recent_failures.len()
            ));
        } else {
            next_actions.push(
                "Seluruh pemeriksaan validasi yang terekam lulus; tambahkan sumber OPD baru lewat `sin ingest file`".into(),
            );
        }

        Ok(QualityReport {
            total_runs,
            total_observations,
            total_checks,
            passed_checks,
            overall_pass_rate,
            by_epss_indicator,
            recent_failures,
            next_actions,
        })
    }

    pub async fn record_deck_reaction(
        &self,
        input: &DeckReactionInput,
    ) -> SinResult<DeckReactionRecord> {
        let reaction_id = format!("rxn-{}", Uuid::new_v4());
        let created_at = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO deck_reactions
             (reaction_id, role, forum, makes_sense, useful, requested_addition, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(&reaction_id)
        .bind(&input.role)
        .bind(&input.forum)
        .bind(&input.makes_sense)
        .bind(&input.useful)
        .bind(&input.requested_addition)
        .bind(&created_at)
        .execute(&self.pool)
        .await?;

        Ok(DeckReactionRecord {
            reaction_id,
            role: input.role.clone(),
            forum: input.forum.clone(),
            makes_sense: input.makes_sense.clone(),
            useful: input.useful.clone(),
            requested_addition: input.requested_addition.clone(),
            created_at,
        })
    }

    pub async fn list_deck_reactions(&self) -> SinResult<Vec<DeckReactionRecord>> {
        let rows = sqlx::query(
            "SELECT reaction_id, role, forum, makes_sense, useful, requested_addition, created_at
             FROM deck_reactions ORDER BY created_at DESC LIMIT 200",
        )
        .fetch_all(&self.pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(DeckReactionRecord {
                reaction_id: r.try_get("reaction_id")?,
                role: r.try_get("role")?,
                forum: r.try_get("forum")?,
                makes_sense: r.try_get("makes_sense")?,
                useful: r.try_get("useful")?,
                requested_addition: r.try_get("requested_addition")?,
                created_at: r.try_get("created_at")?,
            });
        }
        Ok(out)
    }

    async fn load_checks_for_run(&self, run_id: &str) -> SinResult<Vec<ValidationCheckRecord>> {
        let rows = sqlx::query(
            "SELECT check_id, run_id, gsbpm_phase, epss_indicator_code, rule_name,
                    passed, rows_checked, rows_failed, error_rate, detail_json, checked_at
             FROM validation_checks WHERE run_id = $1 ORDER BY checked_at ASC",
        )
        .bind(run_id)
        .fetch_all(&self.pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            let detail_str: String = r.try_get("detail_json")?;
            out.push(ValidationCheckRecord {
                check_id: r.try_get("check_id")?,
                run_id: r.try_get("run_id")?,
                gsbpm_phase: r.try_get("gsbpm_phase")?,
                epss_indicator_code: r.try_get("epss_indicator_code")?,
                rule_name: r.try_get("rule_name")?,
                passed: r.try_get::<i32, _>("passed")? != 0,
                rows_checked: r.try_get("rows_checked")?,
                rows_failed: r.try_get("rows_failed")?,
                error_rate: r.try_get("error_rate")?,
                detail: serde_json::from_str(&detail_str).unwrap_or(Value::Null),
                checked_at: r.try_get("checked_at")?,
            });
        }
        Ok(out)
    }

    async fn load_contexts(
        &self,
        indicator_id: Option<&str>,
        ref_area_code: Option<&str>,
    ) -> SinResult<Vec<ExpertContextRecord>> {
        let rows = sqlx::query(
            "SELECT context_id, indicator_id, ref_area_code, time_period,
                    evidence_label, author_role, summary, source_ref, created_at
             FROM expert_contexts
             WHERE ($1 IS NULL OR indicator_id IS NULL OR indicator_id = $1)
               AND ($2 IS NULL OR ref_area_code IS NULL OR ref_area_code = $2)
             ORDER BY created_at DESC LIMIT 100",
        )
        .bind(indicator_id)
        .bind(ref_area_code)
        .fetch_all(&self.pool)
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(ExpertContextRecord {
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
}

fn normalize_database_url(raw: &str) -> SinResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(SinError::Validation("DATABASE_URL tidak boleh kosong".into()));
    }
    if trimmed.starts_with("sqlite:")
        || trimmed.starts_with("postgres://")
        || trimmed.starts_with("postgresql://")
    {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("sqlite://{trimmed}"))
    }
}

fn sqlite_file_path(url: &str) -> Option<std::path::PathBuf> {
    if !url.starts_with("sqlite:") || url.contains(":memory:") {
        return None;
    }
    let stripped = url
        .trim_start_matches("sqlite://")
        .trim_start_matches("sqlite:");
    let before_query = stripped.split('?').next().unwrap_or(stripped);
    if before_query.is_empty() {
        None
    } else {
        Some(std::path::PathBuf::from(before_query))
    }
}
