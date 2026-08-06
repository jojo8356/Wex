---
title: '17-16 Application Total Transfer Accounting'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-15-wasm-size-optimized-runtime-crate.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** Wex now separates application critical transfer from benchmark tooling, but total transfer still mixed application bytes with the inline measurement script. That made total-size gates useful for raw network pressure but weak for product comparison.

**Approach:** Add `application_transfer_estimate_bytes` and `benchmark_tooling_total_bytes` to browser metrics, then add `--max-application-transfer-bytes` to `benchmark-browser-verify`.

## Evidence Summary

Archived run: `_bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05`.

| Page | App JS | Raw transfer | App transfer estimate | Tooling total | App critical estimate |
|------|--------|--------------|-----------------------|---------------|-----------------------|
| wex | false | 5311 | 2461 | 2850 | 1734 |
| manual-html-css | false | 1705 | 1705 | 0 | 1705 |
| vanilla-js-minimal | true | 2075 | 2075 | 0 | 2075 |
| react-hydrated-shell | true | 3473 | 3473 | 0 | 3473 |
| svelte-compiled-shell | true | 2427 | 2427 | 0 | 2427 |

## Interpretation

**Proved:** Wex stays zero application JS, has the lowest app critical transfer among non-manual baselines, and now has an explicit total app transfer budget gate. Total app transfer is still slightly above Svelte and vanilla on this micro-fixture because Wex pays post-FCP Wasm/interactivity cost.

**Next target:** reduce post-FCP application transfer below vanilla/Svelte by shrinking or lazily replacing the `.wexload.json`/Wasm loading path.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- runner metrics and verify gate.
- `crates/wexc/tests/cli.rs` -- generated runner and failure coverage.
- `_bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05/browser-run.json`
- `_bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05/summary.json`

## Tasks & Acceptance

**Execution:**
- [x] Emit `application_transfer_estimate_bytes`.
- [x] Emit `benchmark_tooling_total_bytes`.
- [x] Aggregate the new metrics across multi-run browser samples.
- [x] Add `--max-application-transfer-bytes`.
- [x] Add pass/fail test coverage.
- [x] Archive and verify real browser evidence.

**Acceptance Criteria:**
- Given a generated browser run, when inspected, then it separates raw transfer from application transfer estimate.
- Given a too-low application transfer budget, when verification runs, then it exits nonzero.
- Given the archived browser run, when verification runs with `--max-application-transfer-bytes 2500`, then it passes.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_browser_verify`
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `node collect-browser-metrics.mjs --runs 2 --trace-dir traces-app-total > browser-run-app-total.json`
- `wexc benchmark-browser-verify --min-runs 2 --require-traces --max-application-transfer-bytes 2500 ... _bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05/browser-run.json`
- `cargo fmt && cargo test`
