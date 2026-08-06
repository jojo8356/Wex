---
title: '17-11 Browser Trace Export'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-10-browser-benchmark-multirun-aggregation.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Numeric browser metrics can prove a regression exists, but they do not explain where browser time was spent. Wex needs trace artifacts to diagnose loading, main-thread blocking, Wasm compilation, and framework baseline cost.

**Approach:** Extend the generated Playwright runner with opt-in Chrome DevTools protocol trace export through `--trace-dir <dir>`. Each page/run sample can reference its trace file without changing the benchmark schema or normal runner cost.

## Boundaries & Constraints

**Always:** Trace export is opt-in. Normal benchmark runs must stay lightweight. Trace files are written per page and per run. The benchmark JSON sample includes `trace_file` only when trace export is active.

**Ask First:** Automated trace analysis, flame chart summaries, and trace-derived gates belong in later stories.

**Never:** Do not use Playwright's proprietary trace zip as the only trace format. Do not require traces for normal CI gates.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Normal runner | no `--trace-dir` | no trace files are emitted | N/A |
| Trace runner | `--trace-dir traces --runs 3` | emits one Chrome trace JSON per page/run | Creates directory recursively |
| Missing trace dir value | `--trace-dir` without value | exits with code 2 | Error explains expected output directory |
| Multi-run trace | four pages and three runs | up to twelve trace files referenced by sample `trace_file` values | N/A |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- generated runner trace export via Chrome DevTools protocol.
- `crates/wexc/tests/cli.rs` -- runner generation assertions for trace support.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add runner `--trace-dir <dir>` parsing and validation.
- [x] `crates/wexc/src/main.rs` -- create trace directory recursively.
- [x] `crates/wexc/src/main.rs` -- start/end CDP `Tracing` around each page run.
- [x] `crates/wexc/src/main.rs` -- read protocol stream and write `.trace.json`.
- [x] `crates/wexc/src/main.rs` -- add `trace_file` to samples when tracing is active.
- [x] `crates/wexc/tests/cli.rs` -- assert generated runner contains trace support.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given a generated runner script, when inspected, then it supports `--trace-dir`, `Tracing.start`, `Tracing.end`, and sample `trace_file`.
- Given the generated runner script, when checked by Node, then it is syntactically valid.
- Given normal benchmark runs without `--trace-dir`, when executed later, then trace overhead is absent.

## Spec Change Log

- 2026-08-05: Implemented opt-in Chrome trace export in the generated browser benchmark runner.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness` -- expected: runner generation test passes.
- Generate harness and run `node --check collect-browser-metrics.mjs` -- expected: generated runner syntax is valid.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.
