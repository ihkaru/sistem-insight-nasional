use chrono::Datelike;
use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::schedule::{self, Schedule};
use sin_core::{ExecutorFilter, TodoQuery, query_todos};

use crate::jobs::IngestSourceJob;
use crate::services::SinRuntime;
use crate::services::sin_runtime::map_sin_error;

/// Declarative recurring upstream sync scheduler executed by `sin-server schedule:work` (Coolify) or cron `schedule:run`.
/// All jobs push asynchronously onto the `ingest` queue (`sin-server queue:work --queue=ingest,default`) and are
/// 100% bitemporally idempotent (SHA-256 Bronze dedup + `is_current` revision tracking).
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // 1. Daily baseline snapshot sync (01:00 UTC = 08:00 WIB)
    schedule
        .job(IngestSourceJob::snapshot())
        .on_queue("ingest")
        .daily_at("01:00");

    // 2. Daily core regulatory + EPSS + transcript FTS index sync (01:15 UTC = 08:15 WIB)
    schedule
        .job(IngestSourceJob::docs())
        .on_queue("ingest")
        .daily_at("01:15");

    // 3. Daily live Bank Oneda CKAN 23-OPD freshness & EPSS 20302 check (02:15 UTC = 09:15 WIB)
    schedule
        .job(IngestSourceJob::ckan_sync())
        .on_queue("ingest")
        .daily_at("02:15");

    // 4. Weekly live DJPK Kemenkeu SIKD APBD & TKDD sync for current fiscal year (Mondays 03:30 UTC = 10:30 WIB)
    let current_year = chrono::Utc::now().year();
    schedule
        .job(IngestSourceJob::djpk_sync(current_year))
        .on_queue("ingest")
        .cron("30 3 * * 1");

    // 5. Weekly live BPS WebAPI 6100/6104 strategic sync (Tuesdays 04:45 UTC = 11:45 WIB, when BPS_WEBAPI_KEY is configured)
    if std::env::var("BPS_WEBAPI_KEY")
        .map(|k| !k.trim().is_empty())
        .unwrap_or(false)
    {
        schedule
            .job(IngestSourceJob::bps_sync())
            .on_queue("ingest")
            .cron("45 4 * * 2");
    }
}

/// Inspect human/agent/hybrid roadmap backlog directly from the server binary.
#[command("sin:todo")]
async fn sin_todo(console: &mut Console, runtime: Inject<SinRuntime>) -> laravel::Result<()> {
    let report = query_todos(
        &runtime.repo_root,
        &TodoQuery {
            executor: ExecutorFilter::All,
            ready_only: true,
            ..Default::default()
        },
    )
    .map_err(map_sin_error)?;

    console.line(format!(
        "Ready sekarang: {} item (Human: {}, Agent: {}, Hybrid: {})",
        report.matched_count,
        report.ready_counts.get("human_only").copied().unwrap_or(0),
        report.ready_counts.get("agent_only").copied().unwrap_or(0),
        report.ready_counts.get("hybrid").copied().unwrap_or(0),
    ));
    Ok(())
}

/// Run synchronous snapshot ingest from container CLI / Coolify shell.
#[command("sin:ingest-snapshot")]
async fn sin_ingest_snapshot(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::snapshot().execute(&runtime).await?;
    console.line(format!(
        "Snapshot ingested: {} observasi (inserted={}, revised={}, unchanged={}, sha256={})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged,
        report.sha256
    ));
    Ok(())
}

/// Run synchronous core documents FTS indexing from container CLI / Coolify shell.
#[command("sin:ingest-docs")]
async fn sin_ingest_docs(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::docs().execute(&runtime).await?;
    console.line(format!(
        "Docs indexed: {} dokumen, {} chunks FTS (sha256={})",
        report.documents_stored, report.chunks_stored, report.sha256
    ));
    Ok(())
}

/// Run live Bank Oneda CKAN 23-OPD freshness sync from container CLI / Coolify shell.
#[command("sin:sync-ckan")]
async fn sin_sync_ckan(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::ckan_sync().execute(&runtime).await?;
    console.line(format!(
        "CKAN live synced: {} observasi (inserted={}, revised={}, unchanged={})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged
    ));
    Ok(())
}

/// Run live DJPK Kemenkeu SIKD sync for current year from container CLI / Coolify shell.
#[command("sin:sync-djpk")]
async fn sin_sync_djpk(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let year = chrono::Utc::now().year();
    let report = IngestSourceJob::djpk_sync(year).execute(&runtime).await?;
    console.line(format!(
        "DJPK {year} live synced: {} observasi (inserted={}, revised={}, unchanged={})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged
    ));
    Ok(())
}

/// Run live BPS WebAPI 6100/6104 sync from container CLI / Coolify shell (requires BPS_WEBAPI_KEY env).
#[command("sin:sync-bps")]
async fn sin_sync_bps(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::bps_sync().execute(&runtime).await?;
    console.line(format!(
        "BPS live synced: {} observasi (inserted={}, revised={}, unchanged={})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged
    ));
    Ok(())
}

/// Display GSBPM/EPSS validation quality report from container CLI / Coolify shell.
#[command("sin:quality")]
async fn sin_quality(console: &mut Console, runtime: Inject<SinRuntime>) -> laravel::Result<()> {
    let store = runtime.store().await.map_err(map_sin_error)?;
    let qr = store
        .quality_report(None, None)
        .await
        .map_err(map_sin_error)?;
    console.line(format!(
        "Runs: {} | Observasi: {} | Validasi lulus: {}/{} ({:.1}%)",
        qr.total_runs,
        qr.total_observations,
        qr.passed_checks,
        qr.total_checks,
        qr.overall_pass_rate * 100.0
    ));
    Ok(())
}

/// Run persistent PostgreSQL 16 health & 14-point NO-DUMMY sanity audit from container CLI / Coolify shell.
#[command("sin:db-sanity")]
async fn sin_db_sanity(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let store = runtime.store().await.map_err(map_sin_error)?;
    let health = store.db_health_report().await.map_err(map_sin_error)?;
    let sanity = store.db_sanity_check().await.map_err(map_sin_error)?;
    console.line(format!(
        "DB Health: {} ({} MB, {:.2} ms, {}/{} tabel, {}/{} indeks)",
        health.status,
        health.database_size_mb,
        health.ping_latency_ms,
        health.tables_present,
        health.tables_expected,
        health.required_indexes_present,
        health.required_indexes_expected
    ));
    console.line(format!(
        "DB Sanity: {} ({}/{} lulus, no_dummy={}, privacy={}, portable={})",
        sanity.overall_status,
        sanity.checks_passed,
        sanity.checks_total,
        sanity.no_dummy_verified,
        sanity.privacy_clean,
        sanity.portable_clean
    ));
    Ok(())
}
