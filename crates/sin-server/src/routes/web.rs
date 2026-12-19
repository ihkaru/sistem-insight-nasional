use laravel::prelude::*;

use crate::http::handlers::web;

pub fn routes(route: &mut Router) {
    route.get("/", web::home);
    route.get("/kalender", web::kalender);
    route.get("/timeline", web::timeline);
    route.get("/kualitas-pertumbuhan", web::growth_quality);
    route.get("/kesejahteraan", web::welfare);
    route.get("/kebijakan", web::policy_brief);
    route.get("/kebijakan/paparan", web::policy_deck);
    route.get("/peta-situs", web::sitemap);
    route.get("/peta-jalan", web::peta_jalan);
    route.get("/arsitektur", web::architecture);
    route.get("/arsitektur/diagram/{model}", web::architecture_diagram);
    route.get("/tata-kelola", web::governance);
    route.get("/api-docs", web::api_docs);
    route.get("/api-docs/scalar", web::api_docs_scalar);
    route.get("/akun", web::account_portal);
    route.get("/masuk", web::login_page);
    route.get("/daftar", web::register_page);
    route.get("/admin/akses", web::admin_auth_console);
    route.get("/insight/{slug}", web::article);
    route.get("/insight/{slug}/deck", web::deck);
    route.get("/deck/indikator-strategis", web::flagship_deck);
}
