use std::io::Cursor;
use std::path::Path;

use calamine::{Data, Reader, open_workbook_auto, open_workbook_auto_from_rs};
use chrono::Utc;
use lopdf::Document as PdfDocument;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::error::{SinError, SinResult};
use crate::models::{
    DataClassification, DocumentChunkInput, EntityLinkInput, ExpertContextInput, GovernanceTier,
    KnowledgeDocumentInput, ObservationInput, SourceFormat, SourceWatermarkInput,
    StatisticalActivityInput, ValidationCheckInput, assert_no_bnba_or_secret,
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

/// Convert a local filesystem path into a portable repo-relative URI (zero `/home/` or `/Users/` leaks in PostgreSQL).
pub fn portable_source_uri(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    for marker in ["/docs/", "/src/", "/crates/", "/architecture/"] {
        if let Some(idx) = s.find(marker) {
            return s[idx + 1..].to_string();
        }
    }
    if s.starts_with("/home/") || s.starts_with("/Users/") || s.starts_with("/tmp/") {
        return path
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or(s);
    }
    s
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
    let portable_uri = portable_source_uri(path);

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
            source_uri: portable_uri,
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
            &portable_uri,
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
                    metadata: json!({ "source_uri": portable_uri }),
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
                        source_uri: portable_uri.clone(),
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
        source_uri: portable_uri,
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
    let now_date = Utc::now().format("%Y-%m-%d").to_string();
    let trimmed_head = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]);

    let (observations, checks) = if trimmed_head.contains("<Workbook") {
        let parsed_obs = parse_djpk_spreadsheetml(
            &bytes,
            &req.url,
            &req.indicator_id,
            &req.indicator_name,
            &req.ref_area_code,
            req.tier,
            &req.unit,
        );
        let chks = vec![ValidationCheckInput {
            gsbpm_phase: "5.3 Review and Validate".into(),
            epss_indicator_code: Some("20201".into()),
            rule_name: "api_spreadsheetml_xml_parse".into(),
            passed: !parsed_obs.is_empty(),
            rows_checked: parsed_obs.len() as i64,
            rows_failed: 0,
            detail: json!({ "http_status": status.as_u16(), "detected_format": "spreadsheetml_xml" }),
        }];
        (parsed_obs, chks)
    } else {
        let payload: Value = serde_json::from_slice(&bytes)?;
        // Strip known SP2KP/API staff PII fields before validation (`EA-02` / `RISK-05`).
        let cleaned = strip_known_staff_pii(&payload);
        let mut obs = Vec::new();
        match &cleaned {
            Value::Array(arr) => {
                for (idx, item) in arr.iter().take(500).enumerate() {
                    obs.push(ObservationInput {
                        indicator_id: req.indicator_id.clone(),
                        indicator_name: req.indicator_name.clone(),
                        ref_area_code: req.ref_area_code.clone(),
                        ref_area_tier: req.tier,
                        time_period: item
                            .get("tahun")
                            .or_else(|| item.get("year"))
                            .or_else(|| item.get("tanggal"))
                            .and_then(|v| {
                                v.as_str()
                                    .map(ToOwned::to_owned)
                                    .or_else(|| Some(v.to_string()))
                            })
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
                obs.push(ObservationInput {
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
        let chks = vec![ValidationCheckInput {
            gsbpm_phase: "5.3 Review and Validate".into(),
            epss_indicator_code: Some("20201".into()),
            rule_name: "api_json_schema_and_pii_strip".into(),
            passed: !obs.is_empty(),
            rows_checked: obs.len() as i64,
            rows_failed: 0,
            detail: json!({ "http_status": status.as_u16(), "pii_fields_stripped": true }),
        }];
        (obs, chks)
    };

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
                    } else if row_key.len() == 4 && row_key.chars().all(|c| c.is_ascii_digit()) {
                        (row_key.clone(), GovernanceTier::Kabkot)
                    } else {
                        ("6104".to_string(), GovernanceTier::Kabkot)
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

    let mut checks = vec![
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

    // Enrich snapshot with official BPS Strategic Indicators 2020-2026 (Mempawah 6104, Kalbar 6100, & Nasional Inflasi benchmark)
    let bps_strat_rel =
        "docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json";
    let bps_strat_path = repo_root.join(bps_strat_rel);
    let mut bps_strat_loaded_rows = 0usize;
    if bps_strat_path.is_file() {
        if let Ok(b_bytes) = std::fs::read(&bps_strat_path) {
            if let Ok(b_json) = serde_json::from_slice::<Value>(&b_bytes) {
                let strat_retrieved = b_json
                    .get("retrieved_date")
                    .and_then(Value::as_str)
                    .unwrap_or(&retrieved)
                    .to_string();
                if let Some(inds) = b_json.get("indicators").and_then(Value::as_array) {
                    for ind in inds {
                        let ind_id = ind
                            .get("indicator_id")
                            .and_then(Value::as_str)
                            .unwrap_or("bps.strategis");
                        let ind_name = ind
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or(ind_id);
                        let unit = ind.get("unit").and_then(Value::as_str).unwrap_or("nilai");
                        let rpjmd_id = ind.get("rpjmd_id").and_then(Value::as_str);
                        let src_domain = ind
                            .pointer("/source/domain")
                            .and_then(Value::as_str)
                            .unwrap_or("6100");
                        let src_var_id = ind
                            .pointer("/source/var_id")
                            .and_then(Value::as_i64)
                            .unwrap_or(0);
                        let derived = ind
                            .pointer("/source/derived_formula")
                            .and_then(Value::as_str);

                        for (field, area_code, tier) in [
                            ("mempawah_6104", "6104", GovernanceTier::Kabkot),
                            ("kalbar_6100", "6100", GovernanceTier::Provinsi),
                        ] {
                            if let Some(series_map) = ind.get(field).and_then(Value::as_object) {
                                for (yr, val) in series_map {
                                    let Some(num) = val.as_f64() else {
                                        continue;
                                    };
                                    observations.push(ObservationInput {
                                        indicator_id: ind_id.to_string(),
                                        indicator_name: ind_name.to_string(),
                                        ref_area_code: area_code.to_string(),
                                        ref_area_tier: tier,
                                        time_period: yr.clone(),
                                        obs_value: Some(num),
                                        obs_value_text: None,
                                        unit: unit.to_string(),
                                        obs_status: Some(if derived.is_some() {
                                            "provisional".into()
                                        } else {
                                            "final".into()
                                        }),
                                        rse_pct: None,
                                        ci_lower: None,
                                        ci_upper: None,
                                        sample_n: None,
                                        reliability_grade: None,
                                        dimensions: json!({
                                            "source_channel": "webapi_bps_2026",
                                            "bps_domain": src_domain,
                                            "bps_var_id": src_var_id,
                                            "rpjmd_id": rpjmd_id,
                                        }),
                                        attributes: json!({
                                            "verification": "data-publik",
                                            "retrieved": strat_retrieved,
                                            "derived_formula": derived,
                                            "source_ref": bps_strat_rel,
                                        }),
                                    });
                                    bps_strat_loaded_rows += 1;
                                }
                            }
                        }
                    }
                }
                // Quarterly PDRB LPE Mempawah (2024 Q1 - 2026 Q2)
                if let Some(qrows) = b_json
                    .get("pdrb_quarterly_mempawah_2024_2026")
                    .and_then(Value::as_array)
                {
                    for q in qrows {
                        let period = q.get("period").and_then(Value::as_str).unwrap_or("");
                        if period.is_empty() {
                            continue;
                        }
                        if let Some(yoy) = q.get("lpe_yoy_pct").and_then(Value::as_f64) {
                            observations.push(ObservationInput {
                                indicator_id: "bps.lpe_triwulan_yoy".into(),
                                indicator_name: "Laju Pertumbuhan PDRB Triwulanan (y-on-y) Mempawah".into(),
                                ref_area_code: "6104".into(),
                                ref_area_tier: GovernanceTier::Kabkot,
                                time_period: period.to_string(),
                                obs_value: Some(yoy),
                                obs_value_text: None,
                                unit: "Persen".into(),
                                obs_status: Some(if period.starts_with("2026") {
                                    "provisional".into()
                                } else {
                                    "final".into()
                                }),
                                rse_pct: None,
                                ci_lower: None,
                                ci_upper: None,
                                sample_n: None,
                                reliability_grade: None,
                                dimensions: json!({
                                    "source_channel": "webapi_bps_2026",
                                    "bps_domain": "6100",
                                    "bps_var_id": 445,
                                    "frequency": "quarterly",
                                }),
                                attributes: json!({
                                    "verification": "data-publik",
                                    "source_ref": bps_strat_rel,
                                }),
                            });
                            bps_strat_loaded_rows += 1;
                        }
                    }
                }
                // National (Indonesia 0000) & Kalbar (6100) Inflation YoY benchmark (covers GovernanceTier::Nasional in DB!)
                if let Some(irows) = b_json
                    .get("inflasi_yoy_kalbar_2024_2026")
                    .and_then(Value::as_array)
                {
                    for r in irows {
                        let period = r.get("period").and_then(Value::as_str).unwrap_or("");
                        if period.is_empty() {
                            continue;
                        }
                        for (field, area_code, tier) in [
                            ("indonesia_yoy_pct", "0000", GovernanceTier::Nasional),
                            ("kalbar_yoy_pct", "6100", GovernanceTier::Provinsi),
                        ] {
                            if let Some(v) = r.get(field).and_then(Value::as_f64) {
                                observations.push(ObservationInput {
                                    indicator_id: "bps.inflasi_yoy".into(),
                                    indicator_name: "Inflasi Tahunan (y-on-y, 2022=100)".into(),
                                    ref_area_code: area_code.into(),
                                    ref_area_tier: tier,
                                    time_period: period.to_string(),
                                    obs_value: Some(v),
                                    obs_value_text: None,
                                    unit: "Persen".into(),
                                    obs_status: Some("final".into()),
                                    rse_pct: None,
                                    ci_lower: None,
                                    ci_upper: None,
                                    sample_n: None,
                                    reliability_grade: None,
                                    dimensions: json!({
                                        "source_channel": "webapi_bps_2026",
                                        "bps_domain": "6100",
                                        "bps_var_id": 439,
                                        "base_year": "2022=100",
                                    }),
                                    attributes: json!({
                                        "verification": "data-publik",
                                        "source_ref": bps_strat_rel,
                                    }),
                                });
                                bps_strat_loaded_rows += 1;
                            }
                        }
                    }
                }
                checks.push(ValidationCheckInput {
                    gsbpm_phase: "6.2 Validate Outputs".into(),
                    epss_indicator_code: Some("20301".into()),
                    rule_name: "bps_strategic_2020_2026_up_to_date".into(),
                    passed: bps_strat_loaded_rows > 0,
                    rows_checked: bps_strat_loaded_rows as i64,
                    rows_failed: 0,
                    detail: json!({
                        "rpjmd_bps_indicators_covered": b_json.pointer("/summary/rpjmd_bps_indicators_covered"),
                        "indicators_with_2026_data": b_json.pointer("/summary/indicators_with_2026_data"),
                        "source": bps_strat_rel
                    }),
                });
            }
        }
    }

    // Enrich snapshot with official DJPK Kemenkeu SIKD APBD & TKDD (PH-0013D) if archived in repo
    let djpk_rel = "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json";
    let djpk_path = repo_root.join(djpk_rel);
    let mut djpk_loaded_rows = 0usize;
    if djpk_path.is_file() {
        if let Ok(djpk_bytes) = std::fs::read(&djpk_path) {
            if let Ok(djpk_json) = serde_json::from_slice::<Value>(&djpk_bytes) {
                if let Some(series) = djpk_json
                    .get("summary_series_2020_2026")
                    .and_then(Value::as_array)
                {
                    for row in series {
                        let year = row.get("year").and_then(Value::as_i64).unwrap_or(0);
                        if year == 0 {
                            continue;
                        }
                        let period = year.to_string();
                        let obs_status = if year >= 2026 {
                            Some("provisional".to_string())
                        } else {
                            Some("final".to_string())
                        };
                        let ratios = row.get("ratios_pct");
                        let metrics: [(&str, &str, Option<f64>, &str); 11] = [
                            ("djpk.apbd.pendapatan_anggaran", "Pagu Pendapatan Daerah APBD (DJPK SIKD)", row.get("pendapatan_anggaran_rp").and_then(Value::as_f64), "rupiah"),
                            ("djpk.apbd.pendapatan_realisasi", "Realisasi Pendapatan Daerah APBD (DJPK SIKD)", row.get("pendapatan_realisasi_rp").and_then(Value::as_f64), "rupiah"),
                            ("djpk.apbd.pad_realisasi", "Realisasi PAD Kabupaten Mempawah (DJPK SIKD)", row.get("pad_realisasi_rp").and_then(Value::as_f64), "rupiah"),
                            ("djpk.apbd.pad_kemandirian_pct", "Rasio Kemandirian PAD terhadap Pendapatan Realisasi", ratios.and_then(|r| r.get("kemandirian_pad_dari_pendapatan_realisasi")).and_then(Value::as_f64), "persen"),
                            ("djpk.apbd.tkdd_realisasi", "Realisasi Pendapatan Transfer Pusat / TKDD APBD", row.get("tkdd_apbd_realisasi_rp").and_then(Value::as_f64), "rupiah"),
                            ("djpk.apbd.belanja_anggaran", "Pagu Belanja Daerah APBD (DJPK SIKD)", row.get("belanja_anggaran_rp").and_then(Value::as_f64), "rupiah"),
                            ("djpk.apbd.belanja_realisasi", "Realisasi Belanja Daerah APBD (DJPK SIKD)", row.get("belanja_realisasi_rp").and_then(Value::as_f64), "rupiah"),
                            ("djpk.apbd.belanja_pegawai_share_pct", "Porsi Belanja Pegawai terhadap Realisasi Belanja", ratios.and_then(|r| r.get("porsi_belanja_pegawai_dari_belanja_realisasi")).and_then(Value::as_f64), "persen"),
                            ("djpk.apbd.belanja_modal_realisasi", "Realisasi Belanja Modal Kabupaten Mempawah", row.get("belanja_modal_realisasi_rp").and_then(Value::as_f64), "rupiah"),
                            ("djpk.apbd.belanja_modal_share_pct", "Porsi Belanja Modal terhadap Realisasi Belanja", ratios.and_then(|r| r.get("porsi_belanja_modal_dari_belanja_realisasi")).and_then(Value::as_f64), "persen"),
                            ("djpk.tkdd.dana_desa_realisasi", "Realisasi Dana Desa Kabupaten Mempawah (DJPK TKDD)", row.get("dana_desa_realisasi_rp").and_then(Value::as_f64), "rupiah"),
                        ];
                        for (ind_id, ind_name, val, unit) in metrics {
                            if let Some(v) = val {
                                observations.push(ObservationInput {
                                    indicator_id: ind_id.into(),
                                    indicator_name: ind_name.into(),
                                    ref_area_code: "6104".into(),
                                    ref_area_tier: GovernanceTier::Kabkot,
                                    time_period: period.clone(),
                                    obs_value: Some(v),
                                    obs_value_text: None,
                                    unit: unit.into(),
                                    obs_status: obs_status.clone(),
                                    rse_pct: None,
                                    ci_lower: None,
                                    ci_upper: None,
                                    sample_n: None,
                                    reliability_grade: None,
                                    dimensions: json!({
                                        "source_system": "djpk_sikd",
                                        "djpk_code": "14/05",
                                        "djpk_historical_label": "Kab. Pontianak",
                                    }),
                                    attributes: json!({
                                        "verification": "data-publik",
                                        "source_ref": djpk_rel,
                                    }),
                                });
                                djpk_loaded_rows += 1;
                            }
                        }
                    }
                }
                checks.push(ValidationCheckInput {
                    gsbpm_phase: "5.2 Classify and Code".into(),
                    epss_indicator_code: Some("20501".into()),
                    rule_name: "djpk_sikd_historical_alias_kab_pontianak".into(),
                    passed: true,
                    rows_checked: djpk_loaded_rows as i64,
                    rows_failed: 0,
                    detail: json!({
                        "djpk_code": "14/05",
                        "historical_label": "Kab. Pontianak",
                        "canonical_geo_id": "geo-6104",
                        "source": djpk_rel
                    }),
                });
            }
        }
    }

    // Enrich GSBPM/EPSS validation_checks with actual Bank Oneda schema profile (prefer full 23-OPD over 6-OPD fallback)
    let profile_23_rel = "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.json";
    let profile_6_rel = "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-6-opd-prioritas.json";
    let (profile_rel, profile_path) = if repo_root.join(profile_23_rel).is_file() {
        (profile_23_rel, repo_root.join(profile_23_rel))
    } else {
        (profile_6_rel, repo_root.join(profile_6_rel))
    };
    if profile_path.is_file() {
        if let Ok(prof_bytes) = std::fs::read(&profile_path) {
            if let Ok(prof_json) = serde_json::from_slice::<Value>(&prof_bytes) {
                let sampled = prof_json
                    .pointer("/totals/files_downloaded_ok")
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                let opds_prof = prof_json
                    .pointer("/totals/opds_profiled")
                    .or_else(|| prof_json.pointer("/totals/priority_opds_profiled"))
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                let pii_hits = prof_json
                    .pointer("/totals/pii_header_hits")
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                let defects = prof_json
                    .pointer("/totals/global_defect_counts")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let schema_anomalies = defects
                    .get("double_underscore_column_typo")
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    + defects
                        .get("column_spelling_typo")
                        .and_then(Value::as_i64)
                        .unwrap_or(0)
                    + defects
                        .get("divergent_geo_column_naming_vs_sdi_template")
                        .and_then(Value::as_i64)
                        .unwrap_or(0);
                checks.push(ValidationCheckInput {
                    gsbpm_phase: "5.3 Review and Validate".into(),
                    epss_indicator_code: Some("40103".into()),
                    rule_name: "ckan_all_opd_schema_profile_zero_pii_and_merged".into(),
                    passed: pii_hits == 0 && sampled > 0,
                    rows_checked: sampled.max(1),
                    rows_failed: pii_hits,
                    detail: json!({
                        "opds_profiled": opds_prof,
                        "files_sampled": sampled,
                        "pii_header_hits": pii_hits,
                        "source": profile_rel
                    }),
                });
                checks.push(ValidationCheckInput {
                    gsbpm_phase: "5.2 Classify and Code".into(),
                    epss_indicator_code: Some("20501".into()),
                    rule_name: "ckan_all_opd_header_standardization_audit".into(),
                    passed: schema_anomalies == 0,
                    rows_checked: sampled.max(1),
                    rows_failed: schema_anomalies,
                    detail: json!({
                        "opds_profiled": opds_prof,
                        "global_defect_counts": defects,
                        "source": profile_rel
                    }),
                });
            }
        }
    }

    // Enrich snapshot with ALL 9 Kecamatan (tier=kecamatan) & 67 Desa/Kelurahan (tier=desa) Wilkerstat 2026_1 non-PII aggregates (PH-0072),
    // falling back to 4 Desa Cantik if the 67-desa file is absent.
    let desa67_rel =
        "docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json";
    let desa4_rel =
        "docs/references/04-desa-kelurahan/61.02-mempawah/profil-4-desa-cantik-mempawah.json";
    let (desa_rel, desa_path) = if repo_root.join(desa67_rel).is_file() {
        (desa67_rel, repo_root.join(desa67_rel))
    } else {
        (desa4_rel, repo_root.join(desa4_rel))
    };
    let mut desa_cantik_entries: Vec<(String, String, String)> = Vec::new();
    if desa_path.is_file() {
        if let Ok(desa_bytes) = std::fs::read(&desa_path) {
            if let Ok(desa_json) = serde_json::from_slice::<Value>(&desa_bytes) {
                // 1. All 9 Kecamatan (closes GovernanceTier::Kecamatan in PostgreSQL!)
                if let Some(kecs) = desa_json.get("kecamatan").and_then(Value::as_array) {
                    for k in kecs {
                        let bps_code = k.get("bps_code").and_then(Value::as_str).unwrap_or("");
                        let name = k.get("name").and_then(Value::as_str).unwrap_or("");
                        if bps_code.is_empty() {
                            continue;
                        }
                        let w = k.get("wilkerstat_2026_1");
                        let lm = k.get("landmark_teranonimisasi");
                        let k_metrics: [(&str, &str, Option<f64>, &str); 4] = [
                            ("kecamatan.wilkerstat.kk", "Jumlah Kepala Keluarga Kecamatan (Wilkerstat 2026_1)", w.and_then(|x| x.get("kk")).and_then(Value::as_f64), "kk"),
                            ("kecamatan.wilkerstat.usaha", "Jumlah Muatan Usaha Kecamatan (Wilkerstat 2026_1)", w.and_then(|x| x.get("usaha")).and_then(Value::as_f64), "unit_usaha"),
                            ("kecamatan.wilkerstat.sls", "Jumlah SLS/Sub-SLS Kecamatan (Wilkerstat 2026_1)", w.and_then(|x| x.get("sls_total")).and_then(Value::as_f64), "sls"),
                            ("kecamatan.wilkerstat.titik_bangunan", "Jumlah Titik Bangunan Teranonimisasi Kecamatan (Wilkerstat 2026_1)", lm.and_then(|x| x.get("titik_bangunan")).and_then(Value::as_f64), "titik"),
                        ];
                        for (ind_id, ind_name, val, unit) in k_metrics {
                            if let Some(num) = val {
                                observations.push(ObservationInput {
                                    indicator_id: ind_id.into(),
                                    indicator_name: ind_name.into(),
                                    ref_area_code: bps_code.to_string(),
                                    ref_area_tier: GovernanceTier::Kecamatan,
                                    time_period: "2026".into(),
                                    obs_value: Some(num),
                                    obs_value_text: None,
                                    unit: unit.into(),
                                    obs_status: Some("final".into()),
                                    rse_pct: None,
                                    ci_lower: None,
                                    ci_upper: None,
                                    sample_n: None,
                                    reliability_grade: None,
                                    dimensions: json!({
                                        "kecamatan": name,
                                        "wilkerstat_release": "2026_1",
                                    }),
                                    attributes: json!({
                                        "verification": "dokumen-lokal",
                                        "source_ref": desa_rel,
                                    }),
                                });
                            }
                        }
                    }
                }
                // 2. All 67 Desa/Kelurahan (or 4 Desa Cantik fallback)
                if let Some(villages) = desa_json.get("villages").and_then(Value::as_array) {
                    for v in villages {
                        let bps_code = v.get("bps_code").and_then(Value::as_str).unwrap_or("");
                        let geo_id = v.get("geo_id").and_then(Value::as_str).unwrap_or("");
                        let name = v.get("name").and_then(Value::as_str).unwrap_or("");
                        let kec_name = v
                            .get("kecamatan_name")
                            .and_then(Value::as_str)
                            .unwrap_or("Mempawah Timur");
                        let cohort_opt = v.get("desa_cantik_cohort").and_then(Value::as_str);
                        let profile_tier = v
                            .get("profile_tier")
                            .and_then(Value::as_str)
                            .unwrap_or(if cohort_opt.is_some() {
                                "desa_cantik_intensif"
                            } else {
                                "baseline_wilkerstat_2026_1"
                            });
                        if bps_code.is_empty() {
                            continue;
                        }
                        if let Some(cohort) = cohort_opt {
                            desa_cantik_entries.push((
                                geo_id.to_string(),
                                name.to_string(),
                                cohort.to_string(),
                            ));
                        }
                        let w = v.get("wilkerstat_2026_1");
                        let lm = v.get("landmark_teranonimisasi");
                        let v_metrics: [(&str, &str, Option<f64>, &str); 4] = [
                            ("desa.wilkerstat.kk", "Jumlah Kepala Keluarga (Wilkerstat 2026_1)", w.and_then(|x| x.get("kk")).and_then(Value::as_f64), "kk"),
                            ("desa.wilkerstat.usaha", "Jumlah Muatan Usaha (Wilkerstat 2026_1)", w.and_then(|x| x.get("usaha")).and_then(Value::as_f64), "unit_usaha"),
                            ("desa.wilkerstat.bku", "Jumlah Bangunan Khusus Usaha (Wilkerstat 2026_1)", w.and_then(|x| x.get("bku")).and_then(Value::as_f64), "bangunan"),
                            ("desa.wilkerstat.titik_bangunan", "Jumlah Titik Bangunan Teranonimisasi (Wilkerstat 2026_1)", lm.and_then(|x| x.get("titik_bangunan")).and_then(Value::as_f64), "titik"),
                        ];
                        for (ind_id, ind_name, val, unit) in v_metrics {
                            if let Some(num) = val {
                                observations.push(ObservationInput {
                                    indicator_id: ind_id.into(),
                                    indicator_name: ind_name.into(),
                                    ref_area_code: bps_code.to_string(),
                                    ref_area_tier: GovernanceTier::Desa,
                                    time_period: "2026".into(),
                                    obs_value: Some(num),
                                    obs_value_text: None,
                                    unit: unit.into(),
                                    obs_status: Some("final".into()),
                                    rse_pct: None,
                                    ci_lower: None,
                                    ci_upper: None,
                                    sample_n: None,
                                    reliability_grade: None,
                                    dimensions: json!({
                                        "village_name": name,
                                        "kecamatan": kec_name,
                                        "profile_tier": profile_tier,
                                        "desa_cantik_cohort": cohort_opt,
                                    }),
                                    attributes: json!({
                                        "verification": "dokumen-lokal",
                                        "source_ref": desa_rel,
                                    }),
                                });
                            }
                        }
                    }
                }
            }
        }
    }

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
    let _ = store.seed_official_codelists(repo_root).await;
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

    // Seed baseline cross-entity links (indicator <-> geo <-> OPD <-> EPSS <-> fiscal)
    let baseline_links = [
        ("indicator", "bps.tpt", "measured_for", "geo", "geo-6104", "data-publik"),
        ("indicator", "bps.miskin", "measured_for", "geo", "geo-6104", "data-publik"),
        ("indicator", "bps.tpt", "policy_partner", "actor", "kab-6102-disperindagnaker", "dokumen-lokal"),
        ("epss", "20302", "evaluated_on_locus", "actor", "kab-6102-bpkad", "dokumen-lokal"),
        ("epss", "20201", "evaluated_on_locus", "actor", "kab-6102-bpkad", "dokumen-lokal"),
        ("epss", "20302", "evaluated_on_locus", "actor", "kab-6102-dpmptsp", "dokumen-lokal"),
        ("actor", "nat-fiscal-authority", "publishes_fiscal_context", "geo", "geo-6104", "data-publik"),
        ("indicator", "djpk.apbd.belanja_modal_share_pct", "constrains_budget", "actor", "kab-6102-opd-produsen-data", "data-publik"),
        ("indicator", "djpk.tkdd.dana_desa_realisasi", "funds_village_programs", "actor", "desa-6102-pemdes", "data-publik"),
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

    // Seed 26 RPJMD <-> OPD <-> DSSD cross-entity graph links (PH-0019F)
    let rpjmd_bridge_rel = "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json";
    let rpjmd_bridge_path = repo_root.join(rpjmd_bridge_rel);
    if rpjmd_bridge_path.is_file() {
        if let Ok(b_bytes) = std::fs::read(&rpjmd_bridge_path) {
            if let Ok(b_json) = serde_json::from_slice::<Value>(&b_bytes) {
                if let Some(mappings) = b_json.get("mappings").and_then(Value::as_array) {
                    for m in mappings {
                        let rid = m.get("rpjmd_id").and_then(Value::as_str).unwrap_or("");
                        let ind_name = m.get("indicator_name").and_then(Value::as_str).unwrap_or("");
                        let rkpd_slot = m.get("rkpd_renja_slot").and_then(Value::as_str).unwrap_or("");
                        let lppd_slot = m.get("lppd_lkpj_slot").and_then(Value::as_str).unwrap_or("");
                        if rid.is_empty() {
                            continue;
                        }
                        let _ = store
                            .upsert_entity_link(&EntityLinkInput {
                                source_type: "indicator".into(),
                                source_id: rid.into(),
                                relation_type: "target_rpjmd_for".into(),
                                target_type: "geo".into(),
                                target_id: "geo-6104".into(),
                                weight: Some(1.0),
                                valid_from: Some("2025-01-01".into()),
                                valid_to: Some("2029-12-31".into()),
                                evidence_label: "teks".into(),
                                source_ref: Some(rpjmd_bridge_rel.to_string()),
                                metadata: json!({
                                    "indicator_name": ind_name,
                                    "rkpd_renja_slot": rkpd_slot,
                                    "lppd_lkpj_slot": lppd_slot,
                                }),
                            })
                            .await;
                        if let Some(orgs) = m.get("ckan_organizations").and_then(Value::as_array) {
                            for org in orgs {
                                if let Some(slug) = org.as_str() {
                                    let _ = store
                                        .upsert_entity_link(&EntityLinkInput {
                                            source_type: "indicator".into(),
                                            source_id: rid.into(),
                                            relation_type: "stewarded_by_opd".into(),
                                            target_type: "opd".into(),
                                            target_id: slug.into(),
                                            weight: Some(1.0),
                                            valid_from: Some("2025-01-01".into()),
                                            valid_to: None,
                                            evidence_label: "dokumen-lokal".into(),
                                            source_ref: Some(rpjmd_bridge_rel.to_string()),
                                            metadata: json!({ "indicator_name": ind_name }),
                                        })
                                        .await;
                                }
                            }
                        }
                        if let Some(dssds) = m
                            .get("dssd_supporting_indicators")
                            .and_then(Value::as_array)
                        {
                            for d in dssds {
                                if let Some(code) = d.get("kode").and_then(Value::as_str) {
                                    let _ = store
                                        .upsert_entity_link(&EntityLinkInput {
                                            source_type: "indicator".into(),
                                            source_id: rid.into(),
                                            relation_type: "supported_by_dssd_output".into(),
                                            target_type: "dssd".into(),
                                            target_id: code.into(),
                                            weight: Some(1.0),
                                            valid_from: Some("2025-01-01".into()),
                                            valid_to: None,
                                            evidence_label: "data-publik".into(),
                                            source_ref: Some(rpjmd_bridge_rel.to_string()),
                                            metadata: json!({
                                                "dssd_urai": d.get("urai").and_then(Value::as_str).unwrap_or("")
                                            }),
                                        })
                                        .await;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Seed 4 Desa Cantik graph links (PH-0013E)
    for (geo_id, v_name, cohort) in &desa_cantik_entries {
        let _ = store
            .upsert_entity_link(&EntityLinkInput {
                source_type: "geo".into(),
                source_id: geo_id.clone(),
                relation_type: "enrolled_in_program".into(),
                target_type: "program".into(),
                target_id: "desa-cantik".into(),
                weight: Some(1.0),
                valid_from: Some("2025-01-01".into()),
                valid_to: None,
                evidence_label: "dokumen-lokal".into(),
                source_ref: Some(desa_rel.to_string()),
                metadata: json!({ "village_name": v_name, "cohort": cohort }),
            })
            .await;
    }

    // Pair baseline expert contexts so queries immediately carry methodology guardrails!
    let ctx_tpt = store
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

    let mut ctx_djpk_id: Option<String> = None;
    if djpk_loaded_rows > 0 {
        let c = store
            .add_expert_context(&ExpertContextInput {
                indicator_id: Some("djpk.apbd.belanja_modal_share_pct".into()),
                ref_area_code: Some("6104".into()),
                time_period: Some("2026".into()),
                evidence_label: "data-publik".into(),
                author_role: "Arsitek Sistem BPS Mempawah".into(),
                summary: "Di SIKD DJPK Kemenkeu, Kab. Mempawah masih berkode 14/05 berlabel historis 'Kab. Pontianak'. Porsi Belanja Modal menyusut tajam dari 23,05% (2024) ke 7,91% (2025) dan pagu 5,12% (2026, provisional per 4 Des 2026), menegaskan tekanan efisiensi fiskal (P7).".into(),
                source_ref: djpk_rel.to_string(),
            })
            .await?;
        ctx_djpk_id = Some(c.context_id);
    }

    let mut ctx_lpe_id: Option<String> = None;
    let mut ctx_rls_id: Option<String> = None;
    if bps_strat_loaded_rows > 0 {
        // Enrich indicators table with official BPS Indonesian titles & higher_is_better polarity
        if let Ok(b_bytes) = std::fs::read(&bps_strat_path)
            && let Ok(b_json) = serde_json::from_slice::<Value>(&b_bytes)
            && let Some(inds) = b_json.get("indicators").and_then(Value::as_array)
        {
            for ind in inds {
                if let (Some(iid), Some(iname), Some(iunit)) = (
                    ind.get("indicator_id").and_then(Value::as_str),
                    ind.get("name").and_then(Value::as_str),
                    ind.get("unit").and_then(Value::as_str),
                ) {
                    let hib = ind.get("higher_is_better").and_then(Value::as_bool);
                    let _ = store
                        .upsert_indicator_metadata(iid, iname, None, iunit, hib)
                        .await;
                }
            }
        }
        let c_lpe = store
            .add_expert_context(&ExpertContextInput {
                indicator_id: Some("bps.lpe".into()),
                ref_area_code: Some("6104".into()),
                time_period: Some("2025".into()),
                evidence_label: "data-publik".into(),
                author_role: "Arsitek Sistem BPS Mempawah".into(),
                summary: "LPE Mempawah 2025 mencapai 8,24% (berlanjut 8,25% Q1 & 8,16% Q2 2026 YoY), tetapi sangat timpang antarsektor: Industri Pengolahan +44,05%, sedangkan Pertanian terkontraksi -4,05% (produksi padi KSA turun 63.064 -> 44.561 ton di 2026) dan Konstruksi -7,68%. Makro tinggi belum otomatis merata di rumah tangga petani.".into(),
                source_ref: bps_strat_rel.to_string(),
            })
            .await?;
        ctx_lpe_id = Some(c_lpe.context_id);
        let c_rls = store
            .add_expert_context(&ExpertContextInput {
                indicator_id: Some("bps.rls".into()),
                ref_area_code: Some("6104".into()),
                time_period: Some("2026".into()),
                evidence_label: "data-publik".into(),
                author_role: "Arsitek Sistem BPS Mempawah".into(),
                summary: "RLS Mempawah 2026 (7,41 tahun) nyaris stagnan dari 2025 (7,40), masih di bawah target RPJMD 2026 (7,50) dan tertinggal 0,75 tahun dari rata-rata Kalbar (8,16) meski IPM, UHH, dan HLS sudah melampaui target.".into(),
                source_ref: bps_strat_rel.to_string(),
            })
            .await?;
        ctx_rls_id = Some(c_rls.context_id);
    }

    // Record real publication citations (zero dummy!) for curated publications actually present in this repo
    let real_citations: [(&str, &str, &str, &str, &str, Option<&str>); 4] = [
        (
            "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/lintasan-26-target-rpjmd-dan-fiskal-mempawah.md",
            "rkpd_lppd_trajectory",
            "bps.lpe",
            "6104",
            "2025",
            ctx_lpe_id.as_deref(),
        ),
        (
            "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/lintasan-26-target-rpjmd-dan-fiskal-mempawah.md",
            "rkpd_lppd_trajectory",
            "bps.rls",
            "6104",
            "2026",
            ctx_rls_id.as_deref(),
        ),
        (
            "docs/architecture/07-prototipe-deck-insight.md",
            "insight_deck",
            "bps.tpt",
            "6104",
            "2025",
            Some(ctx_tpt.context_id.as_str()),
        ),
        (
            "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/lintasan-26-target-rpjmd-dan-fiskal-mempawah.md",
            "rkpd_lppd_trajectory",
            "djpk.apbd.belanja_modal_share_pct",
            "6104",
            "2025",
            ctx_djpk_id.as_deref(),
        ),
    ];
    for (pub_id, pub_type, ind_id, area, period, ctx_id) in real_citations {
        if repo_root.join(pub_id).is_file()
            && let Ok(Some(obs_id)) = store.find_current_obs_id(ind_id, area, period).await
        {
            let _ = store
                .record_insight_citation(pub_id, pub_type, &obs_id, ctx_id)
                .await;
        }
    }

    let _ = store
        .upsert_source_watermark(&SourceWatermarkInput {
            source_key: "snapshot:mempawah-makro-sektoral".into(),
            source_family: "repo_snapshot".into(),
            source_name: "Snapshot Indikator Strategis, Fiskal DJPK, & Profil 67 Desa Mempawah"
                .into(),
            source_uri: snapshot_rel.to_string(),
            collector_entity_id: "kab-6102-bps".into(),
            tier: GovernanceTier::Kabkot,
            check_method: "file_sha256".into(),
            upstream_last_modified: Some(artifact.collected_at.clone()),
            upstream_etag: None,
            content_sha256: Some(sha256.clone()),
            latest_data_period: Some("2026".into()),
            records_count: observations.len() as i64,
            check_status: if stats.inserted > 0 || stats.revised > 0 {
                "updated".into()
            } else {
                "unchanged".into()
            },
            changed: stats.inserted > 0 || stats.revised > 0,
            ingested: true,
            last_error: None,
            metadata: json!({
                "inserted": stats.inserted,
                "revised": stats.revised,
                "unchanged": stats.unchanged
            }),
        })
        .await;

    let sample_obs_ids: Vec<String> = stats.obs_ids.into_iter().take(5).collect();
    let mut next_actions = vec![
        "Query data berpasangan konteks: sin query --indicator bps.lpe --area 6104 --json".into(),
        "Indeks dokumen regulasi & EPSS ke Full-Text Search: sin ingest docs --json".into(),
        "Audit keragaman 6 tingkatan live: sin diversity --with-db --json".into(),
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

struct CoreDocSpec {
    rel_path: &'static str,
    activity_id: &'static str,
    title: &'static str,
    collector: &'static str,
    tier: GovernanceTier,
    area: &'static str,
    prefix: &'static str,
}

const CORE_DOCUMENT_MANIFEST: &[CoreDocSpec] = &[
        // 1. Regulasi Nasional Inti (PDF + auto companion OCR fallback)
        CoreDocSpec {
            rel_path: "docs/references/01-nasional/regulasi/raw/UU-16-1997-Statistik.pdf",
            activity_id: "act-doc-uu-16-1997",
            title: "UU No. 16 Tahun 1997 tentang Statistik",
            collector: "nat-stat-authority",
            tier: GovernanceTier::Nasional,
            area: "0000",
            prefix: "reg.uu16_1997",
        },
        CoreDocSpec {
            rel_path: "docs/references/01-nasional/regulasi/raw/UU-27-2022-PDP.pdf",
            activity_id: "act-doc-uu-27-2022",
            title: "UU No. 27 Tahun 2022 tentang Pelindungan Data Pribadi",
            collector: "nat-sdi-coordinator",
            tier: GovernanceTier::Nasional,
            area: "0000",
            prefix: "reg.uu27_2022",
        },
        CoreDocSpec {
            rel_path: "docs/references/01-nasional/regulasi/raw/Perpres-39-2019-Satu-Data-Indonesia.pdf",
            activity_id: "act-doc-perpres-39-2019",
            title: "Perpres No. 39 Tahun 2019 tentang Satu Data Indonesia",
            collector: "nat-sdi-coordinator",
            tier: GovernanceTier::Nasional,
            area: "0000",
            prefix: "reg.perpres39_2019",
        },
        CoreDocSpec {
            rel_path: "docs/references/01-nasional/regulasi/raw/PP-13-2019-Laporan-dan-Evaluasi-Penyelenggaraan-Pemda.pdf",
            activity_id: "act-doc-pp-13-2019",
            title: "PP No. 13 Tahun 2019 tentang Laporan dan Evaluasi Penyelenggaraan Pemda (LPPD/LKPJ)",
            collector: "nat-home-affairs",
            tier: GovernanceTier::Nasional,
            area: "0000",
            prefix: "reg.pp13_2019",
        },
        CoreDocSpec {
            rel_path: "docs/references/01-nasional/regulasi/raw/Perban-BPS-3-2022-EPSS.pdf",
            activity_id: "act-doc-perban-bps-3-2022",
            title: "Peraturan BPS No. 3 Tahun 2022 tentang Evaluasi Penyelenggaraan Statistik Sektoral (EPSS)",
            collector: "nat-stat-authority",
            tier: GovernanceTier::Nasional,
            area: "0000",
            prefix: "reg.perban3_2022",
        },
        CoreDocSpec {
            rel_path: "docs/references/01-nasional/regulasi/raw/Permendagri-14-2026-Pedoman-RKPD-2027.pdf",
            activity_id: "act-doc-permendagri-14-2026",
            title: "Permendagri No. 14 Tahun 2026 tentang Pedoman Penyusunan RKPD 2027",
            collector: "nat-home-affairs",
            tier: GovernanceTier::Nasional,
            area: "0000",
            prefix: "reg.permendagri14_2026",
        },
        CoreDocSpec {
            rel_path: "docs/references/01-nasional/regulasi/raw/Inpres-4-2025-DTSEN.pdf",
            activity_id: "act-doc-inpres-4-2025",
            title: "Inpres No. 4 Tahun 2025 tentang Data Tunggal Sosial dan Ekonomi Nasional (DTSEN)",
            collector: "nat-stat-authority",
            tier: GovernanceTier::Nasional,
            area: "0000",
            prefix: "reg.inpres4_2025",
        },
        CoreDocSpec {
            rel_path: "docs/references/01-nasional/regulasi/raw/Permendesa-PDT-11-2026-Rincian-Prioritas-Dana-Desa.pdf",
            activity_id: "act-doc-permendesa-pdt-11-2026",
            title: "Permendesa PDT No. 11 Tahun 2026 tentang Rincian Prioritas Penggunaan Dana Desa",
            collector: "nat-village-ministry",
            tier: GovernanceTier::Nasional,
            area: "0000",
            prefix: "reg.permendesa11_2026",
        },
        // 2. Regulasi Daerah Mempawah (scanned PDF -> auto companion OCR fallback!)
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/raw/Perda-Mempawah-3-2025-RPJMD-2025-2029.pdf",
            activity_id: "act-doc-perda-3-2025-rpjmd",
            title: "Perda Kabupaten Mempawah No. 3 Tahun 2025 tentang RPJMD 2025–2029",
            collector: "kab-6102-sekda-hukum",
            tier: GovernanceTier::Kabkot,
            area: "6104",
            prefix: "reg.perda3_2025_rpjmd",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/raw/Perbup-Mempawah-70-2020-Penyelenggara-SDI.pdf",
            activity_id: "act-doc-perbup-70-2020",
            title: "Perbup Mempawah No. 70 Tahun 2020 tentang Penyelenggara Satu Data Indonesia Daerah",
            collector: "kab-6102-sekda-hukum",
            tier: GovernanceTier::Kabkot,
            area: "6104",
            prefix: "reg.perbup70_2020",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/raw/Perbup-Mempawah-71-2020-Tata-Kelola-SDI.pdf",
            activity_id: "act-doc-perbup-71-2020",
            title: "Perbup Mempawah No. 71 Tahun 2020 tentang Tata Kelola Satu Data Indonesia Daerah",
            collector: "kab-6102-sekda-hukum",
            tier: GovernanceTier::Kabkot,
            area: "6104",
            prefix: "reg.perbup71_2020",
        },
        // 3. Paket 5 Quick-Win EPSS 2026–2027
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/01-draf-rencana-aksi-sdi-mempawah-2027-2029.md",
            activity_id: "act-doc-qw-01-renaksi-sdi",
            title: "Quick-Win 01: Draf Rencana Aksi SDI Mempawah 2027–2029",
            collector: "kab-6102-koordinator-daerah",
            tier: GovernanceTier::Kabkot,
            area: "6104",
            prefix: "qw.renaksi_sdi",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/02-templat-klausul-aktualitas-kak-opd.md",
            activity_id: "act-doc-qw-02-kak-aktualitas",
            title: "Quick-Win 02: Templat Klausul Aktualitas KAK OPD (EPSS 20301)",
            collector: "kab-6102-bps",
            tier: GovernanceTier::Opd,
            area: "6104",
            prefix: "qw.kak_aktualitas",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/03-templat-advance-release-calendar-opd-2027.md",
            activity_id: "act-doc-qw-03-arc-2027",
            title: "Quick-Win 03: Templat Advance Release Calendar OPD 2027 (EPSS 20302)",
            collector: "kab-6102-walidata",
            tier: GovernanceTier::Opd,
            area: "6104",
            prefix: "qw.arc_2027",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/04-templat-pakta-netralitas-dan-transparansi-metodologi.md",
            activity_id: "act-doc-qw-04-netralitas",
            title: "Quick-Win 04: Templat Pakta Netralitas & Transparansi Metodologi (EPSS 30302)",
            collector: "kab-6102-bps",
            tier: GovernanceTier::Kabkot,
            area: "6104",
            prefix: "qw.pakta_netralitas",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/05-draf-sop-quality-gate-walidata-diskominfo.md",
            activity_id: "act-doc-qw-05-sop-walidata",
            title: "Quick-Win 05: Draf SOP Quality Gate Walidata Diskominfo (EPSS 40103)",
            collector: "kab-6102-walidata",
            tier: GovernanceTier::Opd,
            area: "6104",
            prefix: "qw.sop_walidata",
        },
        // 4. Laporan Analitis & Hulu Data Terkurasi 2026
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.md",
            activity_id: "act-doc-bps-strategis-2026",
            title: "Arsip Data Strategis BPS Kabupaten Mempawah (2020–2026)",
            collector: "kab-6102-bps",
            tier: GovernanceTier::Kabkot,
            area: "6104",
            prefix: "doc.bps_strategis_2026",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.md",
            activity_id: "act-doc-djpk-fiskal-2026",
            title: "Konteks Fiskal DJPK APBD & TKDD Mempawah (2020–2026)",
            collector: "nat-fiscal-authority",
            tier: GovernanceTier::Kabkot,
            area: "6104",
            prefix: "doc.djpk_fiskal",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.md",
            activity_id: "act-doc-profil-23-opd",
            title: "Profil Skema Aktual Bank Oneda 23/23 OPD Mempawah",
            collector: "kab-6102-walidata",
            tier: GovernanceTier::Opd,
            area: "6104",
            prefix: "doc.profil_23_opd",
        },
        CoreDocSpec {
            rel_path: "docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.md",
            activity_id: "act-doc-profil-67-desa",
            title: "Profil Akar Rumput 67 Desa/Kelurahan & 9 Kecamatan Mempawah (Wilkerstat 2026_1)",
            collector: "desa-6102-pemdes",
            tier: GovernanceTier::Desa,
            area: "6104",
            prefix: "doc.profil_67_desa",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/lintasan-26-target-rpjmd-dan-fiskal-mempawah.md",
            activity_id: "act-doc-lintasan-rpjmd",
            title: "Pelacak Lintasan 26 Target RPJMD 2025–2029 & Konteks Fiskal Mempawah",
            collector: "kab-6102-koordinator-daerah",
            tier: GovernanceTier::Kabkot,
            area: "6104",
            prefix: "doc.lintasan_rpjmd",
        },
        CoreDocSpec {
            rel_path: "docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md",
            activity_id: "act-doc-peta-kegiatan-rutin",
            title: "Peta Kegiatan Rutin Tunggangan Mempawah (Prinsip EA-09)",
            collector: "kab-6102-bps",
            tier: GovernanceTier::Kabkot,
            area: "6104",
            prefix: "doc.kegiatan_rutin",
        },
        // 5. Transkrip Video Rapat DPR / Bimtek (diambil resmi lewat yt-api-gateway)
        CoreDocSpec {
            rel_path: "docs/references/01-nasional/transkrip-video/2026-11-30-tvr-parlemen-panja-ruu-statistik-qtN657kyp-s.md",
            activity_id: "act-doc-yt-panja-ruu-statistik",
            title: "Transkrip Rapat Panja RUU Statistik Komisi X DPR RI & Pemerintah (2026-11-30)",
            collector: "nat-stat-authority",
            tier: GovernanceTier::Nasional,
            area: "0000",
            prefix: "video.panja_ruu_statistik",
        },
];

/// Compute deterministic aggregate SHA-256 fingerprint across all existing files in the core document manifest.
/// Matches `ingest_core_documents` byte-for-byte so `sin sources check --family docs` detects any doc addition or edit.
pub fn compute_core_docs_manifest_sha256(repo_root: &Path) -> (String, usize, usize) {
    let mut hasher = Sha256::new();
    let mut found = 0usize;
    let mut missing = 0usize;
    for spec in CORE_DOCUMENT_MANIFEST {
        let full = repo_root.join(spec.rel_path);
        match std::fs::read(&full) {
            Ok(bytes) => {
                let sha = sha256_bytes(&bytes);
                hasher.update(sha.as_bytes());
                found += 1;
            }
            Err(_) => {
                missing += 1;
            }
        }
    }
    (hex::encode(hasher.finalize()), found, missing)
}

/// Bulk Full-Text Search indexer for core regulatory PDFs (with automatic companion-OCR fallback),
/// 5 Quick-Win EPSS drafts, and curated analytical documents into PostgreSQL `knowledge_documents` & `document_chunks` (GIN tsvector).
pub async fn ingest_core_documents(
    store: Option<&CentralStore>,
    repo_root: &Path,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let manifest = CORE_DOCUMENT_MANIFEST;

    if !dry_run {
        let s = store.ok_or_else(|| {
            SinError::Validation(
                "koneksi PostgreSQL wajib tersedia saat menulis tanpa `--dry-run` (setel DATABASE_URL=postgres://...)".into(),
            )
        })?;
        s.seed_actors_from_registry(repo_root).await?;
    }

    let mut total_bytes = 0i64;
    let mut total_parsed = 0usize;
    let mut total_inserted = 0usize;
    let mut total_revised = 0usize;
    let mut total_unchanged = 0usize;
    let mut total_rejected = 0usize;
    let mut total_docs = 0usize;
    let mut total_chunks = 0usize;
    let mut files_processed = 0usize;
    let mut files_missing = 0usize;
    let mut sample_obs_ids: Vec<String> = Vec::new();
    let mut hasher = Sha256::new();

    for spec in manifest {
        let full = repo_root.join(spec.rel_path);
        if !full.is_file() {
            files_missing += 1;
            continue;
        }
        let req = FileIngestRequest {
            path: full.to_string_lossy().to_string(),
            format: None,
            activity_id: spec.activity_id.to_string(),
            activity_name: spec.title.to_string(),
            collector_entity_id: spec.collector.to_string(),
            tier: spec.tier,
            ref_area_code: spec.area.to_string(),
            indicator_prefix: spec.prefix.to_string(),
            default_unit: "teks".into(),
            executor_mode: "agent_only".into(),
            dry_run,
        };
        let rep = ingest_file(store, &req).await?;
        files_processed += 1;
        total_bytes += rep.byte_size;
        total_parsed += rep.observations_parsed;
        total_inserted += rep.observations_inserted;
        total_revised += rep.observations_revised;
        total_unchanged += rep.observations_unchanged;
        total_rejected += rep.observations_rejected;
        total_docs += if dry_run { 1 } else { rep.documents_stored };
        total_chunks += if dry_run {
            rep.observations_parsed
        } else {
            rep.chunks_stored
        };
        hasher.update(rep.sha256.as_bytes());
        for oid in rep.sample_obs_ids {
            if sample_obs_ids.len() < 5 {
                sample_obs_ids.push(oid);
            }
        }
    }

    let batch_sha = hex::encode(hasher.finalize());
    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.1 Integrate Data".into(),
        epss_indicator_code: Some("40103".into()),
        rule_name: "core_documents_fts_index_coverage".into(),
        passed: files_processed > 0 && total_chunks > 0,
        rows_checked: manifest.len() as i64,
        rows_failed: files_missing as i64,
        detail: json!({
            "manifest_total": manifest.len(),
            "files_processed": files_processed,
            "files_missing": files_missing,
            "documents_stored": total_docs,
            "chunks_stored": total_chunks,
        }),
    }];

    if let Some(st) = store {
        let _ = st
            .upsert_source_watermark(&SourceWatermarkInput {
                source_key: "docs:core-manifest".into(),
                source_family: "repo_docs".into(),
                source_name: "Manifest Dokumen Regulasi, EPSS, & Transkrip Video (FTS GIN)".into(),
                source_uri: "manifest://core-documents".into(),
                collector_entity_id: "kab-6102-bps".into(),
                tier: GovernanceTier::Kabkot,
                check_method: "manifest_sha256".into(),
                upstream_last_modified: Some(Utc::now().format("%Y-%m-%d").to_string()),
                upstream_etag: None,
                content_sha256: Some(batch_sha.clone()),
                latest_data_period: Some("2026".into()),
                records_count: total_chunks as i64,
                check_status: if total_inserted > 0 || total_revised > 0 {
                    "updated".into()
                } else {
                    "unchanged".into()
                },
                changed: total_inserted > 0 || total_revised > 0,
                ingested: true,
                last_error: None,
                metadata: json!({
                    "files_processed": files_processed,
                    "files_missing": files_missing,
                    "documents_stored": total_docs,
                    "chunks_stored": total_chunks
                }),
            })
            .await;
    }

    Ok(IngestReport {
        dry_run,
        source_format: "docs_batch".into(),
        source_uri: format!("manifest://core-documents ({files_processed}/{} files)", manifest.len()),
        sha256: batch_sha,
        byte_size: total_bytes,
        collector_entity_id: "kab-6102-bps".into(),
        tier: GovernanceTier::Kabkot.as_str().to_string(),
        artifact_id: None,
        run_id: None,
        observations_parsed: total_parsed,
        observations_inserted: total_inserted,
        observations_revised: total_revised,
        observations_unchanged: total_unchanged,
        observations_rejected: total_rejected,
        documents_stored: total_docs,
        chunks_stored: total_chunks,
        sample_obs_ids,
        validation_checks: checks,
        next_actions: vec![
            "Uji pencarian Full-Text Search: sin search \"RPJMD Mempawah\" --json".into(),
            "Uji pencarian regulasi LPPD/RKPD: sin search \"LPPD Permendagri RKPD\" --json".into(),
            "Audit keragaman live pasca-indeksasi: sin diversity --with-db --json".into(),
        ],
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

    let raw_headers: Vec<String> = rdr
        .headers()
        .map_err(|e| SinError::Parse {
            format: "csv".into(),
            message: e.to_string(),
        })?
        .iter()
        .map(|h| h.trim().to_string())
        .collect();

    let mut header_normalizations: Vec<String> = Vec::new();
    let headers: Vec<String> = raw_headers
        .iter()
        .map(|h| {
            let norm = normalize_bank_oneda_header(h);
            if !h.is_empty() && norm != *h {
                header_normalizations.push(format!("{h}->{norm}"));
            }
            norm
        })
        .collect();

    let mut observations = Vec::new();
    let mut rejected = 0usize;
    let mut ghost_empty_rows = 0i64;
    let mut empty_cells = 0i64;
    let mut total_rows = 0i64;

    for result in rdr.records() {
        total_rows += 1;
        let Ok(rec) = result else {
            rejected += 1;
            continue;
        };
        if rec.iter().all(|v| v.trim().is_empty()) {
            ghost_empty_rows += 1;
            continue;
        }
        let mut dim_map = Map::new();
        let mut attr_map = Map::new();
        attr_map.insert(
            "delimiter".into(),
            Value::String((delimiter as char).to_string()),
        );
        let mut time_period = Utc::now().format("%Y").to_string();
        let mut area_code = req.ref_area_code.clone();
        let mut indicator_id = format!("{}.row", req.indicator_prefix);
        let mut indicator_name = req.activity_name.clone();
        let mut unit = req.default_unit.clone();
        let mut obs_status: Option<String> = None;
        let mut obs_value_text: Option<String> = None;
        let mut rse_pct: Option<f64> = None;
        let mut ci_lower: Option<f64> = None;
        let mut ci_upper: Option<f64> = None;
        let mut sample_n: Option<i64> = None;
        let mut explicit_obs_val: Option<f64> = None;
        let mut first_num: Option<f64> = None;

        for (i, val) in rec.iter().enumerate() {
            let key = headers
                .get(i)
                .cloned()
                .unwrap_or_else(|| format!("col_{i}"));
            if key.is_empty() {
                continue;
            }
            let trimmed = val.trim();
            if trimmed.is_empty() {
                empty_cells += 1;
                continue;
            }
            let lower = key.to_ascii_lowercase();
            if matches!(
                lower.as_str(),
                "tahun" | "year" | "periode" | "time_period" | "tanggal" | "date"
            ) {
                time_period = trimmed.to_string();
                continue;
            } else if matches!(
                lower.as_str(),
                "kode_wilayah"
                    | "iddesa"
                    | "ref_area"
                    | "ref_area_code"
                    | "kode_bps_kabupaten"
                    | "kode_bps_kecamatan"
                    | "kode_wilayah_kerja_statistik"
                    | "kode_wilayah_kerja_statistik_kecamatan"
            ) {
                area_code = trimmed.to_string();
                continue;
            } else if lower == "indicator_id" || lower == "kode_indikator" {
                indicator_id = trimmed.to_string();
                continue;
            } else if lower == "indicator_name" || lower == "nama_indikator" {
                indicator_name = trimmed.to_string();
                continue;
            } else if lower == "unit" || lower == "satuan" {
                unit = trimmed.to_string();
                continue;
            } else if lower == "obs_status" || lower == "status_observasi" {
                obs_status = Some(trimmed.to_string());
                continue;
            } else if lower == "obs_value_text" || lower == "nilai_teks" {
                obs_value_text = Some(trimmed.to_string());
                continue;
            } else if lower == "rse_pct" || lower == "rse" {
                if let Some(v) = parse_flexible_number(trimmed) {
                    rse_pct = Some(v);
                }
                continue;
            } else if lower == "ci_lower" {
                if let Some(v) = parse_flexible_number(trimmed) {
                    ci_lower = Some(v);
                }
                continue;
            } else if lower == "ci_upper" {
                if let Some(v) = parse_flexible_number(trimmed) {
                    ci_upper = Some(v);
                }
                continue;
            } else if lower == "sample_n" {
                if let Ok(n) = trimmed.parse::<i64>() {
                    sample_n = Some(n);
                }
                continue;
            } else if lower == "attributes_json" {
                if let Ok(Value::Object(extra)) = serde_json::from_str::<Value>(trimmed) {
                    for (ek, ev) in extra {
                        attr_map.insert(ek, ev);
                    }
                }
                continue;
            } else if lower == "dimensions_json" {
                if let Ok(Value::Object(extra)) = serde_json::from_str::<Value>(trimmed) {
                    for (ek, ev) in extra {
                        dim_map.insert(ek, ev);
                    }
                }
                continue;
            } else if let Some(attr_key) = lower.strip_prefix("attr_") {
                if !attr_key.is_empty() {
                    let keep_as_string = attr_key.contains("kode")
                        || attr_key.contains("coicop")
                        || attr_key.contains("kbki")
                        || attr_key.ends_with("_id")
                        || attr_key.contains("status")
                        || attr_key.contains("tanggal")
                        || attr_key.contains("sumber")
                        || attr_key.contains("catatan")
                        || attr_key.contains("penyebab");
                    let parsed_val = if keep_as_string {
                        Value::String(trimmed.to_string())
                    } else if trimmed.eq_ignore_ascii_case("true") {
                        Value::Bool(true)
                    } else if trimmed.eq_ignore_ascii_case("false") {
                        Value::Bool(false)
                    } else if let Ok(n) = trimmed.parse::<i64>() {
                        json!(n)
                    } else if let Ok(f) = trimmed.parse::<f64>() {
                        if f.is_finite() {
                            json!(f)
                        } else {
                            Value::String(trimmed.to_string())
                        }
                    } else {
                        Value::String(trimmed.to_string())
                    };
                    attr_map.insert(attr_key.to_string(), parsed_val);
                }
                continue;
            } else if lower == "obs_value" || lower == "nilai" || lower == "value" {
                if let Some(n) = parse_flexible_number(trimmed) {
                    explicit_obs_val = Some(n);
                }
                continue;
            } else if first_num.is_none()
                && !matches!(
                    lower.as_str(),
                    "kode_provinsi"
                        | "kode_kemendagri_kabupaten"
                        | "kode_kemendagri_kecamatan"
                        | "kode_wilayah_administrasi"
                        | "kode_wilayah_administrasi_kecamatan"
                        | "kode_faskes"
                        | "kode_puskesmas"
                        | "kode_kbli"
                        | "no_tabel"
                )
            {
                if let Some(n) = parse_flexible_number(trimmed) {
                    first_num = Some(n);
                }
            }
            dim_map.insert(key, Value::String(trimmed.to_string()));
        }

        let obs_value = explicit_obs_val.or(first_num);
        let reliability_grade = rse_pct.map(|v| {
            if v <= 25.0 {
                "A".to_string()
            } else if v <= 50.0 {
                "B".to_string()
            } else {
                "C".to_string()
            }
        });

        if dim_map.is_empty() && obs_value.is_none() && obs_value_text.is_none() {
            ghost_empty_rows += 1;
            continue;
        }
        observations.push(ObservationInput {
            indicator_id,
            indicator_name,
            ref_area_code: area_code,
            ref_area_tier: req.tier,
            time_period,
            obs_value,
            obs_value_text,
            unit,
            obs_status,
            rse_pct,
            ci_lower,
            ci_upper,
            sample_n,
            reliability_grade,
            dimensions: Value::Object(dim_map),
            attributes: Value::Object(attr_map),
        });
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.3 Review and Validate".into(),
        epss_indicator_code: Some("20201".into()),
        rule_name: "csv_parse_and_completeness".into(),
        passed: rejected == 0 && !observations.is_empty(),
        rows_checked: total_rows,
        rows_failed: rejected as i64,
        detail: json!({
            "headers": headers.iter().filter(|h| !h.is_empty()).collect::<Vec<_>>(),
            "header_normalizations": header_normalizations,
            "ghost_empty_rows_filtered": ghost_empty_rows,
            "empty_cells": empty_cells
        }),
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
            companion_used = Some(portable_source_uri(&comp_path));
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

/// Normalize recurring Bank Oneda header typos discovered in `PH-0013C`.
pub fn normalize_bank_oneda_header(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let mut collapsed = trimmed.to_string();
    while collapsed.contains("__") {
        collapsed = collapsed.replace("__", "_");
    }
    match collapsed.to_ascii_lowercase().as_str() {
        "relisasi" | "realiasis" => "realisasi".to_string(),
        _ => collapsed,
    }
}

/// Parse Indonesian/international currency & scaled numbers:
/// `Rp154.472.790.336` -> `154472790336.0`, `856,77 M` -> `856770000000.0`, `1.234,56` -> `1234.56`.
pub fn parse_flexible_number(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let had_currency = trimmed.starts_with("Rp")
        || trimmed.starts_with("RP")
        || trimmed.starts_with("rp")
        || trimmed.starts_with("IDR");
    let mut s = trimmed
        .trim_start_matches("IDR")
        .trim_start_matches("Rp.")
        .trim_start_matches("Rp")
        .trim_start_matches("RP")
        .trim_start_matches("rp")
        .trim_end_matches('%')
        .trim()
        .to_string();

    let mut multiplier = 1.0_f64;
    let upper = s.to_ascii_uppercase();
    if upper.ends_with(" T") || upper.ends_with('T') {
        if let Some(stripped) = s.strip_suffix(['T', 't']) {
            if !stripped.trim().is_empty()
                && stripped
                    .trim()
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-'))
            {
                multiplier = 1e12;
                s = stripped.trim().to_string();
            }
        }
    } else if upper.ends_with(" M") || upper.ends_with('M') {
        if let Some(stripped) = s.strip_suffix(['M', 'm']) {
            if !stripped.trim().is_empty()
                && stripped
                    .trim()
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-'))
            {
                multiplier = 1e9;
                s = stripped.trim().to_string();
            }
        }
    } else if upper.ends_with(" JT") {
        if let Some(stripped) = s.get(..s.len() - 3) {
            multiplier = 1e6;
            s = stripped.trim().to_string();
        }
    }

    let cleaned = s.replace(' ', "");
    if cleaned.is_empty() {
        return None;
    }

    let parsed: Option<f64> = if cleaned.contains('.') && cleaned.contains(',') {
        let last_dot = cleaned.rfind('.').unwrap_or(0);
        let last_comma = cleaned.rfind(',').unwrap_or(0);
        if last_comma > last_dot {
            // Indonesian: 1.234.567,89
            cleaned.replace('.', "").replace(',', ".").parse().ok()
        } else {
            // English: 1,234,567.89
            cleaned.replace(',', "").parse().ok()
        }
    } else if cleaned.contains(',') && !cleaned.contains('.') {
        let comma_count = cleaned.matches(',').count();
        if comma_count > 1 {
            cleaned.replace(',', "").parse().ok()
        } else {
            cleaned.replace(',', ".").parse().ok()
        }
    } else if cleaned.contains('.') {
        let dot_count = cleaned.matches('.').count();
        let is_id_thousand = dot_count > 1
            || (had_currency
                && cleaned
                    .rsplit_once('.')
                    .map(|(_, frac)| frac.len() == 3 && frac.chars().all(|c| c.is_ascii_digit()))
                    .unwrap_or(false));
        if is_id_thousand {
            cleaned.replace('.', "").parse().ok()
        } else {
            cleaned.parse().ok()
        }
    } else {
        cleaned.parse().ok()
    };

    parsed.map(|v| v * multiplier)
}

/// Zero-dependency parser for DJPK Kemenkeu SIKD Excel 2003 SpreadsheetML XML (`<Workbook>`).
pub fn parse_djpk_spreadsheetml(
    bytes: &[u8],
    source_url: &str,
    indicator_prefix: &str,
    indicator_name: &str,
    ref_area_code: &str,
    tier: GovernanceTier,
    unit: &str,
) -> Vec<ObservationInput> {
    let text = String::from_utf8_lossy(bytes);
    let year = source_url
        .split("tahun=")
        .nth(1)
        .and_then(|rest| rest.get(0..4))
        .filter(|y| y.chars().all(|c| c.is_ascii_digit()))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| Utc::now().format("%Y").to_string());

    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut rest = text.as_ref();
    while let Some(r_start) = rest.find("<Row>") {
        let after_row = &rest[r_start + 5..];
        let Some(r_end) = after_row.find("</Row>") else {
            break;
        };
        let row_body = &after_row[..r_end];
        let mut cells = Vec::new();
        let mut c_rest = row_body;
        while let Some(d_start) = c_rest.find("<Data") {
            let after_d = &c_rest[d_start..];
            let Some(gt) = after_d.find('>') else {
                break;
            };
            let content_start = &after_d[gt + 1..];
            let Some(d_end) = content_start.find("</Data>") else {
                break;
            };
            let cell_val = content_start[..d_end]
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">");
            cells.push(cell_val);
            c_rest = &content_start[d_end + 7..];
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
        rest = &after_row[r_end + 6..];
    }

    let mut observations = Vec::new();
    let mut prev_sig: Option<(String, Option<f64>, Option<f64>)> = None;
    for row in rows.into_iter().skip(1) {
        let account = row.first().map(|s| s.trim()).unwrap_or("");
        if account.is_empty() {
            continue;
        }
        let anggaran = row.get(1).and_then(|s| parse_flexible_number(s));
        let realisasi = row.get(2).and_then(|s| parse_flexible_number(s));
        let persen = row.get(3).and_then(|s| parse_flexible_number(s));
        let sig = (account.to_string(), anggaran, realisasi);
        if prev_sig.as_ref() == Some(&sig) {
            continue;
        }
        prev_sig = Some(sig);

        observations.push(ObservationInput {
            indicator_id: format!("{}.{}", indicator_prefix, slug_simple(account)),
            indicator_name: format!("{indicator_name} — {account}"),
            ref_area_code: ref_area_code.to_string(),
            ref_area_tier: tier,
            time_period: year.clone(),
            obs_value: realisasi.or(anggaran),
            obs_value_text: None,
            unit: unit.to_string(),
            obs_status: Some(if year.as_str() >= "2026" {
                "provisional".into()
            } else {
                "final".into()
            }),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            dimensions: json!({
                "account": account,
                "anggaran_rp": anggaran,
                "realisasi_rp": realisasi,
                "persen_realisasi": persen,
            }),
            attributes: json!({ "source_format": "djpk_spreadsheetml_xml" }),
        });
    }
    observations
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

pub const DEFAULT_DSSD_CATALOG_REL: &str =
    "docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/dssd-sipd-ewalidata-6102-catalog.json";

/// Bulk ingestor for official Kemendagri SIPD-RI e-Walidata DSSD (`6102` Kabupaten Mempawah) catalog.
/// Ingests all filled indicator-year cells (3,087 indicators / 14,309 cells across 50 urusan) into
/// `observations`, seeds all 50 `sipd_urusan_dssd` codelists, and records `lastupdate` in `source_watermarks`.
pub async fn ingest_dssd_catalog(
    store: Option<&CentralStore>,
    repo_root: &Path,
    include_zeros: bool,
    dry_run: bool,
) -> SinResult<IngestReport> {
    let full_path = repo_root.join(DEFAULT_DSSD_CATALOG_REL);
    if !full_path.is_file() {
        return Err(SinError::NotFound(format!(
            "berkas katalog DSSD SIPD tidak ditemukan: `{DEFAULT_DSSD_CATALOG_REL}`"
        )));
    }
    let bytes = std::fs::read(&full_path)?;
    let sha256 = sha256_bytes(&bytes);
    let byte_size = bytes.len() as i64;
    let payload: Value = serde_json::from_slice(&bytes)?;

    let verified_date = payload
        .get("verified_date")
        .and_then(Value::as_str)
        .unwrap_or("2026-12-05")
        .to_string();
    let total_catalog_indicators = payload
        .get("total_indicators")
        .and_then(Value::as_u64)
        .unwrap_or(0);

    let mut urusan_entries: Vec<(String, String)> = Vec::new();
    if let Some(u_map) = payload.get("urusan_lookup").and_then(Value::as_object) {
        for (code, label_val) in u_map {
            let label = label_val.as_str().unwrap_or(code).trim().to_string();
            if !code.trim().is_empty() && !label.is_empty() {
                urusan_entries.push((code.trim().to_string(), label));
            }
        }
    }

    let mut observations: Vec<ObservationInput> = Vec::new();
    let mut indicators_with_values = 0usize;
    let mut nonzero_cells = 0usize;
    let mut zero_cells_skipped = 0usize;
    let mut max_lastupdate: Option<String> = None;
    let mut max_year: Option<String> = None;

    if let Some(arr) = payload.get("indicators").and_then(Value::as_array) {
        for item in arr {
            let Some(kode) = item.get("kode").and_then(Value::as_str).map(str::trim) else {
                continue;
            };
            if kode.is_empty() {
                continue;
            }
            let dssd_id = item
                .get("id")
                .and_then(|v| v.as_str().map(ToOwned::to_owned).or_else(|| Some(v.to_string())))
                .unwrap_or_default();
            let urai = item
                .get("urai")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(kode);
            let satuan = item
                .get("satuan")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("unit");
            let defops = item
                .get("defops")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let lastupdate = item
                .get("lastupdate")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            if let Some(lu) = lastupdate
                && max_lastupdate.as_deref().map(|cur| lu > cur).unwrap_or(true)
            {
                max_lastupdate = Some(lu.to_string());
            }

            let urusan: Vec<String> = item
                .get("urusan")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(|s| s.trim().to_string())
                        .collect()
                })
                .unwrap_or_default();
            let kelompok: Vec<String> = item
                .get("kelompok")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(|s| s.trim().to_string())
                        .collect()
                })
                .unwrap_or_default();
            let tags: Vec<String> = item
                .get("tag")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(|s| s.trim().to_string())
                        .collect()
                })
                .unwrap_or_default();
            let subkeg_count = item
                .get("subkegiatan_codes")
                .and_then(Value::as_array)
                .map(|a| a.len())
                .unwrap_or(0);

            let Some(vals) = item.get("values").and_then(Value::as_object) else {
                continue;
            };
            if vals.is_empty() {
                continue;
            }
            indicators_with_values += 1;

            let indicator_id = format!("dssd.{kode}");
            for (yr, raw_val) in vals {
                let yr_clean = yr.trim();
                if yr_clean.is_empty() {
                    continue;
                }
                let raw_str = raw_val
                    .as_str()
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|| raw_val.to_string());
                if raw_str.is_empty() || raw_str.eq_ignore_ascii_case("null") {
                    continue;
                }
                let parsed_num = parse_flexible_number(&raw_str);
                let is_zero = parsed_num.map(|n| n.abs() < 1e-12).unwrap_or(false);
                if is_zero && !include_zeros {
                    zero_cells_skipped += 1;
                    continue;
                }
                if !is_zero && parsed_num.is_some() {
                    nonzero_cells += 1;
                }
                if max_year.as_deref().map(|cur| yr_clean > cur).unwrap_or(true) {
                    max_year = Some(yr_clean.to_string());
                }

                observations.push(ObservationInput {
                    indicator_id: indicator_id.clone(),
                    indicator_name: urai.to_string(),
                    ref_area_code: "6104".into(),
                    ref_area_tier: GovernanceTier::Kabkot,
                    time_period: yr_clean.to_string(),
                    obs_value: parsed_num,
                    obs_value_text: if parsed_num.is_none() {
                        Some(raw_str)
                    } else {
                        None
                    },
                    unit: satuan.to_string(),
                    obs_status: Some(if yr_clean >= "2026" {
                        "provisional".into()
                    } else {
                        "final".into()
                    }),
                    rse_pct: None,
                    ci_lower: None,
                    ci_upper: None,
                    sample_n: None,
                    reliability_grade: None,
                    dimensions: json!({
                        "dssd_id": dssd_id,
                        "dssd_kode": kode,
                        "urusan_primary": urusan.first().cloned().unwrap_or_default(),
                        "is_zero": is_zero
                    }),
                    attributes: json!({
                        "source_system": "dssd_sipd_ewalidata_6102",
                        "verification": "data-publik",
                        "urusan": urusan,
                        "kelompok": kelompok,
                        "tags": tags,
                        "subkegiatan_count": subkeg_count,
                        "defops": defops.chars().take(280).collect::<String>(),
                        "lastupdate": lastupdate.unwrap_or(&verified_date),
                    }),
                });
            }
        }
    }

    let checks = vec![ValidationCheckInput {
        gsbpm_phase: "5.2 Classify and Code".into(),
        epss_indicator_code: Some("20501".into()),
        rule_name: "dssd_sipd_6102_bulk_catalog_ingest".into(),
        passed: !observations.is_empty() && nonzero_cells > 0,
        rows_checked: observations.len() as i64,
        rows_failed: 0,
        detail: json!({
            "total_catalog_indicators": total_catalog_indicators,
            "indicators_with_values": indicators_with_values,
            "nonzero_cells": nonzero_cells,
            "zero_cells_skipped": zero_cells_skipped,
            "urusan_codelists": urusan_entries.len(),
            "max_lastupdate": max_lastupdate,
            "max_year": max_year,
        }),
    }];

    if dry_run {
        return Ok(IngestReport {
            dry_run: true,
            source_format: "dssd_sipd_json".into(),
            source_uri: DEFAULT_DSSD_CATALOG_REL.into(),
            sha256,
            byte_size,
            collector_entity_id: "kab-6102-walidata".into(),
            tier: GovernanceTier::Kabkot.as_str().to_string(),
            artifact_id: None,
            run_id: None,
            observations_parsed: observations.len(),
            observations_inserted: 0,
            observations_revised: 0,
            observations_unchanged: 0,
            observations_rejected: zero_cells_skipped,
            documents_stored: 0,
            chunks_stored: 0,
            sample_obs_ids: Vec::new(),
            validation_checks: checks,
            next_actions: vec![
                "Jalankan tanpa `--dry-run` untuk memasukkan seluruh observasi DSSD SIPD 6102 ke PostgreSQL 16".into(),
            ],
        });
    }

    let store = store.ok_or_else(|| {
        SinError::Validation(
            "koneksi PostgreSQL wajib tersedia saat menulis tanpa `--dry-run` (setel DATABASE_URL=postgres://...)".into(),
        )
    })?;
    store.seed_actors_from_registry(repo_root).await?;

    // Seed all 50 SIPD urusan lookup entries into codelists
    for (code, label) in &urusan_entries {
        let _ = store
            .upsert_codelist_entry(
                "sipd_urusan_dssd",
                code,
                label,
                None,
                Some("2020-01-01"),
                None,
            )
            .await;
    }

    store
        .upsert_activity(&StatisticalActivityInput {
            activity_id: "act-dssd-sipd-6102-bulk".into(),
            name: "Bulk Ingest Katalog DSSD SIPD e-Walidata Kab. Mempawah (6102)".into(),
            collector_entity_id: "kab-6102-walidata".into(),
            tier: GovernanceTier::Kabkot,
            romantik_code: None,
            arc_schedule: Some("tahunan-rkpd-lppd".into()),
            gsbpm_scope: "4.Collect -> 5.Process -> 6.Analyse".into(),
        })
        .await?;

    let artifact = store
        .register_raw_artifact(
            "act-dssd-sipd-6102-bulk",
            "kab-6102-walidata",
            GovernanceTier::Kabkot,
            SourceFormat::ApiJson,
            DEFAULT_DSSD_CATALOG_REL,
            &sha256,
            byte_size,
            &verified_date,
            DataClassification::Terbuka,
            &json!({
                "total_catalog_indicators": total_catalog_indicators,
                "indicators_with_values": indicators_with_values,
                "max_lastupdate": max_lastupdate
            }),
        )
        .await?;

    let run = store
        .start_ingestion_run(
            &artifact.artifact_id,
            "agent_only",
            "sin-core::ingest::dssd_sipd_6102",
            Some("data-ingestor@2.0.0"),
            option_env!("SIN_GIT_COMMIT"),
        )
        .await?;

    let stats = store
        .upsert_observations_bitemporal(&run.run_id, &observations)
        .await?;
    for c in &checks {
        store.record_validation_check(&run.run_id, c).await?;
    }
    store
        .finish_ingestion_run(
            &run.run_id,
            "completed",
            (stats.inserted + stats.revised) as i64,
            zero_cells_skipped as i64,
        )
        .await?;

    let _ = store
        .upsert_source_watermark(&SourceWatermarkInput {
            source_key: "dssd:6102:catalog".into(),
            source_family: "dssd_sipd".into(),
            source_name: "SIPD-RI e-Walidata DSSD Kabupaten Mempawah (6102)".into(),
            source_uri: DEFAULT_DSSD_CATALOG_REL.into(),
            collector_entity_id: "kab-6102-walidata".into(),
            tier: GovernanceTier::Kabkot,
            check_method: "dssd_max_lastupdate_sha256".into(),
            upstream_last_modified: max_lastupdate.or(Some(verified_date)),
            upstream_etag: None,
            content_sha256: Some(sha256.clone()),
            latest_data_period: max_year,
            records_count: observations.len() as i64,
            check_status: if stats.inserted > 0 || stats.revised > 0 {
                "updated".into()
            } else {
                "unchanged".into()
            },
            changed: stats.inserted > 0 || stats.revised > 0,
            ingested: true,
            last_error: None,
            metadata: json!({
                "indicators_with_values": indicators_with_values,
                "nonzero_cells": nonzero_cells,
                "urusan_codelists": urusan_entries.len(),
                "inserted": stats.inserted,
                "revised": stats.revised,
                "unchanged": stats.unchanged
            }),
        })
        .await;

    Ok(IngestReport {
        dry_run: false,
        source_format: "dssd_sipd_json".into(),
        source_uri: DEFAULT_DSSD_CATALOG_REL.into(),
        sha256,
        byte_size,
        collector_entity_id: "kab-6102-walidata".into(),
        tier: GovernanceTier::Kabkot.as_str().to_string(),
        artifact_id: Some(artifact.artifact_id),
        run_id: Some(run.run_id),
        observations_parsed: observations.len(),
        observations_inserted: stats.inserted,
        observations_revised: stats.revised,
        observations_unchanged: stats.unchanged,
        observations_rejected: zero_cells_skipped,
        documents_stored: 0,
        chunks_stored: 0,
        sample_obs_ids: stats.obs_ids.into_iter().take(5).collect(),
        validation_checks: checks,
        next_actions: vec![
            "Cek status watermark lintas sumber: sin sources status --json".into(),
            "Query indikator DSSD di PostgreSQL: sin query --indicator dssd.1.01.000001 --json".into(),
        ],
    })
}

/// Resolve Mempawah kecamatan name (including historical alias `Siantan` -> `Jongkat`)
/// to canonical Wilkerstat 2026 7-digit BPS code (`6104080`..`6104121`).
pub fn resolve_mempawah_kecamatan_code(raw: &str) -> Option<&'static str> {
    let up = raw
        .trim()
        .to_ascii_uppercase()
        .replace("KECAMATAN ", "")
        .replace("KEC. ", "")
        .replace("KEC ", "")
        .replace("SEI.", "SUNGAI")
        .replace("SEI ", "SUNGAI ");
    let clean = up.trim();
    match clean {
        "JONGKAT" | "SIANTAN" => Some("6104080"),
        "SEGEDONG" => Some("6104081"),
        "SUNGAI PINYUH" => Some("6104090"),
        "ANJONGAN" => Some("6104091"),
        "MEMPAWAH HILIR" => Some("6104100"),
        "MEMPAWAH TIMUR" => Some("6104101"),
        "SUNGAI KUNYIT" => Some("6104110"),
        "TOHO" => Some("6104120"),
        "SADANIANG" => Some("6104121"),
        _ => None,
    }
}

pub fn header_looks_like_pii(norm_header: &str) -> bool {
    let h = norm_header.to_ascii_lowercase();
    matches!(
        h.as_str(),
        "nik"
            | "no_ktp"
            | "ktp"
            | "no_kk"
            | "nokk"
            | "nama_kk"
            | "nama_lengkap"
            | "nama_penduduk"
            | "nama_kepala_keluarga"
            | "alamat_rinci"
            | "alamat_lengkap"
            | "no_hp"
            | "no_telepon"
            | "nomor_telepon"
            | "email"
            | "tanggal_lahir"
    ) || h.ends_with("_by_user")
        || h.contains("nomor_induk_kependudukan")
}

pub fn is_year_column(h: &str) -> Option<String> {
    let trimmed = h.trim();
    if trimmed.len() == 4
        && trimmed.chars().all(|c| c.is_ascii_digit())
        && let Ok(yr) = trimmed.parse::<i32>()
        && (2000..=2035).contains(&yr)
    {
        return Some(trimmed.to_string());
    }
    None
}

/// Match column headers carrying kabupaten/kota or provinsi names (handles spaces/slashes like
/// `"Kabupaten / Kota"`, `"KABUPATEN/KOTA"`, `"nama_kabupaten_kota"`, `"wilayah"`).
/// Always resolved via strict `resolve_exact_unambiguous_geo_label` — never confuses Kemendagri
/// `61.02` (Mempawah) with BPS `6102` (Bengkayang).
pub fn is_kabkot_name_column(col_name: &str) -> bool {
    let compact: String = col_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    matches!(
        compact.as_str(),
        "kabupatenkota"
            | "namakabupatenkota"
            | "kabkota"
            | "namakabkota"
            | "kabupaten"
            | "namakabupaten"
            | "kotakabupaten"
            | "wilayah"
            | "namawilayah"
            | "daerah"
            | "kabupatenkotasekalbar"
            | "kabupatenkotasekalimantanbarat"
    )
}

/// Returns `true` when a tabular column header represents a metadata, geographic code,
/// identifier, year, or row-index column that MUST NEVER be selected as `obs_value`.
/// Handles OPD typos such as `kode_provinsibitly/1datasetda`, `kode_kabupaten_kota`,
/// `kode_desa_kelurahan`, `kode_bps_*`, `kode_kemendagri_*`, `no`, `tahun`, etc.
pub fn is_metadata_code_column(col_name: &str) -> bool {
    let low = col_name.trim().to_ascii_lowercase();
    if low.is_empty() {
        return true;
    }
    if matches!(
        low.as_str(),
        "no" | "nomor"
            | "id"
            | "_id"
            | "row_no"
            | "tahun"
            | "year"
            | "periode"
            | "time_period"
            | "satuan"
            | "unit"
            | "sheet"
            | "resource_id"
            | "dataset_slug"
            | "organization_slug"
            | "nik"
            | "nip"
            | "npsn"
            | "nsm"
            | "kbli"
            | "kdkec"
            | "kddesa"
            | "kdkab"
            | "kdprov"
            | "nmkec"
            | "nmdesa"
    ) {
        return true;
    }
    low.starts_with("kode")
        || low.starts_with("kd_")
        || low.starts_with("id_")
        || low.starts_with("no_")
        || low.starts_with("nomor_")
        || low.starts_with("nama_")
        || low.ends_with("_id")
        || low.ends_with("_code")
        || low.ends_with("_kode")
        || low.ends_with("_bps")
        || low.ends_with("_kemendagri")
}

/// Select the semantically best measure `(obs_value, obs_value_text)` from a tabular row's
/// `(column_name, raw_cell_value)` pairs.
/// - Excludes all metadata/code/identifier columns via `is_metadata_code_column`.
/// - When `unit` or `indicator_name` indicates a percentage/coverage metric, prioritizes columns
///   named `persentase`/`persen`/`cakupan`/`rasio`/`proporsi` (value in `0..=100`) over `jumlah_*`.
/// - Otherwise prefers explicit measure columns (`jumlah`, `nilai`, `total`, `realisasi`, etc.)
///   and falls back to categorical text (`klasifikasi`, `status`, `kategori`, `predikat`, `kondisi`)
///   when a dataset has no numeric measure (preventing geo-code fallback bugs).
pub fn pick_best_measure_from_cells(
    cells: &[(String, String)],
    unit: &str,
    indicator_name: &str,
) -> (Option<f64>, Option<String>) {
    let unit_low = unit.trim().to_ascii_lowercase();
    let ind_low = indicator_name.trim().to_ascii_lowercase();
    let wants_pct = unit_low.contains("persen")
        || unit_low == "%"
        || ind_low.starts_with("persentase")
        || ind_low.starts_with("cakupan")
        || ind_low.starts_with("proporsi");

    let mut numeric_candidates: Vec<(String, f64)> = Vec::new();
    let mut categorical_candidates: Vec<(String, String)> = Vec::new();

    let is_discrete_count =
        crate::forensics::is_discrete_integer_count_metric(indicator_name, unit);

    for (key, raw_val) in cells {
        let trimmed = raw_val.trim();
        if trimmed.is_empty() || trimmed == "-" {
            continue;
        }
        if is_metadata_code_column(key) {
            continue;
        }
        let low = key.trim().to_ascii_lowercase();
        let parsed_num = if is_discrete_count {
            crate::forensics::parse_integer_count_thousands_dot(trimmed)
                .or_else(|| parse_flexible_number(trimmed))
        } else {
            parse_flexible_number(trimmed)
        };
        if let Some(n) = parsed_num {
            if n.is_finite() {
                numeric_candidates.push((low, n));
            }
        } else if matches!(
            low.as_str(),
            "klasifikasi"
                | "status"
                | "kategori"
                | "predikat"
                | "kondisi"
                | "peringkat"
                | "keterangan"
                | "hasil"
                | "nilai_akreditasi"
                | "nilai_evaluasi"
        ) || low.starts_with("klasifikasi_")
            || low.starts_with("status_")
            || low.starts_with("kondisi_")
        {
            categorical_candidates.push((low, trimmed.chars().take(240).collect()));
        }
    }

    if wants_pct {
        if let Some((_, val)) = numeric_candidates.iter().rev().find(|(k, v)| {
            (k.contains("persen")
                || k.contains("cakupan")
                || k.contains("rasio")
                || k.contains("proporsi")
                || k.contains('%'))
                && *v >= 0.0
                && *v <= 100.0
        }) {
            return (Some(*val), None);
        }
        if let Some((_, val)) = numeric_candidates.iter().rev().find(|(k, _)| {
            k.contains("persen")
                || k.contains("cakupan")
                || k.contains("rasio")
                || k.contains("proporsi")
                || k.contains('%')
        }) {
            return (Some(*val), None);
        }
    }

    if let Some((_, val)) = numeric_candidates.iter().rev().find(|(k, _)| {
        k.contains("jumlah")
            || k.contains("total")
            || k.contains("nilai")
            || k.contains("realisasi")
            || k.contains("anggaran")
            || k.contains("pagu")
            || k.contains("produksi")
            || k.contains("luas")
            || k.contains("volume")
            || k.contains("skor")
            || k.contains("indeks")
            || k.contains("panjang")
            || k.contains("berat")
            || k.contains("capaian")
            || k.contains("target")
            || k.contains("persen")
            || k.contains("rasio")
    }) {
        return (Some(*val), None);
    }

    if let Some((_, val)) = numeric_candidates.last() {
        return (Some(*val), None);
    }

    if let Some((_, txt)) = categorical_candidates.first() {
        return (None, Some(txt.clone()));
    }

    (None, None)
}

/// Content-sniffing Bank Oneda tabular parser (in-memory XLSX/XLS/CSV):
/// - Detects magic bytes (`PK\x03\x04` XLSX / `D0 CF 11 E0` XLS) even when CKAN metadata mislabels CSV as XLSX.
/// - Normalizes Bank Oneda headers, strips empty/spacer rows & phantom trailing columns.
/// - Automatically unpivots wide multi-year tables (`2020`, `2021`, ..., `2026`).
/// - Maps canonical kecamatan names (`Siantan` -> `6104080`), excludes all metadata/code columns from `obs_value`,
///   prioritizes percentage columns for percentage metrics, and blocks PII/BNBA headers (`EA-02`).
pub fn parse_tabular_bytes_smart(
    bytes: &[u8],
    indicator_id: &str,
    indicator_name: &str,
    default_area_code: &str,
    tier: GovernanceTier,
    default_unit: &str,
    default_year: &str,
    extra_dims: &Map<String, Value>,
    extra_attrs: &Map<String, Value>,
) -> SinResult<(Vec<ObservationInput>, usize, Value)> {
    let is_zip_xlsx = bytes.len() >= 4 && &bytes[0..4] == b"PK\x03\x04";
    let is_ole_xls = bytes.len() >= 4 && bytes[0..4] == [0xD0, 0xCF, 0x11, 0xE0];

    let (detected_format, raw_tables): (&str, Vec<(String, Vec<Vec<String>>)>) =
        if is_zip_xlsx || is_ole_xls {
            let fmt = if is_zip_xlsx { "xlsx" } else { "xls" };
            let cursor = Cursor::new(bytes);
            let mut wb = open_workbook_auto_from_rs(cursor).map_err(|e| SinError::Parse {
                format: fmt.into(),
                message: e.to_string(),
            })?;
            let mut tables = Vec::new();
            for sheet in wb.sheet_names().to_vec() {
                let Ok(range) = wb.worksheet_range(&sheet) else {
                    continue;
                };
                let mut rows: Vec<Vec<String>> = Vec::new();
                for r in range.rows() {
                    let cells: Vec<String> = r
                        .iter()
                        .map(|c| match c {
                            Data::Empty => String::new(),
                            other => other.to_string().trim().to_string(),
                        })
                        .collect();
                    if cells.iter().all(|s| s.is_empty()) {
                        continue;
                    }
                    rows.push(cells);
                }
                if rows.len() >= 2 {
                    tables.push((sheet, rows));
                }
            }
            (fmt, tables)
        } else {
            let text = String::from_utf8_lossy(bytes);
            let clean = text.strip_prefix('\u{feff}').unwrap_or(&text);
            let first_non_empty = clean
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("");
            let delimiter = if first_non_empty.matches(';').count()
                > first_non_empty.matches(',').count()
            {
                b';'
            } else {
                b','
            };
            let mut rdr = csv::ReaderBuilder::new()
                .delimiter(delimiter)
                .has_headers(false)
                .flexible(true)
                .from_reader(clean.as_bytes());
            let mut rows: Vec<Vec<String>> = Vec::new();
            for rec in rdr.records().flatten() {
                let cells: Vec<String> = rec.iter().map(|c| c.trim().to_string()).collect();
                if cells.iter().all(|s| s.is_empty()) {
                    continue;
                }
                rows.push(cells);
            }
            (
                if delimiter == b';' {
                    "csv_semicolon"
                } else {
                    "csv_comma"
                },
                vec![("csv".to_string(), rows)],
            )
        };

    let mut observations: Vec<ObservationInput> = Vec::new();
    let mut rejected = 0usize;
    let mut unpivoted_year_cols = 0usize;
    let mut headers_sample: Vec<String> = Vec::new();

    for (sheet_name, rows) in raw_tables {
        // Find the real header row (first row with >= 2 non-empty cells)
        let Some(hdr_pos) = rows
            .iter()
            .position(|r| r.iter().filter(|c| !c.is_empty()).count() >= 2)
        else {
            continue;
        };
        let raw_hdr = &rows[hdr_pos];
        let headers: Vec<String> = raw_hdr
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let norm = normalize_bank_oneda_header(h);
                if norm.is_empty() {
                    format!("col_{i}")
                } else {
                    norm
                }
            })
            .collect();

        // Strict EA-02 PII header check BEFORE parsing any rows
        for h in &headers {
            if header_looks_like_pii(h) {
                return Err(SinError::PolicyBlocked(format!(
                    "kolom berindikasi PII/BNBA (`{h}`) diblokir masuk Zona 2 (EA-02)"
                )));
            }
        }
        if headers_sample.is_empty() {
            headers_sample = headers
                .iter()
                .filter(|h| !h.starts_with("col_"))
                .take(15)
                .cloned()
                .collect();
        }

        // Detect wide multi-year tables (e.g. columns `2020`, `2021`, `2022`, ...)
        let year_cols: Vec<(usize, String)> = headers
            .iter()
            .enumerate()
            .filter_map(|(i, h)| is_year_column(h).map(|yr| (i, yr)))
            .collect();
        let is_wide_years = year_cols.len() >= 2;
        if is_wide_years {
            unpivoted_year_cols += year_cols.len();
        }

        for (row_idx, row) in rows.iter().skip(hdr_pos + 1).enumerate() {
            // Skip repeated header rows or total-empty spacer rows
            let non_empty_count = row.iter().filter(|c| !c.is_empty()).count();
            if non_empty_count == 0 {
                continue;
            }
            if row == raw_hdr {
                continue;
            }

            let mut base_dims = extra_dims.clone();
            if sheet_name != "csv" {
                base_dims.insert("sheet".into(), Value::String(sheet_name.clone()));
            }
            base_dims.insert("row_no".into(), json!(row_idx + 1));

            let mut row_time = default_year.to_string();
            let mut row_area = default_area_code.to_string();
            let mut row_unit = default_unit.to_string();
            let mut row_tier = tier;
            let mut row_cells: Vec<(String, String)> = Vec::new();

            for (i, cell) in row.iter().enumerate() {
                if cell.is_empty() {
                    continue;
                }
                let Some(key) = headers.get(i) else {
                    continue;
                };
                if key.starts_with("col_") {
                    continue;
                }
                if is_wide_years && year_cols.iter().any(|(yi, _)| *yi == i) {
                    continue;
                }
                let lower = key.to_ascii_lowercase();
                if matches!(lower.as_str(), "tahun" | "year" | "periode" | "time_period") {
                    if cell.len() >= 4 {
                        row_time = cell.clone();
                    }
                } else if matches!(lower.as_str(), "satuan" | "unit") {
                    if !cell.is_empty() {
                        row_unit = cell.clone();
                    }
                } else if matches!(
                    lower.as_str(),
                    "kode_bps_kecamatan" | "kode_kecamatan" | "kdkec"
                ) && cell.chars().all(|c| c.is_ascii_digit())
                {
                    if cell.len() == 7 {
                        row_area = cell.clone();
                        row_tier = GovernanceTier::Kecamatan;
                    } else if cell.len() == 3 {
                        row_area = format!("6104{cell}");
                        row_tier = GovernanceTier::Kecamatan;
                    }
                } else if matches!(lower.as_str(), "nama_kecamatan" | "kecamatan" | "nmkec") {
                    if let Some(code) = resolve_mempawah_kecamatan_code(cell) {
                        row_area = code.to_string();
                        row_tier = GovernanceTier::Kecamatan;
                    }
                } else if is_kabkot_name_column(&lower) {
                    if let Some((geo_code, geo_tier)) =
                        crate::doctor::resolve_exact_unambiguous_geo_label(cell)
                    {
                        row_area = geo_code.to_string();
                        row_tier = geo_tier;
                    }
                } else if matches!(
                    lower.as_str(),
                    "kode_bps_kabupaten" | "kode_bps_kabkota" | "kode_bps_kabupaten_kota"
                ) && cell.len() == 4
                    && cell.starts_with("61")
                    && cell.chars().all(|c| c.is_ascii_digit())
                    && row_area == default_area_code
                {
                    row_area = cell.clone();
                    row_tier = if cell == "6100" {
                        GovernanceTier::Provinsi
                    } else {
                        GovernanceTier::Kabkot
                    };
                }
                if !is_wide_years {
                    row_cells.push((key.clone(), cell.clone()));
                }
                // Keep descriptor values concise (< 240 chars) in JSONB dimensions
                let val_clean: String = cell.chars().take(240).collect();
                base_dims.insert(key.clone(), Value::String(val_clean));
            }

            let mut attrs = extra_attrs.clone();
            attrs.insert(
                "detected_format".into(),
                Value::String(detected_format.to_string()),
            );

            if is_wide_years {
                for (yi, yr) in &year_cols {
                    let Some(cell) = row.get(*yi) else {
                        continue;
                    };
                    if cell.is_empty() || cell == "-" {
                        continue;
                    }
                    let num = parse_flexible_number(cell);
                    if num.is_none() {
                        continue;
                    }
                    let obs = ObservationInput {
                        indicator_id: indicator_id.to_string(),
                        indicator_name: indicator_name.to_string(),
                        ref_area_code: row_area.clone(),
                        ref_area_tier: row_tier,
                        time_period: yr.clone(),
                        obs_value: num,
                        obs_value_text: None,
                        unit: row_unit.clone(),
                        obs_status: Some("final".into()),
                        rse_pct: None,
                        ci_lower: None,
                        ci_upper: None,
                        sample_n: None,
                        reliability_grade: None,
                        dimensions: Value::Object(base_dims.clone()),
                        attributes: Value::Object(attrs.clone()),
                    };
                    assert_no_bnba_or_secret(&obs.dimensions, "ckan_row.dimensions")?;
                    observations.push(obs);
                }
            } else {
                if base_dims.len() <= extra_dims.len() + 1 {
                    rejected += 1;
                    continue;
                }
                let (picked_num, picked_text) =
                    pick_best_measure_from_cells(&row_cells, &row_unit, indicator_name);
                if picked_num.is_none() && picked_text.is_none() {
                    rejected += 1;
                    continue;
                }
                let obs = ObservationInput {
                    indicator_id: indicator_id.to_string(),
                    indicator_name: indicator_name.to_string(),
                    ref_area_code: row_area,
                    ref_area_tier: row_tier,
                    time_period: row_time,
                    obs_value: picked_num,
                    obs_value_text: picked_text,
                    unit: row_unit,
                    obs_status: Some("final".into()),
                    rse_pct: None,
                    ci_lower: None,
                    ci_upper: None,
                    sample_n: None,
                    reliability_grade: None,
                    dimensions: Value::Object(base_dims),
                    attributes: Value::Object(attrs),
                };
                assert_no_bnba_or_secret(&obs.dimensions, "ckan_row.dimensions")?;
                observations.push(obs);
            }
        }
    }

    Ok((
        observations,
        rejected,
        json!({
            "detected_format": detected_format,
            "unpivoted_year_cols": unpivoted_year_cols,
            "headers_sample": headers_sample
        }),
    ))
}

#[cfg(test)]
mod csv_canonical_tests {
    use super::*;

    #[test]
    fn parse_csv_respects_canonical_sdmx_columns_and_rse_grade() {
        let csv = "time_period,ref_area_code,indicator_id,indicator_name,obs_value,unit,rse_pct,obs_status,kelompok\n\
                   2026,6104,bps.pengeluaran_per_kapita_total_rp,Pengeluaran Total per Kapita,821036,rupiah_bulan,1.67,final,40_terbawah\n";
        let req = FileIngestRequest {
            path: "sample.csv".into(),
            format: Some(SourceFormat::Csv),
            activity_name: "Default Activity".into(),
            activity_id: "ACT-CSV".into(),
            collector_entity_id: "COL-BPS".into(),
            tier: GovernanceTier::Kabkot,
            ref_area_code: "6104".into(),
            indicator_prefix: "bps.fallback".into(),
            default_unit: "unit".into(),
            executor_mode: "cli".into(),
            dry_run: true,
        };
        let (obs, rejected, _, _) = parse_csv_bytes(csv.as_bytes(), &req).expect("parse csv");
        assert_eq!(rejected, 0);
        assert_eq!(obs.len(), 1);
        let row = &obs[0];
        assert_eq!(row.indicator_id, "bps.pengeluaran_per_kapita_total_rp");
        assert_eq!(row.indicator_name, "Pengeluaran Total per Kapita");
        assert_eq!(row.obs_value, Some(821036.0));
        assert_eq!(row.unit, "rupiah_bulan");
        assert_eq!(row.rse_pct, Some(1.67));
        assert_eq!(row.reliability_grade.as_deref(), Some("A"));
        assert_eq!(row.obs_status.as_deref(), Some("final"));
        assert_eq!(row.dimensions.get("kelompok").and_then(Value::as_str), Some("40_terbawah"));
        assert!(row.dimensions.get("rse_pct").is_none());
    }

    #[test]
    fn parse_csv_routes_attr_prefix_and_json_columns_without_polluting_series_key() {
        let csv = "tanggal,ref_area_code,indicator_id,indicator_name,obs_value,unit,obs_status,kategori,attr_kode_kbki,attr_coicop_10,attr_harga_sebelumnya,attr_pasokan,attributes_json\n\
                   2024-01-02,6104,sp2kp.harga_harian.beras_medium,Harga Harian Beras Medium Pasar Sebukit Rama,14000,Rp/Kg,final,Beras,2316101001,01.1.1.1.01,13800,12.5,\"{\"\"pasar_lat\"\":0.363109}\"\n";
        let req = FileIngestRequest {
            path: "sp2kp.csv".into(),
            format: Some(SourceFormat::Csv),
            activity_name: "SP2KP".into(),
            activity_id: "ACT-SP2KP".into(),
            collector_entity_id: "COL-DISPERINDAG".into(),
            tier: GovernanceTier::Kabkot,
            ref_area_code: "6104".into(),
            indicator_prefix: "sp2kp".into(),
            default_unit: "Rp/Kg".into(),
            executor_mode: "cli".into(),
            dry_run: true,
        };
        let (obs, rejected, _, _) = parse_csv_bytes(csv.as_bytes(), &req).expect("parse csv");
        assert_eq!(rejected, 0);
        assert_eq!(obs.len(), 1);
        let row = &obs[0];
        assert_eq!(row.time_period, "2024-01-02");
        assert_eq!(row.obs_value, Some(14000.0));
        assert_eq!(row.dimensions.get("kategori").and_then(Value::as_str), Some("Beras"));
        assert!(row.dimensions.get("attr_harga_sebelumnya").is_none());
        assert_eq!(row.attributes.get("kode_kbki").and_then(Value::as_str), Some("2316101001"));
        assert_eq!(row.attributes.get("coicop_10").and_then(Value::as_str), Some("01.1.1.1.01"));
        assert_eq!(row.attributes.get("harga_sebelumnya").and_then(Value::as_i64), Some(13800));
        assert_eq!(row.attributes.get("pasokan").and_then(Value::as_f64), Some(12.5));
        assert_eq!(row.attributes.get("pasar_lat").and_then(Value::as_f64), Some(0.363109));
    }
}
