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
            "database_driver": "postgres",
            "storage_engine": "postgresql-16-unified-v2",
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
async fn snapshot_ingest_query_jsonb_trace_quality_and_deck_reactions_work_on_postgres(
    app: Application,
) {
    let has_pg = std::env::var("TEST_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .map(|u| u.starts_with("postgres://") || u.starts_with("postgresql://"))
        .unwrap_or(false);
    if !has_pg {
        eprintln!(
            "SKIP snapshot_ingest_query_jsonb_trace_quality_and_deck_reactions_work_on_postgres: set TEST_DATABASE_URL or DATABASE_URL (postgres://...) to run live PostgreSQL API tests"
        );
        return;
    }

    // 1. Sync ingest Mempawah snapshot into PostgreSQL JSONB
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
    assert!(
        parsed >= 900,
        "expected >= 900 observations from Mempawah snapshot"
    );
    let first_obs_id = ingest["sample_obs_ids"][0]
        .as_str()
        .expect("sample obs id")
        .to_string();

    // 1b. Idempotent re-ingest of the exact same snapshot -> 0 newly inserted, >= 900 unchanged!
    let ingest_again = app
        .post("/api/v1/ingest/dispatch")
        .json(json!({
            "kind": "snapshot",
            "async_mode": false
        }))
        .await;
    ingest_again.assert_ok();
    let again_json: Value = ingest_again.json();
    assert_eq!(again_json["observations_inserted"].as_u64(), Some(0));
    assert!(again_json["observations_unchanged"].as_u64().unwrap_or(0) >= 900);

    // 2. Query observations using native PostgreSQL JSONB containment (@>) via `dim_json`
    let query_resp = app
        .get("/api/v1/observations?area=6104&dim_json=%7B%22source_channel%22%3A%22webapi_bps%22%7D&limit=20")
        .await;
    query_resp.assert_ok();
    let query: Value = query_resp.json();
    assert!(query["count"].as_u64().unwrap_or(0) >= 4);

    // 2b. Temporal geo units seeded from Wilkerstat 2026_1 (9 kecamatan, 67 desa)
    let geo_resp = app.get("/api/v1/geo?parent=geo-6104&tier=kecamatan").await;
    geo_resp.assert_ok();
    let geo_json: Value = geo_resp.json();
    assert_eq!(geo_json["count"].as_u64(), Some(9));

    // 2c. Full-text search across expert contexts & knowledge documents
    let search_resp = app.get("/api/v1/search?q=TPT+RSE").await;
    search_resp.assert_ok();
    let search_json: Value = search_resp.json();
    assert!(search_json["count"].as_u64().unwrap_or(0) >= 1);

    // 2d. Cross-entity knowledge graph query & link creation
    let graph_resp = app.get("/api/v1/graph?node=geo:geo-6104").await;
    graph_resp.assert_ok();
    let graph_json: Value = graph_resp.json();
    assert!(graph_json["count"].as_u64().unwrap_or(0) >= 2);

    app.post("/api/v1/graph/links")
        .json(json!({
            "source_type": "subkegiatan",
            "source_id": "2.09.01.2.01",
            "relation_type": "targets_indicator",
            "target_type": "indicator",
            "target_id": "bps.miskin",
            "weight": 0.9,
            "evidence_label": "dokumen-lokal"
        }))
        .await
        .assert_created();

    // 3. Full W3C PROV-O trace back to canonical collector `kab-6102-bps`
    let trace_resp = app.get(&format!("/api/v1/trace/{first_obs_id}")).await;
    trace_resp.assert_ok();
    let trace: Value = trace_resp.json();
    assert_eq!(trace["collector_entity_id"].as_str(), Some("kab-6102-bps"));
    assert!(trace["raw_artifact"]["sha256"].as_str().is_some());

    // 4. Quality monitoring & data diversity diagnostic report
    let quality_resp = app.get("/api/v1/quality").await;
    quality_resp.assert_ok();
    let quality: Value = quality_resp.json();
    assert!(quality["total_checks"].as_u64().unwrap_or(0) >= 1);

    let div_resp = app.get("/api/v1/diversity?focus=all&with_db=true").await;
    div_resp.assert_ok();
    let div: Value = div_resp.json();
    assert!(div["dimensions"].as_array().map(|a| a.len()).unwrap_or(0) >= 7);
    assert_eq!(div["database"]["connected"].as_bool(), Some(true));
    assert!(
        div["database"]["total_observations_current"]
            .as_i64()
            .unwrap_or(0)
            >= 900
    );

    // 5. Slide 14 deck reactions (Coolify PostgreSQL persistence)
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
    assert!(reactions["count"].as_u64().unwrap_or(0) >= 1);
}

#[laravel::test]
async fn api_key_middleware_enforces_bearer_and_x_api_key() {
    let app = app::testing::configure()
        .with_envs([("SIN_API_KEY", "sin_test_secret_mempawah_6104")])
        .create();

    // Public health remains reachable and advertises auth_required = true
    app.get("/api/v1/health")
        .await
        .assert_ok()
        .assert_json(json!({ "status": "ok", "auth_required": true }));

    // Missing or wrong key -> 401 Unauthorized
    app.get("/api/v1/todos")
        .await
        .assert_unauthorized()
        .assert_json(json!({ "error": true, "error_code": "UNAUTHORIZED" }));

    app.get("/api/v1/todos")
        .header("authorization", "Bearer wrong-key")
        .await
        .assert_unauthorized();

    // Valid Bearer token -> 200 OK
    app.get("/api/v1/todos?executor=human&ready=true")
        .header("authorization", "Bearer sin_test_secret_mempawah_6104")
        .await
        .assert_ok();

    // Valid X-API-Key header -> 200 OK
    app.get("/api/v1/todos?executor=agent&ready=true")
        .header("x-api-key", "sin_test_secret_mempawah_6104")
        .await
        .assert_ok();
}

#[laravel::test]
async fn editorial_web_portal_article_one_click_deck_and_assets_render_ok(app: Application) {
    let home = app.get("/").await;
    home.assert_ok();
    let home_html = home.text();
    assert!(home_html.contains("data-page="));
    assert!(home_html.contains("Home"));
    assert!(home_html.contains("Sistem Insight Nasional"));
    assert!(home_html.contains("simulasi-t1-pdrb-q1-2026"));
    assert!(home_html.contains("sin-chart"));
    assert!(!home_html.contains("PH-0041D"));
    assert!(!home_html.contains("laravel-rust"));

    let article = app.get("/insight/simulasi-t1-pdrb-q1-2026").await;
    article.assert_ok();
    let article_html = article.text();
    assert!(article_html.contains("Article"));
    assert!(article_html.contains("sin-chart"));
    assert!(article_html.contains("41,08%"));
    assert!(!article_html.contains("RISK-07"));
    assert!(!article_html.contains("panel_attrition_partial_release"));

    let deck = app.get("/insight/simulasi-t1-pdrb-q1-2026/deck").await;
    deck.assert_ok();
    let deck_html = deck.text();
    assert!(deck_html.contains("Article"));
    assert!(deck_html.contains("paparan"));
    assert!(deck_html.contains("speaker_note"));

    app.get("/deck/indikator-strategis").await.assert_ok();
    app.get("/api-docs").await.assert_ok();
    app.get("/api-docs/scalar").await.assert_ok();
    app.get("/api/v1/macro-targets").await.assert_ok();
    app.get("/api/v1/articles").await.assert_ok();
    app.get("/insight/slug-tidak-ada").await.assert_status(404);

    // Role-first query route, SSoT Calendar, Unified Jira Timeline, and SSoT Roadmap Control Room
    let desa_home = app.get("/?peran=desa").await;
    desa_home.assert_ok();
    let desa_html = desa_home.text();
    assert!(desa_html.contains("desa"));
    assert!(desa_html.contains("Pemerintah Desa / Desa Cantik"));

    let cal = app.get("/kalender?peran=desa").await;
    cal.assert_status(301);
    cal.assert_header("location", "/timeline?sumber=calendar&peran=desa");

    let tl_cal = app.get("/timeline?sumber=calendar&peran=desa").await;
    tl_cal.assert_ok();
    let tl_cal_html = tl_cal.text();
    assert!(tl_cal_html.contains("Timeline"));
    assert!(tl_cal_html.contains("CAL-RKPDES-USULAN-KE-KABUPATEN"));

    let tl = app.get("/timeline?peran=desa").await;
    tl.assert_ok();
    let tl_html = tl.text();
    assert!(tl_html.contains("Timeline"));
    assert!(tl_html.contains("CAL-RKPDES-USULAN-KE-KABUPATEN"));

    let rm = app.get("/peta-jalan").await;
    rm.assert_ok();
    let rm_html = rm.text();
    assert!(rm_html.contains("Roadmap"));
    assert!(rm_html.contains("Tugas Manusia"));
    assert!(rm_html.contains("PH-0019V"));

    // Agent-ready SSoT JSON endpoints for Calendar, Timeline & Taxonomy
    app.get("/api/v1/calendar?role=desa")
        .await
        .assert_ok();
    app.get("/api/v1/timeline?role=desa")
        .await
        .assert_ok();
    let tax = app.get("/api/v1/taxonomy").await;
    tax.assert_ok();
    let tax_text = tax.text();
    assert!(tax_text.contains("layak_pakai"));
    assert!(tax_text.contains("Desa Cantik"));

    // FINOS CALM SSoT Portal, SVG Endpoint, and JSON API
    let arch = app.get("/arsitektur?model=to-be-l1").await;
    arch.assert_ok();
    let arch_html = arch.text();
    assert!(arch_html.contains("Architecture"));
    assert!(arch_html.contains("ssn-sdi-mempawah-to-be-l1"));

    let svg = app.get("/arsitektur/diagram/to-be-l1").await;
    svg.assert_ok();
    assert!(svg.text().contains("<svg"));

    app.get("/api/v1/architecture").await.assert_ok();

    // Dashboard 5+1 Kesejahteraan Warga (no internal PH-* jargon leaked on public UI)
    let wlf = app.get("/kesejahteraan").await;
    wlf.assert_ok();
    let wlf_html = wlf.text();
    assert!(wlf_html.contains("Welfare"));
    assert!(wlf_html.contains("Meteran 1"));
    assert!(!wlf_html.contains("PH-0121"));

    let wlf_api = app.get("/api/v1/welfare").await;
    wlf_api.assert_ok();
    assert!(wlf_api.text().contains("enclave_series"));
    assert!(wlf_api.text().contains("quarterly_2026"));

    let sm = app.get("/peta-situs").await;
    sm.assert_ok();
    assert!(sm.text().contains("Sitemap"));

    let gov = app.get("/tata-kelola").await;
    gov.assert_ok();
    assert!(gov.text().contains("Governance"));
    assert!(gov.text().contains("B-365/03000/ES/2026"));

    let gov_api = app.get("/api/v1/governance").await;
    gov_api.assert_ok();
    let gov_json: Value = gov_api.json();
    assert_eq!(gov_json["total_controls"].as_u64(), Some(38));
    assert_eq!(gov_json["penyelenggara_count"].as_u64(), Some(16));
    assert_eq!(gov_json["kegiatan_count"].as_u64(), Some(22));
    assert_eq!(gov_json["gap_count"].as_u64(), Some(4));
    assert_eq!(
        gov_json["business_processes"]
            .as_array()
            .map(|items| items.len()),
        Some(5)
    );
}

#[laravel::test]
async fn public_feedback_blocks_pii_and_honeypot_deterministically(app: Application) {
    // EA-02 Privacy Guard must block 16-digit NIK before DB access (403 Forbidden)
    let nik_resp = app
        .post("/api/v1/public/feedback")
        .json(json!({
            "article_slug": "simulasi-t1-pdrb-q1-2026",
            "verdict": "tambah_konteks",
            "reviewer_role": "BPS Mempawah",
            "comment": "Cek warga dengan NIK 6102011203900001 di Desa Sejegi",
            "surface": "article"
        }))
        .await;
    nik_resp.assert_status(403);

    // Anti-spam honeypot must reject bot payload (400 Bad Request)
    let bot_resp = app
        .post("/api/v1/public/feedback")
        .json(json!({
            "article_slug": "simulasi-t1-pdrb-q1-2026",
            "verdict": "layak_pakai",
            "reviewer_role": "Umum",
            "comment": "Komentar normal",
            "website_hp": "https://bot.example"
        }))
        .await;
    bot_resp.assert_status(400);
}
