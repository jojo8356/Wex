---
title: '18-11 Generated Keyed List State Snapshots'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-11-generated-keyed-list-state-snapshots.md'
  - '_bmad-output/benchmark-runs/generated-keyed-list-state-snapshots-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** generated Rust exposed a low-level keyed diff helper, but not a named state snapshot contract that packages target metadata and compact payload for runtime host transport.

**Approach:** generate keyed-list snapshot and transport structs only for keyed-list runtime crates, and generate per-list `*_transport_from_snapshots` functions.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/generated-keyed-list-state-snapshots-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | generated Rust |
| Core JS required | false |
| Snapshot struct | `KeyedListSnapshot` |
| Transport struct | `KeyedListPatchTransport` |
| Transport metadata | `render_node_id`, `key_type`, `compact_payload` |
| Generated transport execution | pass |
| Generated keyed Wasm build | pass |
| `cargo test -p wex_compiler --test emit_wasm` | 10 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** generated keyed-list runtime code can now accept old/new row snapshots, compute a compact payload in Rust, and return the DOM target metadata needed by the runtime host transport path.

**Tradeoff:** the generated handler still does not automatically capture real component state before and after mutation. The next story should wire handler execution to snapshot capture and call the generated transport function.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- WasmPlan transport metadata and generated snapshot/transport code.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated source, native generated crate execution, and Wasm build proof.
- `_bmad-output/benchmark-runs/generated-keyed-list-state-snapshots-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add snapshot and transport entrypoint metadata to keyed-list WasmPlan.
- [x] Generate `KeyedListSnapshot` and `KeyedListPatchTransport` only for keyed-list crates.
- [x] Generate per-list `*_transport_from_snapshots` functions.
- [x] Verify generated source, JSON metadata, no ProductCard bloat and real Wasm build.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given an interactive keyed WexMIR, WasmPlan metadata includes diff and transport entrypoints.
- Given generated keyed source, old/new snapshots produce target metadata and compact payload.
- Given ProductCard, generated source does not contain keyed snapshot or transport structs.
- Given full workspace tests, no current compiler/runtime/CLI behavior regresses.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test`
