---
title: '18-15 Browser Host Wasm Memory Keyed Payload Decoding'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-15-browser-host-wasm-memory-keyed-payload-decoding.md'
  - '_bmad-output/benchmark-runs/browser-host-wasm-memory-keyed-payload-decoding-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** `dom_apply_keyed_list_patch` declared `payload_ptr/payload_len`, but the browser host adapter could not yet decode compact payload bytes from `WebAssembly.Memory`.

**Approach:** resolve optional Wasm memory during adapter `init`, decode numeric payload pointer/length as UTF-8 JSON, and keep direct compact payload-array calls compatible.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-host-wasm-memory-keyed-payload-decoding-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | browser host adapter memory decode + Rust-first ABI |
| Core JS required | false |
| Application JS bytes | 0 |
| Host adapter JS bytes | 3881 |
| Deferred interactivity transfer | 4435 / 4500 bytes |
| Wasm payload source | `WebAssembly.Memory` via `init({ wasmMemory })` |
| Direct payload compatibility | preserved |
| `cargo test -p wex_compiler --test browser_host_adapter` | 4 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** the browser host adapter now accepts the real numeric ABI shape and can decode compact keyed-list patch JSON from Wasm memory without adding JS core dependency. Missing memory returns false without mutating DOM, while direct payload-array calls still work.

**Tradeoff:** this story makes the host side ready for pointer/length payloads. The remaining browser story is to expose the generated Wasm instance memory from the benchmark/runtime loader and call exported handler entrypoints instead of the current host `handler_dispatch` stub.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- compact memory-backed keyed payload decoding.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node fake-DOM test with `WebAssembly.Memory`.
- `crates/wexc/tests/cli.rs` -- aggregate deferred transfer budget raised from 4300 to 4500 for the new memory decode capability.
- `_bmad-output/benchmark-runs/browser-host-wasm-memory-keyed-payload-decoding-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Decode numeric keyed payload pointer/length from `WebAssembly.Memory`.
- [x] Prove missing memory returns false before mutation.
- [x] Preserve direct compact payload-array DOM behavior.
- [x] Keep host adapter under 3900 bytes and aggregate deferred transfer under 4500 bytes.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given `init({ wasmMemory })` and compact JSON bytes in memory, when `dom_apply_keyed_list_patch` receives `payload_ptr/payload_len`, then keyed DOM operations apply successfully.
- Given no memory exists for numeric payload args, when `dom_apply_keyed_list_patch` is called, then it returns false and does not mutate DOM.
- Given direct array payload calls, existing keyed-list DOM behavior is unchanged.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
- `cargo run -q -p wexc -- benchmark-run ... --max-host-adapter-js-bytes 3900 --max-deferred-interactivity-bytes 4500`
