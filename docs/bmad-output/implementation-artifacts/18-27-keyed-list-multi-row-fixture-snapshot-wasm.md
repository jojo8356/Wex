---
title: '18-27 Keyed List Multi Row Fixture Snapshot Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-27-keyed-list-multi-row-fixture-snapshot-wasm.md'
  - '_bmad-output/benchmark-runs/keyed-list-multi-row-fixture-snapshot-wasm-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** explicit fixture snapshots were limited to one keyed row.

**Approach:** preserve multiple fixture declarations for the same component iterable as ordered snapshot rows through RenderIR, WexMIR, WasmPlan and generated no-arg Wasm descriptor payloads.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-multi-row-fixture-snapshot-wasm-2026-08-06`.

| Field | Value |
|-------|-------|
| Row 1 | `product-42` / `<article>Real Product</article>` |
| Row 2 | `product-43` / `<article>Second Product</article>` |
| Legacy fields | mirror row 1 |
| Generated descriptor payload | two insert operations |
| Browser host inserted rows | two DOM rows |
| JavaScript row substitution | none |
| `cargo fmt --check` | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** Wex can now compile ordered fixture rows into Wasm descriptor metadata, and the browser host receives two keyed insert operations from real generated Wasm. The host still does not compute row data.

**Remaining gap:** rows are still compile-time fixtures. The next story should introduce a Wasm-first runtime component data memory model so props/state can feed this row path without JS owning core behavior.

</frozen-after-approval>

## Code Map

- `fixtures/ProductList.wex` -- two explicit fixture rows.
- `crates/wex_compiler/src/ir/mod.rs` -- `RepeatSnapshotRow` and `RepeatSource.snapshot_rows`.
- `crates/wex_compiler/src/lower/mod.rs` -- ordered multi-fixture lowering.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- `WexMirKeyedListSnapshotRow` propagation.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- `WasmKeyedListSnapshotRow` and generated multi-row no-arg descriptor.
- `crates/wex_compiler/tests/for_rendering.rs`, `wex_mir.rs`, `emit_wasm.rs`, `browser_host_adapter.rs` -- multi-row proof.

## Tasks & Acceptance

**Execution:**
- [x] Add a second `ProductList products` fixture row.
- [x] Add snapshot row structs to RenderIR, WexMIR and WasmPlan.
- [x] Lower all matching fixture rows in source order.
- [x] Generate no-arg Wasm descriptor payload with every row.
- [x] Verify real browser host DOM insertion creates both keyed rows.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given two `ProductList products` fixtures, RenderIR/WexMIR/WasmPlan expose two snapshot rows in order.
- Given generated no-arg Wasm descriptor dispatch, the compact payload contains two insert operations.
- Given browser host dispatches real generated Wasm, DOM contains both keyed rows.
- Given older single-row fields, they still mirror the first snapshot row.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test for_rendering`
- `cargo test -p wex_compiler --test wex_mir`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
