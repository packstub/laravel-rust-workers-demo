#!/bin/sh
# Re-create vendor/ from crates.io: the laravel-rust 0.1.5 crates (plus crossterm and symlink),
# made to build for wasm32 by splitting native-only dependencies by target
# (scripts/split-wasm-deps.py) and applying patches/wasm32.patch (source cfg gates and shims).
set -eu
cd "$(dirname "$0")/.."

CRATES="
laravel-rust 0.1.5
laravel-rust-cache 0.1.5
laravel-rust-client 0.1.5
laravel-rust-console 0.1.5
laravel-rust-core 0.1.5
laravel-rust-database 0.1.5
laravel-rust-database-macros 0.1.5
laravel-rust-events 0.1.5
laravel-rust-feature 0.1.5
laravel-rust-http 0.1.5
laravel-rust-http-macros 0.1.5
laravel-rust-macro-support 0.1.5
laravel-rust-macros 0.1.5
laravel-rust-model-macros 0.1.5
laravel-rust-notifications 0.1.5
laravel-rust-queue 0.1.5
laravel-rust-queue-macros 0.1.5
laravel-rust-redis 0.1.5
laravel-rust-schedule 0.1.5
laravel-rust-search 0.1.5
laravel-rust-validation-macros 0.1.5
laravel-rust-workflow 0.1.5
inertia-laravel-rust 0.1.1
inertia-laravel-rust-macros 0.1.0
laravel-vite-rust 0.1.1
crossterm 0.29.0
symlink 0.1.0
"

rm -rf vendor && mkdir vendor
echo "$CRATES" | while read -r name version; do
  [ -n "$name" ] || continue
  curl -fsSL "https://static.crates.io/crates/$name/$name-$version.crate" | tar -xz -C vendor
done
rm -rf vendor/*/tests vendor/*/.cargo_vcs_info.json

python3 scripts/split-wasm-deps.py rustls cap-std >/dev/null
# crossterm ships these two files with CRLF line endings; the patch rewrites them with LF.
perl -pi -e 's/\r$//' vendor/crossterm-0.29.0/src/terminal.rs vendor/crossterm-0.29.0/src/terminal/sys.rs
patch -s -p1 -d vendor < patches/wasm32.patch
echo "vendor/ is ready"
