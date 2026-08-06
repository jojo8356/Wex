---
title: '18-13 Generated Transport Runtime Host Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-12-generated-handler-keyed-list-state-dispatch.md'
  - '_bmad-output/implementation-artifacts/18-10-keyed-list-runtime-payload-host-transport.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** generated Rust can produce keyed-list transports and the runtime can send payloads to the host, but no generated function connects those two pieces. The caller still has to manually wire the generated transport into `RuntimeEngine::dispatch_keyed_list_patch_with_host`.

**Approach:** generate per-handler keyed-list `*_dispatch_to_host` wrappers. The wrapper must compute transport from current/next snapshots, call the runtime host dispatch with the exact payload, then advance state only after the runtime dispatch succeeds.

## Boundaries & Constraints

**Always:** keep the bridge in generated Rust; keep DOM mutation behind `RuntimeHost`; preserve no ProductCard keyed-state code; leave state unchanged on diff or runtime errors.

**Ask First:** adding JS application logic, changing compact payload shape, or bypassing `RuntimeEngine`.

**Never:** update generated keyed state before host dispatch success, silently swallow runtime errors, or require static ProductList to ship Wasm.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Successful host dispatch | current rows, next rows, runtime plan with matching keyed binding | host receives exact compact payload and state advances to next | no error |
| Runtime rejects target | current rows, next rows, runtime plan missing keyed binding | no state advance | returns runtime dispatch error |
| Diff rejects snapshot | duplicate keys in next snapshot | no host call and no state advance | returns diff error |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated runtime-host dispatch wrapper and WasmPlan metadata.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated crate test with fake runtime host.
- `_bmad-output/benchmark-runs/generated-transport-runtime-host-dispatch-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- add host dispatch entrypoint metadata to keyed-list WasmPlan -- make the full bridge inspectable.
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- generate `KeyedListRuntimeDispatchError` and per-handler `*_dispatch_to_host` wrappers -- connect generated transport to runtime host.
- [x] `crates/wex_compiler/tests/emit_wasm.rs` -- run generated wrapper against fake `RuntimeHost` for success and runtime error -- prove state mutation order.
- [x] BMAD artifacts -- archive verification and mark story done -- keep traceability.

**Acceptance Criteria:**
- Given matching runtime keyed binding, generated `*_dispatch_to_host` sends the exact compact payload to host and advances state.
- Given runtime keyed binding is missing, generated state remains unchanged and a runtime error is returned.
- Given duplicate-key snapshot, no host call occurs and generated state remains unchanged.
- Given ProductCard, generated source remains free of keyed host dispatch code.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test emit_wasm` -- expected: generated host dispatch tests pass.
- `cargo test` -- expected: full workspace stays green.
