---
title: 'Epic 7: CLI CI report policy gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/planning-artifacts/prds/prd-Wex-2026-08-05/prd.md
  - _bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md
  - _bmad-output/implementation-artifacts/spec-epic-6-capability-tables-and-standards-gates.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Epic 6 made capability and fallback policy explicit, but the build path still needs a clear CI-grade contract that checks both logical report policy and required artifact presence before declaring a build successful.

**Approach:** Add an explicit artifact policy gate around `report.json` and build outputs, wire it into `wexc build`, and cover positive/negative CLI behavior with tests.

## Boundaries & Constraints

**Always:** Keep zero JS core. Keep policy checks deterministic and dependency-free. Report policy must run before final success. Interactive components must require a `.wasm` output. CLI failures must exit non-zero and avoid writing a misleading `report.json`.

**Ask First:** Only ask before adding external crates, changing `report.json` schema version, or introducing config files for policy customization.

**Never:** Do not add JavaScript fallback to pass policy. Do not make policy rely on parsing emitted JSON strings. Do not silently downgrade unsupported features to warnings.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| HAPPY_PATH | `wexc build --out <dir> fixtures/ProductCard.wex` | Writes HTML, CSS, Wasm, bindings and `report.json`; exits 0 | N/A |
| POLICY_FAIL_LOGICAL | `ReportPlan` has core JS, unsupported strategy, optional JS, or unknown binding | Policy fails before success | `ReportPolicyError` with concrete reason |
| POLICY_FAIL_WASM_ARTIFACT | Interactive report has no written Wasm artifact | Build artifact policy fails | non-zero CLI / policy error |
| COMPILE_FAIL | security/a11y/type fixture fails before report | No final artifact set is produced | structured diagnostic and non-zero exit |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/report/mod.rs` -- owns logical report policy and will own build artifact policy.
- `crates/wex_compiler/src/lib.rs` -- exports policy APIs for CLI and tests.
- `crates/wexc/src/main.rs` -- `wexc build` orchestration and final success boundary.
- `crates/wexc/tests/cli.rs` -- CLI build behavior tests.
- `crates/wex_compiler/tests/e2e_product_card.rs` -- policy-level unit/e2e tests.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- BMAD status tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/report/mod.rs` -- add `validate_build_artifact_policy` -- make artifact presence part of the compiler policy surface.
- [x] `crates/wex_compiler/src/lib.rs` -- export the new policy API -- let CLI and tests use the same gate.
- [x] `crates/wexc/src/main.rs` -- call policy before success and before writing final `report.json` -- make CLI build CI-grade.
- [x] `crates/wex_compiler/tests/e2e_product_card.rs` -- add positive and missing-Wasm artifact policy tests -- prove interactive components require Wasm.
- [x] `crates/wexc/tests/cli.rs` -- add CLI negative build fixture test -- prove failed builds do not emit misleading final reports.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` and Epic 7 story files -- track implementation in BMAD.

**Acceptance Criteria:**
- Given ProductCard is valid, when `wexc build` runs, then all expected artifacts are written and policy passes.
- Given an interactive report has no Wasm artifact, when build artifact policy runs, then it fails with a Wasm-specific message.
- Given a security fixture fails, when `wexc build` runs, then the process exits non-zero and no `report.json` is written.
- Given policy fails logically, when the CLI reaches report validation, then it returns a non-zero build instead of reporting success.

## Design Notes

The new artifact policy should compose with `validate_report_policy` instead of replacing it:

```text
validate_report_policy(report)
validate_build_artifact_policy(report, wasm_artifact_written)
```

This keeps logical compatibility checks independent from filesystem state, while still giving `wexc build` a final CI-grade gate.

## Verification

**Commands:**
- `cargo fmt --check` -- passed.
- `cargo check` -- passed.
- `cargo test -p wex_compiler --test e2e_product_card` -- passed.
- `cargo test -p wexc --test cli` -- passed.
- `cargo test` -- passed.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test e2e_product_card build_artifact_policy` rouge initial: `validate_build_artifact_policy` absent.
- `cargo test -p wex_compiler --test e2e_product_card`
- `cargo test -p wexc --test cli`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Added `validate_build_artifact_policy` as a compiler API that composes with `validate_report_policy`.
- Interactive reports now require a non-empty Wasm output path and a written Wasm artifact.
- `wexc build` validates logical report policy before Wasm build, then validates artifact policy after copying Wasm and before writing final `report.json`.
- CLI now has a negative build test proving invalid source exits non-zero and does not write a final report.

### File List

- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `crates/wex_compiler/tests/e2e_product_card.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/spec-epic-7-cli-ci-report-policy-gates.md`
- `_bmad-output/implementation-artifacts/7-1-cli-ci-report-policy-gates.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- Logical policy remains independent from filesystem state.
- Artifact policy is intentionally narrow: it only checks artifact facts the current MVP can prove.
- The CLI success boundary is stronger because `report.json` is written after both report policy and Wasm artifact policy pass.

## Change Log

- 2026-08-05: Epic 7 spec created, implemented, reviewed and passed to `done`.

## Suggested Review Order

**Policy Contract**

- Entry point: logical policy plus artifact policy composition.
  [`report.rs:338`](../../crates/wex_compiler/src/report/mod.rs#L338)

- Public export keeps CLI and tests on the same policy API.
  [`lib.rs:64`](../../crates/wex_compiler/src/lib.rs#L64)

**CLI Gate**

- Build copies Wasm, validates artifact policy, then writes final report.
  [`main.rs:135`](../../crates/wexc/src/main.rs#L135)

**Tests**

- Policy tests prove valid Wasm and missing Wasm behavior.
  [`e2e_product_card.rs:123`](../../crates/wex_compiler/tests/e2e_product_card.rs#L123)

- CLI negative test proves invalid builds do not write `report.json`.
  [`cli.rs:118`](../../crates/wexc/tests/cli.rs#L118)
