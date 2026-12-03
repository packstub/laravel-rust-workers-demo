//! The guestbook's entries. On the Worker they live in D1 (the `DB` binding); a native build keeps
//! them in memory, so the application still compiles and runs off Workers.
//!
//! The cron trigger in `wrangler.toml` calls [`reset`] every hour: it deletes every entry and puts
//! the sample ones back, so the public demo never keeps what visitors typed for long.

use serde::{Deserialize, Serialize};

/// The most entries the page lists, newest first.
pub const LIMIT: u32 = 50;

/// The entries a reset leaves behind.
pub const SEED: &[(&str, &str)] = &[
    ("Taylor", "Routes, views and validation, compiled to WebAssembly."),
    ("Ada", "Sessions and CSRF work on a Worker too."),
    ("Linus", "This list is wiped and reseeded every hour by a cron trigger."),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: i64,
    pub name: String,
    pub message: String,
    pub created_at: String,
}

pub use store::{all, create, reset};

#[cfg(target_arch = "wasm32")]
mod store {
    use std::cell::RefCell;

    use wasm_bindgen::JsValue;
    use worker::{D1Database, Env};

    use super::{Entry, LIMIT, SEED};

    thread_local! {
        /// The Worker's bindings, set by the fetch and scheduled handlers (a Worker has one thread).
        static ENV: RefCell<Option<Env>> = const { RefCell::new(None) };
    }

    pub(crate) fn set_env(env: Env) {
        ENV.with(|cell| *cell.borrow_mut() = Some(env));
    }

    fn db() -> Result<D1Database, String> {
        ENV.with(|cell| {
            let env = cell.borrow();
            let env = env.as_ref().ok_or("the Worker's bindings aren't set")?;
            env.d1("DB").map_err(|error| error.to_string())
        })
    }

    fn fail(error: worker::Error) -> String {
        error.to_string()
    }

    pub async fn all() -> laravel::Result<Vec<Entry>> {
        Ok(laravel::wasm::assert_send(async {
            db()?
                .prepare("SELECT id, name, message, created_at FROM entries ORDER BY id DESC LIMIT ?1")
                .bind(&[JsValue::from(LIMIT)])
                .map_err(fail)?
                .all()
                .await
                .map_err(fail)?
                .results::<Entry>()
                .map_err(fail)
        })
        .await
        .map_err(laravel::Error::msg)?)
    }

    pub async fn create(name: String, message: String) -> laravel::Result<()> {
        laravel::wasm::assert_send(async move {
            db()?
                .prepare("INSERT INTO entries (name, message) VALUES (?1, ?2)")
                .bind(&[JsValue::from(name), JsValue::from(message)])
                .map_err(fail)?
                .run()
                .await
                .map_err(fail)?;
            Ok::<_, String>(())
        })
        .await
        .map_err(laravel::Error::msg)
    }

    /// Delete every entry and insert [`SEED`], in one batch (D1 runs a batch as a transaction).
    pub async fn reset() -> Result<(), String> {
        let db = db()?;
        let mut statements = vec![
            db.prepare("DELETE FROM entries"),
            db.prepare("DELETE FROM sqlite_sequence WHERE name = 'entries'"),
        ];
        for (name, message) in SEED {
            statements.push(
                db.prepare("INSERT INTO entries (name, message) VALUES (?1, ?2)")
                    .bind(&[JsValue::from(*name), JsValue::from(*message)])
                    .map_err(fail)?,
            );
        }
        db.batch(statements).await.map_err(fail)?;
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod store {
    use std::sync::Mutex;

    use super::{Entry, LIMIT, SEED};

    static ENTRIES: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

    /// Seconds since the epoch, which the view's `for_humans` filter reads as well as D1's timestamps.
    fn now() -> String {
        let since = laravel::wasm::system_time().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        since.as_secs().to_string()
    }

    pub async fn all() -> laravel::Result<Vec<Entry>> {
        let entries = ENTRIES.lock().unwrap();
        Ok(entries.iter().rev().take(LIMIT as usize).cloned().collect())
    }

    pub async fn create(name: String, message: String) -> laravel::Result<()> {
        let mut entries = ENTRIES.lock().unwrap();
        let id = entries.last().map_or(1, |entry| entry.id + 1);
        entries.push(Entry { id, name, message, created_at: now() });
        Ok(())
    }

    pub async fn reset() -> Result<(), String> {
        let mut entries = ENTRIES.lock().unwrap();
        entries.clear();
        for (index, (name, message)) in SEED.iter().enumerate() {
            entries.push(Entry { id: index as i64 + 1, name: (*name).into(), message: (*message).into(), created_at: now() });
        }
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use store::set_env;
