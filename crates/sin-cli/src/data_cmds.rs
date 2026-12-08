use sin_core::{
    ActivityListResponse, ActorListResponse, ArtifactListResponse, CentralStore,
    CodelistListResponse, DocumentDetailResponse, DocumentListResponse, IndicatorDetailResponse,
    IndicatorListResponse, IngestionRunListResponse, QueryFilter, QueryResult, RawArtifactRecord,
    SinError, SinResult,
};

use crate::remote::RemoteClient;

/// Execute a single-page or bounded multi-page (`--all-pages`) observation query transparently over Remote API or Local PostgreSQL.
pub async fn run_query_with_pagination(
    remote: Option<&RemoteClient>,
    database_url: &str,
    mut filter: QueryFilter,
    all_pages: bool,
    max_pages: usize,
) -> SinResult<QueryResult> {
    let cap_pages = if all_pages { max_pages.clamp(1, 200) } else { 1 };
    let local_store = if remote.is_none() {
        Some(CentralStore::connect(database_url).await?)
    } else {
        None
    };

    let mut combined: Option<QueryResult> = None;
    for _ in 0..cap_pages {
        let page = match (remote, local_store.as_ref()) {
            (Some(client), _) => client.query_observations(&filter).await?,
            (None, Some(store)) => store.query_observations(&filter).await?,
            _ => unreachable!(),
        };
        let next_cur = page.next_cursor.clone();
        let has_more = page.has_more;

        match &mut combined {
            None => combined = Some(page),
            Some(acc) => {
                acc.observations.extend(page.observations);
                acc.count = acc.observations.len();
                acc.has_more = has_more;
                acc.next_cursor = next_cur.clone();
                acc.next_page = page.next_page;
                acc.next_actions = page.next_actions;
            }
        }

        if !has_more || next_cur.is_none() {
            break;
        }
        filter.cursor = next_cur;
    }

    Ok(combined.expect("at least 1 page"))
}

pub fn emit_query_format(res: &QueryResult, format: &str, json_mode: bool) -> SinResult<()> {
    match format.trim().to_ascii_lowercase().as_str() {
        "csv" => {
            let csv = CentralStore::format_observations_csv(&res.observations)?;
            print!("{csv}");
            Ok(())
        }
        "ndjson" | "jsonl" => {
            for obs in &res.observations {
                println!("{}", serde_json::to_string(obs)?);
            }
            Ok(())
        }
        "json" => {
            println!("{}", serde_json::to_string_pretty(res)?);
            Ok(())
        }
        "table" => {
            print_query_table(res);
            Ok(())
        }
        "auto" => {
            if json_mode {
                println!("{}", serde_json::to_string_pretty(res)?);
            } else {
                print_query_table(res);
            }
            Ok(())
        }
        other => Err(SinError::Validation(format!(
            "format output tidak dikenal: `{other}` (gunakan: auto | json | ndjson | csv | table)"
        ))),
    }
}

pub fn print_query_table(r: &QueryResult) {
    println!(
        "Observasi: {} | has_more: {} | Konteks: {} | Validasi: {}",
        r.count,
        r.has_more,
        r.expert_contexts.len(),
        r.validation_checks.len()
    );
    for obs in r.observations.iter().take(25) {
        let val_s = obs
            .obs_value
            .map(|v| v.to_string())
            .or_else(|| obs.obs_value_text.clone())
            .unwrap_or_else(|| "-".into());
        println!(
            "- {} | {} [{}] {} = {} {} ({} | {})",
            obs.obs_id,
            obs.indicator_id,
            obs.ref_area_code,
            obs.time_period,
            val_s,
            obs.unit,
            obs.obs_status,
            obs.collector_entity_id
        );
    }
    if let Some(ref c) = r.next_cursor {
        println!("Halaman berikutnya (--cursor): {c}");
    }
}

pub fn print_indicators_human(r: &IndicatorListResponse) {
    println!(
        "Indikator ditemukan: {} (has_more={})",
        r.count, r.has_more
    );
    for i in &r.indicators {
        let stats = match (i.current_rows, &i.min_period, &i.max_period) {
            (Some(n), Some(a), Some(b)) => format!(" | {n} baris ({a}..{b})"),
            (Some(n), _, _) => format!(" | {n} baris"),
            _ => String::new(),
        };
        println!("- {} [{}] — {}{}", i.indicator_id, i.unit, i.name, stats);
    }
    if let Some(ref c) = r.next_cursor {
        println!("Lanjut: sin indicators list --cursor {c}");
    }
}

