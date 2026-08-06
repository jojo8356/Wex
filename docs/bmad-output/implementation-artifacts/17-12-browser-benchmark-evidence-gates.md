# 17-12 — Browser Benchmark Evidence Gates

Status: done
Date: 2026-08-05

## Intent

Reject weak browser benchmark evidence in CI by requiring enough samples and trace artifacts when explicitly requested.

## Scope

- Added `wexc benchmark-browser-verify --min-runs <N>`.
- Added `wexc benchmark-browser-verify --require-traces`.
- Validates declared `run_count`, per-result raw sample counts, and trace file existence.
- Supports trace paths relative to the benchmark JSON file or absolute paths.

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli benchmark_browser_verify`

## Remaining Work

- Execute real Playwright/Chromium runs once Playwright is installed locally.
- Add optional semantic trace analysis later.
