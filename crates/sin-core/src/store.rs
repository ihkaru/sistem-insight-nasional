use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::diversity::DatabaseDiversitySnapshot;
use crate::error::{SinError, SinResult};
use crate::feedback::{
    InsightFeedbackFilter, InsightFeedbackInput, InsightFeedbackListResponse,
    InsightFeedbackRecord, InsightFeedbackResolveInput, validate_and_normalize_feedback,
    validate_feedback_status,
};
use crate::models::{
    ActorRecord, BatchUpsertStats, DataClassification, DeckReactionInput, DeckReactionRecord,
    DocumentChunkInput, EntityLinkInput, EntityLinkRecord, EpssQualitySummary, ExpertContextInput,
    ExpertContextRecord, GeoUnitInput, GeoUnitRecord, GovernanceTier, GraphQueryResult,
    IngestionRunRecord, KnowledgeDocumentInput, KnowledgeDocumentRecord, ObservationInput,
    ObservationRecord, ProvenanceTrace, QualityReport, QueryFilter, QueryResult, RawArtifactRecord,
    SearchHit, SearchResult, SourceCompletenessFamilyRow, SourceFamilySummary, SourceFormat,
    SourceWatermarkInput, SourceWatermarkRecord, SourcesCompletenessReport, SourcesFreshnessReport,
    StatisticalActivityInput, ValidationCheckInput, ValidationCheckRecord,
    assert_no_bnba_or_secret, canonical_series_key, validate_required_source,
};

/// Unified Multi-Model PostgreSQL 16 v2 persistence layer:
/// 1. Shredded SDMX+ (`JSONB` + GIN) with first-class survey uncertainty (`rse_pct`, `ci_lower/upper`, `reliability_grade`)
/// 2. Bitemporal versioning (`revision_no`, `is_current`, `valid_from/valid_to`, `superseded_by`) + idempotent Bronze (`SHA-256`)
/// 3. Temporal geographic hierarchy (`geo_units`, opt-in PostGIS ready)
/// 4. Unstructured document store (`knowledge_documents` + `document_chunks` with `tsvector` GIN full-text, opt-in pgvector ready)
/// 5. Lightweight cross-entity property graph (`entity_links`: APBD <-> RPJMD <-> OPD <-> Desa <-> EPSS)
#[derive(Debug, Clone)]
pub struct CentralStore {
    pool: PgPool,
}

const POSTGRES_DDL: &[&str] = &[
    // 1. Canonical actors (W3C PROV-O Agent)
    r#"CREATE TABLE IF NOT EXISTS actors (
        entity_id TEXT PRIMARY KEY,
        display_name TEXT NOT NULL,
        tier TEXT NOT NULL,
        role TEXT NOT NULL,
        updated_at TEXT NOT NULL
    )"#,
    // 2. Temporal geographic hierarchy (10-digit Kemendagri <-> BPS crosswalk; opt-in PostGIS ready)
    r#"CREATE TABLE IF NOT EXISTS geo_units (
        geo_id TEXT PRIMARY KEY,
        kemendagri_code TEXT,
        bps_code TEXT NOT NULL,
        name TEXT NOT NULL,
        tier TEXT NOT NULL,
        parent_geo_id TEXT REFERENCES geo_units(geo_id) ON DELETE SET NULL,
        valid_from TEXT,
        valid_to TEXT,
        replaced_by TEXT,
        aliases JSONB NOT NULL DEFAULT '[]'::jsonb,
        metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
        updated_at TEXT NOT NULL
    )"#,
    // 3. Statistical activities (ROMANTIK / ARC / GSBPM scope)
    r#"CREATE TABLE IF NOT EXISTS statistical_activities (
        activity_id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        collector_entity_id TEXT NOT NULL REFERENCES actors(entity_id),
        tier TEXT NOT NULL,
        romantik_code TEXT,
        arc_schedule TEXT,
        gsbpm_scope TEXT NOT NULL,
        created_at TEXT NOT NULL
    )"#,
    // 4. Immutable Bronze raw artifacts (idempotent per activity + sha256)
    r#"CREATE TABLE IF NOT EXISTS raw_artifacts (
        artifact_id TEXT PRIMARY KEY,
        activity_id TEXT NOT NULL REFERENCES statistical_activities(activity_id),
        collector_entity_id TEXT NOT NULL REFERENCES actors(entity_id),
        tier TEXT NOT NULL,
        source_format TEXT NOT NULL,
        source_uri TEXT NOT NULL,
        sha256 TEXT NOT NULL,
        byte_size BIGINT NOT NULL,
        collected_at TEXT NOT NULL,
        fetched_at TEXT NOT NULL,
        classification TEXT NOT NULL,
        metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
        UNIQUE (activity_id, sha256)
    )"#,
    // 5. Indicators registry (SDMX / SDSN / KBKI / COICOP + flexible JSONB metadata)
    r#"CREATE TABLE IF NOT EXISTS indicators (
        indicator_id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        sdsn_code TEXT,
        unit TEXT NOT NULL,
        higher_is_better BOOLEAN,
        metadata JSONB NOT NULL DEFAULT '{}'::jsonb
    )"#,
    // 6. Codelists with temporal validity & flexible JSONB metadata (pasar, variant, KBKI, COICOP, KBLI, OPD)
    r#"CREATE TABLE IF NOT EXISTS codelists (
        codelist_id TEXT NOT NULL,
        code TEXT NOT NULL,
        label TEXT NOT NULL,
        parent_code TEXT,
        valid_from TEXT,
        valid_to TEXT,
        metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
        PRIMARY KEY (codelist_id, code)
    )"#,
    // 7. Ingestion runs (W3C PROV-O Activity execution)
    r#"CREATE TABLE IF NOT EXISTS ingestion_runs (
        run_id TEXT PRIMARY KEY,
        artifact_id TEXT NOT NULL REFERENCES raw_artifacts(artifact_id),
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
    // 8. Bitemporal SDMX+ observations with first-class survey uncertainty & JSONB+GIN dimensions
    r#"CREATE TABLE IF NOT EXISTS observations (
        obs_id TEXT PRIMARY KEY,
        series_key TEXT NOT NULL,
        ingestion_run_id TEXT NOT NULL REFERENCES ingestion_runs(run_id),
        indicator_id TEXT NOT NULL REFERENCES indicators(indicator_id),
        indicator_name TEXT NOT NULL,
        ref_area_code TEXT NOT NULL,
        ref_area_tier TEXT NOT NULL,
        time_period TEXT NOT NULL,
        obs_value DOUBLE PRECISION,
        obs_value_text TEXT,
        unit TEXT NOT NULL,
        obs_status TEXT NOT NULL DEFAULT 'final',
        rse_pct DOUBLE PRECISION,
        ci_lower DOUBLE PRECISION,
        ci_upper DOUBLE PRECISION,
        sample_n BIGINT,
        reliability_grade TEXT,
        revision_no INTEGER NOT NULL DEFAULT 1,
        is_current BOOLEAN NOT NULL DEFAULT TRUE,
        superseded_by TEXT,
        valid_from TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        valid_to TIMESTAMPTZ,
        dimensions JSONB NOT NULL DEFAULT '{}'::jsonb,
        attributes JSONB NOT NULL DEFAULT '{}'::jsonb,
        created_at TEXT NOT NULL
    )"#,
    // 9. GSBPM / EPSS validation checks
    r#"CREATE TABLE IF NOT EXISTS validation_checks (
        check_id TEXT PRIMARY KEY,
        run_id TEXT NOT NULL REFERENCES ingestion_runs(run_id),
        gsbpm_phase TEXT NOT NULL,
        epss_indicator_code TEXT,
        rule_name TEXT NOT NULL,
        passed BOOLEAN NOT NULL,
        rows_checked BIGINT NOT NULL,
        rows_failed BIGINT NOT NULL,
        error_rate DOUBLE PRECISION NOT NULL,
        detail JSONB NOT NULL DEFAULT '{}'::jsonb,
        checked_at TEXT NOT NULL
    )"#,
    // 10. Expert context annotations (EA-04)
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
    // 11. Unstructured knowledge documents (Perda, SK, SOP, Dosier, PDFs)
    r#"CREATE TABLE IF NOT EXISTS knowledge_documents (
        doc_id TEXT PRIMARY KEY,
        artifact_id TEXT NOT NULL REFERENCES raw_artifacts(artifact_id),
        collector_entity_id TEXT NOT NULL REFERENCES actors(entity_id),
        title TEXT NOT NULL,
        doc_type TEXT NOT NULL,
        tier TEXT NOT NULL,
        ref_area_code TEXT,
        published_date TEXT,
        classification TEXT NOT NULL,
        source_uri TEXT NOT NULL,
        sha256 TEXT NOT NULL,
        metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
        created_at TEXT NOT NULL,
        UNIQUE (artifact_id)
    )"#,
    // 12. Full-text searchable document chunks (PostgreSQL tsvector + GIN; opt-in pgvector ready)
    r#"CREATE TABLE IF NOT EXISTS document_chunks (
        chunk_id TEXT PRIMARY KEY,
        doc_id TEXT NOT NULL REFERENCES knowledge_documents(doc_id) ON DELETE CASCADE,
        chunk_index INTEGER NOT NULL,
        page_number INTEGER,
        section_heading TEXT,
        content TEXT NOT NULL,
        content_tsv TSVECTOR GENERATED ALWAYS AS (
            to_tsvector('simple', coalesce(section_heading, '') || ' ' || content)
        ) STORED,
        metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
        UNIQUE (doc_id, chunk_index)
    )"#,
    // 13. Lightweight cross-entity property graph (APBD <-> RPJMD <-> OPD <-> Desa <-> EPSS)
    r#"CREATE TABLE IF NOT EXISTS entity_links (
        link_id TEXT PRIMARY KEY,
        source_type TEXT NOT NULL,
        source_id TEXT NOT NULL,
        relation_type TEXT NOT NULL,
        target_type TEXT NOT NULL,
        target_id TEXT NOT NULL,
        weight DOUBLE PRECISION,
        valid_from TEXT,
        valid_to TEXT,
        evidence_label TEXT NOT NULL DEFAULT 'data-publik',
        source_ref TEXT,
        metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
        created_at TEXT NOT NULL,
        UNIQUE (source_type, source_id, relation_type, target_type, target_id)
    )"#,
    // 14. Output citation graph
    r#"CREATE TABLE IF NOT EXISTS insight_citations (
        citation_id TEXT PRIMARY KEY,
        publication_id TEXT NOT NULL,
        publication_type TEXT NOT NULL,
        obs_id TEXT NOT NULL REFERENCES observations(obs_id),
        context_id TEXT REFERENCES expert_contexts(context_id),
        created_at TEXT NOT NULL
    )"#,
    // 15. Slide 14 prototype deck user feedback
    r#"CREATE TABLE IF NOT EXISTS deck_reactions (
        reaction_id TEXT PRIMARY KEY,
        role TEXT NOT NULL,
        forum TEXT NOT NULL,
        makes_sense TEXT NOT NULL,
        useful TEXT NOT NULL,
        requested_addition TEXT,
        created_at TEXT NOT NULL
    )"#,
    // 16. Per-source last_update watermark & incremental change-detection registry
    r#"CREATE TABLE IF NOT EXISTS source_watermarks (
        source_key TEXT PRIMARY KEY,
        source_family TEXT NOT NULL,
        source_name TEXT NOT NULL,
        source_uri TEXT NOT NULL,
        collector_entity_id TEXT NOT NULL REFERENCES actors(entity_id),
        tier TEXT NOT NULL,
        check_method TEXT NOT NULL,
        upstream_last_modified TEXT,
        upstream_etag TEXT,
        content_sha256 TEXT,
        latest_data_period TEXT,
        records_count BIGINT NOT NULL DEFAULT 0,
        check_status TEXT NOT NULL,
        last_checked_at TEXT NOT NULL,
        last_changed_at TEXT,
        last_ingested_at TEXT,
        last_error TEXT,
        metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
        lifecycle_class TEXT NOT NULL DEFAULT 'live_periodic',
        max_stale_days INTEGER
    )"#,
    // 17. Bitemporal many-to-many authority-to-territory mapping (SDMX DATA_PROVIDER <-> REF_AREA; supports pemekaran / DOB multi-wilayah satker)
    r#"CREATE TABLE IF NOT EXISTS authority_jurisdictions (
        assignment_id TEXT PRIMARY KEY,
        satker_entity_id TEXT NOT NULL REFERENCES actors(entity_id),
        bps_domain_code TEXT NOT NULL,
        ref_area_code TEXT NOT NULL,
        ref_area_name TEXT NOT NULL,
        jurisdiction_role TEXT NOT NULL,
        valid_from TEXT NOT NULL,
        valid_to TEXT,
        legal_basis TEXT,
        verification TEXT NOT NULL DEFAULT 'dokumen-lokal',
        notes TEXT,
        updated_at TEXT NOT NULL
    )"#,
    // 18. Human confirmation & free-text feedback per editorial article/deck (closed-loop web <-> CLI)
    r#"CREATE TABLE IF NOT EXISTS insight_feedback (
        feedback_id TEXT PRIMARY KEY,
        article_slug TEXT NOT NULL,
        verdict TEXT NOT NULL,
        reviewer_role TEXT NOT NULL,
        reviewer_org TEXT,
        comment TEXT NOT NULL,
        surface TEXT NOT NULL DEFAULT 'article',
        status TEXT NOT NULL DEFAULT 'open',
        resolution_note TEXT,
        resolved_at TEXT,
        created_at TEXT NOT NULL
    )"#,
    // 19. Self-service & scoped API key registry (stores ONLY SHA-256 hash + non-secret lookup prefix, never plaintext)
    r#"CREATE TABLE IF NOT EXISTS api_keys (
        key_id TEXT PRIMARY KEY,
        key_prefix TEXT NOT NULL,
        key_hash TEXT NOT NULL UNIQUE,
        app_name TEXT NOT NULL,
        organization TEXT NOT NULL,
        purpose TEXT NOT NULL,
        contact_email TEXT,
        scopes JSONB NOT NULL DEFAULT '["read:all"]'::jsonb,
        rate_limit_per_min INTEGER NOT NULL DEFAULT 120,
        status TEXT NOT NULL DEFAULT 'active',
        request_count BIGINT NOT NULL DEFAULT 0,
        last_used_at TEXT,
        expires_at TEXT,
        revoked_at TEXT,
        revoke_reason TEXT,
        created_at TEXT NOT NULL
    )"#,
    // 20. Developer & admin accounts (Argon2id hashes, NIST SP 800-63B policy, progressive lockout)
    r#"CREATE TABLE IF NOT EXISTS auth_users (
        user_id TEXT PRIMARY KEY,
        email TEXT NOT NULL UNIQUE,
        full_name TEXT NOT NULL,
        organization TEXT NOT NULL,
        role TEXT NOT NULL DEFAULT 'developer',
        status TEXT NOT NULL DEFAULT 'active',
        password_hash TEXT NOT NULL,
        email_verified BOOLEAN NOT NULL DEFAULT FALSE,
        max_api_keys INTEGER NOT NULL DEFAULT 5,
        failed_login_attempts INTEGER NOT NULL DEFAULT 0,
        locked_until TEXT,
        last_login_at TEXT,
        password_changed_at TEXT NOT NULL,
        suspend_reason TEXT,
        created_at TEXT NOT NULL,
        updated_at TEXT NOT NULL
    )"#,
    // 21. Stateful server-side sessions (stores ONLY SHA-256 token hash + CSRF token, never raw token)
    r#"CREATE TABLE IF NOT EXISTS auth_sessions (
        session_id TEXT PRIMARY KEY,
        user_id TEXT NOT NULL REFERENCES auth_users(user_id) ON DELETE CASCADE,
        token_hash TEXT NOT NULL UNIQUE,
        csrf_token TEXT NOT NULL,
        user_agent TEXT,
        ip_masked TEXT,
        created_at TEXT NOT NULL,
        last_seen_at TEXT NOT NULL,
        expires_at TEXT NOT NULL,
        revoked_at TEXT
    )"#,
    // 22. Single-use password reset & admin-assisted recovery tokens (SHA-256 hashed, short TTL)
    r#"CREATE TABLE IF NOT EXISTS auth_recovery_tokens (
        token_id TEXT PRIMARY KEY,
        user_id TEXT NOT NULL REFERENCES auth_users(user_id) ON DELETE CASCADE,
        token_hash TEXT NOT NULL UNIQUE,
        purpose TEXT NOT NULL,
        issued_by TEXT,
        expires_at TEXT NOT NULL,
        used_at TEXT,
        created_at TEXT NOT NULL
    )"#,
    // 23. Immutable security audit trail (EA-02: masked IP only, zero raw secrets/passwords/PII)
    r#"CREATE TABLE IF NOT EXISTS auth_audit_logs (
        audit_id TEXT PRIMARY KEY,
        actor_user_id TEXT,
        actor_role TEXT NOT NULL,
        action TEXT NOT NULL,
        target_type TEXT NOT NULL,
        target_id TEXT,
        outcome TEXT NOT NULL,
        ip_masked TEXT,
        detail JSONB NOT NULL DEFAULT '{}'::jsonb,
        created_at TEXT NOT NULL
    )"#,
    // 24. Security incident reports, quota requests, suspension appeals, & recovery tickets
    r#"CREATE TABLE IF NOT EXISTS auth_incidents (
        incident_id TEXT PRIMARY KEY,
        user_id TEXT REFERENCES auth_users(user_id) ON DELETE SET NULL,
        reporter_email TEXT,
        key_id TEXT,
        category TEXT NOT NULL,
        severity TEXT NOT NULL DEFAULT 'normal',
        title TEXT NOT NULL,
        description TEXT NOT NULL,
        status TEXT NOT NULL DEFAULT 'open',
        resolution_note TEXT,
        resolved_by TEXT,
        resolved_at TEXT,
        created_at TEXT NOT NULL,
        updated_at TEXT NOT NULL
    )"#,
    // Safe idempotent upgrades for api_keys lifecycle v2 (CRC32 checksum, grace period, IP allowlist, telemetry)
    r#"ALTER TABLE api_keys ADD COLUMN IF NOT EXISTS user_id TEXT REFERENCES auth_users(user_id) ON DELETE SET NULL"#,
    r#"ALTER TABLE api_keys ADD COLUMN IF NOT EXISTS key_checksum TEXT"#,
    r#"ALTER TABLE api_keys ADD COLUMN IF NOT EXISTS grace_until TEXT"#,
    r#"ALTER TABLE api_keys ADD COLUMN IF NOT EXISTS rotated_from_key_id TEXT"#,
    r#"ALTER TABLE api_keys ADD COLUMN IF NOT EXISTS allowed_ips JSONB NOT NULL DEFAULT '[]'::jsonb"#,
    r#"ALTER TABLE api_keys ADD COLUMN IF NOT EXISTS error_count BIGINT NOT NULL DEFAULT 0"#,
    r#"ALTER TABLE api_keys ADD COLUMN IF NOT EXISTS rate_limit_hits BIGINT NOT NULL DEFAULT 0"#,
    r#"ALTER TABLE api_keys ADD COLUMN IF NOT EXISTS last_used_ip TEXT"#,
    r#"ALTER TABLE api_keys ADD COLUMN IF NOT EXISTS last_error_code TEXT"#,
    // Safe idempotent upgrades if an existing v1 database connects to v2
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS series_key TEXT NOT NULL DEFAULT ''"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS obs_status TEXT NOT NULL DEFAULT 'final'"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS rse_pct DOUBLE PRECISION"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS ci_lower DOUBLE PRECISION"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS ci_upper DOUBLE PRECISION"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS sample_n BIGINT"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS reliability_grade TEXT"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS revision_no INTEGER NOT NULL DEFAULT 1"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS is_current BOOLEAN NOT NULL DEFAULT TRUE"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS superseded_by TEXT"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS valid_from TIMESTAMPTZ NOT NULL DEFAULT NOW()"#,
    r#"ALTER TABLE observations ADD COLUMN IF NOT EXISTS valid_to TIMESTAMPTZ"#,
    r#"ALTER TABLE indicators ADD COLUMN IF NOT EXISTS metadata JSONB NOT NULL DEFAULT '{}'::jsonb"#,
    r#"ALTER TABLE codelists ADD COLUMN IF NOT EXISTS metadata JSONB NOT NULL DEFAULT '{}'::jsonb"#,
    r#"ALTER TABLE source_watermarks ADD COLUMN IF NOT EXISTS lifecycle_class TEXT NOT NULL DEFAULT 'live_periodic'"#,
    r#"ALTER TABLE source_watermarks ADD COLUMN IF NOT EXISTS max_stale_days INTEGER"#,
    r#"CREATE INDEX IF NOT EXISTS idx_source_watermarks_lifecycle ON source_watermarks (lifecycle_class, check_status)"#,
    // High-performance indexes (B-Tree, Partial Unique, Hot-Path Partial Composite, GIN JSONB, GIN Full-Text)
    r#"CREATE INDEX IF NOT EXISTS idx_geo_bps ON geo_units (bps_code)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_geo_kemendagri ON geo_units (kemendagri_code)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_geo_parent ON geo_units (parent_geo_id)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_geo_aliases_gin ON geo_units USING gin (aliases jsonb_path_ops)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_indicators_metadata_gin ON indicators USING gin (metadata jsonb_path_ops)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_codelists_metadata_gin ON codelists USING gin (metadata jsonb_path_ops)"#,
    r#"CREATE UNIQUE INDEX IF NOT EXISTS uq_obs_current_series ON observations (series_key) WHERE is_current = TRUE AND series_key <> ''"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_ind_area_time ON observations (indicator_id, ref_area_code, time_period)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_current_area_time ON observations (ref_area_code, time_period DESC) WHERE is_current = TRUE"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_current_ind_time ON observations (indicator_id, time_period DESC) WHERE is_current = TRUE"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_current_tier_period ON observations (ref_area_tier, time_period DESC) WHERE is_current = TRUE"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_run ON observations (ingestion_run_id)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_valid_window ON observations (valid_from, valid_to)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_dimensions_gin ON observations USING gin (dimensions jsonb_path_ops)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_attributes_gin ON observations USING gin (attributes jsonb_path_ops)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_dq_flags_gin ON observations USING gin ((attributes->'data_quality_flags')) WHERE is_current = TRUE AND attributes ? 'data_quality_flags'"#,
    r#"CREATE INDEX IF NOT EXISTS idx_obs_facets_gin ON observations USING gin ((attributes->'facets') jsonb_path_ops) WHERE is_current = TRUE AND attributes ? 'facets'"#,
    r#"CREATE INDEX IF NOT EXISTS idx_val_run ON validation_checks (run_id)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_val_epss ON validation_checks (epss_indicator_code)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_ctx_ind_area ON expert_contexts (indicator_id, ref_area_code)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_doc_chunks_tsv_gin ON document_chunks USING gin (content_tsv)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_entity_links_src ON entity_links (source_type, source_id)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_entity_links_tgt ON entity_links (target_type, target_id)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_entity_links_rel ON entity_links (relation_type)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_source_watermarks_family_status ON source_watermarks (source_family, check_status, last_checked_at DESC)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_auth_jurisdictions_area ON authority_jurisdictions (ref_area_code, satker_entity_id, valid_from)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_insight_feedback_slug_status ON insight_feedback (article_slug, status, created_at DESC)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_api_keys_prefix_status ON api_keys (key_prefix, status)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_api_keys_user_status ON api_keys (user_id, status)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_auth_users_email_status ON auth_users (email, status)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_auth_sessions_token_active ON auth_sessions (token_hash, revoked_at)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_auth_sessions_user ON auth_sessions (user_id, revoked_at)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_auth_recovery_user ON auth_recovery_tokens (user_id, used_at)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_auth_audit_created_action ON auth_audit_logs (created_at DESC, action)"#,
    r#"CREATE INDEX IF NOT EXISTS idx_auth_incidents_status_created ON auth_incidents (status, created_at DESC)"#,
    // Invarian Provenans 100%: tolak string kosong, NULL (entity_links/legal_basis), atau placeholder generik di layer database persisten
    r#"DO $$
    BEGIN
        IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'chk_raw_artifacts_source_uri_nonempty') THEN
            ALTER TABLE raw_artifacts ADD CONSTRAINT chk_raw_artifacts_source_uri_nonempty
            CHECK (length(btrim(source_uri)) > 0 AND lower(btrim(source_uri)) NOT IN ('-', 'unknown', 'n/a', 'na', 'null', 'none', 'tbd', 'placeholder', 'dummy', 'unset'));
        END IF;
        IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'chk_knowledge_documents_source_uri_nonempty') THEN
            ALTER TABLE knowledge_documents ADD CONSTRAINT chk_knowledge_documents_source_uri_nonempty
            CHECK (length(btrim(source_uri)) > 0 AND lower(btrim(source_uri)) NOT IN ('-', 'unknown', 'n/a', 'na', 'null', 'none', 'tbd', 'placeholder', 'dummy', 'unset'));
        END IF;
        IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'chk_expert_contexts_source_ref_nonempty') THEN
            ALTER TABLE expert_contexts ADD CONSTRAINT chk_expert_contexts_source_ref_nonempty
            CHECK (length(btrim(source_ref)) > 0 AND lower(btrim(source_ref)) NOT IN ('-', 'unknown', 'n/a', 'na', 'null', 'none', 'tbd', 'placeholder', 'dummy', 'unset'));
        END IF;
        IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'chk_entity_links_source_ref_required') THEN
            ALTER TABLE entity_links ADD CONSTRAINT chk_entity_links_source_ref_required
            CHECK (source_ref IS NOT NULL AND length(btrim(source_ref)) > 0 AND lower(btrim(source_ref)) NOT IN ('-', 'unknown', 'n/a', 'na', 'null', 'none', 'tbd', 'placeholder', 'dummy', 'unset'));
        END IF;
        IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'chk_source_watermarks_source_uri_nonempty') THEN
            ALTER TABLE source_watermarks ADD CONSTRAINT chk_source_watermarks_source_uri_nonempty
            CHECK (length(btrim(source_uri)) > 0 AND lower(btrim(source_uri)) NOT IN ('-', 'unknown', 'n/a', 'na', 'null', 'none', 'tbd', 'placeholder', 'dummy', 'unset'));
        END IF;
        IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'chk_auth_jurisdictions_legal_basis_nonempty') THEN
            ALTER TABLE authority_jurisdictions ADD CONSTRAINT chk_auth_jurisdictions_legal_basis_nonempty
            CHECK (legal_basis IS NOT NULL AND length(btrim(legal_basis)) > 0 AND lower(btrim(legal_basis)) NOT IN ('-', 'unknown', 'n/a', 'na', 'null', 'none', 'tbd', 'placeholder', 'dummy', 'unset'));
        END IF;
    END $$;"#,
];

