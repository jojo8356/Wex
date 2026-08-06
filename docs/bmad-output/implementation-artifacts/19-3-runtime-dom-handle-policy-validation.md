# Story 19-3: Runtime DOM Handle Policy Validation

Status: done
Date: 2026-08-06

## Implementation

- Added `RuntimeDomHandlePolicy` to `wex_runtime_wasm::RuntimeAdapterPlan`.
- Runtime validation now rejects:
  - interactive plans without DOM handle policy;
  - non-`Element` DOM handle surfaces;
  - non-`ComponentInstance` owners;
  - non-`component` lifetimes;
  - non-opaque handles;
  - exported handles;
  - handles whose cleanup binding does not release the handle render node.
- `RuntimeMemoryTable` now counts declared DOM handle policies instead of inferring handles from listeners and cleanup bindings.
- Runtime memory stats now align with `BindingPlan.dom_handles` and `report.performance.memory.dom_handle_policy`: `ProductCard` owns one root handle.

## Files

- `crates/wex_runtime_wasm/src/lib.rs`
- `crates/wex_runtime_wasm/tests/runtime_engine.rs`
- `crates/wex_runtime_wasm/tests/runtime_host.rs`
- `crates/wex_compiler/tests/emit_wasm.rs`

## Verification

- `cargo fmt`
- `cargo test -p wex_runtime_wasm`
- `cargo test`

All verification commands passed.

## Design Notes

- This keeps real DOM nodes in the browser host. Rust/Wasm owns the policy and lifecycle obligations, not browser object pointers.
- The runtime table now proves the same invariant as the compiler report: opaque, non-exported, component-owned handles released through `component.unmount`.
