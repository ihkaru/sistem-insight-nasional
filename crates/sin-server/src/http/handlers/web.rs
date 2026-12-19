use std::collections::HashMap;

use laravel::container::Inject;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::view::Html;
use serde::Serialize;
use sin_core::{
    CalendarQuery, CalmPortalReport, EpssGovernanceReport, ExecutorFilter, ExecutorKind,
    GrowthQualityReport, PolicyBriefReport, PortalRoleMeta, TimelineItem, TimelineQuery, TodoQuery,
    WelfareDashboardReport, load_calm_portal_report, load_epss_governance_report,
    load_growth_quality_report_live, load_policy_brief_report_live, load_welfare_dashboard_report,
    load_welfare_dashboard_report_live, normalize_role_id, portal_roles_catalog, query_calendar,
    query_timeline, query_todos, resolve_calm_diagram_svg, role_display_label,
};

use crate::services::SinRuntime;
use crate::services::charts::{HomeRoleChart, build_home_role_charts};
use crate::services::editorial::{
    CompiledArticle, EditorialCardView, LiveMacroStrip, build_catalog_cards,
    load_compiled_article, load_live_macro_strip_live,
};

#[laravel::query]
pub struct RoleQueryParams {
    pub peran: Option<String>,
}

#[laravel::query]
pub struct TimelineQueryParams {
    pub peran: Option<String>,
    pub sumber: Option<String>,
    pub tampilan: Option<String>,
}

#[laravel::query]
pub struct ArchitectureQueryParams {
    pub model: Option<String>,
}

#[laravel::query]
pub struct DiagramQueryParams {
    pub flow: Option<String>,
}

#[derive(Serialize)]
struct RoleOptionProps {
    #[serde(flatten)]
    meta: PortalRoleMeta,
    article_count: usize,
    event_count: usize,
}

#[derive(Serialize)]
struct HomeCalendarSnippet {
    id: String,
    title: String,
    schedule_label: String,
    window_label: String,
    verification_label: String,
    needs_local_confirmation: bool,
    roles: Vec<String>,
    primary_slug: Option<String>,
    primary_slug_label: Option<String>,
}

#[derive(Serialize)]
struct HomeProps {
    #[serde(rename = "macro")]
    macro_strip: LiveMacroStrip,
    active_role: String,
    active_role_label: String,
    roles: Vec<RoleOptionProps>,
    role_charts: Vec<HomeRoleChart>,
    total_articles: usize,
    total_events: usize,
    roadmap_done: usize,
    roadmap_total: usize,
    roadmap_p0_count: usize,
    all_cards: Vec<EditorialCardView>,
    upcoming_events: Vec<HomeCalendarSnippet>,
}

#[derive(Serialize)]
struct RoadmapItemProps {
    id: String,
    wave: String,
    executor_key: String,
    executor_human_label: String,
    status: String,
    on_demand: bool,
    priority_tier: String,
    priority_group: String,
    is_ready: bool,
    unmet_dependencies: Vec<String>,
    roles: Vec<String>,
    role_labels: Vec<String>,
    gate: Option<String>,
    title: String,
    description: String,
    next_actions: Vec<String>,
    related_url: Option<String>,
    related_label: Option<String>,
}

#[derive(Serialize)]
struct RoadmapProps {
    updated: String,
    active_role: String,
    total_items: usize,
    done_count: usize,
    todo_count: usize,
    done_pct: usize,
    p0_count: usize,
    human_todo_count: usize,
    hybrid_todo_count: usize,
    agent_todo_count: usize,
    human_ready_count: usize,
    hybrid_ready_count: usize,
    agent_ready_count: usize,
    roles: Vec<RoleOptionProps>,
    items: Vec<RoadmapItemProps>,
    roadmap_feedback_count: i64,
}

#[derive(Serialize)]
struct TimelineProps {
    active_role: String,
    initial_source: String,
    initial_view: String,
    as_of: String,
    total_items: usize,
    scheduled_count: usize,
    unscheduled_count: usize,
    available_labels: Vec<String>,
    roles: Vec<RoleOptionProps>,
    items: Vec<TimelineItem>,
    timeline_feedback_count: i64,
}

