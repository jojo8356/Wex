---
title: '18-12 Generated Handler Keyed List State Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-11-generated-keyed-list-state-snapshots.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** generated keyed-list transport functions can diff old/new snapshots, but generated Rust does not yet own the previous keyed-list state across handler dispatches. Callers still have to provide both old and new snapshots manually.

**Approach:** generate a keyed-list state holder and per-handler dispatch wrappers for keyed lists. The wrapper takes the next snapshot, computes the compact transport from the stored current snapshot, then updates the stored current snapshot.

## Boundaries & Constraints

**Always:** keep state tracking in generated Rust; keep ProductCard free of keyed-list state code; preserve the existing snapshot and transport functions; build generated keyed crates for native tests and `wasm32-unknown-unknown`.

**Ask First:** storing DOM nodes in Wasm memory, adding JS state management, or changing the compact payload shape.

**Never:** mutate state before successful diffing, silently ignore duplicate-key errors, or force handler-free static lists to ship Wasm.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| First keyed handler dispatch | state current = old rows, next = new rows | returns transport for old -> new and updates current to new | duplicate keys leave current unchanged |
| Second keyed handler dispatch | state current already updated | diff uses the latest current snapshot, not the original one | errors propagate as `KeyedListDiffError` |
| Non-keyed component | ProductCard | no keyed state holder or handler wrappers are generated | existing compact runtime remains unchanged |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated keyed-list state holder, per-handler wrapper metadata and source.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated source and native generated crate execution tests.
- `_bmad-output/benchmark-runs/generated-handler-keyed-list-state-dispatch-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- add handler state dispatch entrypoint metadata to keyed-list WasmPlan -- make handler-state bridge inspectable.
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- generate `KeyedListState` only for keyed-list crates -- avoid non-keyed bloat.
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- generate per-handler keyed-list state dispatch wrappers -- capture current -> next behavior in Rust.
- [x] `crates/wex_compiler/tests/emit_wasm.rs` -- execute generated wrapper twice and verify current snapshot advances -- prove state ownership.
- [x] BMAD artifacts -- archive verification and mark story done -- keep traceability.

**Acceptance Criteria:**
- Given an interactive keyed WexMIR, WasmPlan keyed-list metadata includes handler state dispatch entrypoints.
- Given generated keyed source, the handler state wrapper returns compact payload transport and advances current state after success.
- Given duplicate-key failure, generated wrapper propagates the error and does not advance current state.
- Given ProductCard, generated source does not contain keyed state dispatch code.
- Given full workspace tests, no current behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test emit_wasm` -- expected: generated handler state tests pass.
- `cargo test` -- expected: full workspace stays green.
