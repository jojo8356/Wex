---
title: '17-6 Browser Benchmark Result Gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-5-playwright-runner-script.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The Playwright runner can emit browser metrics, but CI needs a stable command that validates those metrics and fails when runtime/loading budgets regress.

**Approach:** Add `wexc benchmark-browser-verify` to read `wex.browser-benchmark-run.v1` JSON and validate Wex browser metrics against explicit budgets for FCP, LCP, CLS, long tasks, Wasm instantiate time, transfer bytes, request count, and required baselines.

## Boundaries & Constraints

**Always:** Verification must require a `wex` result with `application_js:false`. Budgets apply to Wex metrics, not baseline metrics. Required baselines must be present by name.

**Ask First:** Comparing Wex against baseline deltas or adding percentile aggregation belongs in a later story.

**Never:** Do not claim metrics were collected if the command only verifies a supplied JSON file. Do not install browser tooling as part of this command.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Valid browser run | JSON includes Wex and required baselines within budgets | command succeeds | N/A |
| Missing Wex result | JSON lacks `name:"wex"` | command fails | Error names missing Wex result |
| FCP too slow | Wex `fcp_ms` above budget | command fails | Error names FCP budget |
| Missing baseline | `--require-baseline manual-html-css` absent | command fails | Error names missing baseline |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- `benchmark-browser-verify` command and budget validation.
- `crates/wexc/tests/cli.rs` -- synthetic browser benchmark pass/fail regressions.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add `benchmark-browser-verify`.
- [x] `crates/wexc/src/main.rs` -- support FCP/LCP/CLS/long-task/Wasm/transfer/request budgets.
- [x] `crates/wexc/src/main.rs` -- support `--require-baseline`.
- [x] `crates/wexc/tests/cli.rs` -- add pass/fail synthetic browser run tests.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given a browser run JSON with Wex inside budgets and required baselines, when verification runs, then it exits successfully.
- Given Wex FCP exceeds budget, when verification runs, then it exits nonzero with an FCP budget error.
- Given Wex result is marked `application_js:true`, when verification runs, then it exits nonzero.

## Spec Change Log

- 2026-08-05: Implemented browser benchmark result verification and budget gates.

## Verification

**Commands:**
- `cargo test -p wexc --test cli` -- expected: browser benchmark verify tests pass.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.