#[derive(Serialize)]
struct ArticleProps {
    article: CompiledArticle,
    #[serde(rename = "macro")]
    macro_strip: LiveMacroStrip,
    initial_mode: String,
}

#[derive(Serialize)]
struct ApiDocsProps {
    total_tables: usize,
    allowed_scopes: Vec<&'static str>,
}

async fn fetch_feedback_counts(runtime: &SinRuntime) -> HashMap<String, i64> {
    match runtime.store().await {
        Ok(store) => store.feedback_counts_by_slug().await.unwrap_or_default(),
        Err(_) => HashMap::new(),
    }
}

fn build_role_options(
    cards: &[EditorialCardView],
    event_counts: &HashMap<String, usize>,
) -> Vec<RoleOptionProps> {
    portal_roles_catalog()
        .into_iter()
        .map(|meta| {
            let article_count = cards
                .iter()
                .filter(|c| c.roles.iter().any(|r| r == &meta.id))
                .count();
            let event_count = *event_counts.get(&meta.id).unwrap_or(&0);
            RoleOptionProps {
                meta,
                article_count,
                event_count,
            }
        })
        .collect()
}

fn today_iso_date() -> String {
    chrono::Utc::now().date_naive().format("%Y-%m-%d").to_string()
}

fn resolve_active_role(raw: Option<&str>) -> (String, String) {
    match raw.and_then(normalize_role_id) {
        Some(role) => (role.to_string(), role_display_label(role).to_string()),
        None => (String::new(), "Pilih Peran".to_string()),
    }
}

