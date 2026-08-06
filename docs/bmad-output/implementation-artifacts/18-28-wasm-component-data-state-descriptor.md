---
title: '18-28 Wasm Component Data State Descriptor'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-28-wasm-component-data-state-descriptor.md'
  - '_bmad-output/benchmark-runs/wasm-component-data-state-descriptor-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** generated no-arg descriptors used compiled rows directly instead of an explicit Wasm-owned component data state.

**Approach:** generate `ComponentDataState<'static>::from_compiled()` with keyed-list state initialized from compiled Wex rows. The descriptor now reads `state.keyed_list_n4.current.rows` while preserving the descriptor pointer ABI.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/wasm-component-data-state-descriptor-2026-08-06`.

| Field | Value |
|-------|-------|
| Component data state | `ComponentDataState<'static>::from_compiled` |
| Compiled rows const | `KEYED_LIST_N4_COMPILED_ROWS` |
| Snapshot function | `keyed_list_n4_compiled_snapshot` |
| Descriptor row source | `state.keyed_list_n4.current.rows` |
| Descriptor ABI changed | no |
| JavaScript row substitution | none |
| Browser host proof | two rows inserted |
| `cargo fmt --check` | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** Wex generated Rust now has an explicit component data state boundary before descriptor emission. That is still initialized from compile-time fixtures, but the no-arg descriptor is no longer coupled directly to an inline row literal.

**Remaining gap:** the state is created from compiled fixtures. The next story should expose a typed Wasm memory/input API that can initialize or replace `ComponentDataState` from host-provided bytes without making JS the core owner of data semantics.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated component data state, compiled rows constants and descriptor-from-state flow.
- `crates/wex_compiler/tests/emit_wasm.rs` -- source inspection plus generated crate tests.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- real generated Wasm/browser host ABI proof.
- `_bmad-output/benchmark-runs/wasm-component-data-state-descriptor-2026-08-06/summary.json` -- verification summary.

## Tasks & Acceptance

**Execution:**
- [x] Generate component data state structs for keyed-list rows.
- [x] Move no-arg descriptor row source through `ComponentDataState::from_compiled`.
- [x] Add generated crate tests proving state exposes compiled rows and descriptor uses them.
- [x] Verify real browser host still inserts multi-row DOM from generated Wasm.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given generated Rust for a keyed list, `ComponentDataState` and compiled row constants exist.
- Given no-arg descriptor export, payload rows come from `ComponentDataState`.
- Given browser host dispatches real generated Wasm, DOM insertion remains two keyed rows.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
