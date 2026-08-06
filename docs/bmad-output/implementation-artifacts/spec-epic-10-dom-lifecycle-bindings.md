---
title: 'Epic 10: DOM lifecycle bindings'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md
  - _bmad-output/implementation-artifacts/9-1-local-imports-and-component-selection.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Wex exposes event listener bindings, but the DOM ownership model is still incomplete because component-level DOM handle and unmount lifecycle bindings are allowlisted but not emitted.

**Approach:** Emit component-level `dom.handle` and `component.unmount` binding needs for interactive components, so reports and bindings prove ownership and cleanup before a richer DOM runtime exists.

## Boundaries & Constraints

**Always:** Keep bindings generated and allowlisted. Keep application behavior in Wasm/Rust, not JS. `component.unmount` must be marked cleanup-required. Component lifecycle bindings must be visible in `.bindings.json` and `report.json`.

**Ask First:** Only ask before generating a JavaScript bootstrap, adding browser-specific runtime code, or changing the binding schema.

**Never:** Do not add application JS. Do not hide DOM/lifecycle needs outside the report. Do not attach lifecycle bindings to arbitrary nodes when the component root is available.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| INTERACTIVE_COMPONENT | ProductCard has `onClick` | bindings include `dom.handle` and `component.unmount` | N/A |
| CLEANUP_REQUIRED | component unmount binding emitted | `cleanup_required: true` | policy still passes |
| REPORT_TRACE | report evidence emitted | lifecycle bindings reference root `RenderIR NodeId` | N/A |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/bindings/mod.rs` -- generates Web API binding needs.
- `crates/wex_compiler/tests/bindings.rs` -- binding allowlist and cleanup tests.
- `crates/wex_compiler/tests/e2e_product_card.rs` -- report policy coverage.
- `crates/wexc/tests/cli.rs` -- emitted bindings JSON assertions.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/bindings/mod.rs` -- emit component-level DOM/lifecycle bindings -- make ownership visible.
- [x] `crates/wex_compiler/tests/bindings.rs` -- assert `dom.handle` and `component.unmount` cleanup semantics -- prove binding contract.
- [x] `crates/wexc/tests/cli.rs` -- assert CLI bindings JSON includes lifecycle bindings -- prove generated artifacts.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` and story docs -- track Epic 10 in BMAD.

**Acceptance Criteria:**
- Given ProductCard has an interactive handler, when `plan_bindings` runs, then it includes `dom.handle` and `component.unmount`.
- Given `component.unmount` is emitted, when inspected, then `cleanup_required` is true.
- Given ProductCard is built by CLI, when bindings JSON is read, then lifecycle bindings are present.

## Verification

**Commands:**
- `cargo fmt --check` -- passed.
- `cargo check` -- passed.
- `cargo test -p wex_compiler --test bindings` -- passed.
- `cargo test -p wexc --test cli` -- passed.
- `cargo test` -- passed.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test bindings`
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts`
- `cargo test -p wex_compiler --test e2e_product_card`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Interactive components now emit component-level `dom.handle` and `component.unmount`.
- `component.unmount` is cleanup-required and owned by `ComponentInstance`.
- Lifecycle bindings are visible in `.bindings.json` and report evidence.
- No JavaScript bootstrap was generated; this keeps the core Wasm-first.

### File List

- `crates/wex_compiler/src/bindings/mod.rs`
- `crates/wex_compiler/tests/bindings.rs`
- `crates/wex_compiler/tests/report.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/spec-epic-10-dom-lifecycle-bindings.md`
- `_bmad-output/implementation-artifacts/10-1-dom-lifecycle-bindings.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- The lifecycle boundary is explicit without pretending the browser DOM is Wasm memory.
- The root `RenderIR NodeId` anchors component-level lifecycle evidence.
- A future bootstrap/runtime can consume these bindings without changing the report schema.

## Change Log

- 2026-08-05: Epic 10 spec created, implemented, reviewed and passed to `done`.

## Suggested Review Order

**Binding Contract**

- Component-level lifecycle bindings are emitted for interactive components.
  [`bindings.rs:44`](../../crates/wex_compiler/src/bindings/mod.rs#L44)

- Allowlist already includes DOM handle and unmount lifecycle needs.
  [`bindings.rs:181`](../../crates/wex_compiler/src/bindings/mod.rs#L181)

**Tests**

- Unit tests prove cleanup and root DOM handle semantics.
  [`bindings.rs:75`](../../crates/wex_compiler/tests/bindings.rs#L75)

- CLI artifact test proves lifecycle bindings are emitted.
  [`cli.rs:118`](../../crates/wexc/tests/cli.rs#L118)
