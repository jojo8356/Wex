# 17-7 — Browser Benchmark Baseline Ratio Gates

Status: done
Date: 2026-08-05

## Intent

Prove Wex stays competitive against generated browser baselines, not only under absolute budgets.

## Scope

- Extended `wexc benchmark-browser-verify` with baseline ratio budgets.
- Added `--max-fcp-ratio-to <baseline:ratio>`.
- Added `--max-transfer-ratio-to <baseline:ratio>`.
- Added `--max-requests-ratio-to <baseline:ratio>`.
- Added `--max-navigation-ratio-to <baseline:ratio>`.
- Rejects missing baselines and non-positive baseline values.
- Added synthetic CLI tests for accepted and rejected ratio gates.

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli benchmark_browser_verify`

## Remaining Work

- Execute real Playwright browser runs once Playwright/Chromium is installed.
- Add optional framework baselines later, such as hydrated React, Svelte, and Vue equivalents.
