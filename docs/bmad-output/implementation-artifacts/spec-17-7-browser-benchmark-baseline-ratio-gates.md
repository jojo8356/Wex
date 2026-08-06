---
title: '17-7 Browser Benchmark Baseline Ratio Gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-6-browser-benchmark-result-gates.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Absolute browser budgets prove Wex stays under fixed limits, but they do not prove Wex remains competitive against generated baselines such as pure HTML/CSS or minimal vanilla JS.

**Approach:** Extend `wexc benchmark-browser-verify` with ratio budgets that compare Wex metrics to a named baseline from the same browser run.

## Boundaries & Constraints

**Always:** Ratio budgets compare the `wex` result to a named baseline in `wex.browser-benchmark-run.v1`. Baseline values must be greater than zero. The Wex result must still declare `application_js:false`.

**Ask First:** Adding statistical aggregation across many runs, React/Svelte/Vue baselines, or percentile policies belongs in later benchmark stories.

**Never:** Do not silently use a missing baseline, divide by zero, or treat tooling JavaScript as application JavaScript.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Wex within ratio | `--max-fcp-ratio-to vanilla-js-minimal:1.2` and Wex FCP <= 1.2x baseline | command succeeds | N/A |
| Wex too heavy | `--max-transfer-ratio-to vanilla-js-minimal:1.0` and Wex transfer > baseline | command fails | Error names transfer ratio and baseline |
| Missing baseline | Ratio references a name absent from results | command fails | Error names missing baseline |
| Invalid ratio | Ratio is `0`, negative, non-finite, or missing `:` | command fails | Error names invalid flag value |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- ratio budget flags, parsing, baseline lookup, and comparison logic.
- `crates/wexc/tests/cli.rs` -- synthetic pass/fail ratio budget coverage.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add `--max-fcp-ratio-to <baseline:ratio>`.
- [x] `crates/wexc/src/main.rs` -- add `--max-transfer-ratio-to <baseline:ratio>`.
- [x] `crates/wexc/src/main.rs` -- add `--max-requests-ratio-to <baseline:ratio>`.
- [x] `crates/wexc/src/main.rs` -- add `--max-navigation-ratio-to <baseline:ratio>`.
- [x] `crates/wexc/tests/cli.rs` -- verify accepted ratio budgets and rejected ratio regressions.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given Wex metrics are within configured ratios to `vanilla-js-minimal`, when verification runs, then it exits successfully.
- Given Wex transfer exceeds the configured ratio to `vanilla-js-minimal`, when verification runs, then it exits nonzero and names the ratio failure.
- Given a ratio references a missing baseline or non-positive baseline value, when verification runs, then it exits nonzero instead of producing a misleading pass.

## Spec Change Log

- 2026-08-05: Implemented baseline ratio gates for browser benchmark verification.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_browser_verify` -- expected: browser benchmark verify ratio tests pass.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.
