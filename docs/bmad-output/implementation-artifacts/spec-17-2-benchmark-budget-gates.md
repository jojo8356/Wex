---
title: '17-2 Benchmark Budget Gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-1-artifact-benchmark-runner.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** `benchmark-run` can produce a report, but CI still cannot fail automatically when Wex gets heavier or crosses runtime/loading thresholds.

**Approach:** Add explicit budget flags to `wexc benchmark-run` and validate them after measuring the dist but before writing the benchmark report.

## Boundaries & Constraints

**Always:** Budget failures must return a nonzero CLI status and avoid writing the requested benchmark output file. Budget checks must cover transfer, JS bytes, host calls, patch ops, and initial request count.

**Ask First:** Adding browser timing budgets for FCP/LCP/INP requires the later browser runner.

**Never:** Do not weaken zero-JS verification. Do not count zero-byte artifacts as initial transfer requests.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Budgets pass | ProductCard dist with generous thresholds | `benchmark-run` writes report | N/A |
| Initial transfer too low | `--max-initial-transfer-bytes 1` | command fails and output file is absent | Error mentions initial transfer budget |
| Invalid numeric flag | non-integer budget value | command fails before measurement | Error names the invalid flag |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- benchmark-run budget flags, numeric flag parsing, budget validation.
- `crates/wexc/tests/cli.rs` -- pass/fail budget CLI coverage.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add `--max-initial-transfer-bytes`, `--max-js-bytes`, `--max-host-boundary-calls`, `--max-patch-ops`, and `--max-initial-requests`.
- [x] `crates/wexc/src/main.rs` -- validate budgets before writing output.
- [x] `crates/wexc/tests/cli.rs` -- test passing budgets and failing initial transfer budget.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given thresholds above actual ProductCard metrics, when `benchmark-run` executes, then it writes the benchmark report.
- Given `--max-initial-transfer-bytes 1`, when `benchmark-run` executes, then it exits nonzero and does not write the report.
- Given `--max-js-bytes 0`, when ProductCard remains zero-JS, then the budget passes.

## Spec Change Log

- 2026-08-05: Implemented benchmark-run budget gates.

## Verification

**Commands:**
- `cargo test -p wexc --test cli` -- expected: CLI benchmark budget tests pass.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.
