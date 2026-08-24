#!/usr/bin/env sh
set -eu

# Ensure Wasm compilation target is available for browser host adapter tests
if command -v rustup >/dev/null 2>&1; then
  rustup target add wasm32-unknown-unknown
fi

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -q -p wexc -- quality-lint --root . --rust-comments ratchet
