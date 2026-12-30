# Laravel Rust on Cloudflare Workers

A public demo: a Laravel for Rust app served by a Cloudflare Worker through workers-rs, live at `laravel-rust-workers-demo.xlite.workers.dev`. Rust, not PHP: the workspace's Pint, Pest and Composer rules do not apply, and there is no Herd site. `README.md` says what works, what does not, and how the pieces fit.

## Commands

```bash
npx wrangler d1 migrations apply DB --local
npx wrangler dev --test-scheduled      # http://localhost:8787, needs .dev.vars (README, "Run it")
curl "http://localhost:8787/__scheduled?cron=0+*+*+*+*"   # the hourly guestbook reset, by hand
```

Needs Rust with the `wasm32-unknown-unknown` target, `worker-build` and Node.

## Rules

- `npx wrangler deploy` and `d1 migrations apply DB --remote` change the live demo. Run them only when asked to deploy.
- The framework comes from `forks/rust-framework`, branch `wasm32`, through `[patch.crates-io]` in `Cargo.toml`. A framework fix goes into the fork, not into this repo.
- The release build must stay under 3 MB gzipped (Workers Free plan); it is about 2.7 MB. Check the size after adding a dependency.
- A Worker has no filesystem: views are embedded with `laravel::embed!`, and the guestbook talks to D1 through workers-rs, not through the framework's database layer.
- `APP_KEY` is a Worker secret and `.dev.vars` is ignored. Never commit either.
- The README is public and friendly: no criticism of other tools. Keep its "What works" list true when behaviour changes.
