---
title: '18-17 Browser Host Dispatches Wasm Handler Exports'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-16-browser-loader-exposes-wasm-exports-to-host-adapter.md'
  - '_bmad-output/implementation-artifacts/18-15-browser-host-wasm-memory-keyed-payload-decoding.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the browser host adapter receives Wasm exports, but `handler_dispatch` is still a stub returning `true`. Browser events therefore do not actually call generated Wasm handler exports.

**Approach:** resolve dispatch entrypoint ids through the compact runtime `d` table and invoke `wasmExports[wasm_entrypoint]` when present. Keep missing exports as a false return so the host does not pretend an interaction ran.

## Boundaries & Constraints

**Always:** keep `core_js_required: false`; use the existing compact runtime adapter table; keep direct host adapter tests executable in Node; keep handler invocation behind `handler_dispatch`.

**Ask First:** changing generated Rust handler export names, changing runtime compact `d` shape, or adding framework/runtime JavaScript.

**Never:** leave `handler_dispatch` as unconditional success, eval an entrypoint name, duplicate runtime dispatch tables, or throw on missing exports during normal host checks.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Valid dispatch | `runtime.d[0][2]` names a function in `wasmExports` | `handler_dispatch(0)` calls the export once and returns true | no error |
| Missing export | dispatch entrypoint exists but `wasmExports[name]` is absent | returns false and does not throw | no DOM mutation implied by dispatch |
| Audit runtime shape | runtime uses `dispatch_bindings` objects | resolves `.wasm_entrypoint` and calls matching export | returns false if binding missing |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- generated compact browser host adapter dispatch logic.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node tests for host adapter dispatch and keyed DOM behavior.
- `_bmad-output/benchmark-runs/browser-host-dispatches-wasm-handler-exports-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/browser_host_adapter.rs` -- store `wasmExports` during init and implement `handler_dispatch(entrypoint_id)` -- make browser events call real Wasm exports.
- [x] `crates/wex_compiler/tests/browser_host_adapter.rs` -- add Node assertions for successful export call and missing-export false return -- prove dispatch semantics.
- [x] BMAD artifacts -- archive verification outputs, size metrics and mark story done -- keep traceability.

**Acceptance Criteria:**
- Given runtime compact `d` and matching `wasmExports`, when `handler_dispatch(0)` runs, then the named export is called and the function returns true.
- Given runtime compact `d` but no matching export, when `handler_dispatch(0)` runs, then it returns false without throwing.
- Given full workspace tests and benchmark budgets, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test browser_host_adapter` -- expected: dispatch and DOM tests pass.
- `cargo test` -- expected: full workspace stays green.
