---
title: '18-29 Wasm Row Input Descriptor ABI'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-29-wasm-row-input-descriptor-abi.md'
  - '_bmad-output/benchmark-runs/wasm-row-input-descriptor-abi-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** component data state was still initialized only from compiled fixtures.

**Approach:** generate a Wasm descriptor export that accepts row bytes by pointer/length. Rust/Wasm parses `key<TAB>html` lines, builds keyed rows, diffs from empty state, and writes the existing descriptor memory contract.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/wasm-row-input-descriptor-abi-2026-08-06`.

| Field | Value |
|-------|-------|
| Wire format | `key<TAB>html`, one row per line |
| Generated export | `Inventory_onClick_n1_keyed_list_n4_descriptor_from_rows` |
| Parser owner | generated Rust/Wasm |
| Valid rows | `product-44`, `product-45` |
| Malformed rows | fail closed with pointer `0` |
| Descriptor ABI changed | no |
| JavaScript row parsing | none |
| `cargo fmt --check` | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** the host can transport row bytes into Wasm memory while Rust/Wasm owns parsing and descriptor generation. This is the first real input ABI toward runtime props/state without moving semantics into JS.

**Remaining gap:** the browser host does not yet provide a first-class API to write component props/state bytes and dispatch the row-input descriptor automatically; the proof currently calls the generated Wasm export directly.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated row input parser and descriptor-from-rows export.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated source inspection and parser tests.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- real Wasm memory pointer/length proof.
- `_bmad-output/benchmark-runs/wasm-row-input-descriptor-abi-2026-08-06/summary.json` -- verification summary.

## Tasks & Acceptance

**Execution:**
- [x] Generate row input parser in Rust/Wasm.
- [x] Generate descriptor export accepting `payload_ptr` and `payload_len`.
- [x] Test valid row bytes produce compact insert payload.
- [x] Test invalid row bytes fail closed with descriptor pointer `0`.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given row bytes `product-44<TAB><article>Runtime Product</article>`, the generated export produces a descriptor payload containing that row.
- Given malformed row bytes, the generated export fails closed without JS parsing.
- Given no-arg descriptor export, compiled fixture fallback still works.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
