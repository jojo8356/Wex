---
title: '18-15 Browser Host Wasm Memory Keyed Payload Decoding'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-14-browser-host-keyed-payload-abi-alignment.md'
  - '_bmad-output/implementation-artifacts/18-13-generated-transport-runtime-host-dispatch.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the browser host adapter now declares `payload_ptr` and `payload_len`, but `dom_apply_keyed_list_patch` can only consume an already-decoded JavaScript payload value. The real Wasm boundary still needs a browser-host path that reads compact payload bytes from `WebAssembly.Memory`.

**Approach:** teach the generated browser host adapter to accept `dom_apply_keyed_list_patch(render_node_id, key_type_id, payload_ptr, payload_len)` and decode UTF-8 JSON from a provided Wasm memory. Preserve the existing direct payload-array call shape for current tests and local harnesses.

## Boundaries & Constraints

**Always:** keep `core_js_required: false`; keep the payload format as the existing compact JSON array; keep DOM mutation in the host adapter; allow memory injection through `init` so tests and future Wasm instantiation can provide memory explicitly.

**Ask First:** changing generated Rust export names, changing compact payload JSON shape, or adding a JS framework/runtime.

**Never:** eval payload text, silently mutate DOM when memory is missing or JSON is invalid, or remove direct payload-array compatibility.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Wasm memory payload | `WebAssembly.Memory` with compact JSON at `payload_ptr/payload_len` | host decodes payload and applies keyed insert/update/delete/move DOM ops | returns false if memory, bounds, decode, or JSON parse fails |
| Direct payload compatibility | payload arg is an array/object as before | existing DOM ops still work | existing false behavior for missing target/list remains |
| Memory source variants | `init({ wasmMemory })`, `init({ wasmExports:{ memory } })`, or `globalThis.__WEX_WASM_MEMORY` | adapter resolves the first valid memory source | returns false when none exists for numeric payload args |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- compact generated browser host adapter JS.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node fake-DOM tests for direct and memory-backed payloads.
- `_bmad-output/benchmark-runs/browser-host-wasm-memory-keyed-payload-decoding-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/browser_host_adapter.rs` -- store optional Wasm memory during adapter init and decode numeric pointer/length payloads -- enable the real host ABI path.
- [x] `crates/wex_compiler/tests/browser_host_adapter.rs` -- add a Node fake-DOM test that writes compact JSON into `WebAssembly.Memory` and calls `dom_apply_keyed_list_patch(4, 0, ptr, len)` -- prove the ABI shape works.
- [x] `crates/wex_compiler/tests/browser_host_adapter.rs` -- keep direct array payload and compact size tests passing -- preserve existing harness compatibility.
- [x] BMAD artifacts -- archive verification outputs and mark story done -- keep traceability.

**Acceptance Criteria:**
- Given `init({ wasmMemory })` and compact JSON bytes in memory, when `dom_apply_keyed_list_patch` receives `payload_ptr/payload_len`, then keyed DOM operations apply successfully.
- Given no memory exists for numeric payload args, when `dom_apply_keyed_list_patch` is called, then it returns false and does not mutate DOM.
- Given direct array payload calls, existing keyed-list DOM behavior is unchanged.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test browser_host_adapter` -- expected: direct and Wasm-memory payload tests pass.
- `cargo test` -- expected: full workspace stays green.
