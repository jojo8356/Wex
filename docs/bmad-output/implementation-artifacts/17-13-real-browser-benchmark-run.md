# 17-13 — Real Browser Benchmark Run

Status: done
Date: 2026-08-05

## Intent

Execute the real Chromium benchmark workflow and archive the evidence.

## Scope

- Generated a ProductCard benchmark harness.
- Installed Playwright/Chromium in the temporary harness directory.
- Ran `collect-browser-metrics.mjs --runs 2 --trace-dir traces`.
- Archived browser result JSON, summary, and 10 Chrome trace JSON files.
- Verified archived evidence with `benchmark-browser-verify --min-runs 2 --require-traces`.

## Evidence

- `_bmad-output/benchmark-runs/real-browser-2026-08-05/browser-run.json`
- `_bmad-output/benchmark-runs/real-browser-2026-08-05/summary.json`
- `_bmad-output/benchmark-runs/real-browser-2026-08-05/traces/`

## Key Finding

Wex remains zero application JS, but the current micro-fixture is heavier in initial transfer than the baselines because Wasm and split artifacts add bytes and requests. The next implementation work should optimize loading weight rather than only adding more measurement tools.

## Verification

- Archived report passed `wexc benchmark-browser-verify --min-runs 2 --require-traces`.
