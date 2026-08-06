---
title: 'Epic 11: Performance budget CLI gate'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/implementation-artifacts/8-1-performance-reporting-and-size-gates.md
  - _bmad-output/implementation-artifacts/10-1-dom-lifecycle-bindings.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Wex reports initial transfer size but cannot yet enforce a user-provided performance budget at build time.

**Approach:** Add a deterministic `--max-initial-bytes <N>` CLI gate that sums HTML, CSS, Wasm and JS bytes from `ReportPlan` after Wasm size recording.

## Boundaries & Constraints

**Always:** Budget checks use report data, not filesystem guessing. JS bytes remain part of the sum and must stay 0 for core. Budget failure exits non-zero before writing final `report.json`.

**Ask First:** Only ask before adding config files, per-route budgets, compression estimates or warning-only budget mode.

**Never:** Do not invent compressed sizes. Do not ignore Wasm bytes. Do not turn a budget violation into a warning.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| BUDGET_PASS | ProductCard with high max bytes | build succeeds | N/A |
| BUDGET_FAIL | ProductCard with max `1` | build fails before report write | non-zero CLI error mentioning budget |
| BAD_BUDGET | non-numeric max bytes | build fails | usage error |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/report/mod.rs` -- budget calculation and policy error.
- `crates/wex_compiler/src/lib.rs` -- public budget API export.
- `crates/wexc/src/main.rs` -- CLI argument parsing and build gate.
- `crates/wexc/tests/cli.rs` -- budget pass/fail tests.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/report/mod.rs` -- add total initial transfer and budget validator -- centralize budget policy.
- [x] `crates/wex_compiler/src/lib.rs` -- export budget API -- keep CLI using compiler policy.
- [x] `crates/wexc/src/main.rs` -- parse `--max-initial-bytes` and enforce it after Wasm bytes are known -- make budget gate real.
- [x] `crates/wexc/tests/cli.rs` -- add pass/fail/bad-value tests -- prevent regressions.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` and story docs -- track Epic 11 in BMAD.

**Acceptance Criteria:**
- Given ProductCard is built with a generous byte budget, when build runs, then it succeeds.
- Given ProductCard is built with `--max-initial-bytes 1`, when build runs, then it exits non-zero and no final `report.json` is written.
- Given budget value is non-numeric, when build args parse, then the CLI exits non-zero with usage/budget error.

## Verification

**Commands:**
- `cargo fmt --check` -- passed.
- `cargo check` -- passed.
- `cargo test -p wexc --test cli` -- passed.
- `cargo test` -- passed.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wexc --test cli budget`
- `cargo test -p wexc --test cli`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Added compiler-level `initial_transfer_bytes` and `validate_initial_transfer_budget`.
- Added CLI flag `--max-initial-bytes <N>`.
- Budget is enforced after real Wasm bytes are recorded and before final `report.json` write.
- CLI rejects invalid budget values.

### File List

- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/spec-epic-11-performance-budget-cli-gate.md`
- `_bmad-output/implementation-artifacts/11-1-performance-budget-cli-gate.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- Budget validation is based on `ReportPlan`, keeping the CLI out of performance math.
- The gate includes Wasm and JS bytes, so it preserves the zero-JS and lightweight goals together.
- Compression budgets remain explicitly out of scope until Wex measures them honestly.

## Change Log

- 2026-08-05: Epic 11 spec created, implemented, reviewed and passed to `done`.

## Suggested Review Order

**Budget Policy**

- Initial transfer bytes are summed from report data.
  [`report.rs:430`](../../crates/wex_compiler/src/report/mod.rs#L430)

- Budget validator returns a policy error with actual/max bytes.
  [`report.rs:435`](../../crates/wex_compiler/src/report/mod.rs#L435)

**CLI Gate**

- Build enforces budget after Wasm bytes are known.
  [`main.rs:131`](../../crates/wexc/src/main.rs#L131)

- Argument parser accepts `--max-initial-bytes`.
  [`main.rs:196`](../../crates/wexc/src/main.rs#L196)

**Tests**

- CLI tests cover pass, fail and invalid budget values.
  [`cli.rs:223`](../../crates/wexc/tests/cli.rs#L223)
