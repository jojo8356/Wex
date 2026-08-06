---
title: '17-30 Managed Browser Real Run'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-30-managed-browser-real-run.md'
  - '_bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning browser benchmark">

## Intent

**Problem:** no real browser benchmark could complete before browser tooling was installed.

**Approach:** add project-managed Playwright setup and produce a real Chromium browser run with traces.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06`.

| Field | Value |
|-------|-------|
| Browser runner | Playwright Chromium |
| Run count | 2 |
| Traces | 2 files |
| FCP | 36 ms |
| LCP | 36 ms |
| CLS | 0 |
| Long tasks | 0 |
| Host adapter lazy trigger | `pointerdown` |
| Host adapter download | 13.5 ms |
| Wasm lazy trigger | `pointerdown` |
| Wasm instantiate | 25.6 ms |
| Synthetic interaction latency | 1.4 ms |
| Application critical transfer | 1734 bytes |
| Application transfer | 3870 bytes |

## Interpretation

**Proved:** the lazy host adapter and lazy Wasm path work in a real browser, not only through static artifact checks.

**Still true:** Wex core JS remains zero; browser tooling is project test infrastructure, not runtime core.

</frozen-after-approval>

## Code Map

- `package.json` -- browser benchmark setup scripts.
- `package-lock.json` -- npm lockfile.
- `_bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/browser-run.json` -- real browser result.
- `_bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/traces/` -- trace evidence.

## Tasks & Acceptance

**Execution:**
- [x] Add benchmark browser setup tooling.
- [x] Install Playwright locally.
- [x] Run real browser benchmark.
- [x] Archive browser result and traces.

**Acceptance Criteria:**
- Given browser-run output, when inspected, then host adapter and Wasm lazy triggers are `pointerdown`.
- Given browser-run output, when inspected, then no long tasks or CLS regressions are present.

## Verification

**Commands:**
- `npm install`
- `npm run benchmark:browser:setup`
- `node _bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/harness/collect-browser-metrics.mjs --runs 2 --trace-dir ../traces`

