---
title: '18-24 Keyed List Template HTML Snapshot Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-23-keyed-list-wex-source-metadata-ir-wasm.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** keyed list no-arg descriptors used preserved Wex source metadata, but the generated snapshot row still did not use the repeated body HTML template from Wex render semantics.

**Approach:** derive `template_html` during HIR -> RenderIR lowering from the repeated body. Propagate it through RenderIR, WexMIR, WasmPlan, and generated Rust `KeyedListSpec`, then use it as the no-arg descriptor snapshot HTML.

## Boundaries & Constraints

**Always:** keep template derivation compiler-owned; preserve existing keyed DOM ABI; keep descriptor memory in Rust/Wasm; keep host JS as bridge only.

**Ask First:** changing Wex `for` syntax or moving template rendering into JavaScript.

**Never:** hardcode a generic `<article>Product</article>` snapshot when a real repeated template exists.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/lower/mod.rs` -- derives repeated body `template_html` from RenderNode semantics.
- `crates/wex_compiler/src/ir/mod.rs` -- `RepeatSource.template_html` and JSON emission.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- keyed list `template_html` propagation.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- WasmPlan/generator uses `template_html` for no-arg descriptor rows.
- `crates/wex_compiler/tests/for_rendering.rs`, `wex_mir.rs`, `emit_wasm.rs`, `browser_host_adapter.rs` -- proof coverage.

## Tasks & Acceptance

**Execution:**
- [x] Derive repeated body HTML template from Wex render semantics.
- [x] Propagate `template_html` through RenderIR, WexMIR and WasmPlan.
- [x] Generate no-arg Wasm descriptor payload using the real repeated template.
- [x] Prove browser host real generated Wasm DOM path with template HTML.
- [x] Archive verification outputs and mark story done.

**Acceptance Criteria:**
- Given `ProductList`, RenderIR and WexMIR expose `<article>{{product.name}}</article>` as keyed template HTML.
- Given WasmPlan/generate Rust, `KeyedListSpec` contains the template HTML and no-arg descriptor payload uses it.
- Given browser host dispatches the generated no-arg Wasm export, DOM insertion uses the repeated template HTML.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test for_rendering`
- `cargo test -p wex_compiler --test wex_mir`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
