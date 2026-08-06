---
title: '18-29 Wasm Row Input Descriptor ABI'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-28-wasm-component-data-state-descriptor.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** generated component data state exists, but it is still initialized only from compiled fixtures. There is no Wasm-owned input ABI for externally supplied rows.

**Approach:** generate a descriptor export that accepts a pointer/length to UTF-8 row bytes in Wasm memory. Rust/Wasm parses a minimal line format (`key<TAB>html`, one row per line), builds `KeyedListItem` rows, diffs from empty state, and writes the existing descriptor memory contract.

## Boundaries & Constraints

**Always:** keep parsing and row semantics in Rust/Wasm; preserve descriptor pointer ABI; use host bytes only as transport; keep fixture-backed no-arg descriptor working.

**Ask First:** switching to JSON, adding serde, changing compact patch payload format, or requiring JS to parse rows.

**Never:** make JS the core owner of row semantics, remove compiled fixture fallback, or introduce a framework runtime dependency.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated row input parser and descriptor-from-rows export.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated source and generated crate tests for valid/invalid row bytes.

## Tasks & Acceptance

**Execution:**
- [x] Generate row input parser in Rust/Wasm.
- [x] Generate descriptor export accepting `payload_ptr` and `payload_len`.
- [x] Test valid row bytes produce compact insert payload.
- [x] Test invalid row bytes fail closed with descriptor pointer `0`.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given row bytes `product-44<TAB><article>Runtime Product</article>`, when the generated export runs, then descriptor payload contains that row.
- Given malformed row bytes, when the generated export runs, then it returns `0` and does not require JS parsing.
- Given no-arg descriptor export, compiled fixture fallback still works.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test`
