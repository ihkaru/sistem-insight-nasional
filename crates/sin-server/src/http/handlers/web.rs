use std::collections::HashMap;
use std::fs;

use laravel::container::Inject;
use laravel::prelude::*;
use laravel::view::{Html, View, view};
use serde::Serialize;
use sin_core::{
    CalendarQuery, EnrichedCalendarEvent, EnrichedTodoItem, ExecutorFilter, ExecutorKind,
    PortalRoleMeta, TodoQuery, load_roadmap, normalize_role_id, portal_roles_catalog,
    query_calendar, query_todos, role_display_label,
};

use crate::services::SinRuntime;
use crate::services::charts::{HomeRoleChart, build_home_role_charts};
use crate::services::editorial::{
    CompiledArticle, EditorialCardView, LiveMacroStrip, build_catalog_cards,
    load_compiled_article, load_live_macro_strip,
};

#[laravel::query]
pub struct RoleQueryParams {
    pub peran: Option<String>,
}

#[derive(Serialize)]
struct RoleOptionView {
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
    roles_csv: String,
    primary_slug: Option<String>,
    primary_slug_label: Option<String>,
}

#[derive(Serialize)]
struct HomeViewData {
    #[serde(rename = "macro")]
    macro_strip: LiveMacroStrip,
    active_role: String,
    active_role_label: String,
    roles: Vec<RoleOptionView>,
    role_charts: Vec<HomeRoleChart>,
    total_articles: usize,
    total_events: usize,
    roadmap_done: usize,
    roadmap_total: usize,
    roadmap_p0_count: usize,
    all_cards: Vec<EditorialCardView>,
    public_priority_cards: Vec<EditorialCardView>,
    public_opd_desa_cards: Vec<EditorialCardView>,
    public_governance_cards: Vec<EditorialCardView>,
    expert_team_cards: Vec<EditorialCardView>,
    upcoming_events: Vec<HomeCalendarSnippet>,
}

#[derive(Serialize)]
struct CalendarViewItem {
    #[serde(flatten)]
    event: EnrichedCalendarEvent,
    roles_csv: String,
    legal_basis_text: String,
    owners_text: String,
}

#[derive(Serialize)]
struct CalendarViewData {
    active_role: String,
    active_role_label: String,
    last_verified: String,
    total_events: usize,
    needs_confirmation_count: usize,
    roles: Vec<RoleOptionView>,
    events: Vec<CalendarViewItem>,
    calendar_feedback_count: i64,
}

#[derive(Serialize)]
struct RoadmapViewItem {
    #[serde(flatten)]
    todo: EnrichedTodoItem,
    executor_key: String,
    executor_human_label: String,
    priority_group: String,
    roles_csv: String,
    role_labels: Vec<String>,
    clean_title: String,
    clean_description: String,
}

#[derive(Serialize)]
struct RoadmapViewData {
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
    roles: Vec<RoleOptionView>,
    items: Vec<RoadmapViewItem>,
    roadmap_feedback_count: i64,
}

#[derive(Serialize)]
struct ArticleViewData {
    article: CompiledArticle,
    #[serde(rename = "macro")]
    macro_strip: LiveMacroStrip,
}

#[derive(Serialize)]
struct DeckViewData {
    article: CompiledArticle,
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
) -> Vec<RoleOptionView> {
    portal_roles_catalog()
        .into_iter()
        .map(|meta| {
            let article_count = cards
                .iter()
                .filter(|c| c.roles.iter().any(|r| r == &meta.id))
                .count();
            let event_count = *event_counts.get(&meta.id).unwrap_or(&0);
            RoleOptionView {
                meta,
                article_count,
                event_count,
            }
        })
        .collect()
}

fn resolve_active_role(raw: Option<&str>) -> (String, String) {
    match raw.and_then(normalize_role_id) {
        Some(role) => (role.to_string(), role_display_label(role).to_string()),
        None => (String::new(), "Pilih Peran".to_string()),
    }
}

