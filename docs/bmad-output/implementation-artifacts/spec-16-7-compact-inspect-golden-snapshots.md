---
title: '16-7 Compact Inspect Golden Snapshots'
type: 'chore'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-epic-13-to-16-compiler-passes-inspect-verify.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The CLI inspect tests still rely mostly on marker assertions. That proves rough presence but does not protect compact compiler pass outputs from silent structural drift.

**Approach:** Add exact golden snapshots for compact, high-signal inspect outputs where full-output equality is useful and low-noise: `typed-ir`, `wex-mir`, `patch-plan`, and `wasm-plan`.

## Boundaries & Constraints

**Always:** Snapshots must be committed as plain JSON files and compared against full CLI stdout. Keep snapshots deterministic and tied to `fixtures/ProductCard.wex`.

**Ask First:** Snapshotting every large output or changing the public inspect JSON schema requires a separate decision.

**Never:** Do not replace existing behavior-focused CLI tests. Do not snapshot build artifacts with environment-dependent sizes.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Compact inspect snapshots | `wexc inspect --emit typed-ir|wex-mir|patch-plan|wasm-plan fixtures/ProductCard.wex` | Stdout equals the matching snapshot file | Test failure shows the changed emit name |

</frozen-after-approval>

## Code Map

- `crates/wexc/tests/cli.rs` -- golden snapshot comparison test.
- `crates/wexc/tests/snapshots/*.json` -- exact compact inspect outputs.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/tests/snapshots/inspect-productcard.typed-ir.json` -- add exact typed IR snapshot.
- [x] `crates/wexc/tests/snapshots/inspect-productcard.wex-mir.json` -- add exact Wex MIR snapshot.
- [x] `crates/wexc/tests/snapshots/inspect-productcard.patch-plan.json` -- add exact patch plan snapshot.
- [x] `crates/wexc/tests/snapshots/inspect-productcard.wasm-plan.json` -- add exact Wasm plan snapshot.
- [x] `crates/wexc/tests/cli.rs` -- compare full stdout to snapshots.

**Acceptance Criteria:**
- Given unchanged compiler output, when CLI tests run, then all compact snapshot comparisons pass.
- Given any structural change to these compact inspect outputs, when CLI tests run, then the relevant snapshot comparison fails.

## Spec Change Log

- 2026-08-05: Implemented compact golden snapshots for key inspect passes.

## Verification

**Commands:**
- `cargo test -p wexc --test cli` -- expected: all CLI tests pass.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.
