---
title: '18-20 Generated Rust Wasm Keyed Descriptor Export'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-19-browser-handler-returned-wasm-descriptor-pointer.md'
  - '_bmad-output/implementation-artifacts/18-13-generated-transport-runtime-host-dispatch.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the browser host can consume a numeric descriptor pointer, but generated Rust/Wasm does not yet provide an export that writes descriptor fields and payload bytes into linear memory and returns that pointer.

**Approach:** generate keyed-list descriptor memory helpers plus per-handler `*_descriptor_from_payload(payload_ptr, payload_len) -> u32` exports. The export copies a compact payload from Wasm memory into a stable generated payload buffer, writes `[render_node_id,key_type_id,payload_ptr,payload_len]`, and returns the descriptor pointer.

## Boundaries & Constraints

**Always:** keep this in generated Rust; keep descriptor field order compatible with the browser host adapter; return `0` on invalid payload or oversized payload; keep ProductCard free of keyed descriptor code.

**Ask First:** changing descriptor field order, adding JS core dependency, or adding a non-Rust Wasm backend.

**Never:** allocate descriptor memory in JavaScript, require `wasm-bindgen`, or rely on JS arrays for the compiled ABI path.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Valid compact payload | payload bytes in generated Wasm memory | export returns non-zero descriptor pointer; descriptor points at copied payload bytes | no error |
| Oversized payload | payload length exceeds generated payload buffer | export returns `0` and does not report success | no panic |
| Static component | no keyed lists | no descriptor helper/export is generated | existing ProductCard assertions remain |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated Rust descriptor buffer, helper and export entrypoints.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated crate tests and Wasm build proof.
- `_bmad-output/benchmark-runs/generated-rust-wasm-keyed-descriptor-export-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- add descriptor entrypoint metadata and generated Rust descriptor memory helper -- expose the compiled ABI path.
- [x] `crates/wex_compiler/tests/emit_wasm.rs` -- assert generated source, plan JSON and generated crate memory behavior -- prove descriptor layout.
- [x] BMAD artifacts -- archive verification outputs and mark story done -- keep traceability.

**Acceptance Criteria:**
- Given a keyed-list Wasm plan, when generated Rust is inspected, then it contains `#[no_mangle] extern "C"` descriptor exports.
- Given a generated crate test writes a compact payload, when the descriptor helper runs, then descriptor fields and copied payload bytes match the browser host contract.
- Given ProductCard, no keyed descriptor helper/export code is generated.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test emit_wasm` -- expected: generated descriptor tests pass.
- `cargo test` -- expected: full workspace stays green.
