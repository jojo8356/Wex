---
title: '18-20 Generated Rust Wasm Keyed Descriptor Export'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-20-generated-rust-wasm-keyed-descriptor-export.md'
  - '_bmad-output/benchmark-runs/generated-rust-wasm-keyed-descriptor-export-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** the browser host could consume a numeric descriptor pointer, but generated Rust/Wasm did not yet provide the compiled export that writes descriptor fields and compact keyed payload bytes into linear memory.

**Approach:** extend the Wasm plan and generated Rust runtime crate with keyed-list descriptor entrypoint metadata, a stable descriptor buffer, a bounded payload buffer, and per-handler `*_descriptor_from_payload(payload_ptr, payload_len) -> u32` exports.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/generated-rust-wasm-keyed-descriptor-export-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | generated Rust export -> descriptor pointer -> Wasm memory contract |
| Core JS required | false |
| Descriptor fields | `[render_node_id,key_type_id,payload_ptr,payload_len]` |
| Payload cap | `4096` bytes |
| Invalid UTF-8 behavior | returns `0` |
| Oversized payload behavior | returns `0` through `PayloadTooLarge` |
| Static ProductCard descriptor code | absent |
| `cargo fmt --check` | pass |
| `cargo test -p wex_compiler --test emit_wasm` | 10 passed |
| `cargo test` | 63 passed plus doc-tests |

## Interpretation

**Proved:** generated keyed-list Rust now exposes the Wasm-native descriptor ABI that the browser host can read without relying on JavaScript arrays. The generated crate tests verify descriptor field layout, copied payload bytes, oversized-payload rejection, plan JSON metadata, generated source shape, static-component exclusion, and real `wasm32-unknown-unknown` build viability.

**Tradeoff:** this story proves the generated descriptor export from an existing compact payload. The next story should wire a real browser harness path where a DOM event calls the generated Wasm export and the host applies the returned descriptor to the DOM.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- `descriptor_entrypoints`, generated descriptor/payload buffers, bounded helper, and exported descriptor bridge.
- `crates/wex_compiler/tests/emit_wasm.rs` -- plan JSON, generated source, generated crate memory contract, oversized payload, static ProductCard and real Wasm build assertions.
- `_bmad-output/benchmark-runs/generated-rust-wasm-keyed-descriptor-export-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add descriptor entrypoint metadata to keyed-list Wasm plans.
- [x] Generate Rust descriptor and payload memory helpers.
- [x] Generate per-handler descriptor exports returning numeric Wasm pointers.
- [x] Prove static components do not include keyed descriptor support.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given a keyed-list Wasm plan, when generated Rust is inspected, then it contains `#[no_mangle] extern "C"` descriptor exports.
- Given a generated crate test writes a compact payload, when the descriptor helper runs, then descriptor fields and copied payload bytes match the browser host contract.
- Given ProductCard, no keyed descriptor helper/export code is generated.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test`
