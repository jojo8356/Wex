---
title: '18-21 Browser Host Real Generated Wasm Descriptor Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-21-browser-host-real-generated-wasm-descriptor-dispatch.md'
  - '_bmad-output/benchmark-runs/browser-host-real-generated-wasm-descriptor-dispatch-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** descriptor pointer support had been proven with fake exports and generated Rust had been proven separately, but not as one real generated Wasm instance running through the host dispatch path.

**Approach:** extend compact dispatch to pass optional `payload_ptr`/`payload_len` values into Wasm exports, then add a Node integration test that compiles generated Inventory Rust to `.wasm`, instantiates it, writes compact payload bytes into exported Wasm memory, dispatches the generated descriptor export, and verifies the DOM mutation.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-host-real-generated-wasm-descriptor-dispatch-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | host dispatch -> real generated Wasm export -> descriptor pointer -> Wasm memory -> keyed DOM patch |
| Core JS required | false |
| Descriptor export | `Inventory_onClick_n1_keyed_list_n4_descriptor_from_payload` |
| Dispatch args | `payload_ptr:u32`, `payload_len:u32` |
| No-arg handler compatibility | preserved |
| Host adapter budget | still under `4300` bytes |
| `cargo fmt --check` | pass |
| `cargo test -p wex_compiler --test browser_host_adapter` | 5 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** the browser host can now dispatch into a real generated Wasm descriptor export and use the returned pointer to patch keyed DOM nodes. This removes the earlier gap where the browser proof used a fake export/memory shape.

**Tradeoff:** this still uses a host-provided compact payload pointer. The next story should make the generated no-arg handler export produce the descriptor from compiled state/snapshot logic directly, so the browser event path no longer needs payload metadata in the runtime binding.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- optional dispatch payload argument forwarding.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- generated Wasm instantiation and DOM proof.
- `_bmad-output/benchmark-runs/browser-host-real-generated-wasm-descriptor-dispatch-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Pass optional dispatch payload arguments to Wasm exports.
- [x] Instantiate a real generated keyed-list Wasm artifact in the browser host adapter test.
- [x] Verify descriptor pointer DOM patching through generated Wasm memory.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given compact dispatch payload args, when the host dispatches a generated descriptor export, then the export receives the expected pointer and length.
- Given the export returns a descriptor pointer, when the host reads Wasm memory, then the DOM receives the keyed insert.
- Given existing no-arg dispatches, when tests run, then compatibility remains intact.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