pub fn print_indicator_detail_human(d: &IndicatorDetailResponse) {
    println!("Indikator   : {} — {}", d.indicator_id, d.name);
    println!("Satuan      : {} (observed: {:?})", d.unit, d.units_observed);
    println!(
        "Cakupan     : {} baris aktif ({} total) | periode {:?}..{:?} | {} wilayah",
        d.current_rows, d.total_rows_with_history, d.min_period, d.max_period, d.areas_count
    );
    println!("Pengumpul   : {:?}", d.collectors);
    println!("Dimensi JSON: {:?}", d.dimension_keys);
    println!("Atribut JSON: {:?}", d.attribute_keys);
    if let Some(ref rows) = d.sample_observations {
        println!("Contoh ({} baris):", rows.len());
        for o in rows {
            println!(
                "  - [{}] {} = {:?} {} ({})",
                o.ref_area_code, o.time_period, o.obs_value, o.unit, o.obs_status
            );
        }
    }
}

pub fn print_documents_human(r: &DocumentListResponse) {
    println!("Dokumen ter-ingest: {} (has_more={})", r.count, r.has_more);
    for d in &r.documents {
        println!(
            "- {} [{} | {} | {} chunks] {} ({})",
            d.doc_id, d.doc_type, d.tier, d.chunks_total, d.title, d.source_uri
        );
    }
    if let Some(ref c) = r.next_cursor {
        println!("Lanjut: sin documents list --cursor {c}");
    }
}

pub fn print_document_detail_human(d: &DocumentDetailResponse) {
    println!("Dokumen   : {} — {}", d.document.doc_id, d.document.title);
    println!(
        "Tipe/Tier : {} / {} | Chunks: {} | Sumber: {}",
        d.document.doc_type, d.document.tier, d.document.chunks_total, d.document.source_uri
    );
    if let Some(ref chunks) = d.chunks {
        for c in chunks {
            let preview: String = c.content.chars().take(160).collect();
            println!(
                "  [chunk #{} hal {:?}] {}",
                c.chunk_index, c.page_number, preview
            );
        }
        if let Some(ref next) = d.chunks_next_cursor {
            println!("Chunk berikutnya (--chunk-cursor): {next}");
        }
    }
}

pub fn print_codelists_human(r: &CodelistListResponse) {
    println!("Entri codelist: {} (has_more={})", r.count, r.has_more);
    for e in &r.entries {
        println!("- {}:{} — {}", e.codelist_id, e.code, e.label);
    }
    if let Some(ref c) = r.next_cursor {
        println!("Lanjut: sin codelists --cursor {c}");
    }
}

pub fn print_activities_human(r: &ActivityListResponse) {
    println!("Aktivitas statistik: {} (has_more={})", r.count, r.has_more);
    for a in &r.activities {
        println!(
            "- {} [{} | {} | {} artefak] {}",
            a.activity_id, a.tier, a.collector_entity_id, a.artifacts_count, a.name
        );
    }
    if let Some(ref c) = r.next_cursor {
        println!("Lanjut: sin activities --cursor {c}");
    }
}

pub fn print_actors_human(r: &ActorListResponse) {
    println!("Aktor/Produsen data: {} (has_more={})", r.count, r.has_more);
    for a in &r.actors {
        println!("- {} [{} | {}] {}", a.entity_id, a.tier, a.role, a.display_name);
    }
}

pub fn print_runs_human(r: &IngestionRunListResponse) {
    println!("Ingestion runs: {} (has_more={})", r.count, r.has_more);
    for item in &r.runs {
        println!(
            "- {} [{} | {} | +{} / rej {}] {} ({})",
            item.run.run_id,
            item.run.status,
            item.run.started_at,
            item.run.rows_ingested,
            item.run.rows_rejected,
            item.activity_id,
            item.source_uri
        );
    }
    if let Some(ref c) = r.next_cursor {
        println!("Lanjut: sin runs --cursor {c}");
    }
}

pub fn print_artifacts_human(r: &ArtifactListResponse) {
    println!("Bronze artifacts: {} (has_more={})", r.count, r.has_more);
    for a in &r.artifacts {
        println!(
            "- {} [{} | {} B | {}] {} ({})",
            a.artifact_id,
            a.source_format,
            a.byte_size,
            &a.sha256[..12.min(a.sha256.len())],
            a.activity_id,
            a.source_uri
        );
    }
    if let Some(ref c) = r.next_cursor {
        println!("Lanjut: sin artifacts list --cursor {c}");
    }
}

pub fn print_artifact_detail_human(a: &RawArtifactRecord) {
    println!("Artifact  : {}", a.artifact_id);
    println!("Activity  : {} ({})", a.activity_id, a.collector_entity_id);
    println!("Format    : {} | {} bytes | tier {}", a.source_format, a.byte_size, a.tier);
    println!("SHA-256   : {}", a.sha256);
    println!("Source URI: {}", a.source_uri);
    println!("Fetched At: {}", a.fetched_at);
}
