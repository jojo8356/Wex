# Story 19-2: Opaque DOM Handle Plan

Status: done
Date: 2026-08-06

## Implementation

- Added `DomHandleNeed` to `BindingPlan`.
- Interactive components now declare a compiler-owned opaque root DOM handle:
  - `handle_id`
  - `render_node_id`
  - `browser_surface`
  - `owner`
  - `lifetime`
  - `opaque`
  - `exported`
  - `cleanup_binding`
- `emit_bindings_json` now serializes `dom_handles`.
- `ReportPlan.performance.memory` now includes `dom_handle_policy`.
- Static components keep `dom_handles: 0` and `dom_handle_policy: []`.

## Files

- `crates/wex_compiler/src/bindings/mod.rs`
- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/bindings.rs`
- `crates/wex_compiler/tests/report.rs`
- `crates/wex_compiler/tests/browser_host_adapter.rs`
- `crates/wex_compiler/tests/runtime_adapter.rs`

## Verification

- `cargo fmt`
- `cargo test -p wex_compiler --test bindings --test report`
- `cargo test`

All verification commands passed.

## Design Notes

- This is a metadata and report contract, not a user-facing `ref` syntax.
- The browser still owns actual DOM nodes. Wex now proves the compiler-visible handle is opaque, component-owned, non-exported, and cleaned up through `component.unmount`.
