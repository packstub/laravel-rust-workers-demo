use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::greetings;

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({ "laravel": laravel::VERSION, "runtime": "cloudflare-workers", "target": std::env::consts::ARCH }))
    });
    route.post("/greetings", greetings::store);

    route.fallback(async || laravel::abort(404));
}
