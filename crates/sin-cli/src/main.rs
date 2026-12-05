use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use schemars::schema_for;
use serde_json::{Value, json};
use sin_core::ingest::{ingest_api, ingest_file, ingest_mempawah_snapshot};
use sin_core::{
    ApiIngestRequest, CentralStore, EXIT_OK, ExecutorFilter, FileIngestRequest, GovernanceTier,
    IngestReport, ProvenanceTrace, QualityReport, QueryFilter, QueryResult, SinError, SinResult,
    SourceFormat, TodoQuery, TodoReport, mask_items, query_todos,
};

#[derive(Parser)]
#[command(
    name = "sin",
    version,
    about = "Agent-Ready CLI Sistem Insight Nasional — pemilah tugas human/agent/hybrid, ingest multi-format, query SDMX+ berpasangan konteks, trace provenance, & monitor kualitas GSBPM/EPSS."
)]
struct Cli {
    /// Direktori akar repositori (otomatis dicari ke atas bila dikosongkan).
    #[arg(long, global = true, env = "SIN_REPO_ROOT")]
    repo_root: Option<PathBuf>,

    /// URL database sentral (`sqlite://...` atau `postgres://...`). Default lokal: `.sin/central.sqlite`.
    #[arg(long, global = true, env = "DATABASE_URL")]
    database_url: Option<String>,

    /// Keluaran JSON murni pada stdout (otomatis aktif saat output di-pipe).
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Tampilkan daftar to-do roadmap terpisah: human_only, agent_only, atau hybrid.
    Todo {
        /// Filter eksekutor: all | human | agent | hybrid
        #[arg(long, default_value = "all")]
        executor: String,
        /// Hanya tampilkan tugas yang tidak terblokir dependensi (siap dikerjakan).
        #[arg(long)]
        ready: bool,
        /// Filter gelombang (mis. "Wave 1B", "Wave 2").
        #[arg(long)]
        wave: Option<String>,
        /// Filter prioritas (mis. "P0", "P1").
        #[arg(long)]
        tier: Option<String>,
        /// Sertakan item yang sudah selesai.
        #[arg(long)]
        include_done: bool,
        /// Sertakan item on-demand/deferred (Wave 2B).
        #[arg(long)]
        include_deferred: bool,
        /// Batasi kolom JSON pada array items agar hemat token (pisahkan koma).
        #[arg(long)]
        fields: Option<String>,
    },

    /// Ingest sumber data lintas format (CSV, Excel, PDF, API, Snapshot) dengan provenance penuh.
    Ingest {
        #[command(subcommand)]
        source: IngestCommands,
    },

    /// Query observasi SDMX+ wajib berpasangan konteks pakar & status validasi.
    Query {
        #[arg(long)]
        indicator: Option<String>,
        #[arg(long)]
        area: Option<String>,
        #[arg(long)]
        tier: Option<String>,
        #[arg(long)]
        period: Option<String>,
        #[arg(long)]
        collector: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: i64,
        #[arg(long)]
        no_context: bool,
        #[arg(long)]
        no_quality: bool,
    },

    /// Telusur rantai provenance penuh (W3C PROV-O) dari satu obs_id sampai pengumpul data.
    Trace {
        obs_id: String,
    },

    /// Laporan monitoring kualitas validasi GSBPM & kesiapan indikator EPSS.
    Quality {
        #[arg(long)]
        collector: Option<String>,
        #[arg(long)]
        epss: Option<String>,
    },

    /// Introspeksi JSON Schema offline untuk agen AI (todo | ingest | query | trace | quality).
    Schema {
        target: String,
    },
}

