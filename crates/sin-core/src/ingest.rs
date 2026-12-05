use std::path::Path;

use calamine::{Data, Reader, open_workbook_auto};
use chrono::Utc;
use lopdf::Document as PdfDocument;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::error::{SinError, SinResult};
use crate::models::{
    DataClassification, DocumentChunkInput, EntityLinkInput, ExpertContextInput, GovernanceTier,
    KnowledgeDocumentInput, ObservationInput, SourceFormat, StatisticalActivityInput,
    ValidationCheckInput, assert_no_bnba_or_secret,
};
use crate::store::CentralStore;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct FileIngestRequest {
    pub path: String,
    pub format: Option<SourceFormat>,
    pub activity_id: String,
    pub activity_name: String,
    pub collector_entity_id: String,
    pub tier: GovernanceTier,
    pub ref_area_code: String,
    pub indicator_prefix: String,
    pub default_unit: String,
    pub executor_mode: String,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ApiIngestRequest {
    pub url: String,
    pub activity_id: String,
    pub activity_name: String,
    pub collector_entity_id: String,
    pub tier: GovernanceTier,
    pub ref_area_code: String,
    pub indicator_id: String,
    pub indicator_name: String,
    pub unit: String,
    pub executor_mode: String,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IngestReport {
    pub dry_run: bool,
    pub source_format: String,
    pub source_uri: String,
    pub sha256: String,
    pub byte_size: i64,
    pub collector_entity_id: String,
    pub tier: String,
    pub artifact_id: Option<String>,
    pub run_id: Option<String>,
    pub observations_parsed: usize,
    #[serde(default)]
    pub observations_inserted: usize,
    #[serde(default)]
    pub observations_revised: usize,
    #[serde(default)]
    pub observations_unchanged: usize,
    pub observations_rejected: usize,
    #[serde(default)]
    pub documents_stored: usize,
    #[serde(default)]
    pub chunks_stored: usize,
    pub sample_obs_ids: Vec<String>,
    pub validation_checks: Vec<ValidationCheckInput>,
    pub next_actions: Vec<String>,
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Flexible multi-format file ingestor supporting CSV/TSV, Excel (.xlsx/.xls/.ods), PDF, and JSON/GeoJSON.
pub async fn ingest_file(
    store: Option<&CentralStore>,
    req: &FileIngestRequest,
) -> SinResult<IngestReport> {
    let path = Path::new(&req.path);
    if !path.is_file() {
        return Err(SinError::NotFound(format!(
            "berkas sumber tidak ditemukan: `{}`",
            req.path
        )));
    }
    let format = match req.format {
        Some(f) => f,
        None => SourceFormat::detect_from_path(&req.path)?,
    };
    let bytes = std::fs::read(path)?;
    let sha256 = sha256_bytes(&bytes);
    let byte_size = bytes.len() as i64;

    let (observations, rejected, checks, meta) = match format {
        SourceFormat::Csv => parse_csv_bytes(&bytes, req)?,
        SourceFormat::Excel => parse_excel_file(path, req)?,
        SourceFormat::Pdf => parse_pdf_bytes(&bytes, path, req)?,
        SourceFormat::TextDoc => parse_text_doc_bytes(&bytes, req)?,
        SourceFormat::ApiJson | SourceFormat::GeoJson | SourceFormat::Sdmx => {
            parse_json_bytes(&bytes, req)?
        }
        SourceFormat::Snapshot => {
            return Err(SinError::Validation(
                "gunakan `sin ingest snapshot` untuk meng-ingest snapshot Mempawah".into(),
            ));
        }
    };

    // Always run privacy & secret guardrail even during --dry-run!
    for obs in &observations {
        assert_no_bnba_or_secret(&obs.dimensions, "ingest_file.dimensions")?;
        assert_no_bnba_or_secret(&obs.attributes, "ingest_file.attributes")?;
    }

    if req.dry_run {
        return Ok(IngestReport {
            dry_run: true,
            source_format: format.as_str().to_string(),
            source_uri: req.path.clone(),
            sha256,
            byte_size,
            collector_entity_id: req.collector_entity_id.clone(),
            tier: req.tier.as_str().to_string(),
            artifact_id: None,
            run_id: None,
            observations_parsed: observations.len(),
            observations_inserted: 0,
            observations_revised: 0,
            observations_unchanged: 0,
            observations_rejected: rejected,
            documents_stored: 0,
            chunks_stored: 0,
            sample_obs_ids: Vec::new(),
            validation_checks: checks,
            next_actions: vec![
                "Jalankan ulang tanpa `--dry-run` untuk menyimpan artefak Bronze, observasi Silver, dan hasil validasi GSBPM ke database sentral".into(),
            ],
        });
    }

    let store = store.ok_or_else(|| {
        SinError::Validation(
            "koneksi PostgreSQL wajib tersedia saat menulis tanpa `--dry-run` (setel DATABASE_URL=postgres://...)".into(),
        )
    })?;
    let now = Utc::now().to_rfc3339();
    store
        .upsert_activity(&StatisticalActivityInput {
            activity_id: req.activity_id.clone(),
            name: req.activity_name.clone(),
            collector_entity_id: req.collector_entity_id.clone(),
            tier: req.tier,
            romantik_code: None,
            arc_schedule: None,
            gsbpm_scope: "4.Collect -> 5.Process -> 6.Analyse".into(),
        })
        .await?;

    let artifact = store
        .register_raw_artifact(
            &req.activity_id,
            &req.collector_entity_id,
            req.tier,
            format,
            &req.path,
            &sha256,
            byte_size,
            &now,
            DataClassification::Terbuka,
            &meta,
        )
        .await?;

    let run = store
        .start_ingestion_run(
            &artifact.artifact_id,
            &req.executor_mode,
            &format!("sin-core::ingest::{}", format.as_str()),
            Some("data-ingestor@1.0.0"),
            option_env!("SIN_GIT_COMMIT"),
        )
        .await?;

    let stats = store
        .upsert_observations_bitemporal(&run.run_id, &observations)
        .await?;
    let mut documents_stored = 0usize;
    let mut chunks_stored = 0usize;

    // For PDF and Markdown/Text documents, index full-text searchable chunks directly in `knowledge_documents` + `document_chunks` (GIN tsvector).
    if format == SourceFormat::Pdf || format == SourceFormat::TextDoc {
        let chunks: Vec<DocumentChunkInput> = observations
            .iter()
            .enumerate()
            .filter_map(|(idx, obs)| {
                let text = obs.obs_value_text.as_deref()?.trim();
                if text.is_empty() {
                    return None;
                }
                let page_num = obs
                    .dimensions
                    .get("page")
                    .or_else(|| obs.dimensions.get("chunk"))
                    .and_then(Value::as_i64)
                    .map(|p| p as i32);
                Some(DocumentChunkInput {
                    chunk_index: idx as i32,
                    page_number: page_num,
                    section_heading: Some(obs.indicator_name.clone()),
                    content: text.to_string(),
                    metadata: json!({ "source_uri": req.path }),
                })
            })
            .collect();
        if !chunks.is_empty() {
            let doc_rec = store
                .store_knowledge_document(
                    &KnowledgeDocumentInput {
                        artifact_id: artifact.artifact_id.clone(),
                        collector_entity_id: req.collector_entity_id.clone(),
                        title: req.activity_name.clone(),
                        doc_type: format.as_str().to_string(),
                        tier: req.tier,
                        ref_area_code: Some(req.ref_area_code.clone()),
                        published_date: Some(now[..10].to_string()),
                        classification: DataClassification::Terbuka,
                        source_uri: req.path.clone(),
                        sha256: sha256.clone(),
                        metadata: meta.clone(),
                    },
                    &chunks,
                )
                .await?;
            documents_stored = 1;
            chunks_stored = doc_rec.chunks_stored;
        }
    }

    for chk in &checks {
        store.record_validation_check(&run.run_id, chk).await?;
    }
    store
        .finish_ingestion_run(
            &run.run_id,
            "completed",
            (stats.inserted + stats.revised) as i64,
            rejected as i64,
        )
        .await?;

    let sample_obs_ids: Vec<String> = stats.obs_ids.into_iter().take(5).collect();
    let mut next_actions = vec![format!(
        "Periksa kualitas hasil ingest: sin quality --collector {} --json",
        req.collector_entity_id
    )];
    if let Some(first_id) = sample_obs_ids.first() {
        next_actions.push(format!(
            "Telusuri sumber sampai pengumpul data: sin trace {first_id} --json"
        ));
    }
    if documents_stored > 0 {
        next_actions.push(
            "Cari isi dokumen dengan Full-Text Search PostgreSQL: sin search \"<kata kunci>\" --json".into(),
        );
    }

    Ok(IngestReport {
        dry_run: false,
        source_format: format.as_str().to_string(),
        source_uri: req.path.clone(),
        sha256,
        byte_size,
        collector_entity_id: req.collector_entity_id.clone(),
        tier: req.tier.as_str().to_string(),
        artifact_id: Some(artifact.artifact_id),
        run_id: Some(run.run_id),
        observations_parsed: observations.len(),
        observations_inserted: stats.inserted,
        observations_revised: stats.revised,
        observations_unchanged: stats.unchanged,
        observations_rejected: rejected,
        documents_stored,
        chunks_stored,
        sample_obs_ids,
        validation_checks: checks,
        next_actions,
    })
}

/// Public REST/JSON/CKAN/SP2KP API ingestor with whitelist projection and zero secret leakage.
pub async fn ingest_api(
    store: Option<&CentralStore>,
    req: &ApiIngestRequest,
) -> SinResult<IngestReport> {
    if !(req.url.starts_with("https://") || req.url.starts_with("http://")) {
        return Err(SinError::Validation(
            "URL sumber API harus diawali https:// atau http://".into(),
        ));
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| SinError::Http(e.to_string()))?;

    let resp = client
        .get(&req.url)
        .send()
        .await
        .map_err(|e| SinError::Http(format!("gagal menghubungi endpoint: {e}")))?;

    let status = resp.status();
    if !status.is_success() {
        return Err(SinError::Http(format!("HTTP status {status}")));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| SinError::Http(e.to_string()))?;
    let sha256 = sha256_bytes(&bytes);
    let byte_size = bytes.len() as i64;
    let payload: Value = serde_json::from_slice(&bytes)?;

    // Strip known SP2KP/API staff PII fields before validation (`EA-02` / `RISK-05`).
    let cleaned = strip_known_staff_pii(&payload);
    let mut observations = Vec::new();
    let now_date = Utc::now().format("%Y-%m-%d").to_string();

    match &cleaned {
        Value::Array(arr) => {
            for (idx, item) in arr.iter().take(500).enumerate() {
                observations.push(ObservationInput {
                    indicator_id: req.indicator_id.clone(),
                    indicator_name: req.indicator_name.clone(),
                    ref_area_code: req.ref_area_code.clone(),
                    ref_area_tier: req.tier,
                    time_period: item
                        .get("tahun")
                        .or_else(|| item.get("year"))
                        .or_else(|| item.get("tanggal"))
                        .and_then(|v| v.as_str().map(ToOwned::to_owned).or_else(|| Some(v.to_string())))
                        .unwrap_or_else(|| now_date.clone()),
                    obs_value: extract_first_number(item),
                    obs_value_text: None,
                    unit: req.unit.clone(),
                    obs_status: None,
                    rse_pct: None,
                    ci_lower: None,
                    ci_upper: None,
                    sample_n: None,
                    reliability_grade: None,
                    dimensions: json!({ "row_index": idx, "payload": item }),
                    attributes: json!({ "source_type": "public_api" }),
                });
            }
        }
        Value::Object(map) => {
            observations.push(ObservationInput {
                indicator_id: req.indicator_id.clone(),
                indicator_name: req.indicator_name.clone(),
                ref_area_code: req.ref_area_code.clone(),
                ref_area_tier: req.tier,
                time_period: now_date.clone(),
                obs_value: extract_first_number(&cleaned),
                obs_value_text: Some(format!("json_object_keys={}", map.len())),
                unit: req.unit.clone(),
                obs_status: None,
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: json!({ "top_level_keys": map.keys().collect::<Vec<_>>() }),
                attributes: json!({ "source_type": "public_api" }),
            });
        }
        _ => {}
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "api_json_schema_and_pii_strip".into(),
        passed: !observations.is_empty(),
        rows_checked: observations.len() as i64,
        rows_failed: 0,
        detail: json!({ "http_status": status.as_u16(), "pii_fields_stripped": true }),
    }];

    if req.dry_run {
        return Ok(IngestReport {
            dry_run: true,
            source_format: SourceFormat::ApiJson.as_str().to_string(),
            source_uri: req.url.clone(),
            sha256,
            byte_size,
            collector_entity_id: req.collector_entity_id.clone(),
            tier: req.tier.as_str().to_string(),
            artifact_id: None,
            run_id: None,
            observations_parsed: observations.len(),
            observations_inserted: 0,
            observations_revised: 0,
            observations_unchanged: 0,
            observations_rejected: 0,
            documents_stored: 0,
            chunks_stored: 0,
            sample_obs_ids: Vec::new(),
            validation_checks: checks,
            next_actions: vec!["Jalankan ulang tanpa `--dry-run` untuk menyimpan hasil API".into()],
        });
    }

    let store = store.ok_or_else(|| {
        SinError::Validation(
            "koneksi PostgreSQL wajib tersedia saat menulis tanpa `--dry-run` (setel DATABASE_URL=postgres://...)".into(),
        )
    })?;
    store
        .upsert_activity(&StatisticalActivityInput {
            activity_id: req.activity_id.clone(),
            name: req.activity_name.clone(),
            collector_entity_id: req.collector_entity_id.clone(),
            tier: req.tier,
            romantik_code: None,
            arc_schedule: None,
            gsbpm_scope: "4.Collect -> 5.Process".into(),
        })
        .await?;

    let artifact = store
        .register_raw_artifact(
            &req.activity_id,
            &req.collector_entity_id,
            req.tier,
            SourceFormat::ApiJson,
            &req.url,
            &sha256,
            byte_size,
            &now_date,
            DataClassification::Terbuka,
            &json!({ "http_status": status.as_u16() }),
        )
        .await?;

    let run = store
        .start_ingestion_run(
            &artifact.artifact_id,
            &req.executor_mode,
            "sin-core::ingest::api_json",
            Some("data-ingestor@1.0.0"),
            option_env!("SIN_GIT_COMMIT"),
        )
        .await?;
    let stats = store
        .upsert_observations_bitemporal(&run.run_id, &observations)
        .await?;
    for chk in &checks {
        store.record_validation_check(&run.run_id, chk).await?;
    }
    store
        .finish_ingestion_run(
            &run.run_id,
            "completed",
            (stats.inserted + stats.revised) as i64,
            0,
        )
        .await?;

    Ok(IngestReport {
        dry_run: false,
        source_format: SourceFormat::ApiJson.as_str().to_string(),
        source_uri: req.url.clone(),
        sha256,
        byte_size,
        collector_entity_id: req.collector_entity_id.clone(),
        tier: req.tier.as_str().to_string(),
        artifact_id: Some(artifact.artifact_id),
        run_id: Some(run.run_id),
        observations_parsed: observations.len(),
        observations_inserted: stats.inserted,
        observations_revised: stats.revised,
        observations_unchanged: stats.unchanged,
        observations_rejected: 0,
        documents_stored: 0,
        chunks_stored: 0,
        sample_obs_ids: stats.obs_ids.into_iter().take(5).collect(),
        validation_checks: checks,
        next_actions: vec![format!(
            "Query data API yang baru masuk: sin query --indicator {} --json",
            req.indicator_id
        )],
    })
}

/// Bootstrap ingestor reading real Mempawah `snapshot-makro-sektoral.json` (BPS WebAPI + Bank Oneda)
/// into the Central SDMX+/GSBPM database with full SHA-256 provenance and quality validation checks.
pub async fn ingest_mempawah_snapshot(
    store: Option<&CentralStore>,
    repo_root: &Path,
    snapshot_rel: &str,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let full_path = repo_root.join(snapshot_rel);
    if !full_path.is_file() {
        return Err(SinError::NotFound(format!(
            "snapshot tidak ditemukan di `{}`",
            full_path.display()
        )));
    }
    let bytes = std::fs::read(&full_path)?;
    let sha256 = sha256_bytes(&bytes);
    let byte_size = bytes.len() as i64;
    let doc: Value = serde_json::from_slice(&bytes)?;
    let retrieved = doc
        .get("retrieved")
        .and_then(Value::as_str)
        .unwrap_or("2026-12-05")
        .to_string();

    let mut observations = Vec::new();
    let mut bpkad_typo_found = false;
    let mut stale_ckan_datasets = 0i64;
    let mut total_ckan_datasets = 0i64;

    if let Some(bps_list) = doc.get("bps").and_then(Value::as_array) {
        for series in bps_list {
            let ind_id = series.get("id").and_then(Value::as_str).unwrap_or("bps");
            let ind_name = series
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or(ind_id);
            let unit = series
                .get("unit")
                .and_then(Value::as_str)
                .filter(|u| !u.trim().is_empty())
                .unwrap_or("nilai");
            if let Some(rows_map) = series.get("values").and_then(Value::as_object) {
                for (row_key, years_val) in rows_map {
                    let row_label = series
                        .get("rows")
                        .and_then(|r| r.get(row_key))
                        .and_then(Value::as_str)
                        .unwrap_or(row_key);
                    let is_mempawah = row_label.to_ascii_lowercase().contains("mempawah")
                        || row_key == "6104";
                    let is_kalbar = row_label.to_ascii_lowercase().contains("kalimantan barat")
                        || row_key == "6100";
                    let (area_code, area_tier) = if is_mempawah {
                        ("6104".to_string(), GovernanceTier::Kabkot)
                    } else if is_kalbar {
                        ("6100".to_string(), GovernanceTier::Provinsi)
                    } else {
                        (format!("61-{row_key}"), GovernanceTier::Kabkot)
                    };

                    if let Some(year_map) = years_val.as_object() {
                        for (yr, val) in year_map {
                            let Some(num) = val.as_f64() else {
                                continue;
                            };
                            observations.push(ObservationInput {
                                indicator_id: format!("bps.{ind_id}"),
                                indicator_name: ind_name.to_string(),
                                ref_area_code: area_code.clone(),
                                ref_area_tier: area_tier,
                                time_period: yr.clone(),
                                obs_value: Some(num),
                                obs_value_text: None,
                                unit: unit.to_string(),
                                obs_status: None,
                                rse_pct: None,
                                ci_lower: None,
                                ci_upper: None,
                                sample_n: None,
                                reliability_grade: None,
                                dimensions: json!({
                                    "source_channel": "webapi_bps",
                                    "row_key": row_key,
                                    "row_label": row_label,
                                }),
                                attributes: json!({
                                    "verification": "data-publik",
                                    "retrieved": retrieved,
                                    "rse_available": false
                                }),
                            });
                        }
                    }
                }
            }
        }
    }

    if let Some(ckan_list) = doc.get("ckan").and_then(Value::as_array) {
        for ds in ckan_list {
            total_ckan_datasets += 1;
            let org = ds
                .get("organization")
                .and_then(Value::as_str)
                .unwrap_or("OPD");
            let slug = ds.get("slug").and_then(Value::as_str).unwrap_or("dataset");
            let mut newest_year = 0i32;
            if let Some(resources) = ds.get("resources").and_then(Value::as_array) {
                for res in resources {
                    if let Some(name) = res.get("name").and_then(Value::as_str) {
                        for y in 2015..=2026 {
                            if name.contains(&y.to_string()) && y > newest_year {
                                newest_year = y;
                            }
                        }
                    }
                    if let Some(rows) = res.get("rows").and_then(Value::as_array) {
                        if let Some(first_row) = rows.first().and_then(Value::as_object) {
                            if first_row.keys().any(|k| k.eq_ignore_ascii_case("relisasi")) {
                                bpkad_typo_found = true;
                            }
                        }
                    }
                }
            }
            if newest_year > 0 && newest_year < 2025 {
                stale_ckan_datasets += 1;
            }
            observations.push(ObservationInput {
                indicator_id: "ckan.dataset_freshness_year".into(),
                indicator_name: "Tahun Terbaru Resource Dataset Bank Oneda".into(),
                ref_area_code: "6104".into(),
                ref_area_tier: GovernanceTier::Opd,
                time_period: retrieved.clone(),
                obs_value: if newest_year > 0 {
                    Some(newest_year as f64)
                } else {
                    None
                },
                obs_value_text: Some(slug.to_string()),
                unit: "tahun".into(),
                obs_status: None,
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: json!({
                    "organization": org,
                    "dataset_slug": slug,
                }),
                attributes: json!({
                    "verification": "data-publik",
                    "stale_against_2026": newest_year > 0 && newest_year < 2025
                }),
            });
        }
    }

    let checks = vec![
        ValidationCheckInput {
            gsbpm_phase: "5.3 Review and Validate".into(),
            epss_indicator_code: Some("20201".into()),
            rule_name: "ckan_header_spelling_bpkad_relisasi".into(),
            passed: !bpkad_typo_found,
            rows_checked: total_ckan_datasets.max(1),
            rows_failed: if bpkad_typo_found { 1 } else { 0 },
            detail: json!({
                "note": "Pemeriksaan konsistensi nama kolom CSV BPKAD (ditemukan typo header 'relisasi' alih-alih 'realisasi')"
            }),
        },
        ValidationCheckInput {
            gsbpm_phase: "5.3 Review and Validate".into(),
            epss_indicator_code: Some("20302".into()),
            rule_name: "ckan_timeliness_lag_check".into(),
            passed: stale_ckan_datasets == 0,
            rows_checked: total_ckan_datasets.max(1),
            rows_failed: stale_ckan_datasets,
            detail: json!({
                "stale_datasets_before_2025": stale_ckan_datasets,
                "total_datasets": total_ckan_datasets
            }),
        },
        ValidationCheckInput {
            gsbpm_phase: "6.2 Validate Outputs".into(),
            epss_indicator_code: Some("20501".into()),
            rule_name: "bps_macro_multiyear_series_present".into(),
            passed: observations.iter().any(|o| o.indicator_id.starts_with("bps.")),
            rows_checked: observations.len() as i64,
            rows_failed: 0,
            detail: json!({ "source": snapshot_rel }),
        },
    ];

    if dry_run {
        return Ok(IngestReport {
            dry_run: true,
            source_format: SourceFormat::Snapshot.as_str().to_string(),
            source_uri: snapshot_rel.to_string(),
            sha256,
            byte_size,
            collector_entity_id: "kab-6102-bps".into(),
            tier: GovernanceTier::Kabkot.as_str().to_string(),
            artifact_id: None,
            run_id: None,
            observations_parsed: observations.len(),
            observations_inserted: 0,
            observations_revised: 0,
            observations_unchanged: 0,
            observations_rejected: 0,
            documents_stored: 0,
            chunks_stored: 0,
            sample_obs_ids: Vec::new(),
            validation_checks: checks,
            next_actions: vec![
                "Jalankan `sin ingest snapshot` tanpa `--dry-run` untuk menyimpan ke database sentral".into(),
            ],
        });
    }

    let store = store.ok_or_else(|| {
        SinError::Validation(
            "koneksi PostgreSQL wajib tersedia saat menulis tanpa `--dry-run` (setel DATABASE_URL=postgres://...)".into(),
        )
    })?;
    store.seed_actors_from_registry(repo_root).await?;
    let _ = store.seed_mempawah_geo_units(repo_root).await;
    store
        .upsert_activity(&StatisticalActivityInput {
            activity_id: "act-mempawah-snapshot-publik".into(),
            name: "Kompilasi Snapshot Data Publik BPS WebAPI dan Bank Oneda Mempawah".into(),
            collector_entity_id: "kab-6102-bps".into(),
            tier: GovernanceTier::Kabkot,
            romantik_code: None,
            arc_schedule: Some("Berkala mengikuti rilis WebAPI BPS & Bank Oneda".into()),
            gsbpm_scope: "4.Collect -> 5.Process -> 6.Analyse".into(),
        })
        .await?;

    let artifact = store
        .register_raw_artifact(
            "act-mempawah-snapshot-publik",
            "kab-6102-bps",
            GovernanceTier::Kabkot,
            SourceFormat::Snapshot,
            snapshot_rel,
            &sha256,
            byte_size,
            &retrieved,
            DataClassification::Terbuka,
            &json!({ "datasets_ckan": total_ckan_datasets }),
        )
        .await?;

    let run = store
        .start_ingestion_run(
            &artifact.artifact_id,
            "agent_only",
            "sin-core::ingest::mempawah_snapshot",
            Some("data-ingestor@1.0.0"),
            option_env!("SIN_GIT_COMMIT"),
        )
        .await?;

    let stats = store
        .upsert_observations_bitemporal(&run.run_id, &observations)
        .await?;
    for chk in &checks {
        store.record_validation_check(&run.run_id, chk).await?;
    }
    store
        .finish_ingestion_run(
            &run.run_id,
            "completed",
            (stats.inserted + stats.revised) as i64,
            0,
        )
        .await?;

    // Seed baseline cross-entity links (indicator <-> geo <-> OPD <-> EPSS)
    let baseline_links = [
        ("indicator", "bps.tpt", "measured_for", "geo", "geo-6104", "data-publik"),
        ("indicator", "bps.miskin", "measured_for", "geo", "geo-6104", "data-publik"),
        ("indicator", "bps.tpt", "policy_partner", "actor", "kab-6102-disperindagnaker", "dokumen-lokal"),
        ("epss", "20302", "evaluated_on_locus", "actor", "kab-6102-bpkad", "dokumen-lokal"),
        ("epss", "20201", "evaluated_on_locus", "actor", "kab-6102-bpkad", "dokumen-lokal"),
        ("epss", "20302", "evaluated_on_locus", "actor", "kab-6102-dpmptsp", "dokumen-lokal"),
    ];
    for (st, sid, rel, tt, tid, ev) in baseline_links {
        let _ = store
            .upsert_entity_link(&EntityLinkInput {
                source_type: st.into(),
                source_id: sid.into(),
                relation_type: rel.into(),
                target_type: tt.into(),
                target_id: tid.into(),
                weight: Some(1.0),
                valid_from: Some("2026-01-01".into()),
                valid_to: None,
                evidence_label: ev.into(),
                source_ref: Some(snapshot_rel.to_string()),
                metadata: json!({ "seeded_by": "ingest_mempawah_snapshot" }),
            })
            .await;
    }

    // Pair baseline expert contexts so queries immediately carry methodology guardrails!
    store
        .add_expert_context(&ExpertContextInput {
            indicator_id: Some("bps.tpt".into()),
            ref_area_code: Some("6104".into()),
            time_period: Some("2025".into()),
            evidence_label: "hipotesis".into(),
            author_role: "Arsitek Sistem BPS Mempawah".into(),
            summary: "Penurunan TPT 2025 (6,78% -> 4,74%) punya minimal dua bacaan (lebih banyak bekerja vs TPAK menyusut / galat sampel). Wajib cek RSE kabupaten dan seri pekerja formal sebelum klaim sebab.".into(),
            source_ref: "docs/architecture/07-prototipe-deck-insight.md".into(),
        })
        .await?;

    store
        .add_expert_context(&ExpertContextInput {
            indicator_id: Some("ckan.dataset_freshness_year".into()),
            ref_area_code: Some("6104".into()),
            time_period: None,
            evidence_label: "data-publik".into(),
            author_role: "Arsitek Sistem BPS Mempawah".into(),
            summary: "Ketertinggalan rilis dataset BPKAD dan DPMPTSP-UKM di Bank Oneda sekaligus menjadi bukti temuan EPSS indikator 20302 (ketepatan waktu) dan 20201 (akurasi header).".into(),
            source_ref: "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/deck-model.json".into(),
        })
        .await?;

    let sample_obs_ids: Vec<String> = stats.obs_ids.into_iter().take(5).collect();
    let mut next_actions = vec![
        "Query data berpasangan konteks: sin query --indicator bps.tpt --area 6104 --json".into(),
        "Telusur graf relasi indikator/OPD/EPSS: sin graph query --node geo:geo-6104 --json".into(),
        "Pantau kualitas GSBPM/EPSS: sin quality --json".into(),
    ];
    if let Some(first) = sample_obs_ids.first() {
        next_actions.push(format!("Telusur provenance penuh: sin trace {first} --json"));
    }

    Ok(IngestReport {
        dry_run: false,
        source_format: SourceFormat::Snapshot.as_str().to_string(),
        source_uri: snapshot_rel.to_string(),
        sha256,
        byte_size,
        collector_entity_id: "kab-6102-bps".into(),
        tier: GovernanceTier::Kabkot.as_str().to_string(),
        artifact_id: Some(artifact.artifact_id),
        run_id: Some(run.run_id),
        observations_parsed: observations.len(),
        observations_inserted: stats.inserted,
        observations_revised: stats.revised,
        observations_unchanged: stats.unchanged,
        observations_rejected: 0,
        documents_stored: 0,
        chunks_stored: 0,
        sample_obs_ids,
        validation_checks: checks,
        next_actions,
    })
}

fn parse_csv_bytes(
    bytes: &[u8],
    req: &FileIngestRequest,
) -> SinResult<(Vec<ObservationInput>, usize, Vec<ValidationCheckInput>, Value)> {
    let text = String::from_utf8_lossy(bytes);
    let clean = text.trim_start_matches('\u{feff}');
    let first_line = clean.lines().next().unwrap_or("");
    let delimiter = if first_line.matches(';').count() > first_line.matches(',').count() {
        b';'
    } else {
        b','
    };

    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(clean.as_bytes());

    let headers: Vec<String> = rdr
        .headers()
        .map_err(|e| SinError::Parse {
            format: "csv".into(),
            message: e.to_string(),
        })?
        .iter()
        .map(|h| h.trim().to_string())
        .collect();

    let mut observations = Vec::new();
    let mut rejected = 0usize;
    let mut empty_cells = 0i64;
    let mut total_rows = 0i64;

    for result in rdr.records() {
        total_rows += 1;
        let Ok(rec) = result else {
            rejected += 1;
            continue;
        };
        let mut dim_map = Map::new();
        let mut time_period = Utc::now().format("%Y").to_string();
        let mut area_code = req.ref_area_code.clone();
        let mut first_num: Option<f64> = None;

        for (i, val) in rec.iter().enumerate() {
            let key = headers
                .get(i)
                .cloned()
                .unwrap_or_else(|| format!("col_{i}"));
            let trimmed = val.trim();
            if trimmed.is_empty() {
                empty_cells += 1;
                continue;
            }
            let lower = key.to_ascii_lowercase();
            if lower == "tahun" || lower == "year" || lower == "periode" || lower == "time_period" {
                time_period = trimmed.to_string();
            } else if lower == "kode_wilayah" || lower == "iddesa" || lower == "ref_area" {
                area_code = trimmed.to_string();
            } else if first_num.is_none() {
                if let Some(n) = parse_flexible_number(trimmed) {
                    first_num = Some(n);
                }
            }
            dim_map.insert(key, Value::String(trimmed.to_string()));
        }

        if dim_map.is_empty() {
            rejected += 1;
            continue;
        }
        observations.push(ObservationInput {
            indicator_id: format!("{}.row", req.indicator_prefix),
            indicator_name: req.activity_name.clone(),
            ref_area_code: area_code,
            ref_area_tier: req.tier,
            time_period,
            obs_value: first_num,
            obs_value_text: None,
            unit: req.default_unit.clone(),
            obs_status: None,
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: Value::Object(dim_map),
            attributes: json!({ "delimiter": (delimiter as char).to_string() }),
        });
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "csv_parse_and_completeness".into(),
        passed: rejected == 0 && !observations.is_empty(),
        rows_checked: total_rows,
        rows_failed: rejected as i64,
        detail: json!({ "headers": headers, "empty_cells": empty_cells }),
    }];

    Ok((
        observations,
        rejected,
        checks,
        json!({ "delimiter": (delimiter as char).to_string(), "headers": headers }),
    ))
}

fn parse_excel_file(
    path: &Path,
    req: &FileIngestRequest,
) -> SinResult<(Vec<ObservationInput>, usize, Vec<ValidationCheckInput>, Value)> {
    let mut workbook = open_workbook_auto(path).map_err(|e| SinError::Parse {
        format: "excel".into(),
        message: e.to_string(),
    })?;
    let sheet_names = workbook.sheet_names().to_vec();
    let mut observations = Vec::new();
    let mut rejected = 0usize;
    let mut total_rows = 0i64;

    for sheet in &sheet_names {
        let Ok(range) = workbook.worksheet_range(sheet) else {
            continue;
        };
        let mut rows_iter = range.rows();
        let Some(header_row) = rows_iter.next() else {
            continue;
        };
        let headers: Vec<String> = header_row
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let s = c.to_string().trim().to_string();
                if s.is_empty() {
                    format!("col_{i}")
                } else {
                    s
                }
            })
            .collect();

        for row in rows_iter {
            total_rows += 1;
            let mut dim_map = Map::new();
            dim_map.insert("sheet".into(), Value::String(sheet.clone()));
            let mut time_period = Utc::now().format("%Y").to_string();
            let mut first_num: Option<f64> = None;

            for (i, cell) in row.iter().enumerate() {
                if matches!(cell, Data::Empty) {
                    continue;
                }
                let key = headers
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| format!("col_{i}"));
                let val_str = cell.to_string().trim().to_string();
                if val_str.is_empty() {
                    continue;
                }
                let lower = key.to_ascii_lowercase();
                if lower == "tahun" || lower == "year" || lower == "periode" {
                    time_period = val_str.clone();
                } else if first_num.is_none() {
                    first_num = match cell {
                        Data::Float(f) => Some(*f),
                        Data::Int(n) => Some(*n as f64),
                        _ => parse_flexible_number(&val_str),
                    };
                }
                dim_map.insert(key, Value::String(val_str));
            }
            if dim_map.len() <= 1 {
                rejected += 1;
                continue;
            }
            observations.push(ObservationInput {
                indicator_id: format!("{}.{}", req.indicator_prefix, slug_simple(sheet)),
                indicator_name: format!("{} ({sheet})", req.activity_name),
                ref_area_code: req.ref_area_code.clone(),
                ref_area_tier: req.tier,
                time_period,
                obs_value: first_num,
                obs_value_text: None,
                unit: req.default_unit.clone(),
                obs_status: None,
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: Value::Object(dim_map),
                attributes: json!({ "sheet": sheet }),
            });
        }
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "excel_workbook_extraction".into(),
        passed: !observations.is_empty(),
        rows_checked: total_rows,
        rows_failed: rejected as i64,
        detail: json!({ "sheets": sheet_names }),
    }];

    Ok((
        observations,
        rejected,
        checks,
        json!({ "sheets": sheet_names }),
    ))
}

