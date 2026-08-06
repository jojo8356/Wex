---
title: '18-31 Runtime Row Input Binding Plan'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-31-runtime-row-input-binding-plan.md'
  - '_bmad-output/benchmark-runs/runtime-row-input-binding-plan-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** browser host row-input dispatch worked, but tests still passed row payloads manually.

**Approach:** put an opaque `row_input_payload` on keyed-list patch plans, then let runtime adapter planning generate a `descriptor_from_rows` dispatch binding from handler + keyed-list metadata.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/runtime-row-input-binding-plan-2026-08-06`.

| Field | Value |
|-------|-------|
| Patch field | `KeyedListPatchPlan.row_input_payload` |
| Runtime entrypoint | `Inventory_onClick_n1_keyed_list_n4_descriptor_from_rows` |
| Runtime payload | compiler-generated from snapshot rows |
| Compact runtime owner | runtime adapter metadata |
| Browser host inserted rows | `product-42`, `product-43` |
| JavaScript row parsing | none |
| `cargo fmt --check` | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** row-input dispatch metadata now comes from compiler-generated plans instead of test-only manual runtime bindings. The browser host consumes the planned compact runtime entry and still only transports opaque bytes into Wasm memory.

**Remaining gap:** the row-input payload is still derived from compiled snapshot rows. The next story should make source-level component data declarations or typed prop/state metadata feed the same plan field.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/patch_plan/mod.rs` -- `row_input_payload` generation from WexMIR snapshot rows.
- `crates/wex_compiler/src/runtime_adapter/mod.rs` -- generated `descriptor_from_rows` dispatch binding and payload emission.
- `crates/wex_compiler/tests/runtime_adapter.rs` -- runtime JSON and compact metadata proof.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- real generated Wasm proof consuming planned compact runtime metadata.
- `_bmad-output/benchmark-runs/runtime-row-input-binding-plan-2026-08-06/summary.json` -- verification summary.

## Tasks & Acceptance

**Execution:**
- [x] Add opaque row-input payload to keyed-list patch planning.
- [x] Emit row-input payload in runtime adapter JSON and compact dispatch bindings.
- [x] Generate descriptor-from-rows runtime dispatch binding from handler + keyed-list metadata.
- [x] Verify browser host consumes planned metadata with real generated Wasm.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given WexMIR keyed snapshot rows, patch/runtime plans expose an opaque row-input payload.
- Given a handler and keyed list exist, runtime compact JSON includes `descriptor_from_rows` with row payload.
- Given browser host loads that planned compact runtime, it inserts runtime rows via real generated Wasm.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test runtime_adapter`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
