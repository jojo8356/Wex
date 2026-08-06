---
title: '18-13 Generated Transport Runtime Host Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-13-generated-transport-runtime-host-dispatch.md'
  - '_bmad-output/benchmark-runs/generated-transport-runtime-host-dispatch-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** generated keyed-list transport and runtime host dispatch existed separately, but callers still had to manually wire them together.

**Approach:** generate per-handler `*_dispatch_to_host` wrappers that compute transport, call `RuntimeEngine::dispatch_keyed_list_patch_with_host`, and advance state only after host dispatch success.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/generated-transport-runtime-host-dispatch-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | generated Rust + `wex_runtime_wasm` |
| Core JS required | false |
| Generated wrapper | `*_dispatch_to_host` |
| Runtime bridge | `RuntimeEngine::dispatch_keyed_list_patch_with_host` |
| State update rule | after runtime host success only |
| Diff/runtime error behavior | state unchanged |
| ProductCard keyed host dispatch code | absent |
| `cargo test -p wex_compiler --test emit_wasm` | 10 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** the generated Rust path now carries keyed-list changes from stateful snapshots into the runtime host boundary. The fake host test receives the exact compact payload, and failures do not corrupt generated keyed state.

**Tradeoff:** this is still a generated Rust API exercised in tests. The remaining browser-level work is to expose/pass the generated runtime state through the actual browser host adapter and run a real browser keyed-list interaction.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- host dispatch metadata and generated bridge wrappers.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated crate fake host tests for success, runtime error and diff error.
- `crates/wexc/tests/snapshots/inspect-productcard.wasm-plan.json` -- updated handler `render_node_id` inspect snapshot.
- `_bmad-output/benchmark-runs/generated-transport-runtime-host-dispatch-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add host dispatch entrypoint metadata to keyed-list WasmPlan.
- [x] Generate `KeyedListRuntimeDispatchError`.
- [x] Generate per-handler `*_dispatch_to_host` wrappers.
- [x] Run generated wrapper against fake `RuntimeHost` success and runtime error paths.
- [x] Verify duplicate-key diff error does not call host or mutate state.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given matching runtime keyed binding, generated `*_dispatch_to_host` sends the exact compact payload to host and advances state.
- Given runtime keyed binding is missing, generated state remains unchanged and a runtime error is returned.
- Given duplicate-key snapshot, no host call occurs and generated state remains unchanged.
- Given ProductCard, generated source remains free of keyed host dispatch code.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wexc --test cli inspect_command_matches_compact_golden_snapshots`
- `cargo test`
