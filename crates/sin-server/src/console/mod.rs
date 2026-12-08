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

    // 3. Daily DSSD SIPD e-Walidata 6102 bulk catalog sync (01:30 UTC = 08:30 WIB, idempotent)
    schedule
        .job(IngestSourceJob::dssd())
        .on_queue("ingest")
        .daily_at("01:30");

    // 4. Daily incremental Bank Oneda CKAN 426-dataset / 23-OPD ALL-years row sync (02:15 UTC = 09:15 WIB; skips unchanged via source_watermarks!)
    schedule
        .job(IngestSourceJob::ckan_sync_mode("all"))
        .on_queue("ingest")
        .daily_at("02:15");

    // 4a. Live daily rolling SP2KP Kemendag Pasar Sebukit Rama (pasar_id=517, H-7..today, PII-free)
    //     SP2KP daily prices finalize at 14:00 WIB -> Wave 1 at 14:30 WIB (07:30 UTC) + Wave 2 catch-up at 18:30 WIB (11:30 UTC), Mon-Sat.
    schedule
        .job(IngestSourceJob::sp2kp_sync(517, 7))
        .on_queue("ingest")
        .cron("30 7 * * 1-6");
    schedule
        .job(IngestSourceJob::sp2kp_sync(517, 7))
        .on_queue("ingest")
        .cron("30 11 * * 1-6");

    // 4a2. Weekly lightweight release sensor (Disnakertrans Kalbar UMK & BPS 0000/6104/6100 BRS/Publikasi; Thursdays 03:15 UTC = 10:15 WIB)
    schedule
        .job(IngestSourceJob::release_watch())
        .on_queue("ingest")
        .cron("15 3 * * 4");

    // 4a3. Daily authoritative Rupiah FX (Frankfurter ECB) + BI-Rate & REER (BIS SDMX): 09:05 WIB (02:05 UTC) & 18:10 WIB (11:10 UTC), Mon-Sat
    schedule
        .job(IngestSourceJob::fx_monetary_sync(2020))
        .on_queue("ingest")
        .cron("5 2 * * 1-6");
    schedule
        .job(IngestSourceJob::fx_monetary_sync(2020))
        .on_queue("ingest")
        .cron("10 11 * * 1-6");

    // 4a4. Daily BMKG 9-kecamatan Mempawah weather forecast + Open-Meteo ERA5 rainfall + NOAA ENSO/ONI (07:15 WIB = 00:15 UTC)
    schedule
        .job(IngestSourceJob::climate_sync(2018))
        .on_queue("ingest")
        .cron("15 0 * * *");

    // 4a5. Weekly World Bank Pink Sheet global commodities check (CPO, Aluminum, Brent, Rubber, Rice, Urea; Wednesdays 10:30 WIB = 03:30 UTC)
    schedule
        .job(IngestSourceJob::commodity_sync(2015))
        .on_queue("ingest")
        .cron("30 3 * * 3");

    // 4a6. Monthly World Bank WDI ASEAN-5 macro peer benchmarks (day 5, 11:00 WIB = 04:00 UTC)
    schedule
        .job(IngestSourceJob::worldbank_asean_sync(2015))
        .on_queue("ingest")
        .cron("0 4 5 * *");

    // 4a7. Daily Kemenko PM Dashboard DTSEN Desil 1 auto-sensor (07:45 WIB = 00:45 UTC; skips zero-waste when versi_data unchanged!)
    schedule
        .job(IngestSourceJob::dtsen_sync(false))
        .on_queue("ingest")
        .cron("45 0 * * *");

    // 4b. Daily deterministic 20-point Agent-Readiness Doctor audit after daily sync wave (03:00 UTC = 10:00 WIB)
    schedule.command("sin:doctor").daily_at("03:00");

    // 4c. Weekly incremental Portal Satu Data Prov. Kalbar (14 kab/kota & RPJMD gap) sync (Wednesdays 04:00 UTC = 11:00 WIB)
    schedule
        .job(IngestSourceJob::ckan_kalbar_sync("25|inc|"))
        .on_queue("ingest")
        .cron("0 4 * * 3");

    // 5. Weekly live DJPK Kemenkeu SIKD ALL-years APBD & TKDD sync (Mondays 03:30 UTC = 10:30 WIB; skips unchanged audited years!)
    schedule
        .job(IngestSourceJob::djpk_sync_all())
        .on_queue("ingest")
        .cron("30 3 * * 1");

    // 6a. Weekly live BPS RI Nasional (0000) macro & welfare sync powering /kualitas-pertumbuhan (Tuesdays 04:15 UTC = 11:15 WIB)
    // 6b. Weekly live BPS WebAPI 6100/6104 strategic ALL-years sync (Tuesdays 04:45 UTC = 11:45 WIB)
    // 7. Weekly incremental BPS 6104 full catalog ALL-years sync via list/model/th (Sundays 05:30 UTC = 12:30 WIB; skips unchanged via last_update!)
    // 8. Weekly incremental BPS 6100 Prov. Kalbar full catalog ALL-years sync (Sundays 06:15 UTC = 13:15 WIB)
    if std::env::var("BPS_WEBAPI_KEY")
        .map(|k| !k.trim().is_empty())
        .unwrap_or(false)
    {
        schedule
            .job(IngestSourceJob::bps_national_sync())
            .on_queue("ingest")
            .cron("15 4 * * 2");
        schedule
            .job(IngestSourceJob::bps_sync())
            .on_queue("ingest")
            .cron("45 4 * * 2");
        schedule
            .job(IngestSourceJob::bps_sync_scope("6104:all"))
            .on_queue("ingest")
            .cron("30 5 * * 0");
        schedule
            .job(IngestSourceJob::bps_sync_scope("6100:all"))
            .on_queue("ingest")
            .cron("15 6 * * 0");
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

/// Run synchronous DSSD SIPD e-Walidata 6102 bulk ingestion from container CLI / Coolify shell.
#[command("sin:ingest-dssd")]
async fn sin_ingest_dssd(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::dssd().execute(&runtime).await?;
    console.line(format!(
        "DSSD 6102 ingested: {} observasi (inserted={}, revised={}, unchanged={}, sha256={})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged,
        report.sha256
    ));
    Ok(())
}

/// Run live Bank Oneda CKAN ALL-years incremental row sync across all 426 datasets (watermark-checked).
#[command("sin:sync-ckan-rows")]
async fn sin_sync_ckan_rows(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::ckan_sync_mode("all")
        .execute(&runtime)
        .await?;
    console.line(format!(
        "CKAN ALL-years rows synced: {} observasi (inserted={}, revised={}, unchanged={})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged
    ));
    Ok(())
}

/// Run live incremental Portal Satu Data Prov. Kalbar (`data.kalbarprov.go.id`) sync (14 kab/kota & RPJMD gaps).
#[command("sin:sync-ckan-kalbar")]
async fn sin_sync_ckan_kalbar(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::ckan_kalbar_sync("25|inc|")
        .execute(&runtime)
        .await?;
    console.line(format!(
        "CKAN Kalbar Prov synced: {} observasi (inserted={}, revised={}, unchanged={})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged
    ));
    Ok(())
}

/// Run live DJPK Kemenkeu SIKD ALL-years sync (2020..=current_year, watermark-checked).
#[command("sin:sync-djpk-all")]
async fn sin_sync_djpk_all(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::djpk_sync_all().execute(&runtime).await?;
    console.line(format!(
        "DJPK ALL-years synced: {} observasi (inserted={}, revised={}, unchanged={})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged
    ));
    Ok(())
}

/// Run live incremental BPS WebAPI 6104 full catalog ALL-years sync (via `list/model/th` + `last_update`).
#[command("sin:sync-bps-bulk")]
async fn sin_sync_bps_bulk(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::bps_sync_scope("6104:all")
        .execute(&runtime)
        .await?;
    console.line(format!(
        "BPS 6104 ALL-years bulk synced: {} observasi (inserted={}, revised={}, unchanged={})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged
    ));
    Ok(())
}

/// Audit data completeness across all years/periods & per-source last_update mechanisms.
#[command("sin:sources-completeness")]
async fn sin_sources_completeness(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let store = runtime.store().await.map_err(map_sin_error)?;
    let rep = store
        .sources_completeness_report(&runtime.repo_root)
        .await
        .map_err(map_sin_error)?;
    console.line(format!(
        "Completeness: {:.1}% | Last-update active semua sumber: {} | Observasi aktif: {} | Tahun: {}..{}",
        rep.overall_completeness_pct,
        rep.all_sources_have_last_update_check,
        rep.total_observations_current,
        rep.distinct_periods_global.first().map(String::as_str).unwrap_or("-"),
        rep.distinct_periods_global.last().map(String::as_str).unwrap_or("-"),
    ));
    for f in rep.families {
        console.line(format!(
            "  - {:<16} | {:>5.1}% ({}/{}) | thn={}..{} ({} thn) | obs={:>6} | err={} | mekanisme={}",
            f.source_family,
            f.coverage_pct,
            f.complete_sources,
            f.expected_sources,
            f.min_period.as_deref().unwrap_or("-"),
            f.max_period.as_deref().unwrap_or("-"),
            f.distinct_periods_count,
            f.observations_current,
            f.error_sources,
            f.last_update_mechanism,
        ));
    }
    Ok(())
}

/// Lightweight per-source last_update probe across DSSD, CKAN, DJPK, BPS, and snapshot.
#[command("sin:sources-check")]
async fn sin_sources_check(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let store = runtime.store().await.ok();
    let bps_key = std::env::var("BPS_WEBAPI_KEY").ok();
    let rep = sin_core::check_sources_last_update(
        store,
        &runtime.repo_root,
        "all",
        bps_key.as_deref(),
    )
    .await
    .map_err(map_sin_error)?;
    console.line(format!(
        "Sources checked: {} | Perlu update: {}",
        rep.total_families_checked, rep.families_needing_update
    ));
    for c in rep.checks {
        console.line(format!(
            "  - [{}] {} ({}) upstream={:?} stored={:?} delta={}/{}",
            c.status,
            c.source_family,
            c.check_method,
            c.upstream_last_modified,
            c.stored_last_modified,
            c.items_needing_update,
            c.items_checked
        ));
    }
    Ok(())
}

/// Run persistent PostgreSQL 16 health & 15-point NO-DUMMY sanity audit from container CLI / Coolify shell.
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

/// Run deterministic 14-point Agent-Readiness Doctor (`DOC-01..DOC-14`) on live PostgreSQL 16.
#[command("sin:doctor")]
async fn sin_doctor(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let store = runtime.store().await.map_err(map_sin_error)?;
    let report = store
        .agent_readiness_doctor(&runtime.repo_root)
        .await
        .map_err(map_sin_error)?;
    console.line(format!(
        "Agent-Readiness Doctor: {} ({:.1}%, {}/{} lulus, kritis={}, peringatan={}, agent_ready={})",
        report.overall_status,
        report.agent_readiness_score_pct,
        report.summary.passed_checks,
        report.summary.total_checks,
        report.summary.critical_failures,
        report.summary.warning_failures,
        report.is_agent_ready
    ));
    for c in report.checks.iter().filter(|c| !c.passed) {
        console.line(format!(
            "  - [{}] {} ({}): {} — {} (auto_fixable={})",
            c.severity, c.check_id, c.pillar, c.title, c.detail, c.auto_fixable
        ));
    }
    if !report.is_agent_ready {
        return Err(laravel::Error::msg(format!(
            "Agent-Readiness Doctor gagal: {} kritis, {} peringatan (status={})",
            report.summary.critical_failures,
            report.summary.warning_failures,
            report.overall_status
        )));
    }
    Ok(())
}

/// Run live rolling-window SP2KP Pasar Sebukit Rama daily price sync (PII-free, bitemporal).
#[command("sin:sync-sp2kp")]
async fn sin_sync_sp2kp(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::sp2kp_sync(517, 7)
        .execute(&runtime)
        .await?;
    console.line(format!(
        "SP2KP Sync selesai: parsed={}, inserted={}, revised={}, unchanged={} (run_id={:?})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged,
        report.run_id
    ));
    Ok(())
}

/// Run lightweight external release watcher (Disnakertrans Kalbar UMK & BPS 0000/6104/6100 BRS).
#[command("sin:watch-releases")]
async fn sin_watch_releases(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::release_watch().execute(&runtime).await?;
    console.line(format!(
        "Release Watcher selesai: checked={}, changed={}, unchanged={}",
        report.observations_parsed, report.observations_inserted, report.observations_unchanged
    ));
    Ok(())
}

/// Run live BPS RI Nasional (domain=0000) macro & welfare sync powering /kualitas-pertumbuhan.
#[command("sin:sync-bps-national")]
async fn sin_sync_bps_national(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::bps_national_sync()
        .execute(&runtime)
        .await?;
    console.line(format!(
        "BPS RI (0000) Nasional Sync selesai: parsed={}, inserted={}, revised={}, unchanged={} (run_id={:?})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged,
        report.run_id
    ));
    Ok(())
}

/// Run live FX (Frankfurter ECB) + BI-Rate & REER (BIS SDMX) sync.
#[command("sin:sync-fx")]
async fn sin_sync_fx(console: &mut Console, runtime: Inject<SinRuntime>) -> laravel::Result<()> {
    let report = IngestSourceJob::fx_monetary_sync(2020)
        .execute(&runtime)
        .await?;
    console.line(format!(
        "FX/BI-Rate Sync selesai: parsed={}, inserted={}, revised={}, unchanged={} (run_id={:?})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged,
        report.run_id
    ));
    Ok(())
}

/// Run live World Bank Pink Sheet global commodities sync (CPO, Aluminum, Brent, Rubber, Rice, Urea).
#[command("sin:sync-commodities")]
async fn sin_sync_commodities(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::commodity_sync(2015)
        .execute(&runtime)
        .await?;
    console.line(format!(
        "World Bank Commodities Sync selesai: parsed={}, inserted={}, revised={}, unchanged={} (run_id={:?})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged,
        report.run_id
    ));
    Ok(())
}

/// Run live Climate sync (NOAA ENSO + Open-Meteo Mempawah + BMKG 9 Kecamatan).
#[command("sin:sync-climate")]
async fn sin_sync_climate(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::climate_sync(2018)
        .execute(&runtime)
        .await?;
    console.line(format!(
        "Climate (BMKG+NOAA+Open-Meteo) Sync selesai: parsed={}, inserted={}, revised={}, unchanged={} (run_id={:?})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged,
        report.run_id
    ));
    Ok(())
}

/// Run live World Bank ASEAN-5 macro peer benchmarks sync.
#[command("sin:sync-asean")]
async fn sin_sync_asean(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::worldbank_asean_sync(2015)
        .execute(&runtime)
        .await?;
    console.line(format!(
        "World Bank ASEAN-5 Sync selesai: parsed={}, inserted={}, revised={}, unchanged={} (run_id={:?})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged,
        report.run_id
    ));
    Ok(())
}

/// Run Kemenko PM Dashboard DTSEN Desil 1 live sync (auto-skips if versi_data unchanged).
#[command("sin:sync-dtsen")]
async fn sin_sync_dtsen(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::dtsen_sync(false)
        .execute(&runtime)
        .await?;
    console.line(format!(
        "DTSEN Desil 1 Sync selesai: parsed={}, inserted={}, revised={}, unchanged={} (run_id={:?})",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged,
        report.run_id
    ));
    Ok(())
}

/// Run all 5 authoritative external connectors (FX/BI-Rate, Commodities, Climate/BMKG, ASEAN-5, & DTSEN Desil 1) in one command.
#[command("sin:sync-external")]
async fn sin_sync_external(
    console: &mut Console,
    runtime: Inject<SinRuntime>,
) -> laravel::Result<()> {
    let report = IngestSourceJob::external_all_sync()
        .execute(&runtime)
        .await?;
    console.line(format!(
        "External All Sync selesai: parsed={}, inserted={}, revised={}, unchanged={}",
        report.observations_parsed,
        report.observations_inserted,
        report.observations_revised,
        report.observations_unchanged
    ));
    Ok(())
}
