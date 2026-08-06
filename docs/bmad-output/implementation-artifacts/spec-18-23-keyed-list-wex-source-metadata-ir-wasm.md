---
title: '18-23 Keyed List Wex Source Metadata IR Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-22-generated-wasm-no-arg-keyed-descriptor-dispatch.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the no-arg Wasm descriptor path existed, but the backend still lacked enough Wex source metadata to know which `for` list, item binding, item type, and key expression it represented.

**Approach:** carry keyed repeat source metadata from HIR lowering into RenderIR, WexMIR, WasmPlan JSON, and generated Rust `KeyedListSpec`. The compiler now preserves `products`, `Array<Product>`, `product`, `Product`, and `product.id` for `ProductList(products: Array<Product>)`.

## Boundaries & Constraints

**Always:** keep metadata compiler-owned; preserve existing keyed list ABI; keep ProductCard/static exclusions intact.

**Ask First:** changing the public Wex `for` syntax or introducing runtime JS state ownership.

**Never:** infer keyed source metadata in JavaScript or drop stable key typing.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/ir/mod.rs` -- `RepeatSource` metadata and RenderIR JSON emission.
- `crates/wex_compiler/src/lower/mod.rs` -- HIR `for` lowering now records iterable, binding, item type and key expression.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- keyed lists now preserve source metadata and emit it in WexMIR JSON.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- Wasm keyed list plan and generated Rust `KeyedListSpec` carry source metadata.
- `crates/wex_compiler/tests/for_rendering.rs`, `wex_mir.rs`, `emit_wasm.rs`, `browser_host_adapter.rs` -- coverage for metadata propagation and no-regression.

## Tasks & Acceptance

**Execution:**
- [x] Add RenderIR repeat source metadata.
- [x] Propagate keyed repeat source metadata into WexMIR.
- [x] Expose keyed source metadata in WasmPlan JSON and generated Rust.
- [x] Keep real generated Wasm no-arg DOM proof passing.
- [x] Archive verification outputs and mark story done.

**Acceptance Criteria:**
- Given `for product in products key product.id`, when RenderIR JSON is emitted, then `repeat_source` contains `products`, `product`, `Product`, and `product.id`.
- Given WexMIR is planned for `ProductList`, then its keyed list carries iterable/type/binding/key metadata.
- Given WasmPlan is generated, then JSON and Rust `KeyedListSpec` preserve the keyed source metadata.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test for_rendering`
- `cargo test -p wex_compiler --test wex_mir`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
