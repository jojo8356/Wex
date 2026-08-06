---
title: '18-18 Browser Handler Returned Keyed Payload Descriptor'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-18-browser-handler-returned-keyed-payload-descriptor.md'
  - '_bmad-output/benchmark-runs/browser-handler-returned-keyed-payload-descriptor-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** Wasm handler export dispatch and memory-backed keyed DOM patching existed, but the host did not connect a handler return value to `dom_apply_keyed_list_patch`.

**Approach:** let `handler_dispatch` consume a compact returned descriptor `[render_node_id, key_type_id, payload_ptr, payload_len]` and delegate to the existing keyed-list host method.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-handler-returned-keyed-payload-descriptor-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | handler export -> descriptor -> Wasm memory -> keyed DOM patch |
| Core JS required | false |
| Application JS bytes | 0 |
| Host adapter JS bytes | 4200 / 4200 |
| Deferred interactivity transfer | 4754 / 4800 bytes |
| Descriptor shape | `[render_node_id,key_type_id,payload_ptr,payload_len]` |
| No descriptor behavior | dispatch success without keyed mutation |
| Bad descriptor behavior | dispatch false through `dom_apply_keyed_list_patch` |
| `cargo test -p wex_compiler --test browser_host_adapter` | 4 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** in the browser host adapter test, a fake Wasm export writes compact keyed-list JSON into `WebAssembly.Memory`, returns the descriptor, and `handler_dispatch` applies the keyed DOM patch through the same `dom_apply_keyed_list_patch` path used by host imports.

**Tradeoff:** the proof uses a JS fake export to model the Wasm export return contract. The next story should move this into generated Rust/Wasm export ABI so a compiled Wex component can produce that descriptor itself.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- `handler_dispatch` consumes returned keyed payload descriptors.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node proof with fake Wasm memory and returned descriptor.
- `crates/wexc/tests/cli.rs` -- deferred transfer budget raised to 4800 for the descriptor bridge.
- `_bmad-output/benchmark-runs/browser-handler-returned-keyed-payload-descriptor-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Apply returned keyed payload descriptors from `handler_dispatch`.
- [x] Preserve success for handlers without descriptors.
- [x] Return false for malformed descriptor paths via keyed host method failure.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given a matching export returns `[render_node_id,key_type_id,payload_ptr,payload_len]`, when `handler_dispatch(0)` runs, then the keyed DOM patch is applied and dispatch returns true.
- Given a matching export returns no descriptor, when `handler_dispatch(0)` runs, then dispatch returns true without keyed DOM mutation.
- Given malformed descriptor or missing memory, when `handler_dispatch(0)` runs, then dispatch returns false for that descriptor path.
- Given full workspace tests and benchmark budgets, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
- `cargo run -q -p wexc -- benchmark-run ... --max-host-adapter-js-bytes 4200 --max-deferred-interactivity-bytes 4800`
