---
title: '18-26 Keyed List Explicit Fixture Snapshot Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-26-keyed-list-explicit-fixture-snapshot-wasm.md'
  - '_bmad-output/benchmark-runs/keyed-list-explicit-fixture-snapshot-wasm-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** keyed-list no-arg Wasm descriptors still needed explicit Wex-owned row data instead of compiler sample data.

**Approach:** add `fixture ProductList products { id: "product-42" name: "Real Product" }` syntax and propagate that row from parser/AST/HIR into RenderIR, WexMIR, WasmPlan, generated Rust and browser-host real Wasm descriptor dispatch.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-explicit-fixture-snapshot-wasm-2026-08-06`.

| Field | Value |
|-------|-------|
| Fixture source | `fixture ProductList products { id: "product-42" name: "Real Product" }` |
| Key expr | `product.id` |
| Snapshot key | `product-42` |
| Template HTML | `<article>{{product.name}}</article>` |
| Snapshot HTML | `<article>Real Product</article>` |
| Browser host inserted HTML | `<article data-wex-key="product-42">Real Product</article>` |
| JavaScript row substitution | none |
| `cargo fmt --check` | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** the golden no-arg keyed-list descriptor path can now take explicit row data from Wex source and compile it into Wasm descriptor metadata. JavaScript remains host glue only for descriptor dispatch and DOM insertion; it does not compute the key or replace bindings.

**Remaining gap:** fixtures are intentionally one-row and compile-time. The next runtime milestone is real component props/state flowing through a Wasm-first memory/state model, while retaining this fixture path for tests, demos and compiler snapshots.

</frozen-after-approval>

## Code Map

- `fixtures/ProductList.wex` -- explicit keyed-list fixture source.
- `crates/wex_compiler/src/syntax/token.rs`, `lexer.rs`, `parser.rs` -- `fixture` keyword and parser support.
- `crates/wex_compiler/src/ast/mod.rs`, `hir/mod.rs` -- fixture representation and inspectable JSON.
- `crates/wex_compiler/src/lower/mod.rs` -- fixture lookup and snapshot row substitution.
- `crates/wex_compiler/tests/parser.rs`, `hir.rs`, `for_rendering.rs`, `wex_mir.rs`, `emit_wasm.rs`, `browser_host_adapter.rs` -- end-to-end propagation proof.
- `_bmad-output/benchmark-runs/keyed-list-explicit-fixture-snapshot-wasm-2026-08-06/summary.json` -- command and evidence summary.

## Tasks & Acceptance

**Execution:**
- [x] Add explicit `ProductList products` fixture.
- [x] Preserve fixture in parser, AST JSON and HIR JSON.
- [x] Use matching fixture data for keyed-list snapshot key/html.
- [x] Propagate fixture row through WexMIR, WasmPlan and generated Rust.
- [x] Verify real browser host generated Wasm descriptor DOM insertion.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given `ProductList.wex` declares a fixture, AST/HIR expose it and RenderIR/WexMIR expose `snapshot_key = "product-42"` and `snapshot_html = "<article>Real Product</article>"`.
- Given generated Rust/Wasm plan, the no-arg descriptor payload uses the explicit fixture row without JS substitution.
- Given browser host dispatches real generated Wasm, DOM insertion uses `<article data-wex-key="product-42">Real Product</article>`.
- Given no matching fixture, the existing compiler sample row path remains available.
- Given full workspace tests, no behavior regresses.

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
