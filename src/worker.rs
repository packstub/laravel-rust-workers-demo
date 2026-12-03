//! The Worker: hands each request to the Laravel application's axum router.
//!
//! Laravel for Rust runs on Tokio and spawns tasks of its own (it builds services in tasks, for
//! example), so the Worker keeps one current-thread Tokio runtime and runs every request as a task
//! on it, ticking the runtime until the task finishes. When every task is waiting on JavaScript
//! (an outgoing `fetch`), it sleeps a millisecond on the JavaScript side so those promises settle.

use std::future::Future;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::OnceLock;
use std::time::Duration;

use http_body_util::BodyExt as _;
use laravel::axum::Router;
use laravel::axum::body::Body;
use laravel::axum::http::{Request, Response};
use laravel::wasm::ConnectInfo;
use tower_service::Service as _;
use worker::{Context, Env, HttpRequest, ScheduleContext, ScheduledEvent, event};
// getrandom's JavaScript backends, for every version in the tree.
use {getrandom_02 as _, getrandom_03 as _, getrandom_04 as _};

/// The variables the application reads from the Worker's vars and secrets.
const VARIABLES: &[&str] = &["APP_NAME", "APP_ENV", "APP_KEY", "APP_DEBUG", "APP_URL", "LOG_LEVEL"];

static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
static ROUTER: tokio::sync::OnceCell<Router> = tokio::sync::OnceCell::const_new();

unsafe extern "C" {
    /// Runs the static constructors that `inventory` (route, command and model discovery) relies on.
    fn __wasm_call_ctors();
}

#[event(start)]
fn start() {
    // SAFETY: called once, when the module starts, before any other code reads the registries.
    unsafe { __wasm_call_ctors() };
    console_error_panic_hook::set_once();
}

#[event(fetch)]
async fn fetch(request: HttpRequest, env: Env, _ctx: Context) -> worker::Result<Response<Body>> {
    crate::guestbook::set_env(env.clone());
    let router = ROUTER
        .get_or_try_init(|| async {
            let env = laravel_env(&env);
            run(async move {
                let app = crate::app::configure(env).try_create().map_err(|error| error.to_string())?;
                app.boot().await.map_err(|error| error.to_string())?;
                Ok::<_, String>(app.into_router())
            })
            .await
        })
        .await
        .map_err(worker::Error::RustError)?
        .clone();

    let (mut parts, body) = request.into_parts();
    let body = body.collect().await?.to_bytes();
    let ip = parts
        .headers
        .get("cf-connecting-ip")
        .and_then(|value| value.to_str().ok()?.parse().ok())
        .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));
    parts.extensions.insert(ConnectInfo(SocketAddr::new(ip, 0)));
    let request = Request::from_parts(parts, Body::from(body));

    let mut router = router;
    Ok(run(async move { router.call(request).await }).await.unwrap_or_else(|never| match never {}))
}

/// The cron trigger in `wrangler.toml` (hourly): wipe the guestbook and put the sample entries back.
#[event(scheduled)]
async fn scheduled(event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    crate::guestbook::set_env(env);
    match crate::guestbook::reset().await {
        Ok(()) => worker::console_log!("guestbook reset ({})", event.cron()),
        Err(error) => worker::console_error!("guestbook reset failed: {error}"),
    }
}

fn laravel_env(env: &Env) -> laravel::config::Env {
    VARIABLES
        .iter()
        .filter_map(|name| {
            let value = env.secret(name).or_else(|_| env.var(name)).ok()?;
            Some((*name, value.to_string()))
        })
        .collect()
}

/// Run `future` as a task on the Worker's Tokio runtime and wait for it.
async fn run<F>(future: F) -> F::Output
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let runtime = RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("the Tokio runtime should start")
    });
    let mut task = runtime.spawn(future);
    loop {
        for _ in 0..64 {
            if task.is_finished() {
                return runtime.block_on(&mut task).unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()));
            }
            runtime.block_on(tokio::task::yield_now());
        }
        worker::Delay::from(Duration::from_millis(1)).await;
    }
}
