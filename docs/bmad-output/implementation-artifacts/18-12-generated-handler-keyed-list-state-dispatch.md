---
title: '18-12 Generated Handler Keyed List State Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-12-generated-handler-keyed-list-state-dispatch.md'
  - '_bmad-output/benchmark-runs/generated-handler-keyed-list-state-dispatch-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** generated keyed-list transport still required callers to provide both old and new snapshots manually.

**Approach:** generate `KeyedListState` and per-handler `*_dispatch_with_state` wrappers that diff current -> next, return transport, then advance current only after success.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/generated-handler-keyed-list-state-dispatch-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | generated Rust |
| Core JS required | false |
| State holder | `KeyedListState` |
| Handler wrapper | `*_dispatch_with_state` |
| State update rule | after successful diff only |
| Duplicate-key behavior | error propagated, current unchanged |
| ProductCard keyed state code | absent |
| `cargo test -p wex_compiler --test emit_wasm` | 10 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** generated Rust now owns the previous keyed-list snapshot across handler-like dispatch calls. The generated wrapper can be called repeatedly, uses the latest state, and avoids corrupting state on duplicate-key errors.

**Tradeoff:** this still runs as generated Rust API, not yet as the real exported browser handler flow. The next story should connect the generated stateful transport wrapper to `RuntimeEngine::dispatch_keyed_list_patch_with_host`.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- keyed-list handler state metadata and generated stateful wrappers.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated crate execution proof for repeated stateful dispatch and error behavior.
- `_bmad-output/benchmark-runs/generated-handler-keyed-list-state-dispatch-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add handler state dispatch entrypoint metadata to keyed-list WasmPlan.
- [x] Generate `KeyedListState` only for keyed-list crates.
- [x] Generate per-handler keyed-list state dispatch wrappers.
- [x] Execute generated wrapper twice and verify current snapshot advances.
- [x] Verify duplicate-key error leaves current unchanged.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given an interactive keyed WexMIR, WasmPlan keyed-list metadata includes handler state dispatch entrypoints.
- Given generated keyed source, the handler state wrapper returns compact payload transport and advances current state after success.
- Given duplicate-key failure, generated wrapper propagates the error and does not advance current state.
- Given ProductCard, generated source does not contain keyed state dispatch code.
- Given full workspace tests, no current behavior regresses.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test`
