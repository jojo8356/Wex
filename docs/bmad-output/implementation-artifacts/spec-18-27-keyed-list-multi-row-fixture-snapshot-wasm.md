---
title: '18-27 Keyed List Multi Row Fixture Snapshot Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-26-keyed-list-explicit-fixture-snapshot-wasm.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** explicit fixtures can now drive keyed-list Wasm descriptor snapshots, but the compiler still carries only one snapshot row through RenderIR, WexMIR and WasmPlan.

**Approach:** allow repeated fixture declarations for the same component iterable and compile them into ordered snapshot rows. Keep legacy `snapshot_key` and `snapshot_html` as the first row for compatibility, but make generated no-arg Wasm descriptors emit every fixture row.

## Boundaries & Constraints

**Always:** keep row substitution compiler-owned and Wex-source-owned; preserve existing single-row fields for older tests/consumers; keep JavaScript host logic limited to descriptor dispatch and DOM insertion.

**Ask First:** changing fixture syntax to array literals, adding runtime prop hydration, or changing compact keyed-list payload op format.

**Never:** let JS compute row data, remove the no-fixture sample fallback, or make multi-row fixtures require a JS runtime.

</frozen-after-approval>

## Code Map

- `fixtures/ProductList.wex` -- ordered multi-row fixture source.
- `crates/wex_compiler/src/ir/mod.rs` -- RenderIR snapshot row list plus compatibility first-row fields.
- `crates/wex_compiler/src/lower/mod.rs` -- collect all matching fixtures and produce ordered rows.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- WexMIR snapshot row propagation.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- WasmPlan snapshot rows and generated no-arg descriptor array.
- `crates/wex_compiler/tests/*` -- RenderIR/WexMIR/Wasm/browser host multi-row proof.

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
