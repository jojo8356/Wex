---
title: '17-29 CDP Browser Runner Fallback'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-29-cdp-browser-runner-fallback.md'
  - '_bmad-output/benchmark-runs/cdp-browser-runner-fallback-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning browser fallback">

## Intent

**Problem:** browser benchmark execution was blocked when Playwright was absent.

**Approach:** add a no-npm Chromium CDP fallback runner generated beside the Playwright runner.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/cdp-browser-runner-fallback-2026-08-06`.

| Field | Value |
|-------|-------|
| Harness generated | true |
| CDP runner file | `collect-browser-metrics-cdp.mjs` |
| npm dependencies | none |
| Manifest fallback runner | `chromium-cdp` |
| Syntax check | passed |
| CLI tests | passed |
| Browser run attempted | true |
| Browser run result | failed: no Chromium/Chrome binary available |
| Lazy host adapter assertion | present |

## Interpretation

**Proved:** the project no longer depends only on Playwright for browser collection. A second runner exists and is wired into harness output.

**Still blocked externally:** this machine lacks Chromium/Chrome, so a real browser run cannot complete without installing a browser or setting `WEX_CHROMIUM`.

**Next target:** run the CDP fallback on a machine with Chromium/Chrome or add a project-managed browser acquisition step.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- CDP fallback runner generation.
- `crates/wexc/tests/cli.rs` -- fallback runner test coverage.
- `_bmad-output/benchmark-runs/cdp-browser-runner-fallback-2026-08-06/harness/collect-browser-metrics-cdp.mjs` -- generated fallback runner.
- `_bmad-output/benchmark-runs/cdp-browser-runner-fallback-2026-08-06/cdp-run-output.txt` -- attempted run output.

## Tasks & Acceptance

**Execution:**
- [x] Generate fallback runner.
- [x] Declare fallback in manifest.
- [x] Avoid npm dependencies.
- [x] Add host adapter lazy assertion.
- [x] Archive proof.

**Acceptance Criteria:**
- Given generated harness, when inspected, then `fallback_runner` is declared.
- Given CDP runner, when inspected, then it uses `WEX_CHROMIUM`/Chrome discovery and validates `host_adapter_lazy_trigger`.

## Verification

**Commands:**
- `cargo test -p wexc --test cli`
- `node --check _bmad-output/benchmark-runs/cdp-browser-runner-fallback-2026-08-06/harness/collect-browser-metrics-cdp.mjs`

