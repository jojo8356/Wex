---
title: '18-24 Keyed List Template HTML Snapshot Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-24-keyed-list-template-html-snapshot-wasm.md'
  - '_bmad-output/benchmark-runs/keyed-list-template-html-snapshot-wasm-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** the no-arg descriptor row was derived from metadata, but not yet from the real repeated body HTML template.

**Approach:** add compiler-derived `template_html` for keyed repeats and use it in generated Rust no-arg descriptor snapshots.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-template-html-snapshot-wasm-2026-08-06`.

| Field | Value |
|-------|-------|
| Repeated Wex body | `article() { text(product.name) }` |
| Derived template HTML | `<article>{{product.name}}</article>` |
| Keyed item binding | `product` |
| Key expr | `product.id` |
| Generated no-arg row key | `product-generated` |
| Generated no-arg row HTML | `<article>{{product.name}}</article>` |
| Real generated Wasm DOM proof | passes |
| `cargo test` | pass |

## Interpretation

**Proved:** generated keyed-list no-arg descriptor payloads now use the Wex repeated template HTML, not a generic fixture. The browser host proof instantiates real generated Wasm and inserts the derived template into the DOM.

**Remaining gap:** the row key/value are still representative compile-time data. The next story should introduce actual component state/list sample data or runtime state access for keyed snapshots.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/lower/mod.rs` -- snapshot template rendering helper.
- `crates/wex_compiler/src/ir/mod.rs` -- `RepeatSource.template_html`.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- WexMIR keyed template propagation.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated `KeyedListSpec.template_html` and snapshot HTML use.
- `_bmad-output/benchmark-runs/keyed-list-template-html-snapshot-wasm-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Derive template HTML from Wex repeated body.
- [x] Propagate template HTML through compiler IR layers.
- [x] Use template HTML in generated no-arg descriptor payload.
- [x] Verify real generated Wasm browser host DOM path.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given ProductList, compiler artifacts preserve the real repeated template HTML.
- Given generated Wasm no-arg descriptor dispatch, DOM insertion uses that template HTML.
- Given full tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test for_rendering`
- `cargo test -p wex_compiler --test wex_mir`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
