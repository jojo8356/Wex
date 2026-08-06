---
title: 'Epic 8: Performance reporting and size gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/planning-artifacts/prds/prd-Wex-2026-08-05/prd.md
  - _bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md
  - _bmad-output/implementation-artifacts/7-1-cli-ci-report-policy-gates.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Wex proves zero JS and Wasm artifact presence, but `report.json` still lacks the performance section promised by the PRD: hydration split and initial transfer sizes.

**Approach:** Add deterministic performance reporting to `ReportPlan`, serialize it in `report.json`, and let `wexc build` fill actual Wasm bytes after the real artifact is produced.

## Boundaries & Constraints

**Always:** Keep JS bytes at 0 for core. Keep HTML/CSS byte counts derived from emitted output, not guessed constants. Interactive components must report nonzero Wasm bytes after build. Static and interactive node lists must come from compiler evidence.

**Ask First:** Only ask before adding compression metrics, budgets configurable by user, or external JSON/measurement crates.

**Never:** Do not pretend gzip/brotli sizes are measured. Do not add JavaScript measurements as core. Do not parse `report.json` strings to compute performance.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| HAPPY_PATH | ProductCard build | `report.json.performance` lists hydration split and nonzero HTML/CSS/Wasm bytes with JS bytes 0 | N/A |
| PRE_BUILD_REPORT | `plan_report` before Wasm artifact build | HTML/CSS/JS bytes are known, Wasm bytes starts at 0 | Build artifact policy handles final Wasm requirement |
| MISSING_WASM_BYTES | Interactive report after build policy with zero Wasm bytes | Policy fails | `ReportPolicyError` mentions Wasm bytes |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/report/mod.rs` -- report structures, performance planning, serialization and policy gates.
- `crates/wex_compiler/src/lib.rs` -- public exports for performance structs/helpers.
- `crates/wexc/src/main.rs` -- records actual `.wasm` byte size before final report emission.
- `crates/wex_compiler/tests/report.rs` -- report JSON performance assertions.
- `crates/wex_compiler/tests/e2e_product_card.rs` -- policy tests around Wasm bytes.
- `crates/wexc/tests/cli.rs` -- CLI report artifact assertions.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/report/mod.rs` -- add `PerformanceReport`, hydration and transfer data -- make speed/lightness measurable.
- [x] `crates/wex_compiler/src/report/mod.rs` -- serialize `performance` and enforce JS/Wasm byte policy -- keep CI gates meaningful.
- [x] `crates/wex_compiler/src/lib.rs` -- export new public report types/helpers -- keep tests and CLI on compiler API.
- [x] `crates/wexc/src/main.rs` -- record actual Wasm artifact size before report write -- avoid fake Wasm metrics.
- [x] `crates/wex_compiler/tests/report.rs`, `crates/wex_compiler/tests/e2e_product_card.rs`, `crates/wexc/tests/cli.rs` -- cover report and policy behavior -- prevent regressions.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` and story docs -- track Epic 8 in BMAD.

**Acceptance Criteria:**
- Given ProductCard report is emitted before build, when JSON is inspected, then `performance.initial_transfer.html_bytes`, `css_bytes`, and `js_bytes:0` exist.
- Given ProductCard is built through CLI, when `report.json` is read, then `wasm_bytes` is nonzero.
- Given an interactive report has `wasm_bytes:0` during build artifact policy, when validation runs, then it fails.
- Given ProductCard report is inspected, when hydration data is read, then static and interactive node IDs are separated.

## Design Notes

`ReportPlan` owns estimated deterministic output sizes for HTML/CSS because it already receives `HtmlPlan` and `CssPlan`. Actual Wasm bytes belong to the CLI build boundary because only `build_wasm_plan` produces the real `.wasm`.

## Verification

**Commands:**
- `cargo fmt --check` -- passed.
- `cargo check` -- passed.
- `cargo test -p wex_compiler --test report` -- passed.
- `cargo test -p wex_compiler --test e2e_product_card` -- passed.
- `cargo test -p wexc --test cli` -- passed.
- `cargo test` -- passed.
- `cargo run -q -p wexc -- build --out <tmp> fixtures/ProductCard.wex` -- passed; report measured `html_bytes:258`, `css_bytes:154`, `wasm_bytes:438`, `js_bytes:0`.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test report`
- `cargo test -p wex_compiler --test e2e_product_card`
- `cargo test -p wexc --test cli`
- `cargo fmt --check`
- `cargo check`
- `cargo test`
- `cargo run -q -p wexc -- build --out <tmp> fixtures/ProductCard.wex`

### Completion Notes List

- `ReportPlan` now includes `performance.hydration` and `performance.initial_transfer`.
- HTML/CSS byte counts are computed from emitted outputs inside report planning.
- Wasm bytes are recorded from the real copied `.wasm` artifact at the CLI build boundary.
- Policy now rejects nonzero core JS transfer bytes and interactive builds with zero Wasm bytes.

### File List

- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `crates/wex_compiler/tests/report.rs`
- `crates/wex_compiler/tests/e2e_product_card.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/spec-epic-8-performance-reporting-and-size-gates.md`
- `_bmad-output/implementation-artifacts/8-1-performance-reporting-and-size-gates.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- The report does not claim compressed transfer sizes; it reports deterministic emitted bytes and real Wasm artifact bytes.
- The split between pre-build report planning and post-build Wasm recording keeps responsibilities clean.
- The CI gate remains strict on zero JS and now also enforces meaningful Wasm bytes for interactive components.

## Change Log

- 2026-08-05: Epic 8 spec created, implemented, reviewed and passed to `done`.

## Suggested Review Order

**Performance Contract**

- Entry point: report owns hydration and transfer measurements.
  [`report.rs:84`](../../crates/wex_compiler/src/report/mod.rs#L84)

- Report planning derives HTML/CSS bytes and node hydration split.
  [`report.rs:262`](../../crates/wex_compiler/src/report/mod.rs#L262)

- Serialization emits `performance` alongside compatibility evidence.
  [`report.rs:561`](../../crates/wex_compiler/src/report/mod.rs#L561)

**Policy And CLI**

- Policy rejects JS transfer bytes and zero Wasm bytes for interactive output.
  [`report.rs:352`](../../crates/wex_compiler/src/report/mod.rs#L352)

- CLI records real Wasm artifact size before final report write.
  [`main.rs:139`](../../crates/wexc/src/main.rs#L139)

**Tests**

- Report tests lock performance JSON shape.
  [`report.rs:55`](../../crates/wex_compiler/tests/report.rs#L55)

- CLI test verifies nonzero Wasm bytes in generated report.
  [`cli.rs:111`](../../crates/wexc/tests/cli.rs#L111)
