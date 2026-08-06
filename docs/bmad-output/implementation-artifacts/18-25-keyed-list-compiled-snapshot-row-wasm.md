---
title: '18-25 Keyed List Compiled Snapshot Row Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-25-keyed-list-compiled-snapshot-row-wasm.md'
  - '_bmad-output/benchmark-runs/keyed-list-compiled-snapshot-row-wasm-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** template HTML was preserved, but row data still behaved like a placeholder.

**Approach:** add compiler-derived snapshot row metadata and make the generated no-arg Wasm descriptor use it directly.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-compiled-snapshot-row-wasm-2026-08-06`.

| Field | Value |
|-------|-------|
| Key expr | `product.id` |
| Snapshot key | `product-1` |
| Template HTML | `<article>{{product.name}}</article>` |
| Snapshot HTML | `<article>Name</article>` |
| Generated no-arg descriptor payload | uses compiled row |
| Browser host data substitution | none |
| Real generated Wasm DOM proof | passes |
| `cargo test` | pass |

## Interpretation

**Proved:** the no-arg descriptor path no longer inserts unresolved Wex placeholders. The row key and row HTML are compiled into Rust/Wasm metadata, then passed through Wasm memory to the browser host for keyed DOM insertion.

**Remaining gap:** the snapshot row is still a compiler-generated sample row. The next story should connect descriptor snapshots to real component props/state or introduce explicit Wex fixture/state declarations.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/lower/mod.rs` -- snapshot row derivation and placeholder substitution.
- `crates/wex_compiler/src/ir/mod.rs` -- snapshot row fields in `RepeatSource`.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- WexMIR snapshot row fields.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated Rust snapshot row fields and no-arg descriptor payload.
- `_bmad-output/benchmark-runs/keyed-list-compiled-snapshot-row-wasm-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add compiled snapshot row metadata.
- [x] Use compiled row in generated no-arg descriptor payload.
- [x] Verify browser host real Wasm DOM path.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given ProductList, compiled snapshot row is present in RenderIR/WexMIR/WasmPlan.
- Given generated Wasm no-arg descriptor dispatch, DOM insertion uses the compiled snapshot row.
- Given full tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test for_rendering`
- `cargo test -p wex_compiler --test wex_mir`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