impl CentralStore {
    pub async fn connect(database_url: &str) -> SinResult<Self> {
        let normalized = normalize_postgres_url(database_url)?;
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect(&normalized)
            .await?;

        let store = Self { pool };
        store.init_schema().await?;
        Ok(store)
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    async fn init_schema(&self) -> SinResult<()> {
        for ddl in POSTGRES_DDL {
            sqlx::query(ddl).execute(&self.pool).await?;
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

    async fn ensure_actor_exists(&self, entity_id: &str, tier: &str) -> SinResult<()> {
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO actors (entity_id, display_name, tier, role, updated_at)
             VALUES ($1, $1, $2, 'produsen_data', $3)
             ON CONFLICT (entity_id) DO NOTHING",
        )
        .bind(entity_id)
        .bind(tier)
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
        self.seed_authority_jurisdictions().await?;
        Ok(count)
    }

    /// Seed canonical bitemporal authority-to-territory assignments (`DATA_PROVIDER` <-> `REF_AREA`)
    /// so multi-wilayah BPS satker & pemekaran/DOB transitions are first-class and queryable.
    pub async fn seed_authority_jurisdictions(&self) -> SinResult<usize> {
        let now = Utc::now().to_rfc3339();
        let rows: &[(&str, &str, &str, &str, &str, &str, &str, Option<&str>, &str, &str, &str)] = &[
            (
                "jur-bps-6104-mempawah-primary",
                "kab-6102-bps",
                "6104",
                "6104",
                "Kabupaten Mempawah (eks Kab. Pontianak)",
                "primary",
                "1997-05-19",
                None,
                "UU 16/1997; PP 58/2014 perubahan nama Kab. Pontianak menjadi Kab. Mempawah",
                "dokumen-lokal",
                "Satker primer BPS Kab. Mempawah (domain WebAPI 6104, Kemendagri 61.02).",
            ),
            (
                "jur-bps-6104-kuburaya-dob-history",
                "kab-6102-bps",
                "6104",
                "6112",
                "Kabupaten Kubu Raya (pemekaran dari Kab. Pontianak)",
                "historical_caretaker_dob",
                "2007-08-10",
                Some("2012-12-31"),
                "UU 35/2007 tentang Pembentukan Kab. Kubu Raya",
                "hipotesis",
                "Contoh pola 1 satker menaungi >1 wilayah pasca-pemekaran; tanggal akhir pengampuan (valid_to) berstatus hipotesis menunggu verifikasi SK pembentukan satker BPS Kubu Raya.",
            ),
            (
                "jur-bps-6100-kalbar-provincial",
                "prov-61-bps",
                "6100",
                "6100",
                "Provinsi Kalimantan Barat",
                "provincial_rollup",
                "1997-05-19",
                None,
                "UU 16/1997",
                "dokumen-lokal",
                "Satker BPS Provinsi Kalimantan Barat (domain WebAPI 6100).",
            ),
            (
                "jur-bps-6100-mempawah-peer",
                "prov-61-bps",
                "6100",
                "6104",
                "Kabupaten Mempawah",
                "provincial_peer_provider",
                "1997-05-19",
                None,
                "UU 16/1997",
                "dokumen-lokal",
                "Domain 6100 menerbitkan seri pembanding 14 kab/kota Kalbar termasuk Mempawah (6104).",
            ),
        ];
        for (aid, satker, dom, area, name, role, vfrom, vto, legal, verif, notes) in rows {
            sqlx::query(
                "INSERT INTO authority_jurisdictions
                 (assignment_id, satker_entity_id, bps_domain_code, ref_area_code, ref_area_name,
                  jurisdiction_role, valid_from, valid_to, legal_basis, verification, notes, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
                 ON CONFLICT (assignment_id) DO UPDATE SET
                   ref_area_name = EXCLUDED.ref_area_name,
                   jurisdiction_role = EXCLUDED.jurisdiction_role,
                   valid_to = EXCLUDED.valid_to,
                   legal_basis = EXCLUDED.legal_basis,
                   verification = EXCLUDED.verification,
                   notes = EXCLUDED.notes,
                   updated_at = EXCLUDED.updated_at",
            )
            .bind(*aid)
            .bind(*satker)
            .bind(*dom)
            .bind(*area)
            .bind(*name)
            .bind(*role)
            .bind(*vfrom)
            .bind(*vto)
            .bind(*legal)
            .bind(*verif)
            .bind(*notes)
            .bind(&now)
            .execute(&self.pool)
            .await?;
        }
        Ok(rows.len())
    }

    pub async fn upsert_geo_unit(&self, geo: &GeoUnitInput) -> SinResult<()> {
        assert_no_bnba_or_secret(&geo.metadata, "geo_unit.metadata")?;
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO geo_units
             (geo_id, kemendagri_code, bps_code, name, tier, parent_geo_id, valid_from, valid_to, replaced_by, aliases, metadata, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
             ON CONFLICT (geo_id) DO UPDATE SET
               kemendagri_code = COALESCE(EXCLUDED.kemendagri_code, geo_units.kemendagri_code),
               bps_code = EXCLUDED.bps_code,
               name = EXCLUDED.name,
               tier = EXCLUDED.tier,
               parent_geo_id = EXCLUDED.parent_geo_id,
               valid_from = COALESCE(EXCLUDED.valid_from, geo_units.valid_from),
               valid_to = EXCLUDED.valid_to,
               replaced_by = EXCLUDED.replaced_by,
               aliases = EXCLUDED.aliases,
               metadata = EXCLUDED.metadata,
               updated_at = EXCLUDED.updated_at",
        )
        .bind(&geo.geo_id)
        .bind(&geo.kemendagri_code)
        .bind(&geo.bps_code)
        .bind(&geo.name)
        .bind(geo.tier.as_str())
        .bind(&geo.parent_geo_id)
        .bind(&geo.valid_from)
        .bind(&geo.valid_to)
        .bind(&geo.replaced_by)
        .bind(&geo.aliases)
        .bind(&geo.metadata)
        .bind(&now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Seed canonical temporal geographic hierarchy:
    /// 1 Nasional (`0000`), 1 Provinsi (`6100` Kalbar), all 14 Kab/Kota Kalbar (`6101..6172`),
    /// 9 Kecamatan Mempawah (`6104080..6104121`), and 67 Desa/Kelurahan Mempawah with 100%
    /// BPS <-> Kemendagri crosswalk from `master-kode-wilayah-10digit.json` + Wilkerstat `2026_1`.
    pub async fn seed_mempawah_geo_units(&self, repo_root: &Path) -> SinResult<usize> {
        let csv_path = repo_root
            .join("docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/6104_muatan.csv");
        if !csv_path.is_file() {
            return Ok(0);
        }

        // Load official 67/67 village & 9/9 district Kemendagri crosswalk if available
        let mut desa_kemendagri: HashMap<String, String> = HashMap::new();
        let mut kec_kemendagri: HashMap<String, String> = HashMap::new();
        let xwalk_path = repo_root
            .join("docs/references/04-desa-kelurahan/61.02-mempawah/master-kode-wilayah-10digit.json");
        if let Ok(raw) = std::fs::read_to_string(&xwalk_path)
            && let Ok(doc) = serde_json::from_str::<Value>(&raw)
            && let Some(rows) = doc.get("crosswalk_67_villages").and_then(Value::as_array)
        {
            for item in rows {
                let bps = item.get("bps_code").and_then(Value::as_str).unwrap_or("").trim();
                let kem = item.get("kemendagri_code").and_then(Value::as_str).unwrap_or("").trim();
                if bps.len() == 10 && kem.len() >= 8 {
                    desa_kemendagri.insert(bps.to_string(), kem.to_string());
                    kec_kemendagri.entry(bps[..7].to_string()).or_insert_with(|| kem[..8].to_string());
                }
            }
        }

        // Seed Nasional 0000 and Province 6100 first for FK parent_geo_id
        self.upsert_geo_unit(&GeoUnitInput {
            geo_id: "geo-0000".into(),
            kemendagri_code: Some("00".into()),
            bps_code: "0000".into(),
            name: "INDONESIA".into(),
            tier: GovernanceTier::Nasional,
            parent_geo_id: None,
            valid_from: Some("1945-08-17".into()),
            valid_to: None,
            replaced_by: None,
            aliases: json!(["Nasional", "RI", "Republik Indonesia"]),
            metadata: json!({ "source": "bps-kemendagri-master" }),
        })
        .await?;

        self.upsert_geo_unit(&GeoUnitInput {
            geo_id: "geo-6100".into(),
            kemendagri_code: Some("61".into()),
            bps_code: "6100".into(),
            name: "KALIMANTAN BARAT".into(),
            tier: GovernanceTier::Provinsi,
            parent_geo_id: Some("geo-0000".into()),
            valid_from: Some("2020-01-01".into()),
            valid_to: None,
            replaced_by: None,
            aliases: json!(["Kalbar", "Prov. Kalbar"]),
            metadata: json!({ "source": "wilkerstat-2026_1" }),
        })
        .await?;

        // Seed all 14 Kabupaten/Kota Kalimantan Barat (official BPS <-> Permendagri crosswalk)
        let kalbar_kabkot: &[(&str, &str, &str)] = &[
            ("6101", "61.01", "KABUPATEN SAMBAS"),
            ("6102", "61.07", "KABUPATEN BENGKAYANG"),
            ("6103", "61.08", "KABUPATEN LANDAK"),
            ("6104", "61.02", "KABUPATEN MEMPAWAH"),
            ("6105", "61.03", "KABUPATEN SANGGAU"),
            ("6106", "61.04", "KABUPATEN KETAPANG"),
            ("6107", "61.05", "KABUPATEN SINTANG"),
            ("6108", "61.06", "KABUPATEN KAPUAS HULU"),
            ("6109", "61.09", "KABUPATEN SEKADAU"),
            ("6110", "61.10", "KABUPATEN MELAWI"),
            ("6111", "61.11", "KABUPATEN KAYONG UTARA"),
            ("6112", "61.12", "KABUPATEN KUBU RAYA"),
            ("6171", "61.71", "KOTA PONTIANAK"),
            ("6172", "61.72", "KOTA SINGKAWANG"),
        ];
        for (bps, kem, name) in kalbar_kabkot {
            let (valid_from, aliases, metadata) = if *bps == "6104" {
                (
                    "2014-07-21",
                    json!(["Kab. Pontianak", "Kabupaten Pontianak (historis)", "djpk:14-05"]),
                    json!({
                        "source": "wilkerstat-2026_1",
                        "djpk_sikd_code": "14/05",
                        "djpk_sikd_label": "Kab. Pontianak"
                    }),
                )
            } else {
                ("2020-01-01", json!([]), json!({ "source": "bps-kemendagri-kalbar" }))
            };
            self.upsert_geo_unit(&GeoUnitInput {
                geo_id: format!("geo-{bps}"),
                kemendagri_code: Some((*kem).into()),
                bps_code: (*bps).into(),
                name: (*name).into(),
                tier: GovernanceTier::Kabkot,
                parent_geo_id: Some("geo-6100".into()),
                valid_from: Some(valid_from.into()),
                valid_to: None,
                replaced_by: None,
                aliases,
                metadata,
            })
            .await?;
        }

        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(true)
            .from_path(&csv_path)
            .map_err(|e| SinError::Parse {
                format: "csv".into(),
                message: e.to_string(),
            })?;
        let headers = rdr
            .headers()
            .map_err(|e| SinError::Parse {
                format: "csv".into(),
                message: e.to_string(),
            })?
            .clone();
        let col_idx = |name: &str| headers.iter().position(|h| h.trim().eq_ignore_ascii_case(name));
        let (Some(i_kdkec), Some(i_nmkec), Some(i_kddesa), Some(i_nmdesa)) = (
            col_idx("kdkec"),
            col_idx("nmkec"),
            col_idx("kddesa"),
            col_idx("nmdesa"),
        ) else {
            return Ok(2);
        };
        let i_kk = col_idx("kk");
        let i_usaha = col_idx("usaha");

        let mut kecs: BTreeMap<String, (String, i64, i64, i64)> = BTreeMap::new();
        let mut desas: BTreeMap<String, (String, String, i64, i64, i64)> = BTreeMap::new();

        for rec in rdr.records().flatten() {
            let kdkec = rec.get(i_kdkec).unwrap_or("").trim().to_string();
            let nmkec = rec.get(i_nmkec).unwrap_or("").trim().to_string();
            let kddesa = rec.get(i_kddesa).unwrap_or("").trim().to_string();
            let nmdesa = rec.get(i_nmdesa).unwrap_or("").trim().to_string();
            if kdkec.is_empty() || kddesa.is_empty() {
                continue;
            }
            let kk: i64 = i_kk
                .and_then(|i| rec.get(i))
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0);
            let usaha: i64 = i_usaha
                .and_then(|i| rec.get(i))
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0);

            let kec_code = format!("6104{kdkec}");
            let desa_code = format!("6104{kdkec}{kddesa}");

            let ke = kecs.entry(kec_code.clone()).or_insert((nmkec, 0, 0, 0));
            ke.1 += 1;
            ke.2 += kk;
            ke.3 += usaha;

            let de = desas
                .entry(desa_code)
                .or_insert((nmdesa, kec_code, 0, 0, 0));
            de.2 += 1;
            de.3 += kk;
            de.4 += usaha;
        }

        let mut count = 16usize; // 0000 + 6100 + 14 Kalbar kab/kota
        for (kec_code, (name, sls, kk, usaha)) in &kecs {
            let legacy_bps = crate::doctor::OBSOLETE_MEMPAWAH_KEC_REMAP
                .iter()
                .find(|(_, new_c)| *new_c == kec_code.as_str())
                .map(|(old_c, _)| *old_c);
            let mut alias_list: Vec<String> = Vec::new();
            if name.eq_ignore_ascii_case("JONGKAT") {
                alias_list.push("SIANTAN".into());
                alias_list.push("Kec. Siantan (nomenklatur lama)".into());
            }
            if let Some(old_c) = legacy_bps {
                alias_list.push(format!("bps_legacy:{old_c}"));
            }
            self.upsert_geo_unit(&GeoUnitInput {
                geo_id: format!("geo-{kec_code}"),
                kemendagri_code: kec_kemendagri.get(kec_code).cloned(),
                bps_code: kec_code.clone(),
                name: name.clone(),
                tier: GovernanceTier::Kecamatan,
                parent_geo_id: Some("geo-6104".into()),
                valid_from: Some("2020-01-01".into()),
                valid_to: None,
                replaced_by: None,
                aliases: json!(alias_list),
                metadata: json!({
                    "source": "wilkerstat-2026_1",
                    "total_sls": sls,
                    "total_kk_agregat": kk,
                    "total_usaha_agregat": usaha,
                }),
            })
            .await?;
            count += 1;
        }

        for (desa_code, (name, kec_code, sls, kk, usaha)) in &desas {
            let aliases = if name.to_ascii_uppercase().starts_with("SUNGAI ") {
                json!([name.replacen("SUNGAI ", "SEI ", 1)])
            } else {
                json!([])
            };
            self.upsert_geo_unit(&GeoUnitInput {
                geo_id: format!("geo-{desa_code}"),
                kemendagri_code: desa_kemendagri.get(desa_code).cloned(),
                bps_code: desa_code.clone(),
                name: name.clone(),
                tier: GovernanceTier::Desa,
                parent_geo_id: Some(format!("geo-{kec_code}")),
                valid_from: Some("2020-01-01".into()),
                valid_to: None,
                replaced_by: None,
                aliases,
                metadata: json!({
                    "source": "wilkerstat-2026_1",
                    "total_sls": sls,
                    "total_kk_agregat": kk,
                    "total_usaha_agregat": usaha,
                }),
            })
            .await?;
            count += 1;
        }

        Ok(count)
    }

    pub async fn list_geo_units(
        &self,
        parent_geo_id: Option<&str>,
        tier: Option<GovernanceTier>,
        limit: i64,
    ) -> SinResult<Vec<GeoUnitRecord>> {
        let rows = sqlx::query(
            "SELECT geo_id, kemendagri_code, bps_code, name, tier, parent_geo_id,
                    valid_from, valid_to, replaced_by, aliases, metadata, updated_at
             FROM geo_units
             WHERE ($1::text IS NULL OR parent_geo_id = $1)
               AND ($2::text IS NULL OR tier = $2)
             ORDER BY bps_code ASC
             LIMIT $3",
        )
        .bind(parent_geo_id)
        .bind(tier.map(|t| t.as_str().to_string()))
        .bind(limit.clamp(1, 1000))
        .fetch_all(&self.pool)
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(GeoUnitRecord {
                geo_id: r.try_get("geo_id")?,
                kemendagri_code: r.try_get("kemendagri_code")?,
                bps_code: r.try_get("bps_code")?,
                name: r.try_get("name")?,
                tier: r.try_get("tier")?,
                parent_geo_id: r.try_get("parent_geo_id")?,
                valid_from: r.try_get("valid_from")?,
                valid_to: r.try_get("valid_to")?,
                replaced_by: r.try_get("replaced_by")?,
                aliases: r.try_get("aliases")?,
                metadata: r.try_get("metadata")?,
                updated_at: r.try_get("updated_at")?,
            });
        }
        Ok(out)
    }

    pub async fn upsert_activity(&self, act: &StatisticalActivityInput) -> SinResult<()> {
        self.ensure_actor_exists(&act.collector_entity_id, act.tier.as_str())
            .await?;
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
        let source_uri = validate_required_source("raw_artifact.source_uri", source_uri)?;
        assert_no_bnba_or_secret(metadata, "raw_artifact.metadata")?;
        if classification == DataClassification::Tertutup {
            return Err(SinError::PolicyBlocked(
                "artefak berklasifikasi TERTUTUP tidak boleh masuk database sentral Zona 2; proses hanya di Enklave Zona 1 (EA-02)".into(),
            ));
        }
        self.ensure_actor_exists(collector_entity_id, tier.as_str())
            .await?;

        let candidate_id = format!("art-{}", Uuid::new_v4());
        let fetched_at = Utc::now().to_rfc3339();

        // Idempotent Bronze registration: identical (activity_id, sha256) reuses existing artifact_id.
        let row = sqlx::query(
            "INSERT INTO raw_artifacts
             (artifact_id, activity_id, collector_entity_id, tier, source_format, source_uri, sha256, byte_size, collected_at, fetched_at, classification, metadata)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
             ON CONFLICT (activity_id, sha256) DO UPDATE SET
               source_uri = EXCLUDED.source_uri,
               metadata = EXCLUDED.metadata
             RETURNING artifact_id, fetched_at",
        )
        .bind(&candidate_id)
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
        .bind(metadata)
        .fetch_one(&self.pool)
        .await?;

        let artifact_id: String = row.try_get("artifact_id")?;
        let actual_fetched_at: String = row.try_get("fetched_at")?;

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
            fetched_at: actual_fetched_at,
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

    /// High-throughput idempotent & bitemporal batch upsert for SDMX+ observations:
    /// - Deduplicates duplicate `series_key` within the incoming batch (keeping last entry).
    /// - Pre-fetches existing active rows in chunks of 1,000 via `series_key = ANY($1)` (20x-50x faster for bulk DSSD/CKAN/BPS).
    /// - Identical value & status for an existing active `series_key` -> skipped (zero duplicate rows).
    /// - Changed value, status (`provisional` -> `audited`), or uncertainty -> closes prior row
    ///   (`is_current = FALSE`, `valid_to = NOW()`, `superseded_by = new_id`) and inserts `revision_no + 1`.
    /// - Brand-new observations -> bulk-inserted in chunks of 500 via PostgreSQL `UNNEST`.
    pub async fn upsert_observations_bitemporal(
        &self,
        run_id: &str,
        observations: &[ObservationInput],
    ) -> SinResult<BatchUpsertStats> {
        let mut stats = BatchUpsertStats::default();
        if observations.is_empty() {
            return Ok(stats);
        }
        let now_dt = Utc::now();
        let now_str = now_dt.to_rfc3339();

        // Validate privacy & secrets across the entire batch before opening transaction.
        for obs in observations {
            assert_no_bnba_or_secret(&obs.dimensions, "observation.dimensions")?;
            assert_no_bnba_or_secret(&obs.attributes, "observation.attributes")?;
        }

        // Deduplicate & sanitize incoming batch by canonical `series_key` (last write wins inside a single batch).
        // Enforce persistence-boundary agent-readiness invariants:
        //   1. Drop empty observations (`both_null`) where both obs_value and obs_value_text are empty.
        //   2. Normalize legacy/prefixed `ref_area_code` (`61-6101` -> `6101`, `6104010` -> `6104080`).
        //   3. Guarantee `attributes.verification` epistemic label (`EA-04`).
        let mut normalized_inputs: Vec<ObservationInput> = Vec::with_capacity(observations.len());
        for obs in observations {
            let text_empty = obs
                .obs_value_text
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty();
            if obs.obs_value.is_none() && text_empty {
                continue;
            }
            let mut clean = obs.clone();
            clean.ref_area_code = crate::doctor::normalize_canonical_area_code(&clean.ref_area_code);
            let missing_verif = clean
                .attributes
                .get("verification")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("")
                .is_empty();
            if !clean.attributes.is_object() {
                clean.attributes = json!({});
            }
            if let Some(map) = clean.attributes.as_object_mut() {
                if missing_verif {
                    map.insert(
                        "verification".into(),
                        json!(crate::doctor::default_verification_for_indicator(
                            &clean.indicator_id
                        )),
                    );
                }
                let facets = crate::facets::extract_canonical_facets(
                    &clean.indicator_id,
                    &clean.indicator_name,
                    &clean.time_period,
                    &clean.unit,
                    &clean.dimensions,
                );
                map.insert("facets".into(), Value::Object(facets));
            }
            normalized_inputs.push(clean);
        }
        if normalized_inputs.is_empty() {
            return Ok(stats);
        }

        // 0. Shift-left deterministic O(N) ingest-time forensic guard (sentinels, year-as-value,
        //    % bounds, negative counts, .ddd locale bugs, convex-hull, child<=parent, & scale spread).
        let guard_summary = crate::ingest_guard::apply_ingest_guards(&mut normalized_inputs);
        if guard_summary.flagged_rows > 0 {
            tracing::warn!(
                inspected = guard_summary.inspected_rows,
                flagged = guard_summary.flagged_rows,
                flags = ?guard_summary.flags_by_type,
                "shift-left ingest_guard flagged anomalies prior to bitemporal persistence"
            );
        }

        let mut dedup_order: Vec<String> = Vec::with_capacity(normalized_inputs.len());
        let mut dedup_map: HashMap<String, &ObservationInput> =
            HashMap::with_capacity(normalized_inputs.len());
        for obs in &normalized_inputs {
            let sk = canonical_series_key(
                &obs.indicator_id,
                &obs.ref_area_code,
                &obs.time_period,
                &obs.dimensions,
            );
            if !dedup_map.contains_key(&sk) {
                dedup_order.push(sk.clone());
            }
            dedup_map.insert(sk, obs);
        }

        let mut tx = self.pool.begin().await?;

        // 1. Batch-upsert unique indicators cleanly via PostgreSQL UNNEST (preserving & merging flexible JSONB metadata).
        let mut seen_indicators: HashSet<&str> = HashSet::new();
        let mut ind_rows: Vec<(String, String, String, Value)> = Vec::new();
        for sk in &dedup_order {
            let obs = dedup_map[sk];
            if seen_indicators.insert(obs.indicator_id.as_str()) {
                let mut meta = serde_json::Map::new();
                if let Some(facets) = obs.attributes.get("facets").and_then(Value::as_object) {
                    for k in ["frequency", "measure_type", "domain"] {
                        if let Some(v) = facets.get(k) {
                            meta.insert(k.to_string(), v.clone());
                        }
                    }
                }
                for k in [
                    "kode_kbki",
                    "coicop_10",
                    "coicop_7",
                    "komoditas_id",
                    "variant_id",
                    "pasar_id",
                    "sumber_data",
                ] {
                    if let Some(v) = obs.attributes.get(k) {
                        meta.insert(k.to_string(), v.clone());
                    }
                }
                ind_rows.push((
                    obs.indicator_id.clone(),
                    obs.indicator_name.clone(),
                    obs.unit.clone(),
                    Value::Object(meta),
                ));
            }
        }
        for chunk in ind_rows.chunks(500) {
            let ids: Vec<String> = chunk.iter().map(|r| r.0.clone()).collect();
            let names: Vec<String> = chunk.iter().map(|r| r.1.clone()).collect();
            let units: Vec<String> = chunk.iter().map(|r| r.2.clone()).collect();
            let metas: Vec<Value> = chunk.iter().map(|r| r.3.clone()).collect();
            sqlx::query(
                "INSERT INTO indicators (indicator_id, name, sdsn_code, unit, higher_is_better, metadata)
                 SELECT u.indicator_id, u.name, NULL, u.unit, NULL, u.metadata
                 FROM UNNEST($1::text[], $2::text[], $3::text[], $4::jsonb[])
                      AS u(indicator_id, name, unit, metadata)
                 ON CONFLICT (indicator_id) DO UPDATE
                 SET name = EXCLUDED.name,
                     unit = EXCLUDED.unit,
                     metadata = COALESCE(indicators.metadata, '{}'::jsonb) || EXCLUDED.metadata",
            )
            .bind(&ids)
            .bind(&names)
            .bind(&units)
            .bind(&metas)
            .execute(&mut *tx)
            .await?;
        }

        // 2. Pre-fetch all existing current rows matching our incoming series_keys in chunks of 1,000.
        struct ExistingObs {
            obs_id: String,
            obs_value: Option<f64>,
            obs_value_text: Option<String>,
            obs_status: String,
            rse_pct: Option<f64>,
            reliability_grade: Option<String>,
            revision_no: i32,
            attributes: Value,
        }
        let mut existing_by_sk: HashMap<String, ExistingObs> = HashMap::new();
        for key_chunk in dedup_order.chunks(1000) {
            let keys_vec: Vec<String> = key_chunk.to_vec();
            let rows = sqlx::query(
                "SELECT series_key, obs_id, obs_value, obs_value_text, obs_status, rse_pct, reliability_grade, revision_no, attributes
                 FROM observations
                 WHERE is_current = TRUE AND series_key = ANY($1)",
            )
            .bind(&keys_vec)
            .fetch_all(&mut *tx)
            .await?;
            for r in rows {
                let sk: String = r.try_get("series_key")?;
                existing_by_sk.insert(
                    sk,
                    ExistingObs {
                        obs_id: r.try_get("obs_id")?,
                        obs_value: r.try_get("obs_value")?,
                        obs_value_text: r.try_get("obs_value_text")?,
                        obs_status: r.try_get("obs_status")?,
                        rse_pct: r.try_get("rse_pct")?,
                        reliability_grade: r.try_get("reliability_grade")?,
                        revision_no: r.try_get("revision_no")?,
                        attributes: r.try_get("attributes")?,
                    },
                );
            }
        }

        // 3. Classify into unchanged (skip or in-place attributes enrichment), revised (close old + insert rev+1), and brand-new (bulk UNNEST insert).
        struct PendingInsert<'a> {
            obs_id: String,
            series_key: String,
            obs: &'a ObservationInput,
            status: String,
            revision_no: i32,
        }
        let mut new_inserts: Vec<PendingInsert<'_>> = Vec::new();
        let mut to_close: Vec<(String, String)> = Vec::new(); // (prev_id, new_obs_id)
        let mut to_enrich_attrs: Vec<(String, Value)> = Vec::new(); // (obs_id, merged_attrs)

        for sk in &dedup_order {
            let obs = dedup_map[sk];
            let new_status = obs
                .obs_status
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("final")
                .to_string();

            if let Some(prev) = existing_by_sk.get(sk) {
                let same_val = match (prev.obs_value, obs.obs_value) {
                    (Some(a), Some(b)) => (a - b).abs() < 1e-9,
                    (None, None) => true,
                    _ => false,
                };
                let same_rse = match (prev.rse_pct, obs.rse_pct) {
                    (Some(a), Some(b)) => (a - b).abs() < 1e-9,
                    (None, None) => true,
                    _ => false,
                };

                if same_val
                    && prev.obs_value_text == obs.obs_value_text
                    && prev.obs_status == new_status
                    && same_rse
                    && prev.reliability_grade == obs.reliability_grade
                {
                    if prev.attributes != obs.attributes {
                        to_enrich_attrs.push((prev.obs_id.clone(), obs.attributes.clone()));
                    }
                    stats.unchanged += 1;
                    if stats.obs_ids.len() < 100 {
                        stats.obs_ids.push(prev.obs_id.clone());
                    }
                    continue;
                }

                let new_obs_id = format!("obs-{}", Uuid::new_v4());
                to_close.push((prev.obs_id.clone(), new_obs_id.clone()));
                if stats.obs_ids.len() < 100 {
                    stats.obs_ids.push(new_obs_id.clone());
                }
                new_inserts.push(PendingInsert {
                    obs_id: new_obs_id,
                    series_key: sk.clone(),
                    obs,
                    status: new_status,
                    revision_no: prev.revision_no + 1,
                });
                stats.revised += 1;
            } else {
                let obs_id = format!("obs-{}", Uuid::new_v4());
                if stats.obs_ids.len() < 100 {
                    stats.obs_ids.push(obs_id.clone());
                }
                new_inserts.push(PendingInsert {
                    obs_id,
                    series_key: sk.clone(),
                    obs,
                    status: new_status,
                    revision_no: 1,
                });
                stats.inserted += 1;
            }
        }

        // 3b. Enrich attributes/facets in-place for unchanged rows when richer metadata arrives.
        for chunk in to_enrich_attrs.chunks(500) {
            let obs_ids: Vec<String> = chunk.iter().map(|(id, _)| id.clone()).collect();
            let attrs: Vec<Value> = chunk.iter().map(|(_, a)| a.clone()).collect();
            sqlx::query(
                "UPDATE observations AS o
                 SET attributes = COALESCE(o.attributes, '{}'::jsonb) || u.attrs
                 FROM UNNEST($1::text[], $2::jsonb[]) AS u(obs_id, attrs)
                 WHERE o.obs_id = u.obs_id",
            )
            .bind(&obs_ids)
            .bind(&attrs)
            .execute(&mut *tx)
            .await?;
        }

        // 4. Close superseded rows first so `uq_obs_current_series` never collides.
        for chunk in to_close.chunks(500) {
            let prev_ids: Vec<String> = chunk.iter().map(|(p, _)| p.clone()).collect();
            let next_ids: Vec<String> = chunk.iter().map(|(_, n)| n.clone()).collect();
            sqlx::query(
                "UPDATE observations AS o
                 SET is_current = FALSE, valid_to = $1, superseded_by = u.next_id
                 FROM UNNEST($2::text[], $3::text[]) AS u(prev_id, next_id)
                 WHERE o.obs_id = u.prev_id",
            )
            .bind(now_dt)
            .bind(&prev_ids)
            .bind(&next_ids)
            .execute(&mut *tx)
            .await?;
        }

        // 5. Bulk insert all new + revised rows in chunks of 500 via PostgreSQL UNNEST.
        for chunk in new_inserts.chunks(500) {
            let mut obs_ids = Vec::with_capacity(chunk.len());
            let mut series_keys = Vec::with_capacity(chunk.len());
            let mut indicator_ids = Vec::with_capacity(chunk.len());
            let mut indicator_names = Vec::with_capacity(chunk.len());
            let mut ref_area_codes = Vec::with_capacity(chunk.len());
            let mut ref_area_tiers = Vec::with_capacity(chunk.len());
            let mut time_periods = Vec::with_capacity(chunk.len());
            let mut obs_values = Vec::with_capacity(chunk.len());
            let mut obs_value_texts = Vec::with_capacity(chunk.len());
            let mut units = Vec::with_capacity(chunk.len());
            let mut obs_statuses = Vec::with_capacity(chunk.len());
            let mut rse_pcts = Vec::with_capacity(chunk.len());
            let mut ci_lowers = Vec::with_capacity(chunk.len());
            let mut ci_uppers = Vec::with_capacity(chunk.len());
            let mut sample_ns = Vec::with_capacity(chunk.len());
            let mut reliability_grades = Vec::with_capacity(chunk.len());
            let mut revision_nos = Vec::with_capacity(chunk.len());
            let mut dimensions = Vec::with_capacity(chunk.len());
            let mut attributes = Vec::with_capacity(chunk.len());

            for p in chunk {
                obs_ids.push(p.obs_id.clone());
                series_keys.push(p.series_key.clone());
                indicator_ids.push(p.obs.indicator_id.clone());
                indicator_names.push(p.obs.indicator_name.clone());
                ref_area_codes.push(p.obs.ref_area_code.clone());
                ref_area_tiers.push(p.obs.ref_area_tier.as_str().to_string());
                time_periods.push(p.obs.time_period.clone());
                obs_values.push(p.obs.obs_value);
                obs_value_texts.push(p.obs.obs_value_text.clone());
                units.push(p.obs.unit.clone());
                obs_statuses.push(p.status.clone());
                rse_pcts.push(p.obs.rse_pct);
                ci_lowers.push(p.obs.ci_lower);
                ci_uppers.push(p.obs.ci_upper);
                sample_ns.push(p.obs.sample_n);
                reliability_grades.push(p.obs.reliability_grade.clone());
                revision_nos.push(p.revision_no);
                dimensions.push(p.obs.dimensions.clone());
                attributes.push(p.obs.attributes.clone());
            }

            sqlx::query(
                "INSERT INTO observations
                 (obs_id, series_key, ingestion_run_id, indicator_id, indicator_name, ref_area_code, ref_area_tier, time_period,
                  obs_value, obs_value_text, unit, obs_status, rse_pct, ci_lower, ci_upper, sample_n, reliability_grade,
                  revision_no, is_current, superseded_by, valid_from, valid_to, dimensions, attributes, created_at)
                 SELECT u.obs_id, u.series_key, $1, u.indicator_id, u.indicator_name, u.ref_area_code, u.ref_area_tier, u.time_period,
                        u.obs_value, u.obs_value_text, u.unit, u.obs_status, u.rse_pct, u.ci_lower, u.ci_upper, u.sample_n, u.reliability_grade,
                        u.revision_no, TRUE, NULL, $2, NULL, u.dimensions, u.attributes, $3
                 FROM UNNEST(
                    $4::text[], $5::text[], $6::text[], $7::text[], $8::text[], $9::text[], $10::text[],
                    $11::float8[], $12::text[], $13::text[], $14::text[], $15::float8[], $16::float8[], $17::float8[],
                    $18::bigint[], $19::text[], $20::int4[], $21::jsonb[], $22::jsonb[]
                 ) AS u(
                    obs_id, series_key, indicator_id, indicator_name, ref_area_code, ref_area_tier, time_period,
                    obs_value, obs_value_text, unit, obs_status, rse_pct, ci_lower, ci_upper,
                    sample_n, reliability_grade, revision_no, dimensions, attributes
                 )",
            )
            .bind(run_id)
            .bind(now_dt)
            .bind(&now_str)
            .bind(&obs_ids)
            .bind(&series_keys)
            .bind(&indicator_ids)
            .bind(&indicator_names)
            .bind(&ref_area_codes)
            .bind(&ref_area_tiers)
            .bind(&time_periods)
            .bind(&obs_values)
            .bind(&obs_value_texts)
            .bind(&units)
            .bind(&obs_statuses)
            .bind(&rse_pcts)
            .bind(&ci_lowers)
            .bind(&ci_uppers)
            .bind(&sample_ns)
            .bind(&reliability_grades)
            .bind(&revision_nos)
            .bind(&dimensions)
            .bind(&attributes)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(stats)
    }

    pub async fn insert_observations(
        &self,
        run_id: &str,
        observations: &[ObservationInput],
    ) -> SinResult<Vec<String>> {
        let stats = self
            .upsert_observations_bitemporal(run_id, observations)
            .await?;
        Ok(stats.obs_ids)
    }

    pub async fn record_validation_check(
        &self,
        run_id: &str,
        check: &ValidationCheckInput,
    ) -> SinResult<ValidationCheckRecord> {
        assert_no_bnba_or_secret(&check.detail, "validation_check.detail")?;
        let check_id = format!("chk-{}", Uuid::new_v4());
        let checked_at = Utc::now().to_rfc3339();
        let error_rate = if check.rows_checked > 0 {
            (check.rows_failed as f64) / (check.rows_checked as f64)
        } else {
            0.0
        };

        sqlx::query(
            "INSERT INTO validation_checks
             (check_id, run_id, gsbpm_phase, epss_indicator_code, rule_name, passed, rows_checked, rows_failed, error_rate, detail, checked_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(&check_id)
        .bind(run_id)
        .bind(&check.gsbpm_phase)
        .bind(&check.epss_indicator_code)
        .bind(&check.rule_name)
        .bind(check.passed)
        .bind(check.rows_checked)
        .bind(check.rows_failed)
        .bind(error_rate)
        .bind(&check.detail)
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
        let _ = validate_required_source("expert_context.source_ref", &ctx.source_ref)?;
        // Idempotent guard: reuse existing context_id if identical indicator/area/period/summary already exists.
        if let Some(row) = sqlx::query(
            "SELECT context_id, created_at FROM expert_contexts
             WHERE COALESCE(indicator_id, '') = COALESCE($1, '')
               AND COALESCE(ref_area_code, '') = COALESCE($2, '')
               AND COALESCE(time_period, '') = COALESCE($3, '')
               AND summary = $4
             LIMIT 1",
        )
        .bind(&ctx.indicator_id)
        .bind(&ctx.ref_area_code)
        .bind(&ctx.time_period)
        .bind(&ctx.summary)
        .fetch_optional(&self.pool)
        .await?
        {
            return Ok(ExpertContextRecord {
                context_id: row.get("context_id"),
                indicator_id: ctx.indicator_id.clone(),
                ref_area_code: ctx.ref_area_code.clone(),
                time_period: ctx.time_period.clone(),
                evidence_label: ctx.evidence_label.clone(),
                author_role: ctx.author_role.clone(),
                summary: ctx.summary.clone(),
                source_ref: ctx.source_ref.clone(),
                created_at: row.get("created_at"),
            });
        }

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

    pub async fn upsert_indicator_metadata(
        &self,
        indicator_id: &str,
        name: &str,
        sdsn_code: Option<&str>,
        unit: &str,
        higher_is_better: Option<bool>,
    ) -> SinResult<()> {
        sqlx::query(
            "INSERT INTO indicators (indicator_id, name, sdsn_code, unit, higher_is_better)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (indicator_id) DO UPDATE SET
               name = EXCLUDED.name,
               sdsn_code = COALESCE(EXCLUDED.sdsn_code, indicators.sdsn_code),
               unit = EXCLUDED.unit,
               higher_is_better = COALESCE(EXCLUDED.higher_is_better, indicators.higher_is_better)",
        )
        .bind(indicator_id)
        .bind(name)
        .bind(sdsn_code)
        .bind(unit)
        .bind(higher_is_better)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn upsert_codelist_entry(
        &self,
        codelist_id: &str,
        code: &str,
        label: &str,
        parent_code: Option<&str>,
        valid_from: Option<&str>,
        valid_to: Option<&str>,
    ) -> SinResult<()> {
        sqlx::query(
            "INSERT INTO codelists (codelist_id, code, label, parent_code, valid_from, valid_to)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (codelist_id, code) DO UPDATE SET
               label = EXCLUDED.label,
               parent_code = EXCLUDED.parent_code,
               valid_from = COALESCE(EXCLUDED.valid_from, codelists.valid_from),
               valid_to = EXCLUDED.valid_to",
        )
        .bind(codelist_id)
        .bind(code)
        .bind(label)
        .bind(parent_code)
        .bind(valid_from)
        .bind(valid_to)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Seed real official classification codelists (SIPD urusan, GSBPM v5.1 phases, EPSS indicators,
    /// PDRB 17 sectors, governance tiers, & evidence labels) from archived repo catalogs. Zero dummy entries.
    pub async fn seed_official_codelists(&self, repo_root: &Path) -> SinResult<usize> {
        let mut count = 0usize;

        // 1. Official GSBPM v5.1 Phases
        for (code, label) in [
            ("1", "Specify Needs"),
            ("2", "Design"),
            ("3", "Build"),
            ("4", "Collect"),
            ("5", "Process"),
            ("6", "Analyse"),
            ("7", "Disseminate"),
            ("8", "Evaluate"),
        ] {
            self.upsert_codelist_entry("gsbpm_phase", code, label, None, Some("2019-01-01"), None)
                .await?;
            count += 1;
        }

        // 2. Official Perban BPS No. 3/2022 EPSS priority indicators (Mempawah 2026-2028)
        for (code, label, domain) in [
            ("20201", "Tingkat Kematangan Pemeriksaan Akurasi Data", "Domain 2 - Kualitas Data"),
            ("20301", "Tingkat Kematangan Aktualitas Data", "Domain 2 - Kualitas Data"),
            ("20302", "Tingkat Kematangan Ketepatan Waktu Rilis (ARC)", "Domain 2 - Kualitas Data"),
            ("20501", "Tingkat Kematangan Keterbandingan Data", "Domain 2 - Kualitas Data"),
            ("20502", "Tingkat Kematangan Konsistensi Data", "Domain 2 - Kualitas Data"),
            ("30302", "Tingkat Kematangan Transparansi Metodologi & Netralitas", "Domain 3 - Proses Bisnis"),
            ("40102", "Tingkat Kematangan Profesionalitas & Pakta Netralitas", "Domain 4 - Kelembagaan"),
            ("40103", "Tingkat Kematangan Penjaminan Kualitas Walidata (Quality Gate)", "Domain 4 - Kelembagaan"),
            ("40302", "Tingkat Kematangan Forum Satu Data Indonesia Daerah", "Domain 4 - Kelembagaan"),
            ("50103", "Tingkat Kematangan Pemanfaatan Data Statistik Nasional", "Domain 5 - SSN"),
            ("50301", "Tingkat Kematangan Rencana Aksi SDI & Pembinaan Statistik", "Domain 5 - SSN"),
        ] {
            self.upsert_codelist_entry(
                "epss_indikator",
                code,
                label,
                Some(domain),
                Some("2022-01-01"),
                None,
            )
            .await?;
            count += 1;
        }

        // 3. Official 6 Governance Tiers & 5 Evidence Labels (EA-04)
        for (code, label) in [
            ("desa", "Desa / Kelurahan"),
            ("kecamatan", "Kecamatan (Walidata Pendukung)"),
            ("opd", "OPD / Dinas Produsen Data"),
            ("kabkot", "Kabupaten / Kota"),
            ("provinsi", "Provinsi"),
            ("nasional", "Nasional / Kementerian / Lembaga"),
        ] {
            self.upsert_codelist_entry("governance_tier", code, label, None, Some("2020-01-01"), None)
                .await?;
            count += 1;
        }
        for (code, label) in [
            ("teks", "Kutipan Verbatim Peraturan / Dokumen Hukum"),
            ("data-publik", "Data Resmi Publik (WebAPI BPS, DJPK, Bank Oneda, SIPD)"),
            ("dokumen-lokal", "Dokumen Kurasi Daerah / Administrasi Internal"),
            ("praktisi", "Keterangan Praktisi / Pakar Lapangan Terverifikasi"),
            ("hipotesis", "Hipotesis Analitis Awal (Wajib Konfirmasi Lapangan)"),
        ] {
            self.upsert_codelist_entry("evidence_label", code, label, None, Some("2025-01-01"), None)
                .await?;
            count += 1;
        }

        // 4. Real Kemendagri SIPD Urusan Pemerintahan from DSSD 6102 catalog
        let dssd_path = repo_root.join(
            "docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/dssd-sipd-ewalidata-6102-catalog.json",
        );
        if let Ok(raw) = std::fs::read_to_string(&dssd_path)
            && let Ok(val) = serde_json::from_str::<Value>(&raw)
            && let Some(lookup) = val.get("urusan_lookup").and_then(Value::as_object)
        {
            for (code, name_val) in lookup {
                if let Some(label) = name_val.as_str() {
                    let parent = code.split('.').next();
                    self.upsert_codelist_entry(
                        "sipd_urusan",
                        code,
                        label,
                        parent,
                        Some("2021-01-01"),
                        None,
                    )
                    .await?;
                    count += 1;
                }
            }
        }

        // 5. Real BPS 17 Lapangan Usaha PDRB categories from BPS strategic 2020-2026 archive
        let bps_path = repo_root.join(
            "docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json",
        );
        if let Ok(raw) = std::fs::read_to_string(&bps_path)
            && let Ok(val) = serde_json::from_str::<Value>(&raw)
            && let Some(sectors) = val
                .get("pdrb_sectoral_lpe_mempawah_2023_2026")
                .and_then(Value::as_array)
        {
            for s in sectors {
                if let (Some(no), Some(name)) = (
                    s.get("sector_no").and_then(Value::as_i64),
                    s.get("sector_name").and_then(Value::as_str),
                ) {
                    self.upsert_codelist_entry(
                        "pdrb_lapangan_usaha",
                        &format!("{no:02}"),
                        name,
                        Some("PDRB_SERI_2010"),
                        Some("2010-01-01"),
                        None,
                    )
                    .await?;
                    count += 1;
                }
            }
        }

        Ok(count)
    }

    /// Idempotently record a real publication citation linking a curated report/deck to an actual `obs_id` & `context_id`.
    pub async fn record_insight_citation(
        &self,
        publication_id: &str,
        publication_type: &str,
        obs_id: &str,
        context_id: Option<&str>,
    ) -> SinResult<String> {
        if let Some(row) = sqlx::query(
            "SELECT citation_id FROM insight_citations
             WHERE publication_id = $1 AND obs_id = $2
             LIMIT 1",
        )
        .bind(publication_id)
        .bind(obs_id)
        .fetch_optional(&self.pool)
        .await?
        {
            return Ok(row.get("citation_id"));
        }
        let citation_id = format!("cit-{}", Uuid::new_v4());
        let created_at = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO insight_citations (citation_id, publication_id, publication_type, obs_id, context_id, created_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(&citation_id)
        .bind(publication_id)
        .bind(publication_type)
        .bind(obs_id)
        .bind(context_id)
        .bind(&created_at)
        .execute(&self.pool)
        .await?;
        Ok(citation_id)
    }

    /// Find the active `obs_id` for a specific `(indicator_id, ref_area_code, time_period)` (for real citation linking).
    pub async fn find_current_obs_id(
        &self,
        indicator_id: &str,
        ref_area_code: &str,
        time_period: &str,
    ) -> SinResult<Option<String>> {
        let row = sqlx::query(
            "SELECT obs_id FROM observations
             WHERE is_current = TRUE AND indicator_id = $1 AND ref_area_code = $2 AND time_period = $3
             ORDER BY valid_from DESC
             LIMIT 1",
        )
        .bind(indicator_id)
        .bind(ref_area_code)
        .bind(time_period)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| r.get("obs_id")))
    }

    /// Store an unstructured knowledge document (PDF Perda, SK, SOP, dossier) + full-text indexed chunks.
    pub async fn store_knowledge_document(
        &self,
        doc: &KnowledgeDocumentInput,
        chunks: &[DocumentChunkInput],
    ) -> SinResult<KnowledgeDocumentRecord> {
        assert_no_bnba_or_secret(&doc.metadata, "knowledge_document.metadata")?;
        let _ = validate_required_source("knowledge_document.source_uri", &doc.source_uri)?;
        if doc.classification == DataClassification::Tertutup {
            return Err(SinError::PolicyBlocked(
                "dokumen berklasifikasi TERTUTUP tidak boleh masuk gudang pengetahuan Zona 2 (EA-02)".into(),
            ));
        }
        self.ensure_actor_exists(&doc.collector_entity_id, doc.tier.as_str())
            .await?;

        let candidate_id = format!("doc-{}", Uuid::new_v4());
        let created_at = Utc::now().to_rfc3339();

        let mut tx = self.pool.begin().await?;
        let row = sqlx::query(
            "INSERT INTO knowledge_documents
             (doc_id, artifact_id, collector_entity_id, title, doc_type, tier, ref_area_code, published_date, classification, source_uri, sha256, metadata, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
             ON CONFLICT (artifact_id) DO UPDATE SET
               title = EXCLUDED.title,
               metadata = EXCLUDED.metadata
             RETURNING doc_id, created_at",
        )
        .bind(&candidate_id)
        .bind(&doc.artifact_id)
        .bind(&doc.collector_entity_id)
        .bind(&doc.title)
        .bind(&doc.doc_type)
        .bind(doc.tier.as_str())
        .bind(&doc.ref_area_code)
        .bind(&doc.published_date)
        .bind(doc.classification.as_str())
        .bind(&doc.source_uri)
        .bind(&doc.sha256)
        .bind(&doc.metadata)
        .bind(&created_at)
        .fetch_one(&mut *tx)
        .await?;

        let doc_id: String = row.try_get("doc_id")?;
        let actual_created: String = row.try_get("created_at")?;

        for ch in chunks {
            assert_no_bnba_or_secret(&ch.metadata, "document_chunk.metadata")?;
            let chunk_id = format!("chkdoc-{}", Uuid::new_v4());
            sqlx::query(
                "INSERT INTO document_chunks
                 (chunk_id, doc_id, chunk_index, page_number, section_heading, content, metadata)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)
                 ON CONFLICT (doc_id, chunk_index) DO UPDATE SET
                   page_number = EXCLUDED.page_number,
                   section_heading = EXCLUDED.section_heading,
                   content = EXCLUDED.content,
                   metadata = EXCLUDED.metadata",
            )
            .bind(&chunk_id)
            .bind(&doc_id)
            .bind(ch.chunk_index)
            .bind(ch.page_number)
            .bind(&ch.section_heading)
            .bind(&ch.content)
            .bind(&ch.metadata)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;

        Ok(KnowledgeDocumentRecord {
            doc_id,
            artifact_id: doc.artifact_id.clone(),
            collector_entity_id: doc.collector_entity_id.clone(),
            title: doc.title.clone(),
            doc_type: doc.doc_type.clone(),
            tier: doc.tier.as_str().to_string(),
            ref_area_code: doc.ref_area_code.clone(),
            published_date: doc.published_date.clone(),
            classification: doc.classification.as_str().to_string(),
            source_uri: doc.source_uri.clone(),
            sha256: doc.sha256.clone(),
            chunks_stored: chunks.len(),
            created_at: actual_created,
        })
    }

    /// Unified PostgreSQL Full-Text Search (`tsvector` + GIN + `ts_rank`) across unstructured
    /// `document_chunks` (PDFs/Perda/SK/dossiers) AND `expert_contexts`.
    pub async fn search_knowledge(
        &self,
        query: &str,
        tier: Option<GovernanceTier>,
        limit: i64,
    ) -> SinResult<SearchResult> {
        let q = query.trim();
        if q.is_empty() {
            return Err(SinError::Validation(
                "kata kunci pencarian tidak boleh kosong".into(),
            ));
        }
        let max_rows = limit.clamp(1, 100);
        let tier_str = tier.map(|t| t.as_str().to_string());

        let doc_rows = sqlx::query(
            "SELECT c.chunk_id, d.title, d.collector_entity_id, d.ref_area_code, d.source_uri,
                    c.page_number,
                    ts_headline('simple', c.content, websearch_to_tsquery('simple', $1), 'MaxWords=32, MinWords=12') AS snippet,
                    ts_rank(c.content_tsv, websearch_to_tsquery('simple', $1))::double precision AS rank
             FROM document_chunks c
             JOIN knowledge_documents d ON d.doc_id = c.doc_id
             WHERE c.content_tsv @@ websearch_to_tsquery('simple', $1)
               AND ($2::text IS NULL OR d.tier = $2)
             ORDER BY rank DESC, c.page_number ASC NULLS LAST
             LIMIT $3",
        )
        .bind(q)
        .bind(&tier_str)
        .bind(max_rows)
        .fetch_all(&self.pool)
        .await?;

        let ctx_rows = sqlx::query(
            "SELECT context_id, coalesce(indicator_id, 'konteks-pakar') AS title,
                    ref_area_code, source_ref, evidence_label,
                    ts_headline('simple', summary, websearch_to_tsquery('simple', $1), 'MaxWords=32, MinWords=12') AS snippet,
                    ts_rank(to_tsvector('simple', summary), websearch_to_tsquery('simple', $1))::double precision AS rank
             FROM expert_contexts
             WHERE to_tsvector('simple', summary) @@ websearch_to_tsquery('simple', $1)
             ORDER BY rank DESC
             LIMIT $2",
        )
        .bind(q)
        .bind(max_rows)
        .fetch_all(&self.pool)
        .await?;

        let mut hits = Vec::with_capacity(doc_rows.len() + ctx_rows.len());
        for r in doc_rows {
            hits.push(SearchHit {
                hit_type: "document_chunk".into(),
                id: r.try_get("chunk_id")?,
                title: r.try_get("title")?,
                snippet: r.try_get("snippet")?,
                rank: r.try_get("rank")?,
                collector_entity_id: r.try_get("collector_entity_id")?,
                ref_area_code: r.try_get("ref_area_code")?,
                page_number: r.try_get("page_number")?,
                source_ref: r.try_get("source_uri")?,
                evidence_label: Some("dokumen-lokal".into()),
            });
        }
        for r in ctx_rows {
            hits.push(SearchHit {
                hit_type: "expert_context".into(),
                id: r.try_get("context_id")?,
                title: r.try_get("title")?,
                snippet: r.try_get("snippet")?,
                rank: r.try_get("rank")?,
                collector_entity_id: None,
                ref_area_code: r.try_get("ref_area_code")?,
                page_number: None,
                source_ref: r.try_get("source_ref")?,
                evidence_label: r.try_get("evidence_label")?,
            });
        }

        hits.sort_by(|a, b| {
            b.rank
                .partial_cmp(&a.rank)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        hits.truncate(max_rows as usize);

        Ok(SearchResult {
            query: q.to_string(),
            count: hits.len(),
            hits,
        })
    }

    pub async fn upsert_entity_link(&self, link: &EntityLinkInput) -> SinResult<EntityLinkRecord> {
        let raw_source_ref = link.source_ref.as_deref().ok_or_else(|| {
            SinError::Validation(
                "`entity_link.source_ref` wajib diisi (tidak boleh kosong/None) untuk provenans graf relasi"
                    .into(),
            )
        })?;
        let _ = validate_required_source("entity_link.source_ref", raw_source_ref)?;
        let meta = if link.metadata.is_null() {
            json!({})
        } else {
            link.metadata.clone()
        };
        assert_no_bnba_or_secret(&meta, "entity_link.metadata")?;

        let candidate_id = format!("lnk-{}", Uuid::new_v4());
        let created_at = Utc::now().to_rfc3339();

        let row = sqlx::query(
            "INSERT INTO entity_links
             (link_id, source_type, source_id, relation_type, target_type, target_id, weight, valid_from, valid_to, evidence_label, source_ref, metadata, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
             ON CONFLICT (source_type, source_id, relation_type, target_type, target_id) DO UPDATE SET
               weight = EXCLUDED.weight,
               valid_from = COALESCE(EXCLUDED.valid_from, entity_links.valid_from),
               valid_to = EXCLUDED.valid_to,
               evidence_label = EXCLUDED.evidence_label,
               source_ref = COALESCE(EXCLUDED.source_ref, entity_links.source_ref),
               metadata = EXCLUDED.metadata
             RETURNING link_id, created_at",
        )
        .bind(&candidate_id)
        .bind(&link.source_type)
        .bind(&link.source_id)
        .bind(&link.relation_type)
        .bind(&link.target_type)
        .bind(&link.target_id)
        .bind(link.weight)
        .bind(&link.valid_from)
        .bind(&link.valid_to)
        .bind(&link.evidence_label)
        .bind(&link.source_ref)
        .bind(&meta)
        .bind(&created_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(EntityLinkRecord {
            link_id: row.try_get("link_id")?,
            source_type: link.source_type.clone(),
            source_id: link.source_id.clone(),
            relation_type: link.relation_type.clone(),
            target_type: link.target_type.clone(),
            target_id: link.target_id.clone(),
            weight: link.weight,
            valid_from: link.valid_from.clone(),
            valid_to: link.valid_to.clone(),
            evidence_label: link.evidence_label.clone(),
            source_ref: link.source_ref.clone(),
            metadata: meta,
            created_at: row.try_get("created_at")?,
        })
    }

    /// Traverse lightweight cross-entity knowledge graph by node (`type:id` or bare id) and/or relation type.
    pub async fn query_entity_graph(
        &self,
        node: Option<&str>,
        relation_type: Option<&str>,
        limit: i64,
    ) -> SinResult<GraphQueryResult> {
        let (node_type, node_id) = match node.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => match raw.split_once(':') {
                Some((t, id)) => (Some(t.trim().to_string()), Some(id.trim().to_string())),
                None => (None, Some(raw.to_string())),
            },
            None => (None, None),
        };

        let rows = sqlx::query(
            "SELECT link_id, source_type, source_id, relation_type, target_type, target_id,
                    weight, valid_from, valid_to, evidence_label, source_ref, metadata, created_at
             FROM entity_links
             WHERE ($1::text IS NULL OR relation_type = $1)
               AND (
                 $2::text IS NULL
                 OR (source_id = $2 AND ($3::text IS NULL OR source_type = $3))
                 OR (target_id = $2 AND ($3::text IS NULL OR target_type = $3))
               )
             ORDER BY created_at DESC
             LIMIT $4",
        )
        .bind(relation_type)
        .bind(&node_id)
        .bind(&node_type)
        .bind(limit.clamp(1, 500))
        .fetch_all(&self.pool)
        .await?;

        let mut links = Vec::with_capacity(rows.len());
        for r in rows {
            links.push(EntityLinkRecord {
                link_id: r.try_get("link_id")?,
                source_type: r.try_get("source_type")?,
                source_id: r.try_get("source_id")?,
                relation_type: r.try_get("relation_type")?,
                target_type: r.try_get("target_type")?,
                target_id: r.try_get("target_id")?,
                weight: r.try_get("weight")?,
                valid_from: r.try_get("valid_from")?,
                valid_to: r.try_get("valid_to")?,
                evidence_label: r.try_get("evidence_label")?,
                source_ref: r.try_get("source_ref")?,
                metadata: r.try_get("metadata")?,
                created_at: r.try_get("created_at")?,
            });
        }

        Ok(GraphQueryResult {
            node_filter: node.map(ToOwned::to_owned),
            relation_filter: relation_type.map(ToOwned::to_owned),
            count: links.len(),
            links,
        })
    }

    pub async fn query_observations(&self, filter: &QueryFilter) -> SinResult<QueryResult> {
        let as_of_dt: Option<DateTime<Utc>> = match filter.as_of.as_deref() {
            Some(raw) if !raw.trim().is_empty() => Some(
                DateTime::parse_from_rfc3339(raw.trim())
                    .map_err(|e| {
                        SinError::Validation(format!(
                            "`as_of` harus berformat RFC3339 (contoh: 2026-12-05T09:00:00Z): {e}"
                        ))
                    })?
                    .with_timezone(&Utc),
            ),
            _ => None,
        };

        let eff_limit = filter.limit.clamp(1, 5000);
        let fetch_limit = eff_limit + 1;

        let cursor_opt: Option<crate::data_access::ObsCursor> = match filter
            .cursor
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(raw) => Some(crate::data_access::decode_cursor(raw)?),
            None => None,
        };
        let cur_i = cursor_opt.as_ref().map(|c| c.i.clone());
        let cur_p = cursor_opt.as_ref().map(|c| c.p.clone());
        let cur_a = cursor_opt.as_ref().map(|c| c.a.clone());
        let cur_r = cursor_opt.as_ref().map(|c| c.r);
        let cur_o = cursor_opt.as_ref().map(|c| c.o.clone());

        let prefix_like = filter
            .indicator_prefix
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("{s}%"));
        let search_like = filter
            .search_q
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{s}%"));
        let period_from = filter
            .period_from
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        let period_to = filter
            .period_to
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        let activity_id = filter
            .activity_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        let run_id_filter = filter
            .run_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        let obs_status = filter
            .obs_status
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);

        let rows = sqlx::query(
            "SELECT o.obs_id, o.series_key, o.ingestion_run_id, o.indicator_id, o.indicator_name,
                    o.ref_area_code, o.ref_area_tier, o.time_period,
                    o.obs_value, o.obs_value_text, o.unit, o.obs_status,
                    o.rse_pct, o.ci_lower, o.ci_upper, o.sample_n, o.reliability_grade,
                    o.revision_no, o.is_current, o.superseded_by, o.valid_from, o.valid_to,
                    o.dimensions, o.attributes,
                    a.collector_entity_id, a.source_format, a.source_uri, a.sha256
             FROM observations o
             JOIN ingestion_runs r ON r.run_id = o.ingestion_run_id
             JOIN raw_artifacts a ON a.artifact_id = r.artifact_id
             WHERE ($1::text IS NULL OR o.indicator_id = $1)
               AND ($2::text IS NULL OR o.ref_area_code = $2)
               AND ($3::text IS NULL OR o.ref_area_tier = $3)
               AND ($4::text IS NULL OR o.time_period = $4)
               AND ($5::text IS NULL OR a.collector_entity_id = $5)
               AND ($6::jsonb IS NULL OR o.dimensions @> $6::jsonb)
               AND (
                   ($7::timestamptz IS NOT NULL AND o.valid_from <= $7::timestamptz AND (o.valid_to IS NULL OR o.valid_to > $7::timestamptz))
                   OR ($7::timestamptz IS NULL AND ($8::boolean = TRUE OR o.is_current = TRUE))
               )
               AND ($10::boolean = FALSE OR jsonb_array_length(COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb)) = 0)
               AND ($11::text IS NULL OR COALESCE(o.attributes->'data_quality_flags', '[]'::jsonb) ? $11)
               AND ($12::jsonb IS NULL OR ((o.attributes ? 'facets') AND (o.attributes -> 'facets') @> $12::jsonb))
               AND ($13::text IS NULL OR o.indicator_id LIKE $13)
               AND ($14::text IS NULL OR o.indicator_id ILIKE $14 OR o.indicator_name ILIKE $14 OR COALESCE(o.obs_value_text, '') ILIKE $14)
               AND ($15::text IS NULL OR o.time_period >= $15)
               AND ($16::text IS NULL OR o.time_period <= $16)
               AND ($17::jsonb IS NULL OR o.attributes @> $17::jsonb)
               AND ($18::text IS NULL OR o.obs_status = $18)
               AND ($19::text IS NULL OR a.activity_id = $19)
               AND ($20::text IS NULL OR o.ingestion_run_id = $20)
               AND (
                   $21::text IS NULL
                   OR o.indicator_id > $21
                   OR (o.indicator_id = $21 AND o.time_period < $22)
                   OR (o.indicator_id = $21 AND o.time_period = $22 AND o.ref_area_code > $23)
                   OR (o.indicator_id = $21 AND o.time_period = $22 AND o.ref_area_code = $23 AND o.revision_no < $24)
                   OR (o.indicator_id = $21 AND o.time_period = $22 AND o.ref_area_code = $23 AND o.revision_no = $24 AND o.obs_id > $25)
               )
             ORDER BY o.indicator_id ASC, o.time_period DESC, o.ref_area_code ASC, o.revision_no DESC, o.obs_id ASC
             LIMIT $9",
        )
        .bind(&filter.indicator_id)
        .bind(&filter.ref_area_code)
        .bind(filter.ref_area_tier.map(|t| t.as_str().to_string()))
        .bind(&filter.time_period)
        .bind(&filter.collector_entity_id)
        .bind(&filter.dimension_filter)
        .bind(as_of_dt)
        .bind(filter.include_history)
        .bind(fetch_limit)
        .bind(filter.exclude_flagged)
        .bind(
            filter
                .quality_flag
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty()),
        )
        .bind(&filter.facet_filter)
        .bind(&prefix_like)
        .bind(&search_like)
        .bind(&period_from)
        .bind(&period_to)
        .bind(&filter.attribute_filter)
        .bind(&obs_status)
        .bind(&activity_id)
        .bind(&run_id_filter)
        .bind(&cur_i)
        .bind(&cur_p)
        .bind(&cur_a)
        .bind(cur_r)
        .bind(&cur_o)
        .fetch_all(&self.pool)
        .await?;

        let has_more = rows.len() as i64 > eff_limit;
        let page_rows = if has_more {
            &rows[..eff_limit as usize]
        } else {
            &rows[..]
        };

        let mut observations = Vec::with_capacity(page_rows.len());
        let mut run_ids = Vec::new();
        for r in page_rows {
            let run_id: String = r.try_get("ingestion_run_id")?;
            if !run_ids.contains(&run_id) {
                run_ids.push(run_id.clone());
            }
            let vf: DateTime<Utc> = r.try_get("valid_from")?;
            let vt: Option<DateTime<Utc>> = r.try_get("valid_to")?;
            observations.push(ObservationRecord {
                obs_id: r.try_get("obs_id")?,
                series_key: r.try_get("series_key")?,
                ingestion_run_id: run_id,
                indicator_id: r.try_get("indicator_id")?,
                indicator_name: r.try_get("indicator_name")?,
                ref_area_code: r.try_get("ref_area_code")?,
                ref_area_tier: r.try_get("ref_area_tier")?,
                time_period: r.try_get("time_period")?,
                obs_value: r.try_get("obs_value")?,
                obs_value_text: r.try_get("obs_value_text")?,
                unit: r.try_get("unit")?,
                obs_status: r.try_get("obs_status")?,
                rse_pct: r.try_get("rse_pct")?,
                ci_lower: r.try_get("ci_lower")?,
                ci_upper: r.try_get("ci_upper")?,
                sample_n: r.try_get("sample_n")?,
                reliability_grade: r.try_get("reliability_grade")?,
                revision_no: r.try_get("revision_no")?,
                is_current: r.try_get("is_current")?,
                superseded_by: r.try_get("superseded_by")?,
                valid_from: vf.to_rfc3339(),
                valid_to: vt.map(|t| t.to_rfc3339()),
                dimensions: r.try_get("dimensions")?,
                attributes: r.try_get("attributes")?,
                collector_entity_id: r.try_get("collector_entity_id")?,
                source_format: r.try_get("source_format")?,
                source_uri: r.try_get("source_uri")?,
                artifact_sha256: r.try_get("sha256")?,
            });
        }

        let next_cursor = if has_more {
            observations
                .last()
                .map(|last| {
                    crate::data_access::encode_cursor(&crate::data_access::ObsCursor {
                        i: last.indicator_id.clone(),
                        p: last.time_period.clone(),
                        a: last.ref_area_code.clone(),
                        r: last.revision_no,
                        o: last.obs_id.clone(),
                    })
                })
                .transpose()?
        } else {
            None
        };

        let expert_contexts = if filter.with_context {
            self.load_contexts(
                filter.indicator_id.as_deref(),
                filter.ref_area_code.as_deref(),
            )
            .await?
        } else {
            Vec::new()
        };

        let validation_checks = if filter.with_quality && !run_ids.is_empty() {
            self.load_checks_for_runs(&run_ids).await?
        } else {
            Vec::new()
        };

        let mut next_actions = Vec::new();
        if let Some(first) = observations.first() {
            next_actions.push(format!(
                "Lacak silsilah sumber hingga pengumpul data: sin trace {} --json",
                first.obs_id
            ));
        } else {
            next_actions.push(
                "Belum ada observasi yang cocok; jalankan `sin indicators list` untuk menemukan indicator_id yang tersedia".into(),
            );
        }
        if let Some(ref cur) = next_cursor {
            next_actions.push(format!(
                "Lanjutkan ke halaman berikutnya: sin query --cursor {cur} --json"
            ));
        }

        Ok(QueryResult {
            count: observations.len(),
            has_more,
            next_cursor,
            next_page: None,
            observations,
            expert_contexts,
            validation_checks,
            next_actions,
        })
    }

    pub async fn trace_observation(&self, obs_id: &str) -> SinResult<ProvenanceTrace> {
        let row = sqlx::query(
            "SELECT o.obs_id, o.series_key, o.ingestion_run_id, o.indicator_id, o.indicator_name,
                    o.ref_area_code, o.ref_area_tier, o.time_period,
                    o.obs_value, o.obs_value_text, o.unit, o.obs_status,
                    o.rse_pct, o.ci_lower, o.ci_upper, o.sample_n, o.reliability_grade,
                    o.revision_no, o.is_current, o.superseded_by, o.valid_from, o.valid_to,
                    o.dimensions, o.attributes,
                    r.artifact_id, r.executor_mode, r.ingestor_name, r.skill_version, r.git_commit,
                    r.started_at, r.finished_at, r.status, r.rows_ingested, r.rows_rejected,
                    a.activity_id, a.collector_entity_id, a.tier AS art_tier, a.source_format,
                    a.source_uri, a.sha256, a.byte_size, a.collected_at, a.fetched_at,
                    a.classification, a.metadata,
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
        let vf: DateTime<Utc> = row.try_get("valid_from")?;
        let vt: Option<DateTime<Utc>> = row.try_get("valid_to")?;

        let observation = ObservationRecord {
            obs_id: row.try_get("obs_id")?,
            series_key: row.try_get("series_key")?,
            ingestion_run_id: run_id.clone(),
            indicator_id: indicator_id.clone(),
            indicator_name: row.try_get("indicator_name")?,
            ref_area_code: ref_area_code.clone(),
            ref_area_tier: row.try_get("ref_area_tier")?,
            time_period: row.try_get("time_period")?,
            obs_value: row.try_get("obs_value")?,
            obs_value_text: row.try_get("obs_value_text")?,
            unit: row.try_get("unit")?,
            obs_status: row.try_get("obs_status")?,
            rse_pct: row.try_get("rse_pct")?,
            ci_lower: row.try_get("ci_lower")?,
            ci_upper: row.try_get("ci_upper")?,
            sample_n: row.try_get("sample_n")?,
            reliability_grade: row.try_get("reliability_grade")?,
            revision_no: row.try_get("revision_no")?,
            is_current: row.try_get("is_current")?,
            superseded_by: row.try_get("superseded_by")?,
            valid_from: vf.to_rfc3339(),
            valid_to: vt.map(|t| t.to_rfc3339()),
            dimensions: row.try_get("dimensions")?,
            attributes: row.try_get("attributes")?,
            collector_entity_id: collector_entity_id.clone(),
            source_format: row.try_get("source_format")?,
            source_uri: row.try_get("source_uri")?,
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
            metadata_json: row.try_get("metadata")?,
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
        let total_observations: i64 =
            sqlx::query("SELECT COUNT(*) AS c FROM observations WHERE is_current = TRUE")
                .fetch_one(&self.pool)
                .await?
                .try_get("c")?;

        let rows = sqlx::query(
            "SELECT v.check_id, v.run_id, v.gsbpm_phase, v.epss_indicator_code, v.rule_name,
                    v.passed, v.rows_checked, v.rows_failed, v.error_rate, v.detail, v.checked_at
             FROM validation_checks v
             JOIN ingestion_runs r ON r.run_id = v.run_id
             JOIN raw_artifacts a ON a.artifact_id = r.artifact_id
             WHERE ($1::text IS NULL OR a.collector_entity_id = $1)
               AND ($2::text IS NULL OR v.epss_indicator_code = $2)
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
            let passed: bool = r.try_get("passed")?;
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
                    detail: r.try_get("detail")?,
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

    pub async fn record_insight_feedback(
        &self,
        input: &InsightFeedbackInput,
    ) -> SinResult<InsightFeedbackRecord> {
        let clean = validate_and_normalize_feedback(input)?;
        let feedback_id = format!("fb-{}", Uuid::new_v4());
        let created_at = Utc::now().to_rfc3339();
        let surface = clean.surface.unwrap_or_else(|| "article".to_string());
        sqlx::query(
            "INSERT INTO insight_feedback
             (feedback_id, article_slug, verdict, reviewer_role, reviewer_org, comment, surface, status, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, 'open', $8)",
        )
        .bind(&feedback_id)
        .bind(&clean.article_slug)
        .bind(&clean.verdict)
        .bind(&clean.reviewer_role)
        .bind(&clean.reviewer_org)
        .bind(&clean.comment)
        .bind(&surface)
        .bind(&created_at)
        .execute(&self.pool)
        .await?;

        Ok(InsightFeedbackRecord {
            feedback_id,
            article_slug: clean.article_slug,
            verdict: clean.verdict,
            reviewer_role: clean.reviewer_role,
            reviewer_org: clean.reviewer_org,
            comment: clean.comment,
            surface,
            status: "open".to_string(),
            resolution_note: None,
            resolved_at: None,
            created_at,
        })
    }

    pub async fn list_insight_feedback(
        &self,
        filter: &InsightFeedbackFilter,
    ) -> SinResult<InsightFeedbackListResponse> {
        let limit = filter.limit.unwrap_or(100).clamp(1, 500);
        let slug = filter
            .slug
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_ascii_lowercase);
        let status = match filter
            .status
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        {
            Some(st) => Some(validate_feedback_status(st)?),
            None => None,
        };

        let rows = sqlx::query(
            "SELECT feedback_id, article_slug, verdict, reviewer_role, reviewer_org,
                    comment, surface, status, resolution_note, resolved_at, created_at
             FROM insight_feedback
             WHERE ($1::text IS NULL OR article_slug = $1)
               AND ($2::text IS NULL OR status = $2)
             ORDER BY created_at DESC
             LIMIT $3",
        )
        .bind(&slug)
        .bind(&status)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        let mut items = Vec::with_capacity(rows.len());
        let mut open_count = 0usize;
        let mut resolved_count = 0usize;
        for r in rows {
            let st: String = r.try_get("status")?;
            if st == "resolved" {
                resolved_count += 1;
            } else {
                open_count += 1;
            }
            items.push(InsightFeedbackRecord {
                feedback_id: r.try_get("feedback_id")?,
                article_slug: r.try_get("article_slug")?,
                verdict: r.try_get("verdict")?,
                reviewer_role: r.try_get("reviewer_role")?,
                reviewer_org: r.try_get("reviewer_org")?,
                comment: r.try_get("comment")?,
                surface: r.try_get("surface")?,
                status: st,
                resolution_note: r.try_get("resolution_note")?,
                resolved_at: r.try_get("resolved_at")?,
                created_at: r.try_get("created_at")?,
            });
        }

        Ok(InsightFeedbackListResponse {
            count: items.len(),
            open_count,
            resolved_count,
            items,
        })
    }

    pub async fn resolve_insight_feedback(
        &self,
        feedback_id: &str,
        input: &InsightFeedbackResolveInput,
    ) -> SinResult<InsightFeedbackRecord> {
        let target_status = match input.status.as_deref() {
            Some(s) if !s.trim().is_empty() => validate_feedback_status(s)?,
            _ => "resolved".to_string(),
        };
        let note = input
            .resolution_note
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().take(1000).collect::<String>());
        let resolved_at = if target_status == "resolved" {
            Some(Utc::now().to_rfc3339())
        } else {
            None
        };

        let row = sqlx::query(
            "UPDATE insight_feedback
             SET status = $2,
                 resolution_note = COALESCE($3, resolution_note),
                 resolved_at = COALESCE($4, resolved_at)
             WHERE feedback_id = $1
             RETURNING feedback_id, article_slug, verdict, reviewer_role, reviewer_org,
                       comment, surface, status, resolution_note, resolved_at, created_at",
        )
        .bind(feedback_id.trim())
        .bind(&target_status)
        .bind(&note)
        .bind(&resolved_at)
        .fetch_optional(&self.pool)
        .await?;

        let Some(r) = row else {
            return Err(SinError::NotFound(format!(
                "masukan dengan id `{feedback_id}` tidak ditemukan"
            )));
        };

        Ok(InsightFeedbackRecord {
            feedback_id: r.try_get("feedback_id")?,
            article_slug: r.try_get("article_slug")?,
            verdict: r.try_get("verdict")?,
            reviewer_role: r.try_get("reviewer_role")?,
            reviewer_org: r.try_get("reviewer_org")?,
            comment: r.try_get("comment")?,
            surface: r.try_get("surface")?,
            status: r.try_get("status")?,
            resolution_note: r.try_get("resolution_note")?,
            resolved_at: r.try_get("resolved_at")?,
            created_at: r.try_get("created_at")?,
        })
    }

    pub async fn feedback_counts_by_slug(
        &self,
    ) -> SinResult<std::collections::HashMap<String, i64>> {
        let rows = sqlx::query(
            "SELECT article_slug, COUNT(*)::bigint AS cnt
             FROM insight_feedback
             GROUP BY article_slug",
        )
        .fetch_all(&self.pool)
        .await?;
        let mut out = std::collections::HashMap::with_capacity(rows.len());
        for r in rows {
            let slug: String = r.try_get("article_slug")?;
            let cnt: i64 = r.try_get("cnt")?;
            out.insert(slug, cnt);
        }
        Ok(out)
    }

    async fn load_checks_for_run(&self, run_id: &str) -> SinResult<Vec<ValidationCheckRecord>> {
        self.load_checks_for_runs(&[run_id.to_string()]).await
    }

    /// Constant-roundtrip batched check loader eliminating N+1 queries on multi-run observation pages.
    async fn load_checks_for_runs(&self, run_ids: &[String]) -> SinResult<Vec<ValidationCheckRecord>> {
        if run_ids.is_empty() {
            return Ok(Vec::new());
        }
        let rows = sqlx::query(
            "SELECT check_id, run_id, gsbpm_phase, epss_indicator_code, rule_name,
                    passed, rows_checked, rows_failed, error_rate, detail, checked_at
             FROM validation_checks
             WHERE run_id = ANY($1)
             ORDER BY checked_at ASC",
        )
        .bind(run_ids)
        .fetch_all(&self.pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(ValidationCheckRecord {
                check_id: r.try_get("check_id")?,
                run_id: r.try_get("run_id")?,
                gsbpm_phase: r.try_get("gsbpm_phase")?,
                epss_indicator_code: r.try_get("epss_indicator_code")?,
                rule_name: r.try_get("rule_name")?,
                passed: r.try_get("passed")?,
                rows_checked: r.try_get("rows_checked")?,
                rows_failed: r.try_get("rows_failed")?,
                error_rate: r.try_get("error_rate")?,
                detail: r.try_get("detail")?,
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
             WHERE ($1::text IS NULL OR indicator_id IS NULL OR indicator_id = $1)
               AND ($2::text IS NULL OR ref_area_code IS NULL OR ref_area_code = $2)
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

    /// Aggregate live PostgreSQL 16 diversity metrics across all 6 governance tiers,
    /// formats, FTS documents, geo units, entity graph, expert contexts, and failed GSBPM checks.
    pub async fn database_diversity_snapshot(&self) -> SinResult<DatabaseDiversitySnapshot> {
        let total_observations_current: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM observations WHERE is_current = TRUE",
        )
        .fetch_one(&self.pool)
        .await?;
        let total_observations_all_revisions: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM observations")
                .fetch_one(&self.pool)
                .await?;
        let total_raw_artifacts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM raw_artifacts")
            .fetch_one(&self.pool)
            .await?;
        let total_knowledge_documents: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM knowledge_documents")
                .fetch_one(&self.pool)
                .await?;
        let total_document_chunks: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM document_chunks")
                .fetch_one(&self.pool)
                .await?;
        let total_geo_units: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM geo_units")
            .fetch_one(&self.pool)
            .await?;
        let total_entity_links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM entity_links")
            .fetch_one(&self.pool)
            .await?;
        let total_expert_contexts: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM expert_contexts")
                .fetch_one(&self.pool)
                .await?;

        let mut observations_by_tier = BTreeMap::new();
        for r in sqlx::query(
            "SELECT ref_area_tier, COUNT(*) AS cnt FROM observations WHERE is_current = TRUE GROUP BY ref_area_tier",
        )
        .fetch_all(&self.pool)
        .await?
        {
            let k: String = r.try_get("ref_area_tier")?;
            let v: i64 = r.try_get("cnt")?;
            observations_by_tier.insert(k, v);
        }

        let mut observations_by_status = BTreeMap::new();
        for r in sqlx::query(
            "SELECT obs_status, COUNT(*) AS cnt FROM observations WHERE is_current = TRUE GROUP BY obs_status",
        )
        .fetch_all(&self.pool)
        .await?
        {
            let k: String = r.try_get("obs_status")?;
            let v: i64 = r.try_get("cnt")?;
            observations_by_status.insert(k, v);
        }

        let mut artifacts_by_format = BTreeMap::new();
        for r in sqlx::query(
            "SELECT source_format, COUNT(*) AS cnt FROM raw_artifacts GROUP BY source_format",
        )
        .fetch_all(&self.pool)
        .await?
        {
            let k: String = r.try_get("source_format")?;
            let v: i64 = r.try_get("cnt")?;
            artifacts_by_format.insert(k, v);
        }

        let mut geo_units_by_tier = BTreeMap::new();
        for r in sqlx::query("SELECT tier, COUNT(*) AS cnt FROM geo_units GROUP BY tier")
            .fetch_all(&self.pool)
            .await?
        {
            let k: String = r.try_get("tier")?;
            let v: i64 = r.try_get("cnt")?;
            geo_units_by_tier.insert(k, v);
        }

        let failed_validation_rules: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT rule_name FROM validation_checks WHERE passed = FALSE ORDER BY rule_name",
        )
        .fetch_all(&self.pool)
        .await?;

        let all_tiers = ["desa", "kecamatan", "opd", "kabkot", "provinsi", "nasional"];
        let tiers_with_zero_observations: Vec<String> = all_tiers
            .iter()
            .filter(|t| *observations_by_tier.get(**t).unwrap_or(&0) == 0)
            .map(|t| (*t).to_string())
            .collect();

        Ok(DatabaseDiversitySnapshot {
            connected: true,
            total_observations_current,
            total_observations_all_revisions,
            total_raw_artifacts,
            total_knowledge_documents,
            total_document_chunks,
            total_geo_units,
            total_entity_links,
            total_expert_contexts,
            observations_by_tier,
            observations_by_status,
            artifacts_by_format,
            geo_units_by_tier,
            failed_validation_rules,
            tiers_with_zero_observations,
        })
    }

    /// Upsert per-source `last_update` watermark (`source_watermarks` table #16).
    pub async fn upsert_source_watermark(
        &self,
        input: &SourceWatermarkInput,
    ) -> SinResult<SourceWatermarkRecord> {
        assert_no_bnba_or_secret(&input.metadata, "source_watermark.metadata")?;
        let _ = validate_required_source("source_watermark.source_uri", &input.source_uri)?;
        self.ensure_actor_exists(&input.collector_entity_id, input.tier.as_str())
            .await?;

        let now = Utc::now().to_rfc3339();
        let changed_at = if input.changed { Some(now.clone()) } else { None };
        let ingested_at = if input.ingested { Some(now.clone()) } else { None };
        let (lifecycle_class, max_stale_days) = crate::sp2kp_sync::infer_source_lifecycle(
            &input.source_key,
            &input.source_family,
            input.latest_data_period.as_deref(),
            &input.metadata,
        );

        let row = sqlx::query(
            "INSERT INTO source_watermarks
             (source_key, source_family, source_name, source_uri, collector_entity_id, tier, check_method,
              upstream_last_modified, upstream_etag, content_sha256, latest_data_period, records_count,
              check_status, last_checked_at, last_changed_at, last_ingested_at, last_error, metadata,
              lifecycle_class, max_stale_days)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20)
             ON CONFLICT (source_key) DO UPDATE SET
               source_family = EXCLUDED.source_family,
               source_name = EXCLUDED.source_name,
               source_uri = EXCLUDED.source_uri,
               collector_entity_id = EXCLUDED.collector_entity_id,
               tier = EXCLUDED.tier,
               check_method = EXCLUDED.check_method,
               upstream_last_modified = COALESCE(EXCLUDED.upstream_last_modified, source_watermarks.upstream_last_modified),
               upstream_etag = COALESCE(EXCLUDED.upstream_etag, source_watermarks.upstream_etag),
               content_sha256 = COALESCE(EXCLUDED.content_sha256, source_watermarks.content_sha256),
               latest_data_period = COALESCE(EXCLUDED.latest_data_period, source_watermarks.latest_data_period),
               records_count = CASE WHEN EXCLUDED.records_count > 0 THEN EXCLUDED.records_count ELSE source_watermarks.records_count END,
               check_status = EXCLUDED.check_status,
               last_checked_at = EXCLUDED.last_checked_at,
               last_changed_at = COALESCE(EXCLUDED.last_changed_at, source_watermarks.last_changed_at),
               last_ingested_at = COALESCE(EXCLUDED.last_ingested_at, source_watermarks.last_ingested_at),
               last_error = EXCLUDED.last_error,
               metadata = EXCLUDED.metadata,
               lifecycle_class = EXCLUDED.lifecycle_class,
               max_stale_days = EXCLUDED.max_stale_days
             RETURNING source_key, source_family, source_name, source_uri, collector_entity_id, tier, check_method,
                       upstream_last_modified, upstream_etag, content_sha256, latest_data_period, records_count,
                       check_status, last_checked_at, last_changed_at, last_ingested_at, last_error, metadata,
                       lifecycle_class, max_stale_days",
        )
        .bind(&input.source_key)
        .bind(&input.source_family)
        .bind(&input.source_name)
        .bind(&input.source_uri)
        .bind(&input.collector_entity_id)
        .bind(input.tier.as_str())
        .bind(&input.check_method)
        .bind(&input.upstream_last_modified)
        .bind(&input.upstream_etag)
        .bind(&input.content_sha256)
        .bind(&input.latest_data_period)
        .bind(input.records_count)
        .bind(&input.check_status)
        .bind(&now)
        .bind(&changed_at)
        .bind(&ingested_at)
        .bind(&input.last_error)
        .bind(&input.metadata)
        .bind(lifecycle_class)
        .bind(max_stale_days)
        .fetch_one(&self.pool)
        .await?;

        Ok(row_to_source_watermark(&row)?)
    }

    pub async fn get_source_watermark(
        &self,
        source_key: &str,
    ) -> SinResult<Option<SourceWatermarkRecord>> {
        let row = sqlx::query(
            "SELECT source_key, source_family, source_name, source_uri, collector_entity_id, tier, check_method,
                    upstream_last_modified, upstream_etag, content_sha256, latest_data_period, records_count,
                    check_status, last_checked_at, last_changed_at, last_ingested_at, last_error, metadata,
                    lifecycle_class, max_stale_days
             FROM source_watermarks
             WHERE source_key = $1",
        )
        .bind(source_key)
        .fetch_optional(&self.pool)
        .await?;
        match row {
            Some(r) => Ok(Some(row_to_source_watermark(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list_source_watermarks(
        &self,
        family: Option<&str>,
        status: Option<&str>,
        limit: i64,
    ) -> SinResult<Vec<SourceWatermarkRecord>> {
        let rows = sqlx::query(
            "SELECT source_key, source_family, source_name, source_uri, collector_entity_id, tier, check_method,
                    upstream_last_modified, upstream_etag, content_sha256, latest_data_period, records_count,
                    check_status, last_checked_at, last_changed_at, last_ingested_at, last_error, metadata,
                    lifecycle_class, max_stale_days
             FROM source_watermarks
             WHERE ($1::text IS NULL OR source_family = $1)
               AND ($2::text IS NULL OR check_status = $2)
             ORDER BY last_checked_at DESC, source_key ASC
             LIMIT $3",
        )
        .bind(family)
        .bind(status)
        .bind(limit.clamp(1, 2000))
        .fetch_all(&self.pool)
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(row_to_source_watermark(&r)?);
        }
        Ok(out)
    }

    pub async fn sources_freshness_report(
        &self,
        family: Option<&str>,
        status: Option<&str>,
        limit: i64,
    ) -> SinResult<SourcesFreshnessReport> {
        let fam_rows = sqlx::query(
            "SELECT source_family,
                    COUNT(*) AS total_sources,
                    COUNT(*) FILTER (WHERE check_status = 'updated') AS updated_count,
                    COUNT(*) FILTER (WHERE check_status = 'unchanged') AS unchanged_count,
                    COUNT(*) FILTER (WHERE check_status = 'error') AS error_count,
                    COUNT(*) FILTER (WHERE check_status = 'skipped_pii') AS skipped_pii_count,
                    COALESCE(SUM(records_count), 0)::bigint AS total_records,
                    MAX(upstream_last_modified) AS max_upstream_last_modified,
                    MAX(last_checked_at) AS latest_checked_at,
                    MAX(last_ingested_at) AS latest_ingested_at
             FROM source_watermarks
             WHERE ($1::text IS NULL OR source_family = $1)
             GROUP BY source_family
             ORDER BY source_family ASC",
        )
        .bind(family)
        .fetch_all(&self.pool)
        .await?;

        let mut families = Vec::with_capacity(fam_rows.len());
        let mut total_sources = 0i64;
        for r in fam_rows {
            let count: i64 = r.try_get("total_sources")?;
            total_sources += count;
            families.push(SourceFamilySummary {
                source_family: r.try_get("source_family")?,
                total_sources: count,
                updated_count: r.try_get("updated_count")?,
                unchanged_count: r.try_get("unchanged_count")?,
                error_count: r.try_get("error_count")?,
                skipped_pii_count: r.try_get("skipped_pii_count")?,
                total_records: r.try_get("total_records")?,
                max_upstream_last_modified: r.try_get("max_upstream_last_modified")?,
                latest_checked_at: r.try_get("latest_checked_at")?,
                latest_ingested_at: r.try_get("latest_ingested_at")?,
            });
        }

        let sources = self.list_source_watermarks(family, status, limit).await?;
        let mut next_actions = vec![
            "Cek pembaruan hulu terbaru tanpa unduh berat: sin sources check --family all".into(),
            "Jalankan sinkronisasi inkremental hanya untuk sumber yang berubah: sin sync ckan --mode latest && sin sync bps --scope strategic".into(),
        ];
        if total_sources == 0 {
            next_actions.insert(
                0,
                "Belum ada watermark terekam; jalankan `sin ingest snapshot && sin ingest dssd && sin sources check`.".into(),
            );
        }

        Ok(SourcesFreshnessReport {
            schema_version: "1.0.0".into(),
            total_sources,
            families,
            sources,
            next_actions,
        })
    }

    /// Comprehensive per-source completeness & `last_update` mechanism audit across all upstream data families:
    /// checks whether ALL available years/periods are pulled and whether every source family has an active `last_update` check.
    pub async fn sources_completeness_report(
        &self,
        repo_root: &Path,
    ) -> SinResult<SourcesCompletenessReport> {
        let now_year = chrono::Datelike::year(&Utc::now());
        let generated_at = Utc::now().to_rfc3339();

        // Read deterministic expected catalog sizes from canonical repo files (with clean fallbacks)
        let bps_6104_expected: i64 = std::fs::read_to_string(
            repo_root.join("docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6104.json"),
        )
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.pointer("/counts/var").and_then(Value::as_i64))
        .unwrap_or(434);
        let bps_6100_expected: i64 = std::fs::read_to_string(
            repo_root.join("docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6100.json"),
        )
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.pointer("/counts/var").and_then(Value::as_i64))
        .unwrap_or(314);
        let ckan_datasets_expected: i64 = std::fs::read_to_string(
            repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.json"),
        )
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.pointer("/totals/datasets_covered").and_then(Value::as_i64))
        .unwrap_or(426);
        let djpk_years_expected: i64 = (now_year - 2020 + 1).max(1) as i64;

        let total_observations_current: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM observations WHERE is_current = TRUE",
        )
        .fetch_one(&self.pool)
        .await?;
        let total_watermarks: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM source_watermarks")
            .fetch_one(&self.pool)
            .await?;

        let distinct_periods_global: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT substring(time_period FROM '^(?:19|20)[0-9]{2}') AS yr
             FROM observations
             WHERE is_current = TRUE AND time_period ~ '^(?:19|20)[0-9]{2}'
             ORDER BY yr ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        struct FamilySpec<'a> {
            family: &'a str,
            wm_family: &'a str,
            wm_key_sql: &'a str,
            display: &'a str,
            expected: i64,
            all_years_policy: &'a str,
            mechanism: &'a str,
            obs_prefix_sql: &'a str,
        }
        let specs: &[FamilySpec<'_>] = &[
            FamilySpec {
                family: "bps_webapi",
                wm_family: "bps_webapi",
                wm_key_sql: "(source_key LIKE 'bps:6104:%' OR source_key LIKE 'bps:strategic%')",
                display: "BPS WebAPI v1 Kab. Mempawah (6104 + Strategis)",
                expected: bps_6104_expected + 1,
                all_years_policy: "Semua tahun tersedia per variabel via BPS list/model/th (chunk <=3 thn, fallback legacy turtahun/turvar)",
                mechanism: "bps_th_list_and_last_update",
                obs_prefix_sql: "indicator_id LIKE 'bps.6104.%' OR (indicator_id LIKE 'bps.%' AND indicator_id NOT LIKE 'bps.6100.%')",
            },
            FamilySpec {
                family: "bps_webapi_6100",
                wm_family: "bps_webapi",
                wm_key_sql: "source_key LIKE 'bps:6100:%'",
                display: "BPS WebAPI v1 Prov. Kalbar (6100 · Pembanding 14 Kab/Kota)",
                expected: bps_6100_expected,
                all_years_policy: "Semua tahun tersedia per variabel 6100 via BPS list/model/th (chunk <=3 thn)",
                mechanism: "bps_th_list_and_last_update",
                obs_prefix_sql: "indicator_id LIKE 'bps.6100.%'",
            },
            FamilySpec {
                family: "ckan_bank_oneda",
                wm_family: "ckan_bank_oneda",
                wm_key_sql: "TRUE",
                display: "Bank Oneda CKAN Mempawah (426 Dataset / 23 OPD)",
                expected: ckan_datasets_expected,
                all_years_policy: "Semua tahun unik per dataset (mode=all, dedup CSV/XLSX, blokir PII EA-02)",
                mechanism: "ckan_created_etag_sha256",
                obs_prefix_sql: "indicator_id LIKE 'ckan.%'",
            },
            FamilySpec {
                family: "dssd_sipd",
                wm_family: "dssd_sipd",
                wm_key_sql: "TRUE",
                display: "SIPD-RI e-Walidata DSSD Mempawah (6102)",
                expected: 1,
                all_years_policy: "Semua tahun terisi pada 3.087 indikator lintas 50 urusan (2017–2026)",
                mechanism: "dssd_max_lastupdate_sha256",
                obs_prefix_sql: "indicator_id LIKE 'dssd.%'",
            },
            FamilySpec {
                family: "djpk_apbd",
                wm_family: "djpk_apbd",
                wm_key_sql: "TRUE",
                display: "SIKD DJPK Kemenkeu APBD & TKDD Mempawah (14/05)",
                expected: djpk_years_expected,
                all_years_policy: "Semua tahun anggaran tersedia (2020–tahun berjalan)",
                mechanism: "http_head_etag_last_modified_sha256",
                obs_prefix_sql: "indicator_id LIKE 'djpk.%'",
            },
            FamilySpec {
                family: "repo_snapshot",
                wm_family: "repo_snapshot",
                wm_key_sql: "TRUE",
                display: "Snapshot Strategis & Wilkerstat 67 Desa / 9 Kecamatan",
                expected: 1,
                all_years_policy: "Seluruh seri terverifikasi (2020–2026) + 67 desa & 9 kec",
                mechanism: "file_sha256",
                obs_prefix_sql: "indicator_id LIKE 'wilkerstat.%' OR indicator_id LIKE 'desa.%' OR indicator_id LIKE 'kecamatan.%'",
            },
            FamilySpec {
                family: "repo_docs",
                wm_family: "repo_docs",
                wm_key_sql: "TRUE",
                display: "Dokumen Regulasi, EPSS, & Transkrip Video (FTS GIN)",
                expected: 1,
                all_years_policy: "Seluruh 22 dokumen inti & transkrip berindeks tsvector",
                mechanism: "manifest_sha256",
                obs_prefix_sql: "indicator_id LIKE 'reg.%' OR indicator_id LIKE 'qw.%' OR indicator_id LIKE 'doc.%' OR indicator_id LIKE 'video.%'",
            },
        ];

        let mut families: Vec<SourceCompletenessFamilyRow> = Vec::with_capacity(specs.len());
        let mut weighted_sum = 0.0f64;
        let mut all_have_mechanism = true;

        for sp in specs {
            let wm_sql = format!(
                "SELECT COUNT(*) AS tracked,
                        COUNT(*) FILTER (WHERE check_status IN ('updated', 'unchanged')) AS complete,
                        COUNT(*) FILTER (WHERE check_status = 'error') AS err_cnt,
                        COUNT(*) FILTER (WHERE check_status = 'skipped_pii') AS pii_cnt,
                        COUNT(*) FILTER (WHERE upstream_last_modified IS NOT NULL AND trim(upstream_last_modified) <> '') AS with_ts,
                        MAX(upstream_last_modified) AS max_up,
                        MAX(last_checked_at) AS max_chk,
                        MAX(last_ingested_at) AS max_ing
                 FROM source_watermarks
                 WHERE source_family = $1 AND ({})",
                sp.wm_key_sql
            );
            let wm_row = sqlx::query(&wm_sql)
                .bind(sp.wm_family)
                .fetch_one(&self.pool)
                .await?;

            let tracked: i64 = wm_row.try_get("tracked")?;
            let complete: i64 = wm_row.try_get("complete")?;
            let err_cnt: i64 = wm_row.try_get("err_cnt")?;
            let pii_cnt: i64 = wm_row.try_get("pii_cnt")?;
            let with_ts: i64 = wm_row.try_get("with_ts")?;
            let max_up: Option<String> = wm_row.try_get("max_up")?;
            let max_chk: Option<String> = wm_row.try_get("max_chk")?;
            let max_ing: Option<String> = wm_row.try_get("max_ing")?;

            // For CKAN (where mode=all stores multiple year resources per dataset), count distinct datasets completed!
            let effective_complete: i64 = if sp.family == "ckan_bank_oneda" {
                sqlx::query_scalar(
                    "SELECT COUNT(DISTINCT COALESCE(metadata->>'dataset_slug', source_key))
                     FROM source_watermarks
                     WHERE source_family = 'ckan_bank_oneda'
                       AND source_key LIKE 'ckan:mempawah:res:%'
                       AND check_status IN ('updated', 'unchanged')",
                )
                .fetch_one(&self.pool)
                .await?
            } else {
                complete
            };

            let cov_pct = if sp.expected > 0 {
                ((effective_complete as f64 / sp.expected as f64).min(1.0) * 1000.0).round() / 10.0
            } else {
                100.0
            };
            weighted_sum += cov_pct;

            let obs_sql = format!(
                "SELECT COUNT(*) FROM observations WHERE is_current = TRUE AND ({})",
                sp.obs_prefix_sql
            );
            let obs_count: i64 = sqlx::query_scalar(&obs_sql).fetch_one(&self.pool).await?;

            let per_sql = format!(
                "SELECT DISTINCT substring(time_period FROM '^(?:19|20)[0-9]{{2}}') AS yr
                 FROM observations
                 WHERE is_current = TRUE AND ({}) AND time_period ~ '^(?:19|20)[0-9]{{2}}'
                 ORDER BY yr ASC",
                sp.obs_prefix_sql
            );
            let periods: Vec<String> = sqlx::query_scalar(&per_sql).fetch_all(&self.pool).await?;
            let min_period = periods.first().cloned();
            let max_period = periods.last().cloned();

            let err_sql = format!(
                "SELECT source_key FROM source_watermarks
                 WHERE source_family = $1 AND ({}) AND check_status = 'error'
                 ORDER BY source_key ASC LIMIT 10",
                sp.wm_key_sql
            );
            let err_sample: Vec<String> = sqlx::query_scalar(&err_sql)
                .bind(sp.wm_family)
                .fetch_all(&self.pool)
                .await?;

            let has_mech = tracked > 0 && max_chk.is_some();
            if !has_mech {
                all_have_mechanism = false;
            }

            families.push(SourceCompletenessFamilyRow {
                source_family: sp.family.to_string(),
                display_name: sp.display.to_string(),
                expected_sources: sp.expected,
                tracked_sources: tracked,
                complete_sources: effective_complete,
                error_sources: err_cnt,
                pii_blocked_sources: pii_cnt,
                coverage_pct: cov_pct,
                all_years_policy: sp.all_years_policy.to_string(),
                min_period,
                max_period,
                distinct_periods_count: periods.len() as i64,
                periods_covered: periods,
                observations_current: obs_count,
                has_last_update_mechanism: has_mech,
                last_update_mechanism: sp.mechanism.to_string(),
                sources_with_upstream_timestamp: with_ts,
                latest_upstream_last_modified: max_up,
                latest_checked_at: max_chk,
                latest_ingested_at: max_ing,
                missing_or_error_sample: err_sample,
            });
        }

        // Also include youtube_gateway if any video transcripts have been ingested
        let yt_cnt: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM source_watermarks WHERE source_family = 'youtube_gateway'",
        )
        .fetch_one(&self.pool)
        .await?;
        if yt_cnt > 0 {
            let yt_row = sqlx::query(
                "SELECT COUNT(*) FILTER (WHERE check_status IN ('updated','unchanged')) AS complete,
                        COUNT(*) FILTER (WHERE check_status = 'error') AS err_cnt,
                        MAX(upstream_last_modified) AS max_up,
                        MAX(last_checked_at) AS max_chk,
                        MAX(last_ingested_at) AS max_ing
                 FROM source_watermarks WHERE source_family = 'youtube_gateway'",
            )
            .fetch_one(&self.pool)
            .await?;
            families.push(SourceCompletenessFamilyRow {
                source_family: "youtube_gateway".into(),
                display_name: "Gateway Transkrip YouTube Resmi (yt-api-gateway)".into(),
                expected_sources: yt_cnt,
                tracked_sources: yt_cnt,
                complete_sources: yt_row.try_get("complete")?,
                error_sources: yt_row.try_get("err_cnt")?,
                pii_blocked_sources: 0,
                coverage_pct: 100.0,
                all_years_policy: "Seluruh video rapat DPR & bimtek terverifikasi".into(),
                min_period: None,
                max_period: None,
                distinct_periods_count: 0,
                periods_covered: Vec::new(),
                observations_current: 0,
                has_last_update_mechanism: true,
                last_update_mechanism: "yt_gateway_sha256".into(),
                sources_with_upstream_timestamp: yt_cnt,
                latest_upstream_last_modified: yt_row.try_get("max_up")?,
                latest_checked_at: yt_row.try_get("max_chk")?,
                latest_ingested_at: yt_row.try_get("max_ing")?,
                missing_or_error_sample: Vec::new(),
            });
        }

        // Also include ckan_kalbar_prov (Portal Satu Data Prov. Kalbar) whenever synced
        let kalbar_cnt: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM source_watermarks WHERE source_family = 'ckan_kalbar_prov'",
        )
        .fetch_one(&self.pool)
        .await?;
        if kalbar_cnt > 0 {
            let kb_row = sqlx::query(
                "SELECT COUNT(*) FILTER (WHERE check_status IN ('updated','unchanged')) AS complete,
                        COUNT(*) FILTER (WHERE check_status = 'error') AS err_cnt,
                        COUNT(*) FILTER (WHERE check_status = 'skipped_pii') AS pii_cnt,
                        COUNT(*) FILTER (WHERE upstream_last_modified IS NOT NULL AND trim(upstream_last_modified) <> '') AS with_ts,
                        MAX(upstream_last_modified) AS max_up,
                        MAX(last_checked_at) AS max_chk,
                        MAX(last_ingested_at) AS max_ing
                 FROM source_watermarks WHERE source_family = 'ckan_kalbar_prov'",
            )
            .fetch_one(&self.pool)
            .await?;
            let kb_obs: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM observations WHERE is_current = TRUE AND indicator_id LIKE 'ckan_kalbar.%'",
            )
            .fetch_one(&self.pool)
            .await?;
            let kb_periods: Vec<String> = sqlx::query_scalar(
                "SELECT DISTINCT substring(time_period FROM '^(?:19|20)[0-9]{2}') AS yr
                 FROM observations
                 WHERE is_current = TRUE AND indicator_id LIKE 'ckan_kalbar.%' AND time_period ~ '^(?:19|20)[0-9]{2}'
                 ORDER BY yr ASC",
            )
            .fetch_all(&self.pool)
            .await?;
            let kb_complete: i64 = kb_row.try_get("complete")?;
            let kb_err: i64 = kb_row.try_get("err_cnt")?;
            let kb_pii: i64 = kb_row.try_get("pii_cnt")?;
            let kb_with_ts: i64 = kb_row.try_get("with_ts")?;
            families.push(SourceCompletenessFamilyRow {
                source_family: "ckan_kalbar_prov".into(),
                display_name: "Portal Satu Data Prov. Kalbar (data.kalbarprov.go.id · 14 Kab/Kota)".into(),
                expected_sources: kb_complete.max(1),
                tracked_sources: kalbar_cnt,
                complete_sources: kb_complete,
                error_sources: kb_err,
                pii_blocked_sources: kb_pii,
                coverage_pct: if kb_complete > 0 { 100.0 } else { 0.0 },
                all_years_policy: "Dataset strategis kab/kota & RPJMD lintas OPD Kalbar (DataStore + XLSX/CSV, blokir PII EA-02)".into(),
                min_period: kb_periods.first().cloned(),
                max_period: kb_periods.last().cloned(),
                distinct_periods_count: kb_periods.len() as i64,
                periods_covered: kb_periods,
                observations_current: kb_obs,
                has_last_update_mechanism: true,
                last_update_mechanism: "ckan_kalbar_metadata_modified".into(),
                sources_with_upstream_timestamp: kb_with_ts,
                latest_upstream_last_modified: kb_row.try_get("max_up")?,
                latest_checked_at: kb_row.try_get("max_chk")?,
                latest_ingested_at: kb_row.try_get("max_ing")?,
                missing_or_error_sample: Vec::new(),
            });
        }

        let overall_completeness_pct =
            ((weighted_sum / specs.len() as f64) * 10.0).round() / 10.0;
        let mut next_actions = Vec::new();
        for f in &families {
            if f.coverage_pct < 99.0 || f.error_sources > 0 {
                match f.source_family.as_str() {
                    "bps_webapi" => next_actions.push(format!(
                        "Tuntaskan BPS 6104 semua tahun ({:.1}%, err={}): sin sync bps --scope 6104 --all-years",
                        f.coverage_pct, f.error_sources
                    )),
                    "bps_webapi_6100" => next_actions.push(format!(
                        "Tuntaskan BPS Prov. Kalbar 6100 semua tahun ({:.1}%, err={}): sin sync bps --scope 6100 --all-years",
                        f.coverage_pct, f.error_sources
                    )),
                    "ckan_bank_oneda" => next_actions.push(format!(
                        "Tuntaskan Bank Oneda CKAN semua tahun ({:.1}%, err={}): sin sync ckan --mode all",
                        f.coverage_pct, f.error_sources
                    )),
                    "djpk_apbd" => next_actions.push(format!(
                        "Tuntaskan DJPK semua TA 2020–{} ({:.1}%): sin sync djpk --all-years",
                        now_year, f.coverage_pct
                    )),
                    "dssd_sipd" => next_actions.push("Jalankan bulk ingest DSSD: sin ingest dssd".into()),
                    "repo_docs" => next_actions.push("Indeks seluruh 22 dokumen inti: sin ingest docs".into()),
                    "repo_snapshot" => next_actions.push("Muat snapshot inti: sin ingest snapshot".into()),
                    _ => {}
                }
            }
        }
        if next_actions.is_empty() {
            next_actions.push(
                "Seluruh keluarga sumber data mencapai kelengkapan penuh & memiliki mekanisme cek last_update aktif. Jalankan `sin sources check --family all` secara berkala.".into(),
            );
        }

        Ok(SourcesCompletenessReport {
            schema_version: "1.0.0".into(),
            generated_at,
            overall_completeness_pct,
            all_sources_have_last_update_check: all_have_mechanism,
            total_observations_current,
            total_watermarks,
            distinct_periods_global,
            families,
            next_actions,
        })
    }
}

fn row_to_source_watermark(r: &sqlx::postgres::PgRow) -> Result<SourceWatermarkRecord, sqlx::Error> {
    Ok(SourceWatermarkRecord {
        source_key: r.try_get("source_key")?,
        source_family: r.try_get("source_family")?,
        source_name: r.try_get("source_name")?,
        source_uri: r.try_get("source_uri")?,
        collector_entity_id: r.try_get("collector_entity_id")?,
        tier: r.try_get("tier")?,
        check_method: r.try_get("check_method")?,
        upstream_last_modified: r.try_get("upstream_last_modified")?,
        upstream_etag: r.try_get("upstream_etag")?,
        content_sha256: r.try_get("content_sha256")?,
        latest_data_period: r.try_get("latest_data_period")?,
        records_count: r.try_get("records_count")?,
        check_status: r.try_get("check_status")?,
        last_checked_at: r.try_get("last_checked_at")?,
        last_changed_at: r.try_get("last_changed_at")?,
        last_ingested_at: r.try_get("last_ingested_at")?,
        last_error: r.try_get("last_error")?,
        metadata: r.try_get("metadata")?,
        lifecycle_class: r
            .try_get::<String, _>("lifecycle_class")
            .unwrap_or_else(|_| "live_periodic".to_string()),
        max_stale_days: r.try_get("max_stale_days").ok().flatten(),
    })
}

fn normalize_postgres_url(raw: &str) -> SinResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(SinError::Validation(
            "DATABASE_URL PostgreSQL tidak boleh kosong (contoh: postgres://sin_app:sin_dev@127.0.0.1:5432/sin_central)".into(),
        ));
    }
    if trimmed.starts_with("postgres://") || trimmed.starts_with("postgresql://") {
        Ok(trimmed.to_string())
    } else {
        Err(SinError::Validation(format!(
            "database sentral hanya mendukung PostgreSQL (`postgres://...` atau `postgresql://...`), diterima: `{trimmed}`"
        )))
    }
}
