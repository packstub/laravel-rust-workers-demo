//! A small Laravel for Rust application that runs on Cloudflare Workers through workers-rs.
//!
//! `app` and `routes` are an ordinary Laravel for Rust application; `worker` (wasm32 only) is the
//! Worker's fetch handler, which hands each request to the application's axum router.

pub mod app;
pub mod guestbook;
pub mod http;
pub mod routes;

#[cfg(target_arch = "wasm32")]
mod worker;
