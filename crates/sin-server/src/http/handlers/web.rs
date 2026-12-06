use std::collections::HashMap;
use std::fs;

use laravel::container::Inject;
use laravel::prelude::*;
use laravel::view::{Html, View, view};
use serde::Serialize;

use crate::services::SinRuntime;
use crate::services::charts::{ChartFigure, build_home_charts};
use crate::services::editorial::{
    CompiledArticle, EditorialCardView, LiveMacroStrip, build_catalog_cards,
    load_compiled_article, load_live_macro_strip,
};

#[derive(Serialize)]
struct HomeViewData {
    #[serde(rename = "macro")]
    macro_strip: LiveMacroStrip,
    home_charts: Vec<ChartFigure>,
    total_articles: usize,
    wave1: Vec<EditorialCardView>,
    wave2: Vec<EditorialCardView>,
    wave3: Vec<EditorialCardView>,
    wave4: Vec<EditorialCardView>,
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

/// GET / — Editorial Policy Magazine Landing Page
pub async fn home(runtime: Inject<SinRuntime>) -> View {
    let counts = fetch_feedback_counts(&runtime).await;
    let cards = build_catalog_cards(&runtime.repo_root, &counts);
    let total_articles = cards.len();
    let wave1: Vec<_> = cards.iter().filter(|c| c.wave == 1).cloned().collect();
    let wave2: Vec<_> = cards.iter().filter(|c| c.wave == 2).cloned().collect();
    let wave3: Vec<_> = cards.iter().filter(|c| c.wave == 3).cloned().collect();
    let wave4: Vec<_> = cards.iter().filter(|c| c.wave == 4).cloned().collect();
    let macro_strip = load_live_macro_strip(&runtime.repo_root);
    let home_charts = build_home_charts(&runtime.repo_root);

    view(
        "portal::home",
        HomeViewData {
            macro_strip,
            home_charts,
            total_articles,
            wave1,
            wave2,
            wave3,
            wave4,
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
