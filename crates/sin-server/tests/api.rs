use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn health_and_up_endpoints_respond_ok(app: Application) {
    app.get("/up").await.assert_ok();
    app.get("/api/v1/health")
        .await
        .assert_ok()
        .assert_json(json!({
            "status": "ok",
            "service": "sin-server",
            "framework": "laravel-rust",
            "privacy_zone": "zona-2-agregat-tanpa-bnba",
        }));
}

#[laravel::test]
async fn todos_endpoint_filters_human_and_agent_items(app: Application) {
    let human_resp = app.get("/api/v1/todos?executor=human&ready=true").await;
    human_resp.assert_ok();
    let human: Value = human_resp.json();
    assert!(human["matched_count"].as_u64().unwrap_or(0) > 0);

    let agent_resp = app.get("/api/v1/todos?executor=agent&ready=true").await;
    agent_resp.assert_ok();
    let agent: Value = agent_resp.json();
    assert!(agent["matched_count"].as_u64().unwrap_or(0) > 0);
}

#[laravel::test]
async fn snapshot_ingest_query_trace_quality_and_deck_reactions_work_end_to_end(app: Application) {
    // 1. Sync ingest Mempawah snapshot
    let ingest_resp = app
        .post("/api/v1/ingest/dispatch")
        .json(json!({
            "kind": "snapshot",
            "async_mode": false
        }))
        .await;
    ingest_resp.assert_ok();
    let ingest: Value = ingest_resp.json();

    let parsed = ingest["observations_parsed"].as_u64().unwrap_or(0);
    assert!(parsed >= 4, "expected >= 4 observations from Mempawah snapshot");
    let first_obs_id = ingest["sample_obs_ids"][0]
        .as_str()
        .expect("sample obs id")
        .to_string();

    // 2. Query observations
    let query_resp = app.get("/api/v1/observations?area=6104&limit=20").await;
    query_resp.assert_ok();
    let query: Value = query_resp.json();
    assert!(query["count"].as_u64().unwrap_or(0) >= 4);

    // 3. Full W3C PROV-O trace back to collector
    let trace_resp = app.get(&format!("/api/v1/trace/{first_obs_id}")).await;
    trace_resp.assert_ok();
    let trace: Value = trace_resp.json();
    assert_eq!(trace["collector_entity_id"].as_str(), Some("kab-6102-bps"));
    assert!(trace["raw_artifact"]["sha256"].as_str().is_some());

    // 4. Quality monitoring report
    let quality_resp = app.get("/api/v1/quality").await;
    quality_resp.assert_ok();
    let quality: Value = quality_resp.json();
    assert!(quality["total_checks"].as_u64().unwrap_or(0) >= 1);

    // 5. Slide 14 deck reactions (Coolify server persistence)
    app.post("/api/v1/deck/reactions")
        .json(json!({
            "role": "Kepala Dinas (Pilot)",
            "forum": "Paparan Awal Bapperida",
            "makes_sense": "ya",
            "useful": "ya",
            "requested_addition": "Tambahkan proyeksi per kecamatan"
        }))
        .await
        .assert_created();

    let reactions_resp = app.get("/api/v1/deck/reactions").await;
    reactions_resp.assert_ok();
    let reactions: Value = reactions_resp.json();
    assert_eq!(reactions["count"].as_u64(), Some(1));
}
