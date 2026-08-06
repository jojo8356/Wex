---
title: '17-26 Browser Host Adapter Artifact'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-25-browser-host-import-abi.md'
  - '_bmad-output/planning-artifacts/research/technical-wasm-dom-host-abi-research-2026-08-06.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Wex had a Rust host ABI, but `wexc build` did not emit a browser adapter artifact. That meant the browser bridge was still implicit and could escape report/verify discipline.

**Approach:** generate `ProductCard.host.js` as a declared browser host adapter artifact, expose it in `report.outputs`, copy it into benchmark harnesses, make `inspect --emit browser-host-adapter` auditable, and require it during `verify --strict`.

## Boundaries & Constraints

**Always:** the adapter is outside `core.js_dependency`; it must declare `core_js_required: false`, `wex.browser-host-adapter.v1`, host module `wex_browser_host`, and the six MVP host imports.

**Ask First:** adding framework code, adding application logic to the adapter, or adopting `wasm-bindgen` as core contract.

**Never:** no React/Vue/Svelte hydration markers, no hidden application JS, no handler source strings.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- plan and JS emitter for the browser host adapter.
- `crates/wex_compiler/src/report/mod.rs` -- `outputs.browser_host_adapter`.
- `crates/wexc/src/main.rs` -- build, inspect, verify strict and benchmark harness integration.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- compiler-level adapter contract tests.
- `crates/wexc/tests/cli.rs` -- build/inspect/verify/harness contract tests.

## Tasks & Acceptance

**Execution:**
- [x] Emit `ProductCard.host.js` from `wexc build`.
- [x] Add `outputs.browser_host_adapter` to `report.json`.
- [x] Add `inspect --emit browser-host-adapter`.
- [x] Copy and include host adapter in benchmark harness.
- [x] Make `verify --strict` fail if the adapter is missing or lacks required markers.
- [x] Archive build, verify and test evidence.

**Acceptance Criteria:**
- Given ProductCard is built, when dist is inspected, then `ProductCard.host.js` exists.
- Given `report.json`, when inspected, then `outputs.browser_host_adapter` references `ProductCard.host.js`.
- Given strict verify, when the host adapter is missing, then verification fails.
- Given benchmark harness generation, when `index.html` is inspected, then the adapter is included as declared host adapter.
- Given adapter source, when inspected, then it declares six u32-only host imports and no core JS requirement.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test browser_host_adapter --test report`
- `cargo test -p wexc --test cli`
- `wexc build --out _bmad-output/benchmark-runs/browser-host-adapter-artifact-2026-08-06/dist fixtures/ProductCard.wex`
- `wexc verify --strict _bmad-output/benchmark-runs/browser-host-adapter-artifact-2026-08-06/dist`

