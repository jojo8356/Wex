---
title: '18-21 Browser Host Real Generated Wasm Descriptor Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-20-generated-rust-wasm-keyed-descriptor-export.md'
  - '_bmad-output/implementation-artifacts/18-19-browser-handler-returned-wasm-descriptor-pointer.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the compiler generated a Rust/Wasm descriptor export and the host could consume descriptor pointers, but no test proved the two pieces working together through a real generated `.wasm` instance.

**Approach:** let compact runtime dispatch bindings carry optional `payload_ptr` and `payload_len` fields. The host adapter passes those `u32` values to the Wasm export, receives the returned numeric descriptor pointer, reads descriptor fields from Wasm memory, decodes the compact keyed payload, and applies the DOM patch.

## Boundaries & Constraints

**Always:** keep compatibility with no-arg handlers; keep the browser host compact; keep core JS marked false; prove the path with generated Wasm, not a fake memory struct.

**Ask First:** changing descriptor field order, adding wasm-bindgen, or making JS a language core dependency.

**Never:** require JS arrays for the compiled ABI path or allocate descriptor memory in JavaScript.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- compact handler dispatch now passes optional `payload_ptr`/`payload_len` `u32` arguments into Wasm exports.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node integration test builds generated Wasm, instantiates it, calls the generated descriptor export through the host dispatch path, and verifies DOM output.
- `_bmad-output/benchmark-runs/browser-host-real-generated-wasm-descriptor-dispatch-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/browser_host_adapter.rs` -- pass optional compact/object `payload_ptr` and `payload_len` fields to dispatch exports while preserving no-arg compatibility.
- [x] `crates/wex_compiler/tests/browser_host_adapter.rs` -- build and instantiate generated Inventory Wasm, write compact payload bytes into exported memory, dispatch the generated descriptor export through the host adapter, and verify DOM patch output.
- [x] BMAD artifacts -- archive verification outputs and mark story done.

**Acceptance Criteria:**
- Given a compact dispatch binding includes payload pointer and length, when `handler_dispatch(0)` runs, then the host calls the generated Wasm descriptor export with those two `u32` values.
- Given the generated export returns a numeric descriptor pointer, when the host reads Wasm memory, then keyed DOM patching succeeds with the real generated descriptor.
- Given existing no-arg handlers, when extra dispatch args are passed, then JavaScript and Wasm no-arg compatibility remains intact.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
