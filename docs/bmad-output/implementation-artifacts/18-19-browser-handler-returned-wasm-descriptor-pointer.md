---
title: '18-19 Browser Handler Returned Wasm Descriptor Pointer'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-19-browser-handler-returned-wasm-descriptor-pointer.md'
  - '_bmad-output/benchmark-runs/browser-handler-returned-wasm-descriptor-pointer-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** the prior descriptor bridge accepted JavaScript arrays, but a real Wasm export cannot return a JS array.

**Approach:** let `handler_dispatch` consume a numeric pointer returned by the handler export. The host reads four `u32` fields from `WebAssembly.Memory` and delegates to `dom_apply_keyed_list_patch`.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-handler-returned-wasm-descriptor-pointer-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | handler export -> descriptor pointer -> Wasm memory -> keyed DOM patch |
| Core JS required | false |
| Application JS bytes | 0 |
| Host adapter JS bytes | 4231 / 4300 |
| Deferred interactivity transfer | 4785 / 4900 bytes |
| Descriptor pointer read | `Uint32Array(S.wasmMemory.buffer, ptr, 4)` |
| Descriptor fields | `[render_node_id,key_type_id,payload_ptr,payload_len]` |
| JS array descriptor compatibility | preserved |
| `cargo test -p wex_compiler --test browser_host_adapter` | 4 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** the browser host adapter can now consume the Wasm-native return shape: a numeric pointer into linear memory. The Node proof writes both the descriptor and compact keyed payload into `WebAssembly.Memory`, returns only the descriptor pointer from the fake export, and reaches the final DOM through the normal keyed patch path.

**Tradeoff:** the fake export still models the compiled export. The next story should make generated Rust emit this descriptor pointer from a real compiled handler helper/export.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- numeric descriptor pointer support in `handler_dispatch`.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node proof with descriptor struct in `WebAssembly.Memory`.
- `crates/wexc/tests/cli.rs` -- budgets adjusted to `4300` host adapter and `4900` deferred transfer.
- `_bmad-output/benchmark-runs/browser-handler-returned-wasm-descriptor-pointer-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Read numeric descriptor pointers from Wasm memory.
- [x] Preserve JS array descriptor compatibility.
- [x] Preserve no-descriptor dispatch success behavior.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given a handler export returns a numeric pointer to four `u32` descriptor fields, when `handler_dispatch(0)` runs, then keyed DOM patching succeeds.
- Given a handler export returns the existing JS array descriptor, when `handler_dispatch(0)` runs, then compatibility remains intact.
- Given no descriptor, when `handler_dispatch(0)` runs, then dispatch returns true without keyed DOM mutation.
- Given full workspace tests and benchmark budgets, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
- `cargo run -q -p wexc -- benchmark-run ... --max-host-adapter-js-bytes 4300 --max-deferred-interactivity-bytes 4900`
