---
title: '18-5 Keyed Repeat HTML Template Boundary'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/18-4-static-handler-free-build-without-wasm.md'
  - '_bmad-output/benchmark-runs/keyed-repeat-html-template-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** `RenderNodeKind::Repeated` was emitted as a transparent fragment. The HTML output kept the repeated body, but lost the DOM boundary that says “this is a keyed list”, making later keyed patch execution harder to connect to real HTML.

**Approach:** emit handler-free keyed repeats as native `<template>` boundaries with stable Wex attributes: `data-wex-node-id`, `data-wex-repeat="keyed"` and `data-wex-key-type="<Type>"`. This keeps output JS-free and Wasm-free while preserving a DOM anchor for future runtime expansion.

## Boundaries & Constraints

**Always:** keep HTML native; keep ProductList zero JS and zero Wasm; preserve child HTML under the template; expose the key type in both HTML and HTML plan JSON.

**Ask First:** adding runtime expansion, adding script tags, adding framework hydration, or changing the RenderIR keyed-list contract.

**Never:** render keyed repeats as anonymous fragments; make ProductList require a browser host adapter; remove existing `data-wex-node-id` handles from children.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_html/mod.rs` -- `HtmlNodeKind::RepeatedTemplate` and HTML/JSON emission.
- `crates/wex_compiler/tests/emit_html.rs` -- ProductList template-boundary coverage.
- `_bmad-output/benchmark-runs/keyed-repeat-html-template-2026-08-06/summary.json` -- zero JS/Wasm proof.

## Tasks & Acceptance

**Execution:**
- [x] Add a first-class HTML plan node for keyed repeated templates.
- [x] Emit `<template>` with Wex repeat and key type metadata.
- [x] Keep child body HTML under the template.
- [x] Keep ProductList static build without Wasm or host adapter.
- [x] Archive build, strict verify, benchmark and full tests.

**Acceptance Criteria:**
- Given `ProductList.wex`, when HTML is emitted, then it contains `<template data-wex-repeat="keyed" data-wex-key-type="ProductId">`.
- Given HTML plan JSON, then it contains `kind:"repeated_template"` and `key_type:"ProductId"`.
- Given ProductList benchmark, then JS bytes, Wasm bytes and host adapter JS bytes are all 0.
- Given full test suite, ProductCard interactive behavior still passes.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test emit_html`
- `cargo test`
- `cargo run -q -p wexc -- build --out _bmad-output/benchmark-runs/keyed-repeat-html-template-2026-08-06/dist fixtures/ProductList.wex`
- `cargo run -q -p wexc -- verify --strict _bmad-output/benchmark-runs/keyed-repeat-html-template-2026-08-06/dist`
- `cargo run -q -p wexc -- benchmark-run --out _bmad-output/benchmark-runs/keyed-repeat-html-template-2026-08-06/benchmark-run.json --max-js-bytes 0 --max-host-adapter-js-bytes 0 --max-deferred-interactivity-bytes 0 _bmad-output/benchmark-runs/keyed-repeat-html-template-2026-08-06/dist`
