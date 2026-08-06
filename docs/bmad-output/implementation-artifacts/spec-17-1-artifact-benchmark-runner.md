---
title: '17-1 Artifact Benchmark Runner'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
  - '_bmad-output/implementation-artifacts/12-1-performance-foundations-runtime-loading.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Wex has a benchmark plan, but no executable benchmark output. That leaves the “faster and lighter than JS frameworks” goal without a CI-friendly measurement artifact.

**Approach:** Add a deterministic artifact-level benchmark runner that reads a built Wex dist, consumes `report.json`, measures produced artifact sizes, and emits a structured loading/runtime benchmark report. This is not a browser timing runner yet; it is the baseline contract for transfer, zero-JS, Wasm non-blocking loading, listener count, host boundary calls, and patch work.

## Boundaries & Constraints

**Always:** The runner must validate `report.json` as structured JSON before measuring. It must preserve zero-JS core policy, treat zero-byte artifacts as zero-transfer, and make loading/runtime verdicts explicit.

**Ask First:** Adding Playwright/Chrome, network throttling, or framework comparison fixtures belongs in a follow-up story.

**Never:** Do not introduce application JS into the benchmark path. Do not claim real FCP/LCP/INP timing until a browser runner exists.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Built dist | `wexc benchmark-run --out benchmark-run.json dist` | Writes `wex.benchmark-run.v1` JSON with loading/runtime metrics and verdicts | N/A |
| Invalid report | `report.json` invalid or failing zero-JS policy | Command fails before writing misleading benchmark | Existing structured verify error |
| Zero deferred CSS | Deferred CSS file exists but has 0 bytes | `initial_request_count` counts only nonzero-transfer artifacts | N/A |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/benchmark/mod.rs` -- benchmark run data model and JSON emitter.
- `crates/wex_compiler/src/lib.rs` -- public benchmark run exports.
- `crates/wex_compiler/tests/benchmark.rs` -- benchmark run JSON regression.
- `crates/wexc/src/main.rs` -- `benchmark-run` CLI command and artifact metric collection.
- `crates/wexc/tests/cli.rs` -- build-to-benchmark-run CLI regression.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/benchmark/mod.rs` -- add `BenchmarkRunReport`, metrics, verdict, and emitter.
- [x] `crates/wexc/src/main.rs` -- add `benchmark-run --out <file> <dist-dir>`.
- [x] `crates/wexc/tests/cli.rs` -- test build then benchmark-run.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given a valid built `ProductCard` dist, when `benchmark-run` executes, then the output contains schema `wex.benchmark-run.v1`.
- Given the report proves zero JS and non-blocking Wasm, when `benchmark-run` executes, then verdict includes `zero_js_core:true`, `wasm_first_interactivity:true`, and `loading_grade:"pass"`.
- Given deferred CSS has zero bytes, when request count is computed, then it does not increase initial nonzero transfer request count.

## Spec Change Log

- 2026-08-05: Implemented artifact benchmark runner as a CI-safe performance baseline.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test benchmark` -- expected: benchmark schema tests pass.
- `cargo test -p wexc --test cli` -- expected: CLI benchmark-run test passes.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.
