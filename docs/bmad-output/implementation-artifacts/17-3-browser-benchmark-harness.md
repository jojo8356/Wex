# 17-3 — Browser Benchmark Harness

Status: done
Date: 2026-08-05

## Intent

Generate a standalone browser-loadable benchmark page from a built Wex dist, without adding JS to the Wex core/application output.

## Scope

- Added `wexc benchmark-harness --out <dir> <dist-dir>`.
- The command validates `report.json`, checks safe output paths, copies generated artifacts, writes `index.html`, and writes `benchmark-harness.json`.
- The harness measures browser paint/layout/long-task and deferred Wasm instantiate timing through Web Performance API instrumentation.
- The measurement script is marked as tooling-only.

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli`

## Remaining Work

- Add an automated browser executor once Chrome/Playwright or a CDP-capable browser is available.
- Convert browser timing output into `benchmark-run` metrics and CI budgets.
