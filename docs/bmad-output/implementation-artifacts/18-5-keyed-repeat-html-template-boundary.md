---
title: '18-5 Keyed Repeat HTML Template Boundary'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-18-5-keyed-repeat-html-template-boundary.md'
  - '_bmad-output/benchmark-runs/keyed-repeat-html-template-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** keyed repeats were present in RenderIR/WexMIR but were invisible as a stable HTML boundary.

**Approach:** emit keyed repeat HTML as a native `<template>` boundary carrying Wex metadata, without adding JS, Wasm or host adapter delivery.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-repeat-html-template-2026-08-06`.

| Field | Value |
|-------|-------|
| HTML boundary | `<template>` |
| Repeat marker | `data-wex-repeat="keyed"` |
| Key type marker | `data-wex-key-type="ProductId"` |
| HTML bytes | 152 |
| Wasm bytes | 0 |
| Core JS bytes | 0 |
| Host adapter JS bytes | 0 |
| Initial transfer | 152 bytes |
| Deferred interactivity transfer | 0 bytes |
| Total application transfer | 152 bytes |
| Strict verify | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** ProductList now emits a real, native, inspectable DOM boundary for keyed list rendering while preserving the Wex goal of no JS/Wasm cost when there is no interactive runtime.

**Tradeoff:** `<template>` provides a safe inert boundary for runtime expansion; it does not yet instantiate list rows from actual data. That belongs to the next state/data materialization story.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_html/mod.rs` -- repeated template emission.
- `crates/wex_compiler/tests/emit_html.rs` -- HTML and JSON contract tests.
- `_bmad-output/benchmark-runs/keyed-repeat-html-template-2026-08-06/benchmark-run.json` -- metrics.

## Tasks & Acceptance

**Execution:**
- [x] Add repeated template HTML plan node.
- [x] Emit keyed metadata.
- [x] Test HTML and HTML plan JSON.
- [x] Verify ProductList remains zero JS/Wasm.
- [x] Preserve full test suite.

**Acceptance Criteria:**
- Given ProductList output, keyed repeat metadata exists in HTML.
- Given benchmark metrics, JS/Wasm/host adapter remain zero.
- Given full tests, existing behavior is preserved.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test emit_html`
- `cargo test`