#[derive(Subcommand)]
enum IngestCommands {
    /// Ingest berkas lokal (CSV, Excel .xlsx/.xls/.ods, PDF, JSON/GeoJSON).
    File {
        path: String,
        #[arg(long)]
        format: Option<String>,
        #[arg(long)]
        activity: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        collector: String,
        #[arg(long, default_value = "kabkot")]
        tier: String,
        #[arg(long, default_value = "6104")]
        area: String,
        #[arg(long, default_value = "sectoral")]
        prefix: String,
        #[arg(long, default_value = "nilai")]
        unit: String,
        #[arg(long, default_value = "hybrid")]
        executor_mode: String,
        #[arg(long)]
        dry_run: bool,
    },

    /// Ingest endpoint REST/JSON publik dengan sanitasi PII petugas otomatis.
    Api {
        url: String,
        #[arg(long)]
        activity: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        collector: String,
        #[arg(long, default_value = "nasional")]
        tier: String,
        #[arg(long, default_value = "6104")]
        area: String,
        #[arg(long)]
        indicator: String,
        #[arg(long, default_value = "nilai")]
        unit: String,
        #[arg(long, default_value = "agent_only")]
        executor_mode: String,
        #[arg(long)]
        dry_run: bool,
    },

    /// Muat snapshot publik Mempawah (BPS WebAPI + Bank Oneda) ke database sentral.
    Snapshot {
        #[arg(
            long,
            default_value = "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/snapshot-makro-sektoral.json"
        )]
        path: String,
        #[arg(long)]
        dry_run: bool,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let json_mode = cli.json || !std::io::stdout().is_terminal();

    match run(cli, json_mode).await {
        Ok(()) => ExitCode::from(EXIT_OK as u8),
        Err(err) => {
            let code = err.exit_code();
            if json_mode {
                let payload = json!({
                    "ok": false,
                    "error_code": err.code_name(),
                    "exit_code": code,
                    "message": err.to_string(),
                });
                println!("{}", serde_json::to_string_pretty(&payload).unwrap_or_default());
            } else {
                eprintln!("ERROR [{}]: {}", err.code_name(), err);
            }
            ExitCode::from(code as u8)
        }
    }
}

