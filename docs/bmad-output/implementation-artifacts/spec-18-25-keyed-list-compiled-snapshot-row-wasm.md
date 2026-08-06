---
title: '18-25 Keyed List Compiled Snapshot Row Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-24-keyed-list-template-html-snapshot-wasm.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** generated no-arg descriptor snapshots used the real repeated template, but still inserted placeholder binding syntax (`{{product.name}}`) and a representative key.

**Approach:** derive a compiled snapshot row during lowering. For `for product in products key product.id`, the compiler emits `snapshot_key = "product-1"` and substitutes `{{product.name}}` to produce `snapshot_html = "<article>Name</article>"`. These values propagate through RenderIR, WexMIR, WasmPlan and generated Rust.

## Boundaries & Constraints

**Always:** keep snapshot derivation compiler-owned; keep the browser host free of data substitution logic; preserve the Wasm descriptor ABI.

**Ask First:** adding public Wex syntax for fixtures/state or changing keyed diff payload format.

**Never:** let JavaScript compute row values for the compiled no-arg path.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/lower/mod.rs` -- derives `snapshot_key` and substitutes template bindings into `snapshot_html`.
- `crates/wex_compiler/src/ir/mod.rs` -- `RepeatSource.snapshot_key` and `snapshot_html`.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- keyed snapshot row propagation.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated `KeyedListSpec` and no-arg descriptor row use compiled snapshot values.
- `crates/wex_compiler/tests/for_rendering.rs`, `wex_mir.rs`, `emit_wasm.rs`, `browser_host_adapter.rs` -- propagation and real Wasm DOM proof.

## Tasks & Acceptance

**Execution:**
- [x] Derive keyed snapshot row key from the stable key expression.
- [x] Substitute template bindings into snapshot HTML during compiler lowering.
- [x] Propagate snapshot row through WexMIR and WasmPlan.
- [x] Generate no-arg Wasm descriptor payload with compiled snapshot row.
- [x] Archive verification outputs and mark story done.

**Acceptance Criteria:**
- Given `ProductList`, RenderIR and WexMIR expose `snapshot_key = "product-1"` and `snapshot_html = "<article>Name</article>"`.
- Given generated Rust, `KeyedListSpec` contains the compiled snapshot row and the no-arg descriptor payload uses it.
- Given browser host dispatches real generated Wasm, DOM insertion uses key `product-1` and HTML `Name`.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test for_rendering`
- `cargo test -p wex_compiler --test wex_mir`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
