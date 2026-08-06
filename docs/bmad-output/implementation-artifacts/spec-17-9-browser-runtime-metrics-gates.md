---
title: '17-9 Browser Runtime Metrics Gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-8-framework-browser-baselines.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Browser benchmarks need runtime evidence, not only loading evidence. FCP, transfer size, and request count do not prove Wex stays responsive during interaction.

**Approach:** Extend the generated Playwright runner with total blocking time and synthetic interaction latency metrics, then add `benchmark-browser-verify` budget gates for those metrics.

## Boundaries & Constraints

**Always:** Runtime metrics must be emitted inside `wex.browser-benchmark-run.v1`. Verification must fail closed when a requested metric is absent or not numeric. The Wex result must remain `application_js:false`.

**Ask First:** Real INP field data, Chrome trace export, multi-run statistics, or percentile aggregation belong in later stories.

**Never:** Do not claim lab synthetic latency is field INP. Do not use JS framework baselines as Wex core dependencies.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Runner measures page | Page has long task timeline entries | JSON includes `long_task_count` and `total_blocking_time_ms` | Missing API yields zero entries |
| Runner finds button | Page has first enabled button | JSON includes `synthetic_interaction_latency_ms` | No button yields `null` |
| Budget passes | Wex TBT and interaction latency are below limits | verify exits successfully | N/A |
| Budget fails | Wex interaction latency exceeds limit | verify exits nonzero | Error names synthetic interaction latency |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- Playwright runner metrics and verify budget flags.
- `crates/wexc/tests/cli.rs` -- runner script assertions and synthetic verify regressions.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- emit `long_task_count` for every measured page.
- [x] `crates/wexc/src/main.rs` -- emit `total_blocking_time_ms`.
- [x] `crates/wexc/src/main.rs` -- emit `synthetic_interaction_latency_ms`.
- [x] `crates/wexc/src/main.rs` -- add `--max-total-blocking-ms`.
- [x] `crates/wexc/src/main.rs` -- add `--max-interaction-latency-ms`.
- [x] `crates/wexc/tests/cli.rs` -- add pass/fail coverage for new metrics.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given a generated runner script, when inspected, then it contains TBT and synthetic interaction latency collection.
- Given Wex runtime metrics are within configured budgets, when verification runs, then it exits successfully.
- Given Wex synthetic interaction latency exceeds the configured budget, when verification runs, then it exits nonzero and names the failed budget.

## Spec Change Log

- 2026-08-05: Implemented runtime browser metrics and CI gates.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_browser` -- expected: browser verify tests pass.
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness` -- expected: runner generation test passes.
- Generate harness and run `node --check collect-browser-metrics.mjs` -- expected: generated JS is syntactically valid.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.
