---
title: '17-10 Browser Benchmark Multirun Aggregation'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-9-browser-runtime-metrics-gates.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Single browser runs are noisy. Wex needs repeatable lab evidence with median and p95 values before performance claims can be trusted.

**Approach:** Extend the generated Playwright runner with `--runs N`, preserve raw samples, emit per-page summaries, and let `benchmark-browser-verify` gate p95 metrics.

## Boundaries & Constraints

**Always:** Aggregated output must keep the existing `metrics` object so old absolute and ratio gates keep working. `metrics` represents median values when multiple runs are collected. Raw samples must remain available under `runs`.

**Ask First:** Statistical confidence intervals, warmup discard policies, and Chrome trace export belong in later stories.

**Never:** Do not claim p95 lab results are production field percentiles. Do not hide raw samples.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Default runner | no `--runs` | collects one run per page | N/A |
| Multi-run runner | `--runs 5` | emits `run_count:5`, raw `runs`, and `summary` median/p95 | Invalid runs exits 2 |
| Existing gates | multi-run JSON | gates read median values from `metrics` | N/A |
| P95 gate | `--max-p95-interaction-latency-ms` | verifier reads `summary.synthetic_interaction_latency_ms.p95` | Missing/non-number fails closed |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- generated runner aggregation and p95 verify flags.
- `crates/wexc/tests/cli.rs` -- runner generation and p95 gate tests.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add runner `--runs N`.
- [x] `crates/wexc/src/main.rs` -- emit `run_count`, raw `runs`, and per-page `summary`.
- [x] `crates/wexc/src/main.rs` -- keep median values in `metrics` for existing gates.
- [x] `crates/wexc/src/main.rs` -- add `--max-p95-fcp-ms`.
- [x] `crates/wexc/src/main.rs` -- add `--max-p95-total-blocking-ms`.
- [x] `crates/wexc/src/main.rs` -- add `--max-p95-interaction-latency-ms`.
- [x] `crates/wexc/tests/cli.rs` -- add p95 verify coverage.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given a generated runner script, when inspected, then it supports `--runs`, `summary`, `median`, and `p95`.
- Given a browser run JSON with p95 values inside budget, when verification runs, then it exits successfully.
- Given Wex p95 synthetic interaction latency exceeds budget, when verification runs, then it exits nonzero and names the p95 latency failure.

## Spec Change Log

- 2026-08-05: Implemented multi-run browser aggregation and p95 gates.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness` -- expected: runner generation test passes.
- Generate harness and run `node --check collect-browser-metrics.mjs` -- expected: generated runner syntax is valid.
- `cargo test -p wexc --test cli benchmark_browser_verify` -- expected: p95 gates pass/fail correctly.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.
