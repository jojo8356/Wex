---
title: '18-23 Keyed List Wex Source Metadata IR Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-23-keyed-list-wex-source-metadata-ir-wasm.md'
  - '_bmad-output/benchmark-runs/keyed-list-wex-source-metadata-ir-wasm-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** generated no-arg snapshots were still too disconnected from Wex source structure. The compiler needed to preserve the actual keyed `for` source metadata before deriving real component snapshots.

**Approach:** add `RepeatSource` to RenderIR, propagate it into WexMIR keyed lists, copy it into Wasm keyed list plans, and emit it into generated Rust `KeyedListSpec`.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-wex-source-metadata-ir-wasm-2026-08-06`.

| Field | Value |
|-------|-------|
| Wex source pattern | `for product in products key product.id` |
| Iterable | `products` |
| Iterable type | `Array<Product>` |
| Item binding | `product` |
| Item type | `Product` |
| Key expr | `product.id` |
| Key type | `ProductId` |
| Generated Rust spec | includes iterable/binding/item/key metadata |
| Real no-arg Wasm DOM proof | still passes |
| `cargo test` | 63 passed plus doc-tests |

## Interpretation

**Proved:** the compiler no longer loses the keyed `for` source model before Wasm generation. This creates the data path needed to replace proof snapshots with real component-derived snapshots in the next story.

**Remaining gap:** the no-arg descriptor snapshot is still generated as a minimal representative row, now based on preserved Wex metadata. The next story should derive snapshot rows from actual render template/data binding semantics.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/ir/mod.rs` -- `RepeatSource` and JSON.
- `crates/wex_compiler/src/lower/mod.rs` -- repeated node source metadata extraction.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- WexMIR keyed source metadata.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- WasmPlan and generated `KeyedListSpec` metadata.
- `_bmad-output/benchmark-runs/keyed-list-wex-source-metadata-ir-wasm-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Preserve keyed `for` source metadata in RenderIR.
- [x] Preserve keyed `for` source metadata in WexMIR.
- [x] Preserve keyed `for` source metadata in WasmPlan and generated Rust.
- [x] Verify no-regression on generated Wasm no-arg DOM path.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given ProductList, RenderIR/WexMIR/WasmPlan all expose keyed source metadata.
- Given generated Rust, `KeyedListSpec` contains iterable, item binding, item type and key expression.
- Given the existing no-arg browser Wasm proof, DOM patching still succeeds.
- Given full tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test for_rendering`
- `cargo test -p wex_compiler --test wex_mir`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
