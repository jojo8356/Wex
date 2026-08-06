---
title: '18-4 Static Handler-Free Build Without Wasm'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/18-3-keyed-list-host-execution-abi.md'
  - '_bmad-output/benchmark-runs/static-product-list-no-wasm-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** `wexc build fixtures/ProductList.wex` failed because the build path forced `plan_wasm`, even when the component had no event handler. That contradicted the Wex product rule: HTML/CSS should compile directly, and Wasm should appear only when a feature truly needs runtime interactivity.

**Approach:** make handler-free components compile through an explicit static runtime path: no `.wasm`, no `.wexload.json`, no runtime adapter JSON, no browser host adapter JS, while still emitting HTML, CSS, bindings audit, patch plan and compact patch audit.

## Boundaries & Constraints

**Always:** keep interactive components strict: handlers still require non-empty Wasm output and strict runtime artifacts. Static handler-free builds must keep core JS at 0 and Wasm bytes at 0.

**Ask First:** generating placeholder Wasm for static components, adding JS host code for handler-free pages, or changing the report schema version.

**Never:** hide a JavaScript dependency in static output; count audit-only patch artifacts as deferred interactivity transfer when no runtime consumes them; weaken ProductCard Wasm gates.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- static empty `WasmPlan` for handler-free WexMIR.
- `crates/wex_compiler/src/wasm_loading/mod.rs` -- static loading manifest values used only inside reports.
- `crates/wex_compiler/src/report/mod.rs` -- optional Wasm/runtime outputs and static feature reporting.
- `crates/wexc/src/main.rs` -- build, verify and benchmark support for optional Wasm/runtime artifacts.
- `crates/wex_compiler/tests/report.rs` -- static ProductList report coverage.
- `crates/wexc/tests/cli.rs` -- build/verify/benchmark coverage for ProductList without Wasm.

## Tasks & Acceptance

**Execution:**
- [x] Let `ProductList` build without calling real Wasm compilation.
- [x] Emit no Wasm, loading manifest, runtime adapter or browser host adapter for handler-free output.
- [x] Preserve bindings and patch audit artifacts.
- [x] Make strict verify accept static handler-free reports while preserving interactive checks.
- [x] Make benchmark-run count absent Wasm/host artifacts as zero transfer.

**Acceptance Criteria:**
- Given `ProductList.wex`, when `wexc build` runs, then output contains HTML/CSS/report/patch artifacts and no `.wasm` or `.host.js`.
- Given the static build report, then `requires_wasm:false`, `wasm_bytes:0`, `js_bytes:0`, and no handler/event-binding feature is declared.
- Given `wexc verify --strict`, then ProductList passes without requiring runtime artifacts.
- Given `benchmark-run`, then ProductList reports 56 bytes initial transfer, 0 JS, 0 Wasm, and 0 deferred interactivity transfer.
- Given ProductCard, then the existing full Wasm/runtime tests still pass.

## Verification

**Commands:**
- `cargo test -p wexc --test cli build_command_writes_static_product_list_without_wasm_or_host_adapter`
- `cargo test -p wex_compiler --test report --test wasm_loading`
- `cargo test`
- `cargo run -q -p wexc -- build --out _bmad-output/benchmark-runs/static-product-list-no-wasm-2026-08-06/dist fixtures/ProductList.wex`
- `cargo run -q -p wexc -- verify --strict _bmad-output/benchmark-runs/static-product-list-no-wasm-2026-08-06/dist`
- `cargo run -q -p wexc -- benchmark-run --out _bmad-output/benchmark-runs/static-product-list-no-wasm-2026-08-06/benchmark-run.json --max-js-bytes 0 --max-host-adapter-js-bytes 0 --max-deferred-interactivity-bytes 0 _bmad-output/benchmark-runs/static-product-list-no-wasm-2026-08-06/dist`
