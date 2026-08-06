# 17-9 — Browser Runtime Metrics Gates

Status: done
Date: 2026-08-05

## Intent

Measure and gate browser runtime responsiveness, not only loading and transfer size.

## Scope

- Generated Playwright runner now emits:
  - `long_task_count`
  - `total_blocking_time_ms`
  - `synthetic_interaction_latency_ms`
- `wexc benchmark-browser-verify` now supports:
  - `--max-total-blocking-ms`
  - `--max-interaction-latency-ms`
- Synthetic CLI tests cover accepted metrics and rejected interaction latency regressions.

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli benchmark_browser`
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- Generated harness script passed `node --check`.

## Remaining Work

- Execute real Playwright/Chromium runs.
- Add trace export and multi-run median/p95 aggregation.
