use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::schedule::{self, Schedule};
use sin_core::{ExecutorFilter, TodoQuery, query_todos};

use crate::jobs::IngestSourceJob;
use crate::services::SinRuntime;
use crate::services::sin_runtime::map_sin_error;

/// Declarative recurring ingest scheduler executed by `sin-server schedule:work` (Coolify) or cron `schedule:run`.
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // Daily freshness sync for Mempawah strategic indicator snapshot (02:00 UTC = 09:00 WIB)
    schedule
        .job(IngestSourceJob::snapshot())
        .on_queue("ingest")
        .daily_at("02:00");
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
        "Snapshot ingested: {} observasi (sha256: {})",
        report.observations_parsed, report.sha256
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