/// GET / — Role-First Editorial Policy Portal Landing Page (with full overview option)
pub async fn home(
    runtime: Inject<SinRuntime>,
    Query(params): Query<RoleQueryParams>,
) -> View {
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

    let (roadmap_done, roadmap_total, roadmap_p0_count) = load_roadmap(&runtime.repo_root)
        .map(|doc| {
            let p0 = doc
                .items
                .iter()
                .filter(|i| i.status != "done" && i.priority_tier == "P0-kritis")
                .count();
            (doc.summary.done, doc.summary.total_items, p0)
        })
        .unwrap_or((61, 109, 5));

    let public_priority_cards: Vec<_> = cards
        .iter()
        .filter(|c| {
            !c.is_internal_team
                && matches!(
                    c.slug.as_str(),
                    "simulasi-t1-pdrb-q1-2026"
                        | "ringkasan-eksekutif-pimpinan"
                        | "lembar-bahan-tpid"
                        | "rencana-aksi-sdi-2027-2029"
                )
        })
        .cloned()
        .collect();

    let public_opd_desa_cards: Vec<_> = cards
        .iter()
        .filter(|c| !c.is_internal_team && (c.wave == 3 || c.slug == "4-desa-cantik-mempawah"))
        .cloned()
        .collect();

    let public_governance_cards: Vec<_> = cards
        .iter()
        .filter(|c| {
            !c.is_internal_team
                && matches!(
                    c.slug.as_str(),
                    "playbook-hub-and-spoke"
                        | "sop-quality-gate-walidata"
                        | "arc-opd-2027"
                        | "klausul-aktualitas-kak-opd"
                        | "pakta-netralitas-metodologi"
                )
        })
        .cloned()
        .collect();

    let expert_team_cards: Vec<_> = cards
        .iter()
        .filter(|c| c.is_internal_team)
        .cloned()
        .collect();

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
                        roles_csv: ev.roles.join(","),
                        primary_slug,
                        primary_slug_label,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let macro_strip = load_live_macro_strip(&runtime.repo_root);
    let role_charts = build_home_role_charts(&runtime.repo_root);

    view(
        "portal::home",
        HomeViewData {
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
            public_priority_cards,
            public_opd_desa_cards,
            public_governance_cards,
            expert_team_cards,
            upcoming_events,
        },
    )
}

/// GET /kalender — Role-Filterable Calendar of Legal & Local Deadlines (SSoT: kalender-tenggat.json)
pub async fn kalender(
    runtime: Inject<SinRuntime>,
    Query(params): Query<RoleQueryParams>,
) -> View {
    let counts = fetch_feedback_counts(&runtime).await;
    let cards = build_catalog_cards(&runtime.repo_root, &counts);
    let report = query_calendar(&runtime.repo_root, &CalendarQuery::default()).ok();

    let (last_verified, total_events, needs_confirmation_count, event_counts, events) =
        match report {
            Some(r) => {
                let mapped = r
                    .items
                    .into_iter()
                    .map(|event| {
                        let roles_csv = event.roles.join(",");
                        let legal_basis_text = event.legal_basis.join(" · ");
                        let owners_text = event.owner_labels.join(", ");
                        CalendarViewItem {
                            event,
                            roles_csv,
                            legal_basis_text,
                            owners_text,
                        }
                    })
                    .collect();
                (
                    r.last_verified,
                    r.total_events,
                    r.needs_confirmation_count,
                    r.counts_by_role,
                    mapped,
                )
            }
            None => (
                "2026-12-06".to_string(),
                0,
                0,
                HashMap::new(),
                Vec::new(),
            ),
        };

    let roles = build_role_options(&cards, &event_counts);
    let (active_role, active_role_label) = match params.peran.as_deref().and_then(normalize_role_id)
    {
        Some(role) => (role.to_string(), role_display_label(role).to_string()),
        None => ("semua".to_string(), "Semua Peran".to_string()),
    };
    let calendar_feedback_count = *counts.get("kalender-tenggat").unwrap_or(&0);

    view(
        "portal::kalender",
        CalendarViewData {
            active_role,
            active_role_label,
            last_verified,
            total_events,
            needs_confirmation_count,
            roles,
            events,
            calendar_feedback_count,
        },
    )
}