async fn run(cli: Cli, json_mode: bool) -> SinResult<()> {
    let repo_root = resolve_repo_root(cli.repo_root.as_deref())?;
    let db_url = cli.database_url.unwrap_or_else(|| {
        format!(
            "sqlite://{}",
            repo_root.join(".sin/central.sqlite").display()
        )
    });

    match cli.command {
        Commands::Todo {
            executor,
            ready,
            wave,
            tier,
            include_done,
            include_deferred,
            fields,
        } => {
            let filter = TodoQuery {
                executor: ExecutorFilter::parse(&executor)?,
                ready_only: ready,
                wave,
                priority_tier: tier,
                include_done,
                include_deferred,
            };
            let report = query_todos(&repo_root, &filter)?;
            if json_mode {
                let val = serde_json::to_value(&report)?;
                let masked = match fields {
                    Some(f) => {
                        let cols: Vec<String> = f
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        mask_items(&val, &cols)
                    }
                    None => val,
                };
                println!("{}", serde_json::to_string_pretty(&masked)?);
            } else {
                print_todo_human(&report);
            }
        }

        Commands::Ingest { source } => {
            let store = CentralStore::connect(&db_url).await?;
            let report = match source {
                IngestCommands::File {
                    path,
                    format,
                    activity,
                    name,
                    collector,
                    tier,
                    area,
                    prefix,
                    unit,
                    executor_mode,
                    dry_run,
                } => {
                    let parsed_fmt = match format {
                        Some(f) => Some(parse_format(&f)?),
                        None => None,
                    };
                    let req = FileIngestRequest {
                        path,
                        format: parsed_fmt,
                        activity_name: name.unwrap_or_else(|| activity.clone()),
                        activity_id: activity,
                        collector_entity_id: collector,
                        tier: GovernanceTier::parse(&tier)?,
                        ref_area_code: area,
                        indicator_prefix: prefix,
                        default_unit: unit,
                        executor_mode,
                        dry_run,
                    };
                    ingest_file(&store, &req).await?
                }
                IngestCommands::Api {
                    url,
                    activity,
                    name,
                    collector,
                    tier,
                    area,
                    indicator,
                    unit,
                    executor_mode,
                    dry_run,
                } => {
                    let req = ApiIngestRequest {
                        url,
                        activity_name: name.unwrap_or_else(|| activity.clone()),
                        activity_id: activity,
                        collector_entity_id: collector,
                        tier: GovernanceTier::parse(&tier)?,
                        ref_area_code: area,
                        indicator_name: indicator.clone(),
                        indicator_id: indicator,
                        unit,
                        executor_mode,
                        dry_run,
                    };
                    ingest_api(&store, &req).await?
                }
                IngestCommands::Snapshot { path, dry_run } => {
                    ingest_mempawah_snapshot(&store, &repo_root, &path, dry_run).await?
                }
            };
            emit_output(&report, json_mode, print_ingest_human)?;
        }

        Commands::Query {
            indicator,
            area,
            tier,
            period,
            collector,
            limit,
            no_context,
            no_quality,
        } => {
            let store = CentralStore::connect(&db_url).await?;
            let parsed_tier = match tier {
                Some(t) => Some(GovernanceTier::parse(&t)?),
                None => None,
            };
            let res = store
                .query_observations(&QueryFilter {
                    indicator_id: indicator,
                    ref_area_code: area,
                    ref_area_tier: parsed_tier,
                    time_period: period,
                    collector_entity_id: collector,
                    limit,
                    with_context: !no_context,
                    with_quality: !no_quality,
                })
                .await?;
            emit_output(&res, json_mode, print_query_human)?;
        }

        Commands::Trace { obs_id } => {
            let store = CentralStore::connect(&db_url).await?;
            let trace = store.trace_observation(&obs_id).await?;
            emit_output(&trace, json_mode, print_trace_human)?;
        }

        Commands::Quality { collector, epss } => {
            let store = CentralStore::connect(&db_url).await?;
            let report = store
                .quality_report(collector.as_deref(), epss.as_deref())
                .await?;
            emit_output(&report, json_mode, print_quality_human)?;
        }

        Commands::Schema { target } => {
            let schema: Value = match target.to_ascii_lowercase().as_str() {
                "todo" => serde_json::to_value(schema_for!(TodoReport))?,
                "ingest" => serde_json::to_value(schema_for!(IngestReport))?,
                "query" => serde_json::to_value(schema_for!(QueryResult))?,
                "trace" => serde_json::to_value(schema_for!(ProvenanceTrace))?,
                "quality" => serde_json::to_value(schema_for!(QualityReport))?,
                other => {
                    return Err(SinError::Validation(format!(
                        "schema `{other}` tidak dikenal (pilih: todo, ingest, query, trace, quality)"
                    )));
                }
            };
            println!("{}", serde_json::to_string_pretty(&schema)?);
        }
    }

    Ok(())
}

fn emit_output<T: serde::Serialize>(
    value: &T,
    json_mode: bool,
    human_fn: fn(&T),
) -> SinResult<()> {
    if json_mode {
        println!("{}", serde_json::to_string_pretty(value)?);
    } else {
        human_fn(value);
    }
    Ok(())
}

fn parse_format(raw: &str) -> SinResult<SourceFormat> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "csv" | "tsv" => Ok(SourceFormat::Csv),
        "excel" | "xlsx" | "xls" | "ods" => Ok(SourceFormat::Excel),
        "pdf" => Ok(SourceFormat::Pdf),
        "api" | "api_json" | "json" => Ok(SourceFormat::ApiJson),
        "sdmx" => Ok(SourceFormat::Sdmx),
        "geojson" => Ok(SourceFormat::GeoJson),
        other => Err(SinError::Validation(format!(
            "format `{other}` tidak dikenal (pilih: csv, excel, pdf, api_json, sdmx, geojson)"
        ))),
    }
}

