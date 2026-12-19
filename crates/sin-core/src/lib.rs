pub mod anomalies;
pub mod api_guard;
pub mod api_keys;
pub mod auth;
pub mod bps_national_sync;
pub mod calendar;
pub mod calm;
pub mod catalog;
pub mod data_access;
pub mod db_health;
pub mod diversity;
pub mod doctor;
pub mod error;
pub mod eurostat_forensics;
pub mod external_signals_charts;
pub mod external_sync;
pub mod facets;
pub mod feedback;
pub mod forensics;
pub mod geo_spatial;
pub mod governance;
pub mod growth_quality;
pub mod ingest;
pub mod ingest_guard;
pub mod kalbar_ckan;
pub mod macro_targets;
pub mod models;
pub mod policy_brief;
pub mod roadmap;
pub mod sp2kp_sync;
pub mod store;
pub mod sync;
pub mod taxonomy;
pub mod timeline;
pub mod welfare;

pub use anomalies::{
    StatisticalForensicsSnapshot, is_structural_constant_indicator, recover_percentage_from_dims,
    strategic_channel_precedence, value_matches_own_code_dimension,
};
pub use db_health::{
    DbHealthReport, DbSanityReport, DbTablesPreviewReport, EXPECTED_V2_TABLES,
    REQUIRED_V2_INDEXES, SanityCheckItem, TablePreview, TableStatusRow,
};
pub use diversity::{
    DatabaseDiversitySnapshot, DesaDiversitySummary, DimensionScore, DiversityFocus,
    DiversityReport, DssdDiversitySummary, OpdDiversitySummary, RpjmdDiversitySummary,
    SourceChannelRow, UnderutilizedGap, UrusanCoverageRow, analyze_data_diversity,
};
pub use doctor::{
    DoctorCheckItem, DoctorFixAction, DoctorFixReport, DoctorReport, DoctorSummary,
    OBSOLETE_MEMPAWAH_KEC_REMAP, default_verification_for_indicator, evaluate_doctor_score,
    normalize_canonical_area_code,
};

