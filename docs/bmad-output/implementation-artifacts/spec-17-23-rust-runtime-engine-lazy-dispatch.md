---
title: '17-23 Rust Runtime Engine Lazy Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-22-product-runtime-adapter-plan.md'
  - '_bmad-output/benchmark-runs/rust-runtime-engine-lazy-dispatch-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning runtime tests">

## Intent

**Problem:** Wex emitted a product runtime adapter plan, but `wex_runtime_wasm` was still a placeholder crate. There was no Rust runtime lifecycle that could mount a plan, enforce Wasm readiness before dispatch, apply a patch batch, and clean up listeners.

**Approach:** implement a Rust-first runtime engine in `wex_runtime_wasm`. The engine is DOM-independent for this story: browser APIs remain host bindings, while the core lifecycle is pure Rust and testable.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/rust-runtime-engine-lazy-dispatch-2026-08-06`.

| Field | Value |
|-------|-------|
| Runtime crate | `wex_runtime_wasm` |
| Runtime tests | passed |
| Strategy | `rust_wasm_host_adapter` |
| Core JS required | false |
| Readiness contract | `wasm_ready_before_handler_dispatch` |
| Listener event | `click` |
| Dispatch event | `click` |
| Wasm entrypoint | `ProductCard_onClick_n1` |
| Patch host binding | `dom.apply_patch_batch` |
| Cleanup bindings | `component.unmount`, `listener.detach` |

## Interpretation

**Proved:** the runtime lifecycle is no longer only a compiler artifact. A Rust engine now validates a zero-JS-core adapter plan, mounts listeners, ensures Wasm readiness before handler dispatch, applies one patch batch, and runs cleanup.

**Corrected:** the generated runtime adapter now normalizes `onClick` to DOM event `click` for both listener and dispatch bindings.

**Next target:** implement the browser host binding layer that maps this Rust lifecycle to real `EventTarget`, DOM handles and Wasm module instantiation in the browser.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- Rust runtime engine, plan structs, lifecycle validation.
- `crates/wex_runtime_wasm/tests/runtime_engine.rs` -- mount, dispatch, cleanup and zero-JS-core rejection coverage.
- `crates/wex_compiler/src/runtime_adapter/mod.rs` -- normalized dispatch event generation.
- `crates/wex_compiler/tests/runtime_adapter.rs` -- adapter JSON/lifecycle coverage.
- `_bmad-output/benchmark-runs/rust-runtime-engine-lazy-dispatch-2026-08-06/summary.json` -- archived proof.

## Tasks & Acceptance

**Execution:**
- [x] Replace placeholder runtime crate with Rust runtime lifecycle primitives.
- [x] Validate zero-JS-core runtime plans.
- [x] Ensure Wasm readiness before dispatch.
- [x] Apply one patch batch per handler dispatch.
- [x] Run cleanup bindings on unmount.
- [x] Normalize generated dispatch event from `onClick` to `click`.
- [x] Archive runtime proof.

**Acceptance Criteria:**
- Given a ProductCard-like runtime plan, when the engine mounts it, then listeners are attached and Wasm is not ready yet.
- Given a click event, when dispatch runs, then Wasm becomes ready before handler dispatch and one patch batch is applied.
- Given unmount, when cleanup runs, then listeners are detached and cleanup bindings are counted.
- Given a runtime plan requiring core JS, when validated, then it is rejected.
- Given generated `runtime-adapter`, when inspected, then listener and dispatch both use DOM event `click`.

## Verification

**Commands:**
- `cargo test -p wex_runtime_wasm`
- `cargo test -p wex_compiler --test runtime_adapter`
- `wexc inspect --emit runtime-adapter fixtures/ProductCard.wex`

