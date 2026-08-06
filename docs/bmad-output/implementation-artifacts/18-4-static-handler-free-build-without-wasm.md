---
title: '18-4 Static Handler-Free Build Without Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-18-4-static-handler-free-build-without-wasm.md'
  - '_bmad-output/benchmark-runs/static-product-list-no-wasm-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** Wex still forced Wasm for a component with no handlers, which made a simple HTML/CSS page heavier than needed.

**Approach:** add a static handler-free build path that keeps compiler audit artifacts but omits runtime delivery artifacts.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/static-product-list-no-wasm-2026-08-06`.

| Field | Value |
|-------|-------|
| Component | `ProductList` |
| HTML bytes | 56 |
| CSS bytes | 0 |
| Wasm bytes | 0 |
| Core JS bytes | 0 |
| Host adapter JS bytes | 0 |
| Patch audit JSON | 315 bytes |
| Compact patch audit JSON | 87 bytes |
| Initial transfer | 56 bytes |
| Initial request count | 1 |
| Deferred interactivity transfer | 0 bytes |
| Deferred interactivity request count | 0 |
| Total application transfer | 56 bytes |
| `verify --strict` | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** handler-free components can now ship as HTML/CSS-only output with zero Wasm and zero JS runtime delivery. Audit artifacts remain available for compiler/runtime planning without becoming page loading cost.

**Tradeoff:** `ProductList` still has dynamic RenderIR nodes because list data comes from props. This story proves the no-handler delivery path; the next runtime story should decide how data-backed list expansion and keyed updates are materialized when state changes exist.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- static empty Wasm plan.
- `crates/wex_compiler/src/wasm_loading/mod.rs` -- static non-required loading manifest.
- `crates/wex_compiler/src/report/mod.rs` -- no Wasm/runtime outputs for handler-free reports.
- `crates/wexc/src/main.rs` -- optional build outputs, strict verify branching, benchmark zero-byte accounting.
- `_bmad-output/benchmark-runs/static-product-list-no-wasm-2026-08-06/benchmark-run.json` -- proof metrics.

## Tasks & Acceptance

**Execution:**
- [x] Build ProductList without Wasm.
- [x] Keep ProductCard interactive path strict.
- [x] Make strict verify understand optional static outputs.
- [x] Make benchmark-run report zero deferred interactivity transfer for static output.
- [x] Archive proof.

**Acceptance Criteria:**
- Given ProductList build, no `.wasm` or `.host.js` is emitted.
- Given static report, `requires_wasm:false`.
- Given static benchmark, JS/Wasm/host/deferred-interactivity bytes are all 0.
- Given full test suite, existing interactive behavior still passes.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wexc --test cli build_command_writes_static_product_list_without_wasm_or_host_adapter`
- `cargo test -p wex_compiler --test report --test wasm_loading`
- `cargo test`
