---
title: '18-18 Browser Handler Returned Keyed Payload Descriptor'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-17-browser-host-dispatches-wasm-handler-exports.md'
  - '_bmad-output/implementation-artifacts/18-15-browser-host-wasm-memory-keyed-payload-decoding.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** browser `handler_dispatch` now calls Wasm exports, and the host can decode keyed-list payloads from memory, but the two steps are still separate. A handler export can run without causing its returned keyed-list payload to reach the DOM.

**Approach:** allow `handler_dispatch` to consume a compact returned descriptor `[render_node_id, key_type_id, payload_ptr, payload_len]`. When an export returns that descriptor, the host immediately calls `dom_apply_keyed_list_patch` with the existing memory-backed payload ABI.

## Boundaries & Constraints

**Always:** keep `core_js_required: false`; reuse `dom_apply_keyed_list_patch`; keep missing/false handler results non-mutating; keep direct dispatch success for handlers that return no descriptor.

**Ask First:** changing runtime compact dispatch table shape, changing keyed payload JSON shape, or requiring framework JavaScript.

**Never:** eval handler return values, mutate DOM when the returned descriptor is malformed, or bypass the existing keyed-list host method.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Descriptor return | handler export writes compact payload JSON in `WebAssembly.Memory` and returns `[4,0,ptr,len]` | `handler_dispatch(0)` applies keyed DOM patch and returns true | false if payload decode or DOM apply fails |
| No descriptor | handler export returns `undefined` | export is called and dispatch returns true | no DOM keyed mutation |
| Malformed descriptor | handler export returns too-short array or bad pointer | dispatch returns false for descriptor path | no silent success |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- `handler_dispatch` and keyed payload host bridge.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node fake DOM, fake Wasm memory, returned descriptor proof.
- `_bmad-output/benchmark-runs/browser-handler-returned-keyed-payload-descriptor-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/browser_host_adapter.rs` -- make `handler_dispatch` apply returned keyed payload descriptors -- bridge export return to DOM patch.
- [x] `crates/wex_compiler/tests/browser_host_adapter.rs` -- test export-returned descriptor with memory payload mutates DOM through `handler_dispatch` -- prove event-side contract.
- [x] BMAD artifacts -- archive verification outputs and size metrics, then mark story done -- keep traceability.

**Acceptance Criteria:**
- Given a matching export returns `[render_node_id,key_type_id,payload_ptr,payload_len]`, when `handler_dispatch(0)` runs, then the keyed DOM patch is applied and dispatch returns true.
- Given a matching export returns no descriptor, when `handler_dispatch(0)` runs, then dispatch returns true without keyed DOM mutation.
- Given malformed descriptor or missing memory, when `handler_dispatch(0)` runs, then dispatch returns false for that descriptor path.
- Given full workspace tests and benchmark budgets, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test browser_host_adapter` -- expected: descriptor bridge and existing DOM tests pass.
- `cargo test` -- expected: full workspace stays green.
