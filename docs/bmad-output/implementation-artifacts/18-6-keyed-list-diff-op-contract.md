---
title: '18-6 Keyed List Diff Op Contract'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-18-6-keyed-list-diff-op-contract.md'
  - '_bmad-output/benchmark-runs/keyed-list-diff-op-contract-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** Wex had a keyed list strategy but no concrete operation vocabulary for runtime list diffs.

**Approach:** make `insert/delete/move/update` first-class in PatchPlan and RuntimeAdapterPlan, with compact encodings ready for runtime consumption.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-diff-op-contract-2026-08-06`.

| Field | Value |
|-------|-------|
| Strategy | `stable_keyed_dom_patch` |
| Host binding | `dom.apply_keyed_list_patch` |
| Key type | `ProductId` |
| Audit ops | `insert`, `delete`, `move`, `update` |
| Compact ops | `i`, `d`, `m`, `u` |
| Compact fields | `k`, `t`, `h` |
| HTML bytes | 152 |
| Patch audit JSON | 604 bytes |
| Patch compact JSON | 153 bytes |
| Wasm bytes | 0 |
| Core JS bytes | 0 |
| Host adapter JS bytes | 0 |
| Initial transfer | 152 bytes |
| Deferred interactivity transfer | 0 bytes |
| `cargo test` | pass |

## Interpretation

**Proved:** the compiler now emits a stable, machine-readable keyed diff operation contract without adding JS/Wasm delivery cost to handler-free output.

**Tradeoff:** this still does not execute reorder/insert/delete in the browser. The next story should implement the host/runtime application of these operations against the `<template data-wex-repeat="keyed">` boundary.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/patch_plan/mod.rs` -- keyed diff op model and compact encoding.
- `crates/wex_compiler/src/runtime_adapter/mod.rs` -- runtime adapter diff op propagation.
- `crates/wex_compiler/tests/patch_plan.rs` -- patch contract coverage.
- `crates/wex_compiler/tests/runtime_adapter.rs` -- runtime adapter coverage.

## Tasks & Acceptance

**Execution:**
- [x] Add keyed diff op model.
- [x] Emit audit JSON and compact JSON.
- [x] Propagate runtime adapter ops.
- [x] Verify ProductList build/strict/benchmark.
- [x] Run full tests.

**Acceptance Criteria:**
- Given ProductList patch artifacts, all four keyed ops are visible.
- Given ProductList benchmark, JS/Wasm/host adapter remain 0.
- Given full tests, no regression.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test patch_plan --test runtime_adapter`
- `cargo test`
