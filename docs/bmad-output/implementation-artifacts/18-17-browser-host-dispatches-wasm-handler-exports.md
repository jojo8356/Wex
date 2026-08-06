---
title: '18-17 Browser Host Dispatches Wasm Handler Exports'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-17-browser-host-dispatches-wasm-handler-exports.md'
  - '_bmad-output/benchmark-runs/browser-host-dispatches-wasm-handler-exports-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** `handler_dispatch` was still a browser host stub even after the loader exposed Wasm exports.

**Approach:** resolve dispatch entrypoint ids through compact runtime `d` or audit `dispatch_bindings`, then call the named function on `wasmExports`.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-host-dispatches-wasm-handler-exports-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | browser host adapter -> Wasm export function |
| Core JS required | false |
| Application JS bytes | 0 |
| Host adapter JS bytes | 4115 / 4200 |
| Deferred interactivity transfer | 4669 / 4700 bytes |
| Dispatch table | compact `runtime.d` and audit `dispatch_bindings` |
| Missing export behavior | returns false |
| `cargo test -p wex_compiler --test browser_host_adapter` | 4 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** browser host dispatch now calls real Wasm exports by entrypoint name and no longer reports unconditional success. The Node host adapter proof covers successful compact dispatch, missing export false return, audit dispatch shape, Wasm-memory keyed payload decoding, and direct keyed payload compatibility.

**Tradeoff:** this still uses a generated-export call with no handler return payload contract. The remaining Epic 18 work should prove a full browser keyed interaction where the exported handler produces or triggers the keyed-list payload path end to end.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- `handler_dispatch` resolves runtime dispatch entries and calls `wasmExports`.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node host adapter dispatch and DOM proof.
- `crates/wexc/tests/cli.rs` -- updated host adapter and deferred transfer budgets for the real dispatch bridge.
- `_bmad-output/benchmark-runs/browser-host-dispatches-wasm-handler-exports-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Store `wasmExports` during adapter init.
- [x] Dispatch compact runtime `d` entrypoints to Wasm export functions.
- [x] Dispatch audit `dispatch_bindings` entrypoints to Wasm export functions.
- [x] Return false for missing exports without throwing.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given runtime compact `d` and matching `wasmExports`, when `handler_dispatch(0)` runs, then the named export is called and the function returns true.
- Given runtime compact `d` but no matching export, when `handler_dispatch(0)` runs, then it returns false without throwing.
- Given full workspace tests and benchmark budgets, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
- `cargo run -q -p wexc -- benchmark-run ... --max-host-adapter-js-bytes 4200 --max-deferred-interactivity-bytes 4700`
