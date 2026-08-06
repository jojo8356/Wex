---
title: '17-31 Browser Host Adapter Gates'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-31-browser-host-adapter-gates.md'
  - '_bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/browser-verify-output.txt'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning browser verify">

## Intent

**Problem:** host adapter lazy behavior needed CI-enforceable browser gates.

**Approach:** extend `benchmark-browser-verify` with host adapter trigger and download-time checks.

## Evidence Summary

| Field | Value |
|-------|-------|
| CLI tests | passed |
| Real browser verify | passed |
| Required host adapter trigger | `pointerdown` |
| Max host adapter download | 30 ms |
| Actual host adapter download | 13.5 ms |
| Required Wasm trigger | `pointerdown` |
| Actual Wasm instantiate | 25.6 ms |

## Interpretation

**Proved:** the lazy host adapter contract is now enforceable in automated browser verification.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- new gate implementation.
- `crates/wexc/tests/cli.rs` -- browser gate tests.
- `_bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/browser-verify-output.txt` -- real run verification proof.

## Tasks & Acceptance

**Execution:**
- [x] Add host adapter trigger gate.
- [x] Add host adapter download gate.
- [x] Test pass/fail cases.
- [x] Verify real browser run.

**Acceptance Criteria:**
- Given wrong host adapter trigger, verify fails.
- Given too-low host adapter download budget, verify fails.
- Given real browser run and budgets, verify passes.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_browser_verify`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --max-host-adapter-download-ms 30 --require-host-adapter-lazy-trigger pointerdown _bmad-output/benchmark-runs/managed-browser-real-run-2026-08-06/browser-run.json`

