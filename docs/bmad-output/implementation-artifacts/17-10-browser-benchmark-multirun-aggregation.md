# 17-10 — Browser Benchmark Multirun Aggregation

Status: done
Date: 2026-08-05

## Intent

Make browser benchmark evidence less noisy by supporting repeated runs, median metrics, raw samples, and p95 gates.

## Scope

- Generated Playwright runner supports `--runs N`.
- Output now includes `run_count`, raw per-page `runs`, and per-page `summary`.
- Existing `metrics` remains present and stores median values for compatibility with current gates.
- Added p95 verification flags:
  - `--max-p95-fcp-ms`
  - `--max-p95-total-blocking-ms`
  - `--max-p95-interaction-latency-ms`

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `cargo test -p wexc --test cli benchmark_browser_verify`
- Generated harness script passed `node --check`.

## Remaining Work

- Execute real Playwright/Chromium benchmark runs.
- Add optional Chrome trace export and warmup/discard policy.
