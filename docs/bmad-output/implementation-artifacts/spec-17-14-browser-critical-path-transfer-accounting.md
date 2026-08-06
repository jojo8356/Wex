---
title: '17-14 Browser Critical Path Transfer Accounting'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-13-real-browser-benchmark-run.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** The first real browser run proved the workflow, but it also showed misleading transfer data: Wex looked heavier partly because the benchmark harness itself injected measurement JavaScript and because deferred Wasm/CSS could still enter the pre-FCP request window.

**Approach:** Add browser metrics for critical transfer before FCP, post-FCP transfer, benchmark tooling overhead, and estimated application critical transfer. Defer Wex Wasm and deferred CSS until after FCP in the harness, then verify the corrected real browser evidence.

## Evidence Summary

Archived run: `_bmad-output/benchmark-runs/real-browser-critical-2026-08-05`.

| Page | App JS | Critical bytes | App critical estimate | Tooling bytes | Post-FCP bytes | Critical requests |
|------|--------|----------------|-----------------------|---------------|----------------|-------------------|
| wex | false | 4584 | 1734 | 2850 | 1038 | 3 |
| manual-html-css | false | 1705 | 1705 | 0 | 0 | 3 |
| vanilla-js-minimal | true | 2075 | 2075 | 0 | 0 | 3 |
| react-hydrated-shell | true | 3473 | 3473 | 0 | 0 | 5 |
| svelte-compiled-shell | true | 2427 | 2427 | 0 | 0 | 3 |

## Interpretation

**Proved:** On this ProductCard micro-fixture, Wex remains zero application JS and its estimated application critical transfer is lower than vanilla JS, React hydrated shell, and Svelte compiled shell. It is within 29 bytes of the manual HTML/CSS baseline.

**Still true:** Total transfer remains higher because Wex still downloads deferred CSS and Wasm post-FCP for interactivity. The next optimization work should reduce Wasm bytes and consolidate post-FCP artifacts.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- critical transfer metrics, tooling overhead accounting, post-FCP Wasm/CSS scheduling, and verify gates.
- `crates/wexc/tests/cli.rs` -- coverage for generated runner and application critical transfer gate.
- `_bmad-output/benchmark-runs/real-browser-critical-2026-08-05/browser-run.json`
- `_bmad-output/benchmark-runs/real-browser-critical-2026-08-05/summary.json`
- `_bmad-output/benchmark-runs/real-browser-critical-2026-08-05/traces/*.trace.json`

## Tasks & Acceptance

**Execution:**
- [x] Emit `critical_transfer_size_bytes`.
- [x] Emit `post_fcp_transfer_size_bytes`.
- [x] Emit `benchmark_tooling_inline_script_bytes`.
- [x] Emit `application_critical_transfer_estimate_bytes`.
- [x] Add `--max-critical-transfer-bytes`.
- [x] Add `--max-application-critical-transfer-bytes`.
- [x] Add `--max-critical-requests`.
- [x] Defer Wasm and deferred CSS until after FCP in the benchmark harness.
- [x] Archive and verify corrected real browser benchmark evidence.

**Acceptance Criteria:**
- Given a generated browser run, when Wex is measured, then the report separates benchmark tooling overhead from estimated application critical transfer.
- Given the archived corrected browser run, when verification runs with min-runs, traces, critical transfer, and application critical transfer gates, then it passes.
- Given a too-low application critical transfer budget, when verification runs, then it exits nonzero and names the failed budget.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_browser_verify`
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `node collect-browser-metrics.mjs --runs 2 --trace-dir traces-critical-4 > browser-run-critical-4.json`
- `wexc benchmark-browser-verify --min-runs 2 --require-traces --max-critical-transfer-bytes 5000 --max-application-critical-transfer-bytes 2000 --max-critical-requests 3 ... _bmad-output/benchmark-runs/real-browser-critical-2026-08-05/browser-run.json`
- `cargo fmt && cargo test`
