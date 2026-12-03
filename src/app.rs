use laravel::Application;
use laravel::config::Env;
use laravel::foundation::ApplicationBuilder;

use crate::routes;

/// The application, configured from `env` alone: a Worker has no `.env` file and no process
/// environment, so the fetch handler passes the Worker's vars and secrets.
pub fn configure(env: Env) -> ApplicationBuilder {
    Application::configure()
        .replace_env(env)
        .with_views(|views, _| {
            // A Worker has no filesystem, so the views are compiled into the binary.
            views.namespace("demo", laravel::embed!("resources/views"));
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
}
