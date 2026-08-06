# Story 19-4: Runtime Adapter DOM Handle Policy Propagation

Status: done
Date: 2026-08-06

## Implementation

- Added `RuntimeDomHandlePolicy` to compiler-side `RuntimeAdapterPlan`.
- `plan_runtime_adapter` now copies DOM handle policies from `BindingPlan.dom_handles`.
- Audit runtime adapter JSON now emits full `dom_handle_policies` with:
  - handle id;
  - render node id;
  - browser surface;
  - owner;
  - lifetime;
  - opaque/exported flags;
  - cleanup binding.
- Compact runtime adapter JSON now emits `h` entries as `[handle_id, render_node_id]`.
- The full policy remains available in audit runtime JSON, bindings JSON, and report JSON; compact JSON uses schema-level invariants to avoid growing the deferred interactivity payload.
- Added a regression assertion that compact `readiness_contract` is emitted once.

## Files

- `crates/wex_compiler/src/runtime_adapter/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/runtime_adapter.rs`

## Verification

- `cargo fmt`
- `cargo test -p wex_compiler --test runtime_adapter`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo test`

All verification commands passed.

## Benchmark Notes

- The initial full compact policy pushed deferred interactivity above the current `5600` byte budget.
- Instead of raising the budget, compact `h` was reduced to `[handle_id, render_node_id]` while audit/report artifacts retain full policy proof.
- This keeps the runtime adapter policy propagated without weakening loading discipline.
