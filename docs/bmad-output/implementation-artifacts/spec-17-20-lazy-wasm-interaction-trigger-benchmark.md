---
title: '17-20 Lazy Wasm Interaction Trigger Benchmark'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-19-split-initial-and-deferred-loading-budgets.md'
  - '_bmad-output/benchmark-runs/real-browser-lazy-interaction-2026-08-06/browser-run.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** the benchmark harness deferred Wasm until after FCP, but still started it eagerly via `requestIdleCallback`. That proved Wasm did not block first render, but did not prove a lazy interaction strategy.

**Approach:** change the Wex browser harness so Wasm instantiation is triggered by first interaction signals (`pointerdown`, `focusin`, `click`) instead of idle-after-FCP. The Playwright runner snapshots pre-interaction resources before synthetic interaction, then triggers `pointerdown` and waits for `window.__WEX_WASM_READY()` so transfer and instantiate time are measured.

## Evidence Summary

Archived run: `_bmad-output/benchmark-runs/real-browser-lazy-interaction-2026-08-06`.

| Page | App JS | Requests | Critical requests | App transfer | App critical | Post-FCP transfer | Wasm trigger | Wasm ms | Interaction ms |
|------|--------|----------|-------------------|--------------|--------------|-------------------|--------------|---------|----------------|
| wex | false | 4 | 3 | 2161 | 1734 | 427 | pointerdown | 5.6 | 14.9 |
| manual-html-css | false | 3 | 3 | 1705 | 1705 | 0 | n/a | n/a | 1.1 |
| vanilla-js-minimal | true | 3 | 3 | 2075 | 2075 | 0 | n/a | n/a | 8.3 |
| react-hydrated-shell | true | 10 | 10 | 3473 | 3473 | 0 | n/a | n/a | 5.1 |
| svelte-compiled-shell | true | 3 | 3 | 2427 | 2427 | 0 | n/a | n/a | 3.0 |

## Interpretation

**Proved:** Wex no longer starts Wasm from idle-after-FCP in the browser benchmark harness. Wasm is triggered by `pointerdown`, remains outside the pre-interaction critical transfer, and still passes strict FCP, transfer, instantiate and interaction gates.

**Observed cost:** total app transfer remains `2161` bytes because lazy loading moves when Wasm is fetched, not how large the app is. Interaction latency is still below the current `50 ms` gate, but higher than static/manual baselines because the benchmark waits for Wasm readiness before clicking.

**Next target:** implement the production runtime path that maps Wex event bindings to lazy Wasm readiness without relying on benchmark tooling. This story proves the loading strategy and measurement model, not the final production event runtime.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- browser harness lazy Wasm trigger, pre-interaction resource snapshot, browser verify `--require-wasm-lazy-trigger`.
- `crates/wexc/tests/cli.rs` -- harness assertions and verifier pass/fail coverage.
- `_bmad-output/benchmark-runs/real-browser-lazy-interaction-2026-08-06/browser-run.json` -- real Playwright evidence.

## Tasks & Acceptance

**Execution:**
- [x] Remove idle-after-FCP Wasm instantiation from the browser benchmark harness.
- [x] Add lazy trigger listeners for `pointerdown`, `focusin`, and `click`.
- [x] Expose `window.__WEX_WASM_READY()` for the runner to await Wasm readiness.
- [x] Snapshot pre-interaction resources before triggering Wasm.
- [x] Add `--require-wasm-lazy-trigger`.
- [x] Archive and verify a real browser run.

**Acceptance Criteria:**
- Given generated Wex benchmark HTML, when inspected, then it does not contain `requestIdleCallback`.
- Given generated Wex benchmark HTML, when inspected, then it arms `pointerdown`, `focusin`, and `click`.
- Given a browser benchmark run, when verified with `--require-wasm-lazy-trigger pointerdown`, then it passes.
- Given a fixture with trigger `pointerdown`, when verified with `--require-wasm-lazy-trigger click`, then it fails and names both values.
- Given the real archived run, when strict browser budgets are applied, then Wex passes.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `cargo test -p wexc --test cli benchmark_browser_verify`
- `node collect-browser-metrics.mjs --runs 2 --trace-dir traces > browser-run.json`
- `wexc benchmark-browser-verify --require-wasm-lazy-trigger pointerdown --max-wasm-instantiate-ms 20 --max-application-critical-transfer-bytes 2000 --max-application-transfer-bytes 2200 _bmad-output/benchmark-runs/real-browser-lazy-interaction-2026-08-06/browser-run.json`