/// GET / — Role-First Editorial Policy Portal (Inertia + Svelte 5)
pub async fn home(runtime: Inject<SinRuntime>, Query(params): Query<RoleQueryParams>) -> Page {
    let counts = fetch_feedback_counts(&runtime).await;
    let cards = build_catalog_cards(&runtime.repo_root, &counts);
    let total_articles = cards.len();

    let cal_report = query_calendar(&runtime.repo_root, &CalendarQuery::default()).ok();
    let total_events = cal_report.as_ref().map(|r| r.total_events).unwrap_or(0);
    let event_counts = cal_report
        .as_ref()
        .map(|r| r.counts_by_role.clone())
        .unwrap_or_default();

    let roles = build_role_options(&cards, &event_counts);
    let (active_role, active_role_label) = resolve_active_role(params.peran.as_deref());

    let (roadmap_done, roadmap_total, roadmap_p0_count) = query_todos(
        &runtime.repo_root,
        &TodoQuery {
            executor: ExecutorFilter::All,
            include_done: true,
            include_deferred: true,
            ..Default::default()
        },
    )
    .map(|r| {
        let total = r.items.len();
        let done = r.items.iter().filter(|i| i.status == "done").count();
        let p0 = r
            .items
            .iter()
            .filter(|i| i.status != "done" && i.priority_tier == "P0-kritis")
            .count();
        (done, total, p0)
    })
    .unwrap_or((0, 0, 0));

    let upcoming_events: Vec<HomeCalendarSnippet> = cal_report
        .map(|r| {
            r.items
                .into_iter()
                .filter(|ev| ev.window_bucket != "horizon")
                .take(18)
                .map(|ev| {
                    let (primary_slug, primary_slug_label) = ev
                        .related_insights
                        .first()
                        .map(|li| (Some(li.slug.clone()), Some(li.label.clone())))
                        .unwrap_or((None, None));
                    HomeCalendarSnippet {
                        id: ev.id,
                        title: ev.title,
                        schedule_label: ev.schedule_label,
                        window_label: ev.window_label,
                        verification_label: ev.verification_label,
                        needs_local_confirmation: ev.needs_local_confirmation,
                        roles: ev.roles,
                        primary_slug,
                        primary_slug_label,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let macro_strip = load_live_macro_strip_live(&runtime).await;
    let role_charts = build_home_role_charts(&runtime.repo_root);

    inertia::render(
        "Home",
        HomeProps {
            macro_strip,
            active_role,
            active_role_label,
            roles,
            role_charts,
            total_articles,
            total_events,
            roadmap_done,
            roadmap_total,
            roadmap_p0_count,
            all_cards: cards,
            upcoming_events,
        },
    )
}

/// GET /kalender — Permanent redirect to unified `/timeline?sumber=calendar` (preserving `?peran=`).
pub async fn kalender(Query(params): Query<RoleQueryParams>) -> Response {
    let role = params
        .peran
        .as_deref()
        .and_then(normalize_role_id)
        .filter(|r| *r != "semua");
    let target = match role {
        Some(r) => format!("/timeline?sumber=calendar&peran={r}"),
        None => "/timeline?sumber=calendar".to_string(),
    };
    (StatusCode::MOVED_PERMANENTLY, [("location", target)]).into_response()
}

/// GET /timeline — Full-Page Unified Jira-Style Timeline & Calendar Agenda (SSoT: kalender + roadmap)
pub async fn timeline(
    runtime: Inject<SinRuntime>,
    Query(params): Query<TimelineQueryParams>,
) -> Page {
    let counts = fetch_feedback_counts(&runtime).await;
    let cards = build_catalog_cards(&runtime.repo_root, &counts);
    let cal_counts = query_calendar(&runtime.repo_root, &CalendarQuery::default())
        .map(|r| r.counts_by_role)
        .unwrap_or_default();
    let roles = build_role_options(&cards, &cal_counts);

    let report = query_timeline(
        &runtime.repo_root,
        &TimelineQuery {
            include_done: true,
            ..Default::default()
        },
    )
    .ok();

    let (as_of, total_items, scheduled_count, unscheduled_count, available_labels, items) =
        match report {
            Some(r) => (
                r.as_of,
                r.total_items,
                r.scheduled_count,
                r.unscheduled_count,
                r.available_labels,
                r.items,
            ),
            None => (today_iso_date(), 0, 0, 0, Vec::new(), Vec::new()),
        };

    let active_role = params
        .peran
        .as_deref()
        .and_then(normalize_role_id)
        .unwrap_or("semua")
        .to_string();
    let initial_source = match params.sumber.as_deref() {
        Some("calendar" | "human" | "hybrid" | "agent") => params.sumber.unwrap(),
        _ => "all".to_string(),
    };
    let initial_view = match params.tampilan.as_deref() {
        Some("agenda") => "agenda".to_string(),
        _ => "gantt".to_string(),
    };
    let timeline_feedback_count =
        *counts.get("kalender-tenggat").unwrap_or(&0) + *counts.get("peta-jalan").unwrap_or(&0);

    inertia::render(
        "Timeline",
        TimelineProps {
            active_role,
            initial_source,
            initial_view,
            as_of,
            total_items,
            scheduled_count,
            unscheduled_count,
            available_labels,
            roles,
            items,
            timeline_feedback_count,
        },
    )
}

/// GET /peta-jalan — Team Execution Control Room (SSoT: docs/roadmap/roadmap.json)
pub async fn peta_jalan(
    runtime: Inject<SinRuntime>,
    Query(params): Query<RoleQueryParams>,
) -> Page {
    let counts = fetch_feedback_counts(&runtime).await;
    let cards = build_catalog_cards(&runtime.repo_root, &counts);
    let cal_counts = query_calendar(&runtime.repo_root, &CalendarQuery::default())
        .map(|r| r.counts_by_role)
        .unwrap_or_default();
    let roles = build_role_options(&cards, &cal_counts);

    let report = query_todos(
        &runtime.repo_root,
        &TodoQuery {
            executor: ExecutorFilter::All,
            include_done: true,
            include_deferred: true,
            ..Default::default()
        },
    )
    .ok();

    let (
        updated,
        total_items,
        done_count,
        todo_count,
        p0_count,
        human_todo_count,
        hybrid_todo_count,
        agent_todo_count,
        human_ready_count,
        hybrid_ready_count,
        agent_ready_count,
        items,
    ) = match report {
        Some(r) => {
            let total = r.items.len();
            let done = r.items.iter().filter(|i| i.status == "done").count();
            let todo = total.saturating_sub(done);
            let p0 = r
                .items
                .iter()
                .filter(|i| i.status != "done" && i.priority_tier == "P0-kritis")
                .count();
            let h_todo = r
                .items
                .iter()
                .filter(|i| i.status != "done" && i.executor == ExecutorKind::HumanOnly)
                .count();
            let hy_todo = r
                .items
                .iter()
                .filter(|i| i.status != "done" && i.executor == ExecutorKind::Hybrid)
                .count();
            let a_todo = r
                .items
                .iter()
                .filter(|i| i.status != "done" && i.executor == ExecutorKind::AgentOnly)
                .count();
            let h_ready = *r.ready_counts.get("human_only").unwrap_or(&0);
            let hy_ready = *r.ready_counts.get("hybrid").unwrap_or(&0);
            let a_ready = *r.ready_counts.get("agent_only").unwrap_or(&0);

            let mapped = r
                .items
                .into_iter()
                .map(|t| {
                    let (executor_key, executor_human_label) = match t.executor {
                        ExecutorKind::HumanOnly => ("human", "Tugas Manusia"),
                        ExecutorKind::Hybrid => ("hybrid", "Kolaborasi Tim + Sistem"),
                        ExecutorKind::AgentOnly => ("agent", "Otomatis Sistem"),
                    };
                    let priority_group = if t.priority_tier.starts_with("P0") {
                        "p0"
                    } else if t.priority_tier.starts_with("P1") {
                        "p1"
                    } else if t.priority_tier.starts_with("P2") {
                        "p2"
                    } else {
                        "horizon"
                    };
                    let role_labels = t
                        .portal_roles
                        .iter()
                        .map(|rid| role_display_label(rid).to_string())
                        .collect();
                    RoadmapItemProps {
                        id: t.id,
                        wave: t.wave,
                        executor_key: executor_key.into(),
                        executor_human_label: executor_human_label.into(),
                        status: t.status,
                        on_demand: t.on_demand,
                        priority_tier: t.priority_tier,
                        priority_group: priority_group.into(),
                        is_ready: t.is_ready,
                        unmet_dependencies: t.unmet_dependencies,
                        roles: t.portal_roles,
                        role_labels,
                        gate: t.gate,
                        title: t.title.replace('`', ""),
                        description: t.description.replace('`', ""),
                        next_actions: t.next_actions,
                        related_url: t.related_url,
                        related_label: t.related_label,
                    }
                })
                .collect();

            (
                r.updated, total, done, todo, p0, h_todo, hy_todo, a_todo, h_ready, hy_ready,
                a_ready, mapped,
            )
        }
        None => (today_iso_date(), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, Vec::new()),
    };

    let done_pct = if total_items > 0 {
        (done_count * 100) / total_items
    } else {
        0
    };
    let active_role = params
        .peran
        .as_deref()
        .and_then(normalize_role_id)
        .unwrap_or("semua")
        .to_string();
    let roadmap_feedback_count = *counts.get("peta-jalan").unwrap_or(&0);

    inertia::render(
        "Roadmap",
        RoadmapProps {
            updated,
            active_role,
            total_items,
            done_count,
            todo_count,
            done_pct,
            p0_count,
            human_todo_count,
            hybrid_todo_count,
            agent_todo_count,
            human_ready_count,
            hybrid_ready_count,
            agent_ready_count,
            roles,
            items,
            roadmap_feedback_count,
        },
    )
}

#[laravel::query]
pub struct ArticleQueryParams {
    pub mode: Option<String>,
}

/// GET /insight/{slug} — Unified Single-Source Article <-> Presentation Reader
pub async fn article(
    runtime: Inject<SinRuntime>,
    Params(slug): Params<String>,
    Query(params): Query<ArticleQueryParams>,
) -> Response {
    let counts = fetch_feedback_counts(&runtime).await;
    let count = *counts.get(&slug).unwrap_or(&0);
    let Some(compiled) = load_compiled_article(&runtime.repo_root, &slug, count) else {
        return not_found_page(&slug);
    };
    let macro_strip = load_live_macro_strip_live(&runtime).await;
    let initial_mode = match params.mode.as_deref() {
        Some("paparan") | Some("deck") => "paparan".to_string(),
        _ => "article".to_string(),
    };
    inertia::render(
        "Article",
        ArticleProps {
            article: compiled,
            macro_strip,
            initial_mode,
        },
    )
    .into_response()
}

/// GET /insight/{slug}/deck — Unified Article UI opened directly in Presentation Mode
pub async fn deck(runtime: Inject<SinRuntime>, Params(slug): Params<String>) -> Response {
    let counts = fetch_feedback_counts(&runtime).await;
    let count = *counts.get(&slug).unwrap_or(&0);
    let Some(compiled) = load_compiled_article(&runtime.repo_root, &slug, count) else {
        return not_found_page(&slug);
    };
    let macro_strip = load_live_macro_strip_live(&runtime).await;
    inertia::render(
        "Article",
        ArticleProps {
            article: compiled,
            macro_strip,
            initial_mode: "paparan".to_string(),
        },
    )
    .into_response()
}

#[derive(Serialize)]
struct ArchitectureProps {
    active_model_key: String,
    report: CalmPortalReport,
}

/// GET /arsitektur — Interactive CALM Architecture & Diagram SSoT View
pub async fn architecture(
    runtime: Inject<SinRuntime>,
    Query(params): Query<ArchitectureQueryParams>,
) -> Response {
    match load_calm_portal_report(&runtime.repo_root) {
        Ok(report) => {
            let active_model_key = params
                .model
                .as_deref()
                .filter(|k| report.models.iter().any(|m| m.model_key == *k))
                .unwrap_or("to-be-l1")
                .to_string();
            inertia::render(
                "Architecture",
                ArchitectureProps {
                    active_model_key,
                    report,
                },
            )
            .into_response()
        }
        Err(_) => not_found_page("arsitektur"),
    }
}

/// GET /arsitektur/diagram/{model} — Official CALM Docify Generated SVG Endpoint
pub async fn architecture_diagram(
    runtime: Inject<SinRuntime>,
    Params(model): Params<String>,
    Query(params): Query<DiagramQueryParams>,
) -> Response {
    match resolve_calm_diagram_svg(&runtime.repo_root, &model, params.flow.as_deref()) {
        Ok(svg) => (
            StatusCode::OK,
            [
                ("content-type", "image/svg+xml; charset=utf-8"),
                ("cache-control", "public, max-age=300"),
            ],
            svg,
        )
            .into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "Diagram CALM tidak ditemukan").into_response(),
    }
}

#[derive(Serialize)]
struct GrowthQualityProps {
    report: GrowthQualityReport,
}

/// GET /kualitas-pertumbuhan — Pemantau Kualitas Pertumbuhan Ekonomi (PostgreSQL-First: Indonesia Nasional & Kab. Mempawah)
pub async fn growth_quality(runtime: Inject<SinRuntime>) -> Response {
    let store = runtime.store().await.ok();
    match load_growth_quality_report_live(&runtime.repo_root, store).await {
        Ok(report) => inertia::render("GrowthQuality", GrowthQualityProps { report }).into_response(),
        Err(_) => not_found_page("kualitas-pertumbuhan"),
    }
}

#[derive(Serialize)]
struct WelfareProps {
    report: WelfareDashboardReport,
}

/// GET /kesejahteraan — Dashboard 5+1 Kesejahteraan Warga & Anti-Kebocoran Enklave (live PG SP2KP overlay)
pub async fn welfare(runtime: Inject<SinRuntime>) -> Response {
    let store = runtime.store().await.ok();
    match load_welfare_dashboard_report_live(&runtime.repo_root, store).await {
        Ok(report) => inertia::render("Welfare", WelfareProps { report }).into_response(),
        Err(_) => not_found_page("kesejahteraan"),
    }
}

#[derive(Serialize)]
struct PolicyBriefProps {
    brief: PolicyBriefReport,
}

/// GET /kebijakan — Decision-First Policy Brief & 5 Preskripsi Kebijakan Kesejahteraan (PostgreSQL-First)
pub async fn policy_brief(runtime: Inject<SinRuntime>) -> Response {
    let store = runtime.store().await.ok();
    match load_policy_brief_report_live(&runtime.repo_root, store).await {
        Ok(brief) => inertia::render("PolicyBrief", PolicyBriefProps { brief }).into_response(),
        Err(_) => not_found_page("kebijakan"),
    }
}

/// GET /kebijakan/paparan — Mode Paparan 15 Menit (9 Slide Swiss Editorial Live, PostgreSQL-First)
pub async fn policy_deck(runtime: Inject<SinRuntime>) -> Response {
    let store = runtime.store().await.ok();
    match load_policy_brief_report_live(&runtime.repo_root, store).await {
        Ok(brief) => inertia::render("PolicyDeck", PolicyBriefProps { brief }).into_response(),
        Err(_) => not_found_page("kebijakan-paparan"),
    }
}

#[derive(Serialize)]
struct GovernanceProps {
    report: EpssGovernanceReport,
}

/// GET /tata-kelola — Governance-as-Code (38 Indikator EPSS B-365 x UU 28/2026 x Gerbang Renja/RKA/LPPD)
pub async fn governance(runtime: Inject<SinRuntime>) -> Response {
    match load_epss_governance_report(&runtime.repo_root) {
        Ok(report) => inertia::render("Governance", GovernanceProps { report }).into_response(),
        Err(_) => not_found_page("tata-kelola"),
    }
}

#[derive(Serialize)]
struct SitemapProps {
    total_articles: usize,
    total_events: usize,
    roadmap_done: usize,
    roadmap_total: usize,
    calm_models: usize,
    welfare_series_count: usize,
    welfare_gaps_count: usize,
}

/// GET /peta-situs — National-to-Local Sitemap & Regional Coverage Architecture
pub async fn sitemap(runtime: Inject<SinRuntime>) -> Response {
    let counts = fetch_feedback_counts(&runtime).await;
    let total_articles = build_catalog_cards(&runtime.repo_root, &counts).len();
    let total_events = query_calendar(&runtime.repo_root, &CalendarQuery::default())
        .map(|r| r.total_events)
        .unwrap_or(0);
    let (roadmap_done, roadmap_total) = query_todos(
        &runtime.repo_root,
        &TodoQuery {
            include_done: true,
            include_deferred: true,
            ..TodoQuery::default()
        },
    )
    .map(|r| {
        let done = r.items.iter().filter(|i| i.status == "done").count();
        (done, r.items.len())
    })
    .unwrap_or((0, 0));
    let calm_models = load_calm_portal_report(&runtime.repo_root)
        .map(|r| r.total_models)
        .unwrap_or(0);
    let (welfare_series_count, welfare_gaps_count) =
        load_welfare_dashboard_report(&runtime.repo_root)
            .map(|r| (r.available_count, r.gap_count))
            .unwrap_or((0, 0));

    inertia::render(
        "Sitemap",
        SitemapProps {
            total_articles,
            total_events,
            roadmap_done,
            roadmap_total,
            calm_models,
            welfare_series_count,
            welfare_gaps_count,
        },
    )
    .into_response()
}

/// GET /deck/indikator-strategis — Legacy route unified onto Article Presentation Mode (Guizang HTML removed)
pub async fn flagship_deck(runtime: Inject<SinRuntime>) -> Response {
    let slug = "ringkasan-eksekutif-pimpinan";
    let counts = fetch_feedback_counts(&runtime).await;
    let count = *counts.get(slug).unwrap_or(&0);
    let Some(compiled) = load_compiled_article(&runtime.repo_root, slug, count) else {
        return not_found_page("deck/indikator-strategis");
    };
    let macro_strip = load_live_macro_strip_live(&runtime).await;
    inertia::render(
        "Article",
        ArticleProps {
            article: compiled,
            macro_strip,
            initial_mode: "paparan".to_string(),
        },
    )
    .into_response()
}

/// GET /api-docs — Interactive OpenAPI 3.1 Developer Portal & Self-Service API Key Registry
pub async fn api_docs() -> Response {
    inertia::render(
        "ApiDocs",
        ApiDocsProps {
            total_tables: sin_core::EXPECTED_V2_TABLES.len(),
            allowed_scopes: sin_core::ALLOWED_SELF_SERVICE_SCOPES.to_vec(),
        },
    )
    .into_response()
}

#[derive(Serialize)]
struct AccountPortalProps {
    initial_tab: &'static str,
    allowed_scopes: Vec<&'static str>,
    registration_mode: &'static str,
}

fn render_account_portal(initial_tab: &'static str) -> Response {
    let registration_mode = if std::env::var("SIN_AUTH_REGISTRATION_MODE")
        .map(|s| s.trim().eq_ignore_ascii_case("approval_required"))
        .unwrap_or(false)
    {
        "approval_required"
    } else {
        "open"
    };
    inertia::render(
        "AccountPortal",
        AccountPortalProps {
            initial_tab,
            allowed_scopes: sin_core::ALLOWED_SELF_SERVICE_SCOPES.to_vec(),
            registration_mode,
        },
    )
    .into_response()
}

/// GET /akun — Developer Account Portal (multi-key v2, grace rotation, sessions, diagnostics, incidents)
pub async fn account_portal() -> Response {
    render_account_portal("login")
}

/// GET /masuk — Direct login tab on Developer Account Portal
pub async fn login_page() -> Response {
    render_account_portal("login")
}

/// GET /daftar — Direct registration tab on Developer Account Portal
pub async fn register_page() -> Response {
    render_account_portal("register")
}

/// GET /admin/akses — Admin Console for user management, API key controls, incidents, & audit logs
pub async fn admin_auth_console() -> Response {
    inertia::render("AdminAuthConsole", serde_json::json!({})).into_response()
}

/// GET /api-docs/scalar — Official MIT-licensed Scalar OpenAPI 3.1 Interactive Reference
pub async fn api_docs_scalar() -> Response {
    const HTML: &str = r#"<!doctype html>
<html lang="id">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width,initial-scale=1" />
  <title>Scalar OpenAPI 3.1 · Sistem Insight Nasional</title>
</head>
<body>
  <div id="app"></div>
  <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference"></script>
  <script>
    if (window.Scalar && typeof window.Scalar.createApiReference === 'function') {
      window.Scalar.createApiReference('#app', {
        url: '/api/v1/openapi.json',
        theme: 'default',
        hideDownloadButton: false,
        defaultHttpClient: { targetKey: 'shell', clientKey: 'curl' }
      });
    } else {
      document.getElementById('app').innerHTML = '<main style="font-family:system-ui,sans-serif;max-width:44rem;margin:2rem auto;padding:1rem"><h1>Sistem Insight Nasional · OpenAPI 3.1</h1><p>Gunakan <a href="/api-docs">Portal Dokumentasi API &amp; Registrasi Kunci</a> atau unduh spesifikasi mentah di <a href="/api/v1/openapi.json">/api/v1/openapi.json</a>.</p></main>';
    }
  </script>
</body>
</html>"#;
    Html::raw(HTML).into_response()
}

fn not_found_page(slug: &str) -> Response {
    let body = format!(
        "<!doctype html><html lang=\"id\"><head><meta charset=\"utf-8\"/><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/><title>Halaman Tidak Ditemukan</title></head><body style=\"font-family:system-ui,sans-serif;padding:2rem;max-width:42rem;margin:0 auto\"><h1>Halaman Tidak Ditemukan</h1><p>Artikel <code>{}</code> belum terdaftar di portal editorial.</p><a href=\"/\">← Kembali ke Beranda Portal</a></body></html>",
        slug.replace('<', "&lt;").replace('>', "&gt;")
    );
    (StatusCode::NOT_FOUND, Html::raw(body)).into_response()
}
