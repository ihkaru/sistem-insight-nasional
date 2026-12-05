use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::routes;
use crate::services::SinRuntime;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_services(|app| {
            app.singleton(async |_app| SinRuntime::from_env().await);
        })
        .with_routing(|routing, _| {
            routing
                .api(routes::api::routes)
                .api_prefix("/api/v1")
                .health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