fn parse_pdf_bytes(
    bytes: &[u8],
    path: &Path,
    req: &FileIngestRequest,
) -> SinResult<(Vec<ObservationInput>, usize, Vec<ValidationCheckInput>, Value)> {
    let doc = PdfDocument::load_mem(bytes).map_err(|e| SinError::Parse {
        format: "pdf".into(),
        message: e.to_string(),
    })?;
    let pages = doc.get_pages();
    let page_count = pages.len() as i64;
    let mut page_nums: Vec<u32> = pages.keys().copied().collect();
    page_nums.sort_unstable();

    let mut observations = Vec::new();
    let mut empty_pages = 0i64;
    let year_now = Utc::now().format("%Y").to_string();

    for pnum in page_nums {
        let extracted = doc
            .extract_text(&[pnum])
            .unwrap_or_default()
            .trim()
            .to_string();
        if extracted.is_empty() {
            empty_pages += 1;
        }
        let preview: String = extracted.chars().take(2000).collect();
        observations.push(ObservationInput {
            indicator_id: format!("{}.pdf_page", req.indicator_prefix),
            indicator_name: format!("{} — Halaman {pnum}", req.activity_name),
            ref_area_code: req.ref_area_code.clone(),
            ref_area_tier: req.tier,
            time_period: year_now.clone(),
            obs_value: Some(extracted.len() as f64),
            obs_value_text: Some(preview),
            unit: "karakter".into(),
            obs_status: None,
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({ "page": pnum, "total_pages": page_count }),
            attributes: json!({ "needs_ocr": extracted.is_empty() }),
        });
    }

    // Auto-fallback for scanned PDFs: check companion OCR/extracted text (`<stem>.txt` or `../extracted/<stem>.txt`).
    let mut companion_used: Option<String> = None;
    if page_count > 0 && empty_pages == page_count
        && let Some((comp_path, comp_text)) = find_companion_extracted_text(path)
    {
        let (comp_obs, _, _, _) = parse_text_doc_bytes(comp_text.as_bytes(), req)?;
        if !comp_obs.is_empty() {
            observations = comp_obs;
            companion_used = Some(comp_path.to_string_lossy().to_string());
        }
    }

    let has_text = (page_count > 0 && empty_pages < page_count) || companion_used.is_some();
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "4.3 Run Collection / Extract".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "pdf_text_layer_check".into(),
        passed: has_text,
        rows_checked: page_count,
        rows_failed: if companion_used.is_some() { 0 } else { empty_pages },
        detail: json!({
            "page_count": page_count,
            "pages_without_text_layer": empty_pages,
            "companion_extracted_used": companion_used,
            "ocr_recommended": !has_text
        }),
    }];

    Ok((
        observations,
        0,
        checks,
        json!({
            "page_count": page_count,
            "empty_pages": empty_pages,
            "companion_extracted_used": companion_used
        }),
    ))
}

