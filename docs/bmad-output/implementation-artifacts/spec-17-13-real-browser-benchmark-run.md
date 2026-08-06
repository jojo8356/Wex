---
title: '17-13 Real Browser Benchmark Run'
type: 'evidence'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-12-browser-benchmark-evidence-gates.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** The benchmark harness and gates were implemented but still needed a real Chromium run to prove the workflow actually produces browser metrics and trace artifacts.

**Approach:** Generate a ProductCard harness, install Playwright/Chromium in the temporary harness directory, run `collect-browser-metrics.mjs --runs 2 --trace-dir traces`, archive the JSON and traces under `_bmad-output/benchmark-runs/real-browser-2026-08-05`, then verify the archived evidence.

## Evidence Summary

| Page | App JS | Transfer bytes | Requests | Median FCP ms | P95 FCP ms | TBT ms | Synthetic latency ms | Traces |
|------|--------|----------------|----------|---------------|------------|--------|----------------------|--------|
| wex | false | 4937 | 5 | 56 | 84 | 0 | 3.70 | 2 |
| manual-html-css | false | 1705 | 3 | 32 | 44 | 0 | 7.00 | 2 |
| vanilla-js-minimal | true | 2075 | 3 | 36 | 40 | 0 | 2.60 | 2 |
| react-hydrated-shell | true | 3473 | 10 | 36 | 68 | 0 | 5.20 | 2 |
| svelte-compiled-shell | true | 2427 | 3 | 32 | 40 | 0 | 7.40 | 2 |

## Interpretation

**Proved:** The real Chromium runner works, emits `wex.browser-benchmark-run.v1`, records 2 samples per page, writes 10 Chrome trace JSON files, and the archived evidence passes `benchmark-browser-verify --min-runs 2 --require-traces`.

**Important finding:** Wex is zero application JS in the browser result, but this micro-fixture is not yet lighter in initial transfer than the HTML/CSS, vanilla, React-shell, or Svelte-shell baselines. The current Wex path pays for Wasm and several split artifacts. This confirms the next optimization work should target request consolidation, Wasm size, and conditional Wasm loading for static-first pages.

</frozen-after-approval>

## Code Map

- `_bmad-output/benchmark-runs/real-browser-2026-08-05/browser-run.json`
- `_bmad-output/benchmark-runs/real-browser-2026-08-05/summary.json`
- `_bmad-output/benchmark-runs/real-browser-2026-08-05/traces/*.trace.json`
- `crates/wexc/src/main.rs` -- runner and verifier used for the run.

## Verification

**Commands:**
- `node collect-browser-metrics.mjs --runs 2 --trace-dir traces > browser-run.json` -- executed in generated harness.
- `wexc benchmark-browser-verify --min-runs 2 --require-traces --require-baseline manual-html-css --require-baseline vanilla-js-minimal --require-baseline react-hydrated-shell --require-baseline svelte-compiled-shell --max-fcp-ms 200 --max-p95-fcp-ms 250 --max-total-blocking-ms 10 --max-p95-total-blocking-ms 10 --max-interaction-latency-ms 50 --max-p95-interaction-latency-ms 75 --max-transfer-bytes 10000 --max-requests 10 _bmad-output/benchmark-runs/real-browser-2026-08-05/browser-run.json` -- passed.

## Next Optimization Recommendation

Create the next story around loading weight:

- Skip Wasm download/instantiate when a component has no required first-load interactivity.
- Consolidate non-critical artifacts or allow inlining tiny manifests/plans out of the initial request graph.
- Add a stricter target gate once optimized: Wex transfer/request count should beat the React hydrated shell and approach vanilla/minimal for static-first components.
