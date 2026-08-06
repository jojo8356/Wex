---
title: '18-28 Wasm Component Data State Descriptor'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-27-keyed-list-multi-row-fixture-snapshot-wasm.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** multi-row fixture data reaches generated Wasm descriptors, but the no-arg descriptor still builds directly from a generated row literal instead of an explicit component data state model.

**Approach:** generate a Rust/Wasm-owned `ComponentDataState` that contains keyed-list state initialized from compiled Wex rows. The no-arg descriptor reads rows from that state, preserving the existing browser ABI while making the next runtime props/state step concrete.

## Boundaries & Constraints

**Always:** keep data ownership in generated Rust/Wasm; preserve descriptor pointer ABI; keep JavaScript host logic limited to dispatch and DOM operations; keep compiled fixture rows as the initial state source.

**Ask First:** adding host-provided JS props, changing fixture syntax, or changing compact keyed-list payload format.

**Never:** let JS own row substitution, require a JS core runtime, or remove existing snapshot row metadata.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated `ComponentDataState`, compiled row constants and descriptor-from-state flow.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated Rust source and generated crate tests for state-owned rows.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- real Wasm/browser host proof remains ABI-compatible.

## Tasks & Acceptance

**Execution:**
- [x] Generate component data state structs for keyed-list rows.
- [x] Move no-arg descriptor row source through `ComponentDataState::from_compiled`.
- [x] Add generated crate tests proving state exposes compiled rows and descriptor uses them.
- [x] Verify real browser host still inserts multi-row DOM from generated Wasm.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given generated Rust for a keyed list, when inspecting `lib_rs`, then `ComponentDataState` and compiled row constants exist.
- Given no-arg descriptor export, when executed in the generated crate, then payload rows come from `ComponentDataState`.
- Given browser host dispatches real generated Wasm, then DOM insertion remains two keyed rows.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