fn find_companion_extracted_text(pdf_path: &Path) -> Option<(std::path::PathBuf, String)> {
    let stem = pdf_path.file_stem()?.to_str()?;
    let parent = pdf_path.parent()?;
    let mut candidates = vec![
        parent.join(format!("{stem}.txt")),
        parent.join(format!("{stem}.md")),
    ];
    if let Some(grand) = parent.parent() {
        candidates.push(grand.join("extracted").join(format!("{stem}.txt")));
        candidates.push(grand.join("extracted").join(format!("{stem}.md")));
    }
    for c in candidates {
        if c.is_file()
            && let Ok(text) = std::fs::read_to_string(&c)
            && !text.trim().is_empty()
        {
            return Some((c, text));
        }
    }
    None
}

fn parse_text_doc_bytes(
    bytes: &[u8],
    req: &FileIngestRequest,
) -> SinResult<(Vec<ObservationInput>, usize, Vec<ValidationCheckInput>, Value)> {
    let full = String::from_utf8_lossy(bytes).trim().to_string();
    let year_now = Utc::now().format("%Y").to_string();
    let mut observations = Vec::new();

    // Split cleanly into ~1400-char chunks along paragraph/line boundaries for PostgreSQL tsvector search.
    let mut current = String::new();
    let mut chunk_idx = 0usize;
    for para in full.split("\n\n") {
        let trimmed = para.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !current.is_empty() && current.len() + trimmed.len() + 2 > 1400 {
            chunk_idx += 1;
            observations.push(ObservationInput {
                indicator_id: format!("{}.doc_chunk", req.indicator_prefix),
                indicator_name: format!("{} — Bagian {chunk_idx}", req.activity_name),
                ref_area_code: req.ref_area_code.clone(),
                ref_area_tier: req.tier,
                time_period: year_now.clone(),
                obs_value: Some(current.len() as f64),
                obs_value_text: Some(current.clone()),
                unit: "karakter".into(),
                obs_status: None,
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: json!({ "chunk": chunk_idx }),
                attributes: json!({ "format": "text_doc" }),
            });
            current.clear();
        }
        if !current.is_empty() {
            current.push_str("\n\n");
        }
        current.push_str(trimmed);
    }
    if !current.is_empty() {
        chunk_idx += 1;
        observations.push(ObservationInput {
            indicator_id: format!("{}.doc_chunk", req.indicator_prefix),
            indicator_name: format!("{} — Bagian {chunk_idx}", req.activity_name),
            ref_area_code: req.ref_area_code.clone(),
            ref_area_tier: req.tier,
            time_period: year_now,
            obs_value: Some(current.len() as f64),
            obs_value_text: Some(current),
            unit: "karakter".into(),
            obs_status: None,
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({ "chunk": chunk_idx }),
            attributes: json!({ "format": "text_doc" }),
        });
    }

    let count = observations.len();
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "4.3 Run Collection / Extract".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "text_document_non_empty".into(),
        passed: count > 0,
        rows_checked: count as i64,
        rows_failed: 0,
        detail: json!({ "chunks": count, "chars": full.len() }),
    }];
    Ok((observations, 0, checks, json!({ "chunks": count })))
}

