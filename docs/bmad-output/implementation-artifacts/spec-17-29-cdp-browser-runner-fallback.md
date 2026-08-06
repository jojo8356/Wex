---
title: '17-29 CDP Browser Runner Fallback'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-28-lazy-host-adapter-loading.md'
  - '_bmad-output/benchmark-runs/cdp-browser-runner-fallback-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** real browser benchmark collection depended only on Playwright. In this workspace Playwright is not installed, which blocked verification of `host_adapter_lazy_trigger` in a browser.

**Approach:** keep the Playwright runner, but generate a second runner `collect-browser-metrics-cdp.mjs` that uses only Node built-ins plus a local Chromium/Chrome DevTools endpoint. The fallback has no npm dependency and fails with a precise setup message if no browser binary is available.

## Boundaries & Constraints

**Always:** the fallback runner must be declared in `benchmark-harness.json`; it must require no npm packages; it must validate `host_adapter_lazy_trigger`; it must emit `wex.browser-benchmark-run.v1`.

**Ask First:** installing Chromium, Playwright, or any npm dependency.

**Never:** do not replace the Playwright runner; do not silently pass when no browser is available; do not remove the lazy host adapter assertion.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- emits `collect-browser-metrics-cdp.mjs` and declares `fallback_runner`.
- `crates/wexc/tests/cli.rs` -- asserts fallback runner generation, no npm deps, CDP markers and host adapter lazy validation.

## Tasks & Acceptance

**Execution:**
- [x] Generate `collect-browser-metrics-cdp.mjs` with `--with-runner-script`.
- [x] Declare `fallback_runner` in benchmark harness manifest.
- [x] Use `WEX_CHROMIUM` or common Chromium/Chrome binaries.
- [x] Use CDP `Runtime.evaluate` through Node global `WebSocket`.
- [x] Fail clearly if Chromium/Chrome is missing.
- [x] Validate `host_adapter_lazy_trigger` in the browser result.
- [x] Archive syntax check and attempted run evidence.

**Acceptance Criteria:**
- Given harness generation, when `--with-runner-script` is used, then both Playwright and CDP runners are written.
- Given benchmark manifest, when inspected, then it declares `fallback_runner.kind = chromium-cdp` and `npm_dependencies = []`.
- Given no Chromium/Chrome binary, when CDP runner executes, then it fails with setup guidance.
- Given a future local Chromium, when CDP runner executes, then it must fail if `host_adapter_lazy_trigger` is missing.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `node --check _bmad-output/benchmark-runs/cdp-browser-runner-fallback-2026-08-06/harness/collect-browser-metrics-cdp.mjs`
- `node _bmad-output/benchmark-runs/cdp-browser-runner-fallback-2026-08-06/harness/collect-browser-metrics-cdp.mjs --runs 1`

**Known Gap:**
- Real browser execution still needs a Chromium/Chrome binary installed or `WEX_CHROMIUM` pointing to one.