pub use error::{
    EXIT_DRIFT_OR_NOT_FOUND, EXIT_EXTERNAL_OR_IO, EXIT_OK, EXIT_POLICY_OR_GATE_BLOCKED,
    EXIT_USAGE_OR_VALIDATION, SinError, SinResult,
};
pub use eurostat_forensics::{EurostatForensicsSnapshot, compute_hb_outlier_indices};
pub use facets::extract_canonical_facets;
pub use feedback::{
    ALLOWED_FEEDBACK_STATUSES, ALLOWED_FEEDBACK_VERDICTS, InsightFeedbackFilter,
    InsightFeedbackInput, InsightFeedbackListResponse, InsightFeedbackRecord,
    InsightFeedbackResolveInput, validate_and_normalize_feedback, validate_feedback_status,
};
pub use ingest_guard::{
    IngestGuardSummary, apply_ingest_guards, area_tier, is_sentinel_magic_value,
    is_year_as_value_leak, parent_area_code,
};
pub use forensics::{
    AnomalySample, AnomalyTriageReport, AnomalyTriageRow, ComprehensiveForensicsSnapshot,
    FlagCountRow, classify_semantic_concept, is_bounded_share_percentage_metric,
    is_discrete_integer_count_metric, is_three_decimal_thousands_bug,
    normalize_generic_concept_title, parse_integer_count_thousands_dot,
};
pub use ingest::{
    ApiIngestRequest, DEFAULT_DSSD_CATALOG_REL, FileIngestRequest, IngestReport,
    header_looks_like_pii, ingest_dssd_catalog, is_kabkot_name_column, is_metadata_code_column,
    is_year_column, parse_flexible_number, parse_tabular_bytes_smart,
    pick_best_measure_from_cells, resolve_mempawah_kecamatan_code,
};
pub use kalbar_ckan::{
    CKAN_KALBAR_BASE, CKAN_KALBAR_DEFAULT_QUERIES, KalbarCkanSyncOptions,
    normalize_kalbar_ckan_url, parse_ckan_datastore_records, sync_ckan_kalbar,
};
pub use api_guard::{
    IdempotencyBegin, IdempotencyStore, RateLimitDecision, TieredRateLimiter, constant_time_eq,
    sha256_hex,
};
pub use api_keys::{
    ALLOWED_SELF_SERVICE_SCOPES, API_KEY_PREFIX, AdminUpdateApiKeyInput, ApiKeyFormatCheck,
    ApiKeyIssuedResponse, ApiKeyMetadata, ApiKeyRegisterInput, ApiKeyVerification,
    KeyDiagnosisReport, MAX_GRACE_HOURS, generate_prefixed_api_key, ip_matches_allowlist,
    normalize_allowed_ips, normalize_self_service_scopes, scope_allows_request,
    validate_key_format, validate_registration_input,
};
pub use auth::{
    ALLOWED_INCIDENT_CATEGORIES, ALLOWED_INCIDENT_SEVERITIES, ALLOWED_INCIDENT_STATUSES,
    ALLOWED_USER_ROLES, ALLOWED_USER_STATUSES, AdminAuthOverview, AdminUpdateUserInput,
    AuditLogEntry, AuditLogInput, AuthSessionInfo, AuthUserPublic, ChangePasswordInput,
    CreateIncidentInput, IncidentRecord, IssuedSession, LoginInput, RecoveryTokenIssued,
    RegisterUserInput, ResolveIncidentInput, VerifiedSession, dummy_password_verify,
    generate_opaque_token, hash_password, mask_ip_for_audit, normalize_email,
    session_ttl_for_role, validate_password_policy, verify_password,
};
pub use bps_national_sync::{BPS_NATIONAL_ACTIVITY_ID, sync_bps_national_live};
pub use external_sync::{
    BmkgKecamatanForecastRow, CLIMATE_ACTIVITY_ID, COMMODITY_ACTIVITY_ID, DTSEN_ACTIVITY_ID,
    DTSEN_BASE_URL, DTSEN_WATERMARK_KEY, DtsenConvergenceTier, DtsenKalbarRankRow,
    DtsenKecamatanRow, DtsenMempawahLive, DtsenMetricHighlight, DtsenPriorityVillageRow,
    FX_MONETARY_ACTIVITY_ID, WB_ASEAN_ACTIVITY_ID, WelfareExternalPressureLive,
    WelfarePressureCard, query_dtsen_mempawah_live, query_welfare_external_pressure_live,
    sync_climate_live, sync_commodities_live, sync_dtsen_live, sync_external_all_live,
    sync_fx_monetary_live, sync_worldbank_asean_live,
};
pub use data_access::{
    ActivityListResponse, ActorListResponse, ArtifactListResponse, CodelistCursor,
    CodelistEntryItem, CodelistListResponse, DocumentCatalogItem, DocumentChunkItem,
    DocumentDetailResponse, DocumentListFilter, DocumentListResponse, IdCursor,
    IndicatorCatalogItem, IndicatorDetailResponse, IndicatorListFilter, IndicatorListResponse,
    IngestionRunListItem, IngestionRunListResponse, ObsCursor, StatisticalActivityItem,
    TimeIdCursor, decode_cursor, encode_cursor,
};
pub use sp2kp_sync::{
    DEFAULT_SP2KP_PASAR_ID, DISNAKERTRANS_UMK_API_URL, SP2KP_BASE_URL, Sp2kpLiveSummary,
    infer_source_lifecycle, query_sp2kp_live_summary, sync_sp2kp_live, watch_external_releases,
};
pub use external_signals_charts::{
    AseanCountrySeries, AseanMultiYearHistory, ClimateHistory, CommoditiesHistory,
    ExternalSignalsHistory, FxMonetaryHistory, load_external_signals_history_from_pg,
};
pub use macro_targets::{
    MacroTargetIndicator, MacroTargetPoint, MacroTargetTrackerReport,
    load_mempawah_macro_targets_live,
};
pub use geo_spatial::{
    DesaWilkerstatMuatan, MempawahSpatialIndex, load_mempawah_desa_muatan, mempawah_spatial_index,
};
pub use governance::{
    EpssGovernanceReport, GovernanceBudgetGate, GovernanceControlRow, GovernanceDomainSummary,
    OpdBudgetGateEvaluation, load_epss_governance_report,
};
pub use growth_quality::{
    GROWTH_QUALITY_SNAPSHOT_REL, GrowthQualityReport, load_growth_quality_report,
    load_growth_quality_report_live,
};
pub use policy_brief::load_policy_brief_report_live;
pub use welfare::load_welfare_dashboard_report_live;
pub use sync::{
    BpsSyncScope, CkanSyncMode, DEFAULT_YT_GATEWAY_URL, YoutubeIngestRequest,
    build_bps_3yr_windows, check_sources_last_update, chunk_bps_th_ids_max3,
    extract_youtube_video_id, ingest_youtube_transcript, sync_bps_live, sync_bps_with_options,
    sync_ckan_live, sync_ckan_with_options, sync_djpk_all_years, sync_djpk_live,
};
pub use models::{
    ActorRecord, BatchUpsertStats, DataClassification, DeckReactionInput, DeckReactionRecord,
    DocumentChunkInput, EntityLinkInput, EntityLinkRecord, EpssQualitySummary, ExpertContextInput,
    ExpertContextRecord, GeoUnitInput, GeoUnitRecord, GovernanceTier, GraphQueryResult,
    IngestionRunRecord, KnowledgeDocumentInput, KnowledgeDocumentRecord, ObservationInput,
    ObservationRecord, ProvenanceTrace, QualityReport, QueryFilter, QueryResult, RawArtifactRecord,
    SearchHit, SearchResult, SourceCheckItem, SourceCompletenessFamilyRow, SourceFamilySummary,
    SourceFormat, SourceWatermarkInput, SourceWatermarkRecord, SourcesCheckReport,
    SourcesCompletenessReport, SourcesFreshnessReport, StatisticalActivityInput,
    ValidationCheckInput, ValidationCheckRecord, assert_no_bnba_or_secret, canonical_series_key,
};
pub use calendar::{
    CalendarQuery, CalendarReport, EnrichedCalendarEvent, LinkedInsightRef, PortalRoleMeta,
    load_calendar_events, normalize_role_id, portal_roles_catalog, query_calendar,
    role_display_label,
};
pub use calm::{
    CalmControlView, CalmFlowStepView, CalmFlowView, CalmModelView, CalmNodeView,
    CalmPortalReport, CalmRelationshipView, CalmTimelineMomentView, load_calm_portal_report,
    resolve_calm_diagram_svg,
};
pub use catalog::{
    EditorialCatalogDocument, EditorialCatalogEntryDoc, FlagshipPortalLink,
    HomeRoleChartConfig, linked_insights_from_catalog, load_editorial_catalog,
    related_portal_link_from_catalog,
};
pub use policy_brief::{
    EvidenceChartLink, ExecutiveBluf, HumanSignalCard, PlainGlossaryItem, PolicyBriefReport,
    PolicyDeckSlide, PolicyPrescription, PolicyRoleFilter, TheoryOfChangeChain,
    load_policy_brief_report,
};
pub use roadmap::{
    EnrichedTodoItem, ExecutorFilter, ExecutorKind, RoadmapDocument, RoadmapItem, TodoQuery,
    TodoReport, load_roadmap, mask_items, query_todos,
};
pub use store::CentralStore;
pub use taxonomy::{
    LabeledOption, PortalTaxonomies, calendar_category_label, canonical_taxonomies,
    verdict_display_label,
};
pub use timeline::{TimelineItem, TimelineQuery, TimelineReport, query_timeline};
pub use welfare::{
    EnclaveYearPoint, FinancingSummary, GuardrailYearPoint, IndeksDesaKalbarRow,
    KecamatanIdmPoint, NamedMetricBar, PbjtCompareRow, PovertyYearPoint, QuarterlyEnclavePoint,
    SimpleYearPoint, WELFARE_SNAPSHOT_REL, WalletYearPoint, WelfareDashboardReport,
    WelfareHeadlineVerdict, WelfareMeterCard, WelfareMeterMetric, WelfareMethodTrap,
    WelfareRoadmapGap, load_welfare_dashboard_report,
};

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use serde_json::json;

    #[test]
    fn privacy_guard_blocks_bnba_and_secrets() {
        let pii = json!({ "nik": "6102010101010001", "desa": "Sejegi" });
        let err = assert_no_bnba_or_secret(&pii, "test").unwrap_err();
        assert_eq!(err.exit_code(), EXIT_POLICY_OR_GATE_BLOCKED);

        let token = json!({ "note": "ghp_abcdefghijklmnopqrstuvwxyz123456" });
        let err2 = assert_no_bnba_or_secret(&token, "test").unwrap_err();
        assert_eq!(err2.exit_code(), EXIT_POLICY_OR_GATE_BLOCKED);

        let safe = json!({ "iddesa": "6104020001", "kbli": "47", "usaha": 42 });
        assert!(assert_no_bnba_or_secret(&safe, "test").is_ok());
    }

    #[test]
    fn canonical_series_key_is_deterministic_across_json_key_order() {
        let k1 = canonical_series_key(
            "bps.tpt",
            "6104",
            "2025",
            &json!({ "a": 1, "b": { "y": "x", "z": "w" } }),
        );
        let k2 = canonical_series_key(
            "bps.tpt",
            "6104",
            "2025",
            &json!({ "b": { "z": "w", "y": "x" }, "a": 1 }),
        );
        assert_eq!(k1, k2);
        let k3 = canonical_series_key("bps.tpt", "6104", "2024", &json!({ "a": 1 }));
        assert_ne!(k1, k3);
    }

    #[tokio::test]
    async fn dry_run_csv_and_snapshot_ingestors_work_without_database() {
        let tmp = std::env::temp_dir().join(format!("sin_dry_{}.csv", uuid::Uuid::new_v4()));
        std::fs::write(
            &tmp,
            "tahun;iddesa;komoditas;produksi_ton\n2025;6104020001;Padi;124,5\n2026;6104020001;Padi;138,2\n",
        )
        .unwrap();

        let dry = ingest::ingest_file(
            None,
            &FileIngestRequest {
                path: tmp.to_string_lossy().to_string(),
                format: None,
                activity_id: "act-desa-padi".into(),
                activity_name: "Pendataan Produksi Padi Desa Cantik".into(),
                collector_entity_id: "desa-6102-pemdes".into(),
                tier: GovernanceTier::Desa,
                ref_area_code: "6104020001".into(),
                indicator_prefix: "desa.padi".into(),
                default_unit: "ton".into(),
                executor_mode: "hybrid".into(),
                dry_run: true,
            },
        )
        .await
        .unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert!(dry.dry_run);
        assert_eq!(dry.observations_parsed, 2);
        assert!(dry.run_id.is_none());

        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let snap = ingest::ingest_mempawah_snapshot(
            None,
            repo_root,
            "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/snapshot-makro-sektoral.json",
            true,
        )
        .await
        .unwrap();
        assert!(snap.dry_run);
        assert!(snap.observations_parsed >= 1000);
        assert!(snap.validation_checks.len() >= 5);
        assert_eq!(snap.collector_entity_id, "kab-6102-bps");
    }

    #[tokio::test]
    async fn handles_bank_oneda_csv_quirks_and_djpk_spreadsheetml_natively() {
        assert_eq!(
            ingest::parse_flexible_number("Rp154.472.790.336"),
            Some(154_472_790_336.0)
        );
        assert_eq!(
            ingest::parse_flexible_number("856,77 M"),
            Some(856_770_000_000.0)
        );
        assert_eq!(ingest::parse_flexible_number("1.234,56"), Some(1234.56));
        assert_eq!(
            ingest::normalize_bank_oneda_header("nama__kecamatan"),
            "nama_kecamatan"
        );
        assert_eq!(
            ingest::normalize_bank_oneda_header("relisasi"),
            "realisasi"
        );

        let bpkad_csv = "kode_provinsi;kode_bps_kabupaten;tahun;pendapatan_daerah;anggaran;relisasi;satuan\n\
            61;6104;2022;PAD;Rp126.087.706.872;Rp154.472.790.336;rupiah\n\
            ;;;;;;\n\
            ;;;;;;\n";
        let tmp = std::env::temp_dir().join(format!("sin_bpkad_{}.csv", uuid::Uuid::new_v4()));
        std::fs::write(&tmp, bpkad_csv).unwrap();
        let report = ingest::ingest_file(
            None,
            &FileIngestRequest {
                path: tmp.to_string_lossy().to_string(),
                format: None,
                activity_id: "act-bpkad-test".into(),
                activity_name: "Uji CSV BPKAD Bank Oneda".into(),
                collector_entity_id: "kab-6102-opd-produsen-data".into(),
                tier: GovernanceTier::Opd,
                ref_area_code: "6104".into(),
                indicator_prefix: "bpkad.apbd".into(),
                default_unit: "rupiah".into(),
                executor_mode: "agent_only".into(),
                dry_run: true,
            },
        )
        .await
        .unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(report.observations_parsed, 1);
        assert_eq!(report.observations_rejected, 0);
        assert_eq!(
            report.validation_checks[0].detail["ghost_empty_rows_filtered"],
            json!(2)
        );

        let djpk_xml = br#"<?xml version="1.0" encoding="UTF-8"?><Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"><Worksheet><Table>
            <Row><Cell><Data>Akun</Data></Cell><Cell><Data>Anggaran</Data></Cell><Cell><Data>Realisasi</Data></Cell><Cell><Data>Persentase</Data></Cell></Row>
            <Row><Cell><Data> Belanja Pegawai</Data></Cell><Cell><Data>483537827397</Data></Cell><Cell><Data>464156484306.5</Data></Cell><Cell><Data>95.99</Data></Cell></Row>
            <Row><Cell><Data> Belanja Pegawai</Data></Cell><Cell><Data>483537827397</Data></Cell><Cell><Data>464156484306.5</Data></Cell><Cell><Data>95.99</Data></Cell></Row>
            <Row><Cell><Data>DANA DESA</Data></Cell><Cell><Data>61,54 M</Data></Cell><Cell><Data>49,47 M</Data></Cell><Cell><Data>80.39</Data></Cell></Row>
        </Table></Worksheet></Workbook>"#;
        let obs = ingest::parse_djpk_spreadsheetml(
            djpk_xml,
            "https://djpk.kemenkeu.go.id/portal/csv_apbd?tahun=2025&provinsi=14&pemda=05",
            "djpk.apbd",
            "APBD Mempawah",
            "6104",
            GovernanceTier::Kabkot,
            "rupiah",
        );
        assert_eq!(obs.len(), 2);
        assert_eq!(obs[0].time_period, "2025");
        assert_eq!(obs[0].obs_status.as_deref(), Some("final"));
        assert_eq!(obs[1].obs_value, Some(49_470_000_000.0));
    }

    #[test]
    fn data_diversity_audit_surfaces_real_gaps_cleanly() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let rep = analyze_data_diversity(repo_root, DiversityFocus::All, None).unwrap();
        assert_eq!(rep.dimensions.len(), 7);
        assert!(rep.overall_readiness_pct > 0.0 && rep.overall_readiness_pct <= 100.0);
        assert!(!rep.underutilized_gaps.is_empty());
        let rpjmd = rep.rpjmd.unwrap();
        assert_eq!(rpjmd.total_indicators, 26);
        assert_eq!(rpjmd.with_verified_snapshot_data, 10);
        assert_eq!(rpjmd.missing_snapshot_data_count, 16);
        assert!(rpjmd.stale_before_2025.is_empty());
        let opd = rep.opd.unwrap();
        assert_eq!(opd.total_opds, 23);
        assert_eq!(opd.schema_profiled_opds, 23);
        assert_eq!(opd.lk01_missing_opds.len(), 4);
        let desa = rep.desa.unwrap();
        assert_eq!(desa.total_desa_kelurahan, 67);
        assert_eq!(desa.crosswalk_matched, 67);
        assert_eq!(desa.villages_baseline_profiled, 67);
        assert_eq!(desa.kecamatan_profiled, 9);
        assert_eq!(desa.desa_cantik_profiled, 4);
        let channels = rep.source_channels.unwrap();
        let active_ch = channels.iter().filter(|c| c.items_available > 0).count();
        assert_eq!(active_ch, 8);
    }

    #[tokio::test]
    async fn dry_run_dssd_and_smart_bank_oneda_parser_unpivots_and_blocks_pii() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let dssd = ingest::ingest_dssd_catalog(None, repo_root, true, true)
            .await
            .unwrap();
        assert!(dssd.dry_run);
        assert!(dssd.observations_parsed >= 9000);

        // Wide multi-year CSV with semicolon & historical Siantan alias -> unpivoted + canonical Wilkerstat geo 6104080
        let wide_csv = b"nama_kecamatan;indikator;2024;2025\nKec. Siantan;Usaha Aktif;120;145\n";
        let (obs, _rej, meta) = parse_tabular_bytes_smart(
            wide_csv,
            "ckan.test.wide",
            "Uji Wide Bank Oneda",
            "6104",
            GovernanceTier::Opd,
            "unit",
            "2025",
            &serde_json::Map::new(),
            &serde_json::Map::new(),
        )
        .unwrap();
        assert_eq!(obs.len(), 2);
        assert_eq!(obs[0].ref_area_code, "6104080");
        assert_eq!(obs[0].ref_area_tier, GovernanceTier::Kecamatan);
        assert_eq!(obs[0].time_period, "2024");
        assert_eq!(obs[1].time_period, "2025");
        assert_eq!(meta["unpivoted_year_cols"], json!(2));

        // Strict EA-02 PII header blocker
        let pii_csv = b"nik;nama_lengkap;desa;bantuan\n6102010101010001;Budi;Sejegi;500000\n";
        let blocked = parse_tabular_bytes_smart(
            pii_csv,
            "ckan.test.pii",
            "Uji PII",
            "6104",
            GovernanceTier::Opd,
            "rupiah",
            "2025",
            &serde_json::Map::new(),
            &serde_json::Map::new(),
        )
        .unwrap_err();
        assert_eq!(blocked.exit_code(), EXIT_POLICY_OR_GATE_BLOCKED);
    }

    #[tokio::test]
    async fn dry_run_core_documents_fts_manifest_parses_pdfs_and_markdown() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let rep = ingest::ingest_core_documents(None, repo_root, true)
            .await
            .unwrap();
        assert!(rep.dry_run);
        assert_eq!(rep.source_format, "docs_batch");
        assert!(rep.documents_stored >= 15);
        assert!(rep.chunks_stored >= 50);
    }

    #[tokio::test]
    async fn postgres_v2_bitemporal_geo_fulltext_graph_and_trace_end_to_end() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL").or_else(|_| std::env::var("DATABASE_URL"))
        else {
            eprintln!(
                "SKIP postgres_v2_bitemporal_geo_fulltext_graph_and_trace_end_to_end: set TEST_DATABASE_URL or DATABASE_URL (postgres://...) to run live PostgreSQL v2 tests"
            );
            return;
        };
        if !(url.starts_with("postgres://") || url.starts_with("postgresql://")) {
            return;
        }

        let store = CentralStore::connect(&url).await.unwrap();
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();

        // 1. Seed temporal geo hierarchy from official Wilkerstat 2026_1 (1 prov + 1 kab + 9 kec + 67 desa = 78)
        let geo_count = store.seed_mempawah_geo_units(repo_root).await.unwrap();
        assert_eq!(geo_count, 78);
        let kecs = store
            .list_geo_units(Some("geo-6104"), Some(GovernanceTier::Kecamatan), 50)
            .await
            .unwrap();
        assert_eq!(kecs.len(), 9);
        let desas = store
            .list_geo_units(None, Some(GovernanceTier::Desa), 100)
            .await
            .unwrap();
        assert_eq!(desas.len(), 67);

        // 2. Bitemporal + Idempotent observation upsert + RSE/CI uncertainty
        let unique_ind = format!("desa.padi.{}", uuid::Uuid::new_v4().simple());
        store
            .upsert_actor(&ActorRecord {
                entity_id: "desa-6102-pemdes".into(),
                display_name: "Pemerintah Desa Sejegi".into(),
                tier: "desa".into(),
                role: "produsen_data_desa".into(),
            })
            .await
            .unwrap();
        store
            .upsert_activity(&StatisticalActivityInput {
                activity_id: format!("act-{unique_ind}"),
                name: "Uji Bitemporal Desa".into(),
                collector_entity_id: "desa-6102-pemdes".into(),
                tier: GovernanceTier::Desa,
                romantik_code: None,
                arc_schedule: None,
                gsbpm_scope: "4.Collect -> 5.Process".into(),
            })
            .await
            .unwrap();
        let real_sha = ingest::sha256_bytes(unique_ind.as_bytes());
        let art = store
            .register_raw_artifact(
                &format!("act-{unique_ind}"),
                "desa-6102-pemdes",
                GovernanceTier::Desa,
                SourceFormat::Csv,
                "test://padi.csv",
                &real_sha,
                128,
                "2026-12-05",
                DataClassification::Terbuka,
                &json!({ "source": "unit_test" }),
            )
            .await
            .unwrap();
        // Re-registering identical (activity, sha256) reuses same Bronze artifact_id!
        let art_dup = store
            .register_raw_artifact(
                &format!("act-{unique_ind}"),
                "desa-6102-pemdes",
                GovernanceTier::Desa,
                SourceFormat::Csv,
                "test://padi.csv",
                &real_sha,
                128,
                "2026-12-05",
                DataClassification::Terbuka,
                &json!({ "source": "unit_test" }),
            )
            .await
            .unwrap();
        assert_eq!(art.artifact_id, art_dup.artifact_id);

        let run1 = store
            .start_ingestion_run(&art.artifact_id, "hybrid", "test", None, None)
            .await
            .unwrap();
        let obs_v1 = ObservationInput {
            indicator_id: unique_ind.clone(),
            indicator_name: "Produksi Padi Desa Sejegi".into(),
            ref_area_code: "6104100001".into(),
            ref_area_tier: GovernanceTier::Desa,
            time_period: "2026".into(),
            obs_value: Some(124.5),
            obs_value_text: None,
            unit: "ton".into(),
            obs_status: Some("provisional".into()),
            rse_pct: Some(12.4),
            ci_lower: Some(110.0),
            ci_upper: Some(139.0),
            sample_n: Some(45),
            reliability_grade: Some("A".into()),
            dimensions: json!({ "komoditas": "Padi" }),
            attributes: json!({ "metode": "ubinan" }),
        };

        let s1 = store
            .upsert_observations_bitemporal(&run1.run_id, &[obs_v1.clone()])
            .await
            .unwrap();
        assert_eq!(s1.inserted, 1);
        assert_eq!(s1.revised, 0);

        // Idempotent re-ingest of identical value -> 0 inserted, 0 revised, 1 unchanged!
        let s_dup = store
            .upsert_observations_bitemporal(&run1.run_id, &[obs_v1.clone()])
            .await
            .unwrap();
        assert_eq!(s_dup.inserted, 0);
        assert_eq!(s_dup.revised, 0);
        assert_eq!(s_dup.unchanged, 1);

        // Snapshot timestamp BEFORE revision for bitemporal AS OF time-travel test
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        let ts_before_revision = chrono::Utc::now().to_rfc3339();
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;

        // Revised (audited) observation -> closes v1 and creates revision_no = 2
        let mut obs_v2 = obs_v1.clone();
        obs_v2.obs_value = Some(131.8);
        obs_v2.obs_status = Some("audited".into());
        let s2 = store
            .upsert_observations_bitemporal(&run1.run_id, &[obs_v2])
            .await
            .unwrap();
        assert_eq!(s2.inserted, 0);
        assert_eq!(s2.revised, 1);

        // Current query returns ONLY v2 (131.8, audited, revision_no = 2) with JSONB @> GIN filter
        let cur = store
            .query_observations(&QueryFilter {
                indicator_id: Some(unique_ind.clone()),
                dimension_filter: Some(json!({ "komoditas": "Padi" })),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(cur.count, 1);
        assert_eq!(cur.observations[0].obs_value, Some(131.8));
        assert_eq!(cur.observations[0].obs_status, "audited");
        assert_eq!(cur.observations[0].revision_no, 2);
        assert_eq!(cur.observations[0].rse_pct, Some(12.4));
        assert_eq!(cur.observations[0].reliability_grade.as_deref(), Some("A"));

        // Bitemporal AS OF query returns historical v1 (124.5, provisional, revision_no = 1)!
        let past = store
            .query_observations(&QueryFilter {
                indicator_id: Some(unique_ind.clone()),
                as_of: Some(ts_before_revision),
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(past.count, 1);
        assert_eq!(past.observations[0].obs_value, Some(124.5));
        assert_eq!(past.observations[0].obs_status, "provisional");
        assert_eq!(past.observations[0].revision_no, 1);

        // History query returns BOTH revisions (v2 and v1)
        let hist = store
            .query_observations(&QueryFilter {
                indicator_id: Some(unique_ind.clone()),
                include_history: true,
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(hist.count, 2);

        // 3. Knowledge document + Full-Text Search (tsvector + GIN)
        let doc_rec = store
            .store_knowledge_document(
                &KnowledgeDocumentInput {
                    artifact_id: art.artifact_id.clone(),
                    collector_entity_id: "desa-6102-pemdes".into(),
                    title: "Perda RPJMD Mempawah Ketahanan Pangan".into(),
                    doc_type: "perda".into(),
                    tier: GovernanceTier::Kabkot,
                    ref_area_code: Some("6104".into()),
                    published_date: Some("2025-05-01".into()),
                    classification: DataClassification::Terbuka,
                    source_uri: "docs/perda-rpjmd.pdf".into(),
                    sha256: art.sha256.clone(),
                    metadata: json!({ "pages": 1 }),
                },
                &[DocumentChunkInput {
                    chunk_index: 0,
                    page_number: Some(1),
                    section_heading: Some("Bab III Ketahanan Pangan".into()),
                    content: "Peningkatan produktivitas padi sawah irigasi dan kesejahteraan petani mikro di Kabupaten Mempawah.".into(),
                    metadata: json!({}),
                }],
            )
            .await
            .unwrap();
        assert_eq!(doc_rec.chunks_stored, 1);

        let search = store
            .search_knowledge("produktivitas padi Mempawah", None, 10)
            .await
            .unwrap();
        assert!(search.count >= 1);
        assert_eq!(search.hits[0].hit_type, "document_chunk");

        // 4. Lightweight Cross-Entity Property Graph (`entity_links`)
        let link = store
            .upsert_entity_link(&EntityLinkInput {
                source_type: "subkegiatan".into(),
                source_id: format!("apbd-padi-{unique_ind}"),
                relation_type: "funds_indicator".into(),
                target_type: "indicator".into(),
                target_id: unique_ind.clone(),
                weight: Some(0.85),
                valid_from: Some("2026-01-01".into()),
                valid_to: None,
                evidence_label: "dokumen-lokal".into(),
                source_ref: Some("dssd-sipd".into()),
                metadata: json!({ "opd": "distan-kpkp" }),
            })
            .await
            .unwrap();
        assert_eq!(link.relation_type, "funds_indicator");

        let graph = store
            .query_entity_graph(Some(&format!("indicator:{unique_ind}")), Some("funds_indicator"), 20)
            .await
            .unwrap();
        assert_eq!(graph.count, 1);
        assert_eq!(graph.links[0].source_type, "subkegiatan");

        // 5. Provenance trace still works end-to-end
        let trace = store.trace_observation(&s2.obs_ids[0]).await.unwrap();
        assert_eq!(trace.collector_entity_id, "desa-6102-pemdes");
        assert_eq!(trace.observation.revision_no, 2);

        // 6. Source watermark + Official codelists seed + DB health + 15-point sanity check (incl. NO DUMMY, EA-02, portability, watermarks)
        let _wm = store
            .upsert_source_watermark(&SourceWatermarkInput {
                source_key: format!("test:source:{unique_ind}"),
                source_family: "unit_test".into(),
                source_name: "Uji Watermark".into(),
                source_uri: "test://watermark.csv".into(),
                collector_entity_id: "desa-6102-pemdes".into(),
                tier: GovernanceTier::Desa,
                check_method: "file_sha256".into(),
                upstream_last_modified: Some("2026-12-05T00:00:00Z".into()),
                upstream_etag: Some("\"etag-v1\"".into()),
                content_sha256: Some(real_sha.clone()),
                latest_data_period: Some("2026".into()),
                records_count: 1,
                check_status: "updated".into(),
                changed: true,
                ingested: true,
                last_error: None,
                metadata: json!({}),
            })
            .await
            .unwrap();
        let fresh = store.sources_freshness_report(None, None, 50).await.unwrap();
        assert!(fresh.total_sources >= 1);

        let cl_count = store.seed_official_codelists(repo_root).await.unwrap();
        assert!(cl_count >= 50);
        let health = store.db_health_report().await.unwrap();
        assert_eq!(health.tables_present, EXPECTED_V2_TABLES.len());
        assert_eq!(health.required_indexes_present, REQUIRED_V2_INDEXES.len());
        assert_eq!(health.status, "healthy");

        let sanity = store.db_sanity_check().await.unwrap();
        assert_eq!(sanity.checks_total, 16);
        assert!(sanity.no_dummy_verified);
        assert!(sanity.privacy_clean);
        assert!(sanity.portable_clean);
        assert_eq!(sanity.checks_failed_critical, 0);

        let preview = store.db_tables_preview(3).await.unwrap();
        assert_eq!(preview.total_tables, EXPECTED_V2_TABLES.len());
    }

    #[test]
    fn roadmap_splits_human_agent_and_hybrid_cleanly() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let human = query_todos(
            repo_root,
            &TodoQuery {
                executor: ExecutorFilter::HumanOnly,
                ready_only: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(human.matched_count > 0);
        assert!(
            human
                .items
                .iter()
                .all(|i| i.executor == ExecutorKind::HumanOnly && i.is_ready)
        );

        let agent = query_todos(
            repo_root,
            &TodoQuery {
                executor: ExecutorFilter::AgentOnly,
                ready_only: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(agent.matched_count > 0);
        assert!(
            agent
                .items
                .iter()
                .all(|i| i.executor == ExecutorKind::AgentOnly && i.is_ready)
        );
    }
}
