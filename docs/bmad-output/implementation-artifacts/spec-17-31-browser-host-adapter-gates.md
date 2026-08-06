---
title: '17-31 Browser Host Adapter Gates'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-30-managed-browser-real-run.md'
  - '_bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** the browser run proved lazy host adapter loading, but `benchmark-browser-verify` could not yet enforce host adapter trigger or download budget.

**Approach:** add `--require-host-adapter-lazy-trigger` and `--max-host-adapter-download-ms` gates to browser benchmark verification.

## Boundaries & Constraints

**Always:** host adapter trigger must be read from `metrics.browser_result.metrics.host_adapter_lazy_trigger`; download budget must read `host_adapter_download_ms`; missing fields fail verification.

**Ask First:** adding ratio gates for host adapter or changing browser-run schema.

**Never:** do not infer host adapter success from Wasm trigger alone.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- browser benchmark verification flags and checks.
- `crates/wexc/tests/cli.rs` -- pass/fail tests for host adapter browser gates.

## Tasks & Acceptance

**Execution:**
- [x] Add `--require-host-adapter-lazy-trigger`.
- [x] Add `--max-host-adapter-download-ms`.
- [x] Add passing fixture coverage.
- [x] Add failing trigger test.
- [x] Add failing download budget test.
- [x] Verify real browser run with new gates.

**Acceptance Criteria:**
- Given browser-run output with `host_adapter_lazy_trigger: pointerdown`, when required trigger is `pointerdown`, then verify passes.
- Given required trigger `click`, when actual is `pointerdown`, then verify fails.
- Given max host adapter download lower than actual, when verify runs, then it fails.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_browser_verify`
- `wexc benchmark-browser-verify --require-host-adapter-lazy-trigger pointerdown --max-host-adapter-download-ms 30 _bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/browser-run.json`

