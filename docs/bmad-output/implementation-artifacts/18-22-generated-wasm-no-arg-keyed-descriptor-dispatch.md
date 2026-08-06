---
title: '18-22 Generated Wasm No-Arg Keyed Descriptor Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-22-generated-wasm-no-arg-keyed-descriptor-dispatch.md'
  - '_bmad-output/benchmark-runs/generated-wasm-no-arg-keyed-descriptor-dispatch-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** the host/browser proof still supplied compact payload bytes to the generated descriptor export. That proved the descriptor ABI, but not a cleaner compiled no-arg dispatch path.

**Approach:** generate `*_descriptor() -> u32` exports that build compact keyed payloads inside Rust/Wasm from compiled snapshots, write descriptor fields and payload bytes into Wasm memory, and return only the descriptor pointer to the host.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/generated-wasm-no-arg-keyed-descriptor-dispatch-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | host dispatch -> generated no-arg Wasm export -> descriptor pointer -> Wasm memory -> keyed DOM patch |
| Core JS required | false |
| No-arg export | `Inventory_onClick_n1_keyed_list_n4_descriptor` |
| Host-provided payload metadata | not required on no-arg path |
| Descriptor fields | `[render_node_id,key_type_id,payload_ptr,payload_len]` |
| Static ProductCard descriptor code | absent through existing tests |
| `cargo fmt --check` | pass |
| `cargo test -p wex_compiler --test emit_wasm` | 10 passed |
| `cargo test -p wex_compiler --test browser_host_adapter` | 5 passed |
| `cargo test` | 63 passed plus doc-tests |

## Interpretation

**Proved:** the browser host can dispatch a real generated Wasm no-arg descriptor export and apply the returned descriptor to the DOM without receiving payload pointer metadata from the runtime binding.

**Remaining gap:** the compiled snapshots are still a minimal generated proof fixture. The next story should derive these snapshots from real Wex component state/list data instead of hardcoded generated snapshot rows.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- no-arg descriptor entrypoint metadata and Rust export generation.
- `crates/wex_compiler/tests/emit_wasm.rs` -- source/JSON/generated-crate assertions for no-arg descriptor payload.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- generated `.wasm` no-arg dispatch DOM proof.
- `_bmad-output/benchmark-runs/generated-wasm-no-arg-keyed-descriptor-dispatch-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add no-arg descriptor entrypoint metadata.
- [x] Generate no-arg descriptor export from compiled snapshots.
- [x] Prove generated crate memory payload.
- [x] Prove real generated Wasm no-arg dispatch through host adapter.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given generated JSON, `no_arg_descriptor_entrypoints` declares the no-arg export.
- Given generated Rust, no-arg descriptor export exists and writes descriptor memory.
- Given browser host dispatch, no payload pointer metadata is required for the compiled no-arg path.
- Given full tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