/// GET /peta-jalan — Team Execution Control Room (SSoT: docs/roadmap/roadmap.json)
pub async fn peta_jalan(
    runtime: Inject<SinRuntime>,
    Query(params): Query<RoleQueryParams>,
) -> View {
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
            ready_only: false,
            wave: None,
            priority_tier: None,
            role: None,
            include_done: true,
            include_deferred: true,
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
            let human_todo = r
                .items
                .iter()
                .filter(|i| i.status != "done" && i.executor == ExecutorKind::HumanOnly)
                .count();
            let hybrid_todo = r
                .items
                .iter()
                .filter(|i| i.status != "done" && i.executor == ExecutorKind::Hybrid)
                .count();
            let agent_todo = r
                .items
                .iter()
                .filter(|i| i.status != "done" && i.executor == ExecutorKind::AgentOnly)
                .count();
            let h_ready = *r.ready_counts.get("human_only").unwrap_or(&0);
            let hy_ready = *r.ready_counts.get("hybrid").unwrap_or(&0);
            let a_ready = *r.ready_counts.get("agent_only").unwrap_or(&0);

            let view_items = r
                .items
                .into_iter()
                .map(|todo| {
                    let (executor_key, executor_human_label) = match todo.executor {
                        ExecutorKind::HumanOnly => ("human", "Tugas Manusia"),
                        ExecutorKind::Hybrid => ("hybrid", "Kolaborasi Tim + Sistem"),
                        ExecutorKind::AgentOnly => ("agent", "Otomatis Sistem"),
                    };
                    let priority_group = if todo.priority_tier.starts_with("P0") {
                        "p0"
                    } else if todo.priority_tier.starts_with("P1") {
                        "p1"
                    } else if todo.priority_tier.starts_with("P2") {
                        "p2"
                    } else {
                        "horizon"
                    };
                    let roles_csv = todo.portal_roles.join(",");
                    let role_labels = todo
                        .portal_roles
                        .iter()
                        .map(|rid| role_display_label(rid).to_string())
                        .collect();
                    let clean_title = todo.title.replace('`', "");
                    let clean_description = todo.description.replace('`', "");
                    RoadmapViewItem {
                        todo,
                        executor_key: executor_key.to_string(),
                        executor_human_label: executor_human_label.to_string(),
                        priority_group: priority_group.to_string(),
                        roles_csv,
                        role_labels,
                        clean_title,
                        clean_description,
                    }
                })
                .collect();

            (
                r.updated,
                total,
                done,
                todo,
                p0,
                human_todo,
                hybrid_todo,
                agent_todo,
                h_ready,
                hy_ready,
                a_ready,
                view_items,
            )
        }
        None => (
            "2026-12-06".to_string(),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            Vec::new(),
        ),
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

    view(
        "portal::peta_jalan",
        RoadmapViewData {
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

/// GET /insight/{slug} — Mobile-first Editorial Article Reader + Confirmation Card
pub async fn article(runtime: Inject<SinRuntime>, Params(slug): Params<String>) -> Response {
    let counts = fetch_feedback_counts(&runtime).await;
    let count = *counts.get(&slug).unwrap_or(&0);
    let Some(compiled) = load_compiled_article(&runtime.repo_root, &slug, count) else {
        return not_found_page(&slug);
    };
    let macro_strip = load_live_macro_strip(&runtime.repo_root);
    view(
        "portal::article",
        ArticleViewData {
            article: compiled,
            macro_strip,
        },
    )
    .into_response()
}

/// GET /insight/{slug}/deck — 1-Click Horizontal Swipe Presentation Deck Mode
pub async fn deck(runtime: Inject<SinRuntime>, Params(slug): Params<String>) -> Response {
    let counts = fetch_feedback_counts(&runtime).await;
    let count = *counts.get(&slug).unwrap_or(&0);
    let Some(compiled) = load_compiled_article(&runtime.repo_root, &slug, count) else {
        return not_found_page(&slug);
    };
    view("portal::deck", DeckViewData { article: compiled }).into_response()
}

/// GET /deck/indikator-strategis — Serves the flagship 14-slide prototype HTML deck directly
pub async fn flagship_deck(runtime: Inject<SinRuntime>) -> Response {
    let path = runtime
        .repo_root
        .join("prototype/deck-indikator-strategis/index.html");
    match fs::read_to_string(&path) {
        Ok(html) => Html::raw(html).into_response(),
        Err(_) => not_found_page("deck/indikator-strategis"),
    }
}

fn not_found_page(slug: &str) -> Response {
    let body = format!(
        "<!doctype html><html lang=\"id\"><head><meta charset=\"utf-8\"/><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/><title>Halaman Tidak Ditemukan</title><link rel=\"stylesheet\" href=\"/vendor/portal/editorial.css\"/></head><body><main class=\"container\"><h1>Halaman Tidak Ditemukan</h1><p>Artikel <code>{}</code> belum terdaftar di portal editorial.</p><a class=\"btn btn-teal\" href=\"/\">← Kembali ke Beranda Portal</a></main></body></html>",
        slug.replace('<', "&lt;").replace('>', "&gt;")
    );
    (StatusCode::NOT_FOUND, Html::raw(body)).into_response()
}
