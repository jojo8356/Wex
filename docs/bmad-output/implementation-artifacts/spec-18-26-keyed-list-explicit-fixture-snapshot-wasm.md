---
title: '18-26 Keyed List Explicit Fixture Snapshot Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-25-keyed-list-compiled-snapshot-row-wasm.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** keyed-list no-arg Wasm descriptors now carry compiled snapshot rows, but the row still comes from compiler sample data instead of explicit Wex source.

**Approach:** add a small Wex fixture declaration for component list data. For `fixture ProductList products { id: "product-42" name: "Real Product" }`, the parser, AST JSON and HIR preserve the fixture; lowering uses it for `for product in products key product.id`, producing `snapshot_key = "product-42"` and `snapshot_html = "<article>Real Product</article>"` through RenderIR, WexMIR, WasmPlan and generated Rust.

## Boundaries & Constraints

**Always:** keep snapshot data compiler-owned and Wex-source-owned; keep JavaScript host logic limited to Wasm descriptor dispatch and DOM insertion; preserve existing keyed-list descriptor ABI and no-arg path.

**Ask First:** changing public fixture syntax beyond one-row component list fixtures, adding runtime props/state loading, or changing keyed diff payload shape.

**Never:** let JavaScript compute fixture substitutions, depend on JS as core runtime behavior, or remove the fallback compiler sample row for components without fixtures.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Explicit fixture row | `fixture ProductList products { id: "product-42" name: "Real Product" }` plus `for product in products key product.id` | Snapshot row key is `product-42`; snapshot HTML is `<article>Real Product</article>`; generated Wasm no-arg descriptor inserts that row. | N/A |
| No matching fixture | Component has a keyed `for`, but no fixture for that iterable | Existing compiler-generated sample row remains available. | N/A |
| Invalid fixture value | Fixture field uses an unsupported value expression | Parser returns a structured diagnostic instead of accepting ambiguous data. | Diagnostic from parser |

</frozen-after-approval>

## Code Map

- `fixtures/ProductList.wex` -- golden Wex source containing the explicit keyed-list fixture.
- `crates/wex_compiler/src/syntax/token.rs`, `lexer.rs`, `parser.rs` -- public `fixture` syntax and parser diagnostics.
- `crates/wex_compiler/src/ast/mod.rs`, `hir/mod.rs` -- AST/HIR representation and JSON inspection output.
- `crates/wex_compiler/src/lower/mod.rs` -- fixture lookup by component and iterable, key extraction, and template substitution.
- `crates/wex_compiler/tests/parser.rs`, `hir.rs`, `for_rendering.rs`, `wex_mir.rs`, `emit_wasm.rs`, `browser_host_adapter.rs` -- parser-to-real-Wasm proof path.

## Tasks & Acceptance

**Execution:**
- [x] `fixtures/ProductList.wex` -- add explicit `ProductList products` fixture -- proves data originates in Wex source.
- [x] `crates/wex_compiler/src/syntax/*`, `src/ast/mod.rs`, `src/hir/mod.rs` -- complete fixture parsing/lowering/JSON -- makes fixture inspectable before rendering.
- [x] `crates/wex_compiler/src/lower/mod.rs` -- derive snapshot key/html from matching fixture -- removes compiler-only sample data from the golden path.
- [x] `crates/wex_compiler/tests/*.rs` -- update and add tests across parser, HIR, RenderIR, WexMIR, WasmPlan and browser host -- proves propagation into generated Wasm DOM insertion.
- [x] `_bmad-output/benchmark-runs/keyed-list-explicit-fixture-snapshot-wasm-2026-08-06` -- archive verification outputs -- keeps BMAD evidence reproducible.

**Acceptance Criteria:**
- Given `ProductList.wex` declares `fixture ProductList products`, when parsing and lowering, then AST/HIR expose the fixture and RenderIR/WexMIR expose `snapshot_key = "product-42"` and `snapshot_html = "<article>Real Product</article>"`.
- Given generated Rust/Wasm plan, when the no-arg keyed-list descriptor is emitted, then the descriptor payload uses the explicit fixture row without JS substitution.
- Given browser host dispatches real generated Wasm, when the descriptor is executed, then DOM insertion uses `<article data-wex-key="product-42">Real Product</article>`.
- Given components without a matching fixture, when lowering a keyed list, then the existing compiler sample row still works.
- Given full workspace tests, no behavior regresses.

## Design Notes

Fixture declarations are intentionally narrow for this story: one component, one iterable target, and one row of scalar fields. That keeps the MVP compiler-owned, Wasm-first proof path small while reserving runtime props/state and multi-row fixture semantics for later stories.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test parser`
- `cargo test -p wex_compiler --test hir`
- `cargo test -p wex_compiler --test for_rendering`
- `cargo test -p wex_compiler --test wex_mir`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
