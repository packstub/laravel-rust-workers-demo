use laravel::prelude::*;

use crate::http::handlers::{greetings, guestbook, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/greeting", async || "Hello World");
    route.get("/hello/{name}", greetings::show);
    route.get("/guestbook", guestbook::index);
    route.post("/guestbook", guestbook::store);

    route.fallback(async || laravel::abort(404));
}