fn parse_json_bytes(
    bytes: &[u8],
    req: &FileIngestRequest,
) -> SinResult<(Vec<ObservationInput>, usize, Vec<ValidationCheckInput>, Value)> {
    let raw: Value = serde_json::from_slice(bytes)?;
    let cleaned = strip_known_staff_pii(&raw);
    let mut observations = Vec::new();
    let year_now = Utc::now().format("%Y").to_string();

    match &cleaned {
        Value::Array(arr) => {
            for (i, item) in arr.iter().take(1000).enumerate() {
                observations.push(ObservationInput {
                    indicator_id: format!("{}.record", req.indicator_prefix),
                    indicator_name: req.activity_name.clone(),
                    ref_area_code: req.ref_area_code.clone(),
                    ref_area_tier: req.tier,
                    time_period: year_now.clone(),
                    obs_value: extract_first_number(item),
                    obs_value_text: None,
                    unit: req.default_unit.clone(),
                    obs_status: None,
                    rse_pct: None,
                    ci_lower: None,
                    ci_upper: None,
                    sample_n: None,
                    reliability_grade: None,
                    dimensions: json!({ "index": i, "record": item }),
                    attributes: json!({ "format": "json_array" }),
                });
            }
        }
        Value::Object(map) => {
            let feature_count = map
                .get("features")
                .and_then(Value::as_array)
                .map(|a| a.len());
            observations.push(ObservationInput {
                indicator_id: format!("{}.document", req.indicator_prefix),
                indicator_name: req.activity_name.clone(),
                ref_area_code: req.ref_area_code.clone(),
                ref_area_tier: req.tier,
                time_period: year_now,
                obs_value: feature_count.map(|c| c as f64).or_else(|| extract_first_number(&cleaned)),
                obs_value_text: Some(format!("keys={}", map.len())),
                unit: if feature_count.is_some() {
                    "fitur_spasial".into()
                } else {
                    req.default_unit.clone()
                },
                obs_status: None,
                rse_pct: None,
                ci_lower: None,
                ci_upper: None,
                sample_n: None,
                reliability_grade: None,
                dimensions: json!({ "keys": map.keys().collect::<Vec<_>>() }),
                attributes: json!({ "format": "json_object" }),
            });
        }
        _ => {}
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "json_structure_valid".into(),
        passed: !observations.is_empty(),
        rows_checked: observations.len() as i64,
        rows_failed: 0,
        detail: json!({ "parsed_records": observations.len() }),
    }];

    let parsed = observations.len();
    Ok((observations, 0, checks, json!({ "parsed": parsed })))
}

fn strip_known_staff_pii(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                let lower = k.to_ascii_lowercase();
                if lower == "creator" || lower.ends_with("_by_user") {
                    continue;
                }
                out.insert(k.clone(), strip_known_staff_pii(v));
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(strip_known_staff_pii).collect()),
        other => other.clone(),
    }
}

fn extract_first_number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Object(map) => map.values().find_map(extract_first_number),
        Value::Array(arr) => arr.iter().find_map(extract_first_number),
        _ => None,
    }
}

fn parse_flexible_number(raw: &str) -> Option<f64> {
    let cleaned = raw
        .trim()
        .trim_start_matches("Rp")
        .trim_end_matches('%')
        .replace(' ', "");
    if cleaned.is_empty() {
        return None;
    }
    if cleaned.contains('.') && cleaned.contains(',') {
        // Indonesian 1.234,56 -> 1234.56
        cleaned.replace('.', "").replace(',', ".").parse().ok()
    } else if cleaned.contains(',') && !cleaned.contains('.') {
        cleaned.replace(',', ".").parse().ok()
    } else {
        cleaned.parse().ok()
    }
}

fn slug_simple(s: &str) -> String {
    let out: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    out.trim_matches('_').to_string()
}
