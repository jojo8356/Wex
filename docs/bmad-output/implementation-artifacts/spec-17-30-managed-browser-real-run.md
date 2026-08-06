---
title: '17-30 Managed Browser Real Run'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-29-cdp-browser-runner-fallback.md'
  - '_bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** browser metrics were blocked by missing Playwright/Chromium tooling.

**Approach:** add project-level Node tooling for browser benchmark setup, install Playwright locally, install Chromium through Playwright, then run the Wex harness in a real browser with traces.

## Boundaries & Constraints

**Always:** tooling stays outside Wex core; browser tooling is declared in `package.json`; Node artifacts are ignored except the reproducible lockfile; Wex runtime remains zero JS core.

**Ask First:** adding application runtime dependencies, changing Rust workspace dependencies for browser tooling, or requiring system package installation.

**Never:** do not treat Playwright as a Wex runtime dependency; do not hide browser tooling bytes as app bytes.

</frozen-after-approval>

## Code Map

- `package.json` -- benchmark browser setup scripts and Playwright dev dependency.
- `package-lock.json` -- reproducible npm dependency lock.
- `.gitignore` -- local Node/cache artifacts ignored.
- `_bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/browser-run.json` -- real browser benchmark result.

## Tasks & Acceptance

**Execution:**
- [x] Add project browser benchmark setup script.
- [x] Install npm dependencies.
- [x] Install Chromium via Playwright.
- [x] Generate fresh ProductCard dist and harness.
- [x] Run browser benchmark with 2 runs and traces.
- [x] Archive browser result.

**Acceptance Criteria:**
- Given the project setup, when `npm install` and `npm run benchmark:browser:setup` run, then Playwright Chromium is available.
- Given generated harness, when Playwright runner executes, then `browser-run.json` is produced.
- Given browser-run output, when inspected, then `host_adapter_lazy_trigger` and `wasm_lazy_trigger` are both `pointerdown`.

## Verification

**Commands:**
- `npm install`
- `npm run benchmark:browser:setup`
- `node _bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/harness/collect-browser-metrics.mjs --runs 2 --trace-dir ../traces`

