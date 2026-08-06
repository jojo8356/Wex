---
title: '17-12 Browser Benchmark Evidence Gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-11-browser-trace-export.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Browser benchmark JSON can now include multi-run samples and trace files, but CI still needs to reject weak evidence: one-run reports and reports that omit or lose trace artifacts.

**Approach:** Extend `wexc benchmark-browser-verify` with `--min-runs <N>` and `--require-traces`. The verifier checks top-level `run_count`, per-result sample counts, and trace file existence relative to the benchmark JSON file.

## Boundaries & Constraints

**Always:** `--min-runs` must validate both declared `run_count` and actual per-result `runs` length. `--require-traces` must fail closed when any sample lacks `metrics.trace_file` or references a missing file.

**Ask First:** Trace semantic analysis and trace-derived budgets belong in later stories.

**Never:** Do not accept a declared `run_count` as proof without samples. Do not require traces unless the explicit flag is passed.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Enough samples | `--min-runs 3`, `run_count:3`, each result has 3 samples | verify succeeds | N/A |
| Weak run count | `--min-runs 2`, `run_count:1` | verify fails | Error names run_count and minimum |
| Missing sample traces | `--require-traces`, sample lacks `trace_file` | verify fails | Error names result/run |
| Missing trace file | `trace_file` points to absent file | verify fails | Error names missing file path |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- browser verify evidence gates.
- `crates/wexc/tests/cli.rs` -- min-runs and trace verification tests.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add `--min-runs <N>`.
- [x] `crates/wexc/src/main.rs` -- validate top-level `run_count`.
- [x] `crates/wexc/src/main.rs` -- validate per-result `runs` sample count.
- [x] `crates/wexc/src/main.rs` -- add `--require-traces`.
- [x] `crates/wexc/src/main.rs` -- validate trace file presence and existence.
- [x] `crates/wexc/tests/cli.rs` -- add pass/fail coverage.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given a benchmark run with enough samples and existing trace files, when verification runs with `--min-runs` and `--require-traces`, then it exits successfully.
- Given `run_count` is below the configured minimum, when verification runs, then it exits nonzero and names the minimum.
- Given a trace file is missing, when verification runs with `--require-traces`, then it exits nonzero and names the missing trace.

## Spec Change Log

- 2026-08-05: Implemented browser benchmark evidence gates for run count and trace artifacts.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_browser_verify` -- expected: evidence gate tests pass.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.
