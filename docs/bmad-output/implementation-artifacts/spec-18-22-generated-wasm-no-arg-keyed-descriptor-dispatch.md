---
title: '18-22 Generated Wasm No-Arg Keyed Descriptor Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-21-browser-host-real-generated-wasm-descriptor-dispatch.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the previous generated Wasm/browser proof still needed the host runtime binding to provide `payload_ptr` and `payload_len`, which kept too much keyed-list payload responsibility on the browser host side.

**Approach:** generate a no-argument descriptor export per handler/keyed-list pair. The export derives a compact keyed payload from compiled snapshots inside Rust/Wasm, writes the descriptor into Wasm memory, and returns only the numeric descriptor pointer to the host.

## Boundaries & Constraints

**Always:** keep the host compatible with existing no-arg handler exports; keep descriptor memory in generated Rust/Wasm; keep the browser host as a minimal bridge; preserve static ProductCard exclusion.

**Ask First:** changing descriptor field order or moving compiled state generation into JavaScript.

**Never:** require `payload_ptr`/`payload_len` for the no-arg compiled path, require JS arrays for the compiled ABI path, or add `wasm-bindgen`.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated `*_descriptor()` no-arg exports and `no_arg_descriptor_entrypoints` plan metadata.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated source, JSON metadata, generated crate descriptor payload and real Wasm build proof.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- real generated Wasm host dispatch test now calls the no-arg descriptor export and verifies DOM output.
- `_bmad-output/benchmark-runs/generated-wasm-no-arg-keyed-descriptor-dispatch-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] Generate no-arg descriptor entrypoint metadata for keyed-list plans.
- [x] Generate Rust/Wasm `*_descriptor() -> u32` exports that build compact payloads from compiled snapshots.
- [x] Update the browser host proof to dispatch a real generated no-arg Wasm export.
- [x] Archive verification outputs and mark story done.

**Acceptance Criteria:**
- Given a keyed-list Wasm plan, when JSON is emitted, then `no_arg_descriptor_entrypoints` names the generated no-arg export.
- Given generated Rust is inspected, then it contains a `#[no_mangle] extern "C" fn *_descriptor() -> u32` export.
- Given a generated crate test calls the no-arg descriptor export, then the descriptor points to a compact payload produced inside Rust/Wasm.
- Given the browser host dispatches a real generated Wasm no-arg descriptor export, then keyed DOM patching succeeds without host-provided payload metadata.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
