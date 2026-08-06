# 17-5 — Playwright Runner Script

Status: done
Date: 2026-08-05

## Intent

Generate an optional Playwright runner for the browser benchmark harness without adding JS to Wex core/application output.

## Scope

- Added `--with-runner-script` to `wexc benchmark-harness`.
- Generated `collect-browser-metrics.mjs`.
- Runner serves harness files locally, launches Chromium through Playwright, visits Wex and baseline pages, and prints `wex.browser-benchmark-run.v1`.
- Manifest declares runner metadata as tooling JS.

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli`

## Remaining Work

- Add repo-level browser tooling install/CI only after deciding whether to adopt npm/Playwright as a maintained dev dependency.
- Execute real browser runs when Chromium/Playwright is installed.
