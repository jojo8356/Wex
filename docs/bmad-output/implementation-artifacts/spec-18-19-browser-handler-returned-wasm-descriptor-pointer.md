---
title: '18-19 Browser Handler Returned Wasm Descriptor Pointer'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-18-browser-handler-returned-keyed-payload-descriptor.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** `handler_dispatch` can consume a JS array descriptor, but a real Wasm export cannot return a JavaScript array. A compiled handler needs a Wasm-native return path, usually a numeric pointer into linear memory.

**Approach:** allow handler exports to return a numeric descriptor pointer. The browser host adapter reads four `u32` values from `WebAssembly.Memory` at that pointer: `[render_node_id, key_type_id, payload_ptr, payload_len]`, then reuses `dom_apply_keyed_list_patch`.

## Boundaries & Constraints

**Always:** keep `core_js_required: false`; keep the existing JS-array descriptor compatibility; reject missing memory or invalid numeric descriptors with `false`; reuse the keyed-list host method.

**Ask First:** changing descriptor field order, adding framework JavaScript, or changing compact keyed payload JSON shape.

**Never:** treat arbitrary numbers as success without memory validation, eval memory contents, or bypass `dom_apply_keyed_list_patch`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Numeric descriptor pointer | handler export returns `descriptor_ptr`; memory at ptr contains four `u32` values | host reads descriptor, decodes payload, and applies keyed DOM patch | false if memory is missing or descriptor read fails |
| JS descriptor array | handler export returns `[node,key,ptr,len]` | existing descriptor path still works | false if keyed patch fails |
| No descriptor | handler export returns `undefined` | dispatch returns true with no keyed mutation | no error |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- `handler_dispatch` descriptor pointer decoding.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node fake DOM and fake Wasm memory tests.
- `_bmad-output/benchmark-runs/browser-handler-returned-wasm-descriptor-pointer-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/browser_host_adapter.rs` -- add numeric descriptor pointer support in `handler_dispatch` -- model a real Wasm return ABI.
- [x] `crates/wex_compiler/tests/browser_host_adapter.rs` -- add a fake export that returns descriptor pointer with descriptor and payload bytes in memory -- prove the Wasm-native path.
- [x] BMAD artifacts -- archive verification outputs and transfer metrics, then mark story done -- keep traceability.

**Acceptance Criteria:**
- Given a handler export returns a numeric pointer to four `u32` descriptor fields, when `handler_dispatch(0)` runs, then keyed DOM patching succeeds.
- Given a handler export returns the existing JS array descriptor, when `handler_dispatch(0)` runs, then compatibility remains intact.
- Given no descriptor, when `handler_dispatch(0)` runs, then dispatch returns true without keyed DOM mutation.
- Given full workspace tests and benchmark budgets, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test browser_host_adapter` -- expected: pointer, array and direct payload tests pass.
- `cargo test` -- expected: full workspace stays green.