fn resolve_repo_root(explicit: Option<&Path>) -> SinResult<PathBuf> {
    if let Some(p) = explicit {
        return Ok(p.to_path_buf());
    }
    let cwd = std::env::current_dir()?;
    for candidate in cwd.ancestors() {
        if candidate.join("docs/roadmap/roadmap.json").is_file() {
            return Ok(candidate.to_path_buf());
        }
    }
    Ok(cwd)
}

fn print_todo_human(r: &TodoReport) {
    println!(
        "Roadmap To-Do ({} cocok | siap: human_only={}, agent_only={}, hybrid={})",
        r.matched_count,
        r.ready_counts.get("human_only").copied().unwrap_or(0),
        r.ready_counts.get("agent_only").copied().unwrap_or(0),
        r.ready_counts.get("hybrid").copied().unwrap_or(0),
    );
    for item in &r.items {
        let ready_mark = if item.is_ready { "SIAP" } else { "BLOK" };
        println!(
            "- [{}] {} ({:?} | {}) — {}",
            ready_mark, item.id, item.executor, item.priority_tier, item.title
        );
    }
}

fn print_ingest_human(r: &IngestReport) {
    println!(
        "Ingest [{}] format={} collector={} tier={} obs={} ditolak={} sha256={}",
        if r.dry_run { "DRY-RUN" } else { "TERSIPAN" },
        r.source_format,
        r.collector_entity_id,
        r.tier,
        r.observations_parsed,
        r.observations_rejected,
        &r.sha256[..12.min(r.sha256.len())]
    );
}

fn print_query_human(r: &QueryResult) {
    println!(
        "Observasi: {} | Konteks pakar: {} | Cek validasi: {}",
        r.count,
        r.expert_contexts.len(),
        r.validation_checks.len()
    );
    for obs in r.observations.iter().take(15) {
        println!(
            "- {} | {} [{}] {} = {:?} {} (pengumpul: {})",
            obs.obs_id,
            obs.indicator_id,
            obs.ref_area_code,
            obs.time_period,
            obs.obs_value,
            obs.unit,
            obs.collector_entity_id
        );
    }
}

fn print_trace_human(t: &ProvenanceTrace) {
    println!("Provenance Trace untuk {}", t.observation.obs_id);
    println!(
        "  Indikator : {} ({}) = {:?} {} [{} / {}]",
        t.observation.indicator_id,
        t.observation.indicator_name,
        t.observation.obs_value,
        t.observation.unit,
        t.observation.ref_area_code,
        t.observation.time_period
    );
    println!(
        "  Pengumpul : {} ({} | tier={})",
        t.collector_display_name, t.collector_entity_id, t.collector_tier
    );
    println!("  Kegiatan  : {}", t.activity_name);
    println!(
        "  Artefak   : {} ({}, {} byte, sha256={})",
        t.raw_artifact.source_uri,
        t.raw_artifact.source_format,
        t.raw_artifact.byte_size,
        t.raw_artifact.sha256
    );
    println!(
        "  Ingest Run: {} ({}, status={})",
        t.ingestion_run.run_id, t.ingestion_run.ingestor_name, t.ingestion_run.status
    );
    println!("  Validasi  : {} aturan terekam", t.validation_checks.len());
}

fn print_quality_human(q: &QualityReport) {
    println!(
        "Quality Monitor: {} run | {} observasi | {}/{} cek lulus ({:.1}%)",
        q.total_runs,
        q.total_observations,
        q.passed_checks,
        q.total_checks,
        q.overall_pass_rate * 100.0
    );
    for ep in &q.by_epss_indicator {
        println!(
            "- EPSS {}: {}/{} lulus ({:.1}%, gagal={} dari {} baris)",
            ep.epss_indicator_code,
            ep.checks_passed,
            ep.checks_total,
            ep.pass_rate * 100.0,
            ep.rows_failed,
            ep.rows_checked
        );
    }
}
