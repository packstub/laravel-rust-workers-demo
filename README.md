# Laravel Rust on Cloudflare Workers

Live: https://laravel-rust-workers-demo.xlite.workers.dev

A small [Laravel for Rust](https://laravel.com/rust) application served by a Cloudflare Worker through [workers-rs](https://github.com/cloudflare/workers-rs).

Laravel for Rust 0.7.0 targets a server: Tokio with its network driver, rustls, a TCP listener, local files. None of that builds for `wasm32-unknown-unknown`, the target workers-rs compiles to. This demo builds the framework from [packstub/rust-framework](https://github.com/packstub/rust-framework/tree/wasm32), a fork whose `wasm32` branch is 0.7.0 patched for wasm32, and hands each request to the application's axum router (`Application::into_router()`).

## What works

- Routes, route parameters, closures and handlers (`src/routes/`, `src/http/handlers/`)
- Jinja views, embedded in the binary with `laravel::embed!` (a Worker has no filesystem)
- The web middleware stack: encrypted cookie sessions, CSRF (`XSRF-TOKEN`), security headers
- API routes, JSON, validated input with `Valid<T>` (422 with errors)
- The health route `/up`, framework 404 pages (HTML and JSON)
- A guestbook at `/guestbook`: a form (CSRF, validation errors and old input after the redirect, a flash message) and a table of entries stored in Cloudflare D1
- An hourly cron trigger that wipes the guestbook and puts the sample entries back
- Concurrent requests (one isolate, single-threaded)

Not on Workers: the framework's database layer (sqlx; the guestbook talks to D1 through workers-rs instead), Redis, queues, the scheduler, processes, local disks, the `serve` command. They compile, and fail at runtime with an error when called.

## Run it

You need Rust 1.99+ with the `wasm32-unknown-unknown` target, `worker-build` and Node.

```sh
rustup target add wasm32-unknown-unknown
cargo install worker-build
npx wrangler d1 migrations apply DB --local
printf "APP_KEY=base64:%s\nAPP_URL=http://localhost:8787\n" "$(openssl rand -base64 32)" > .dev.vars
npx wrangler dev --test-scheduled   # http://localhost:8787
```

Run the cron by hand with `curl "http://localhost:8787/__scheduled?cron=0+*+*+*+*"`.

Deploy (set `APP_URL` in `wrangler.toml` to the Worker's URL first: Laravel answers only requests for that host and returns 400 for others):

```sh
npx wrangler d1 create laravel-rust-workers-demo   # put its id in wrangler.toml
npx wrangler d1 migrations apply DB --remote
npx wrangler secret put APP_KEY   # base64:… as above
npx wrangler deploy
```

The release build is about 2.7 MB gzipped, under the Workers Free plan's 3 MB limit.

## How it fits together

| File | What |
| --- | --- |
| `src/app.rs` | `Application::configure()`: env from the Worker (no `.env`), embedded views, routes |
| `src/worker.rs` | The `#[event(fetch)]` handler builds and boots the application once, then runs each request through the router; `#[event(scheduled)]` resets the guestbook |
| `src/guestbook.rs` | The guestbook's entries: D1 queries on the Worker, an in-memory list in native builds |
| `src/http/handlers/guestbook.rs`, `resources/views/guestbook.html` | The page, the form's `Valid<StoreEntry>` input and the redirect with a flash message |
| `migrations/` | The D1 schema (`wrangler d1 migrations apply`) |
| `Cargo.toml` | `[patch.crates-io]` takes every `laravel-rust*` crate, crossterm and symlink from the fork's `wasm32` branch |
| `.cargo/config.toml` | `getrandom`'s JavaScript backend, and `--cfg tokio_unstable` so `tokio::fs` compiles on wasm32 |

The framework spawns Tokio tasks and awaits them inside requests, so the Worker keeps one current-thread Tokio runtime and runs each request as a task on it, ticking the runtime until the task finishes; when every task is waiting on JavaScript (an outgoing `fetch`), it sleeps 1 ms so the promises settle.

### The fork, in short

The [`wasm32` branch](https://github.com/packstub/rust-framework/tree/wasm32) is the `v0.7.0` tag plus these changes ([the diff](https://github.com/laravel/rust-framework/compare/v0.7.0...packstub:rust-framework:wasm32)):

- Native-only dependencies (Tokio's `net` and multi-thread runtime, rustls, cap-std, axum's server) in `cfg(not(target_arch = "wasm32"))` tables, with fewer features on wasm32

- `laravel::wasm`: `assert_send` (fetch futures aren't `Send`; a Worker has one thread), `ConnectInfo` (filled from `CF-Connecting-IP`), `system_time()` from `Date.now()` and `Instant` from `web-time` (std's clocks panic on wasm32)
- HTTP client: reqwest's `fetch` backend, bodies read with `bytes_stream`, no redirect policy or connect timeout
- Stand-ins that refuse at runtime: the local disk driver, `tokio::process`, and in the fork's `wasm/` folder crossterm's terminal and `symlink`
- No request, request-body or HTTP client timeouts: Tokio's timer reads a clock that panics on wasm32, and the Workers platform limits request time itself
- No `lang/` directory: only translations embedded in the binary load
- No `public/` static-file fallback (use Workers Static Assets), no SSE keep-alive, no TCP server

On native targets the fork passes the framework's own CI checks: `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -D warnings`, the library tests and the core, http and validation suites.

## License

MIT. Laravel for Rust and the fork are MIT as well.
