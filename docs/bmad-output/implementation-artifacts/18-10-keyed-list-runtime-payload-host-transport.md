---
title: '18-10 Keyed List Runtime Payload Host Transport'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-10-keyed-list-runtime-payload-host-transport.md'
  - '_bmad-output/benchmark-runs/keyed-list-runtime-payload-host-transport-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** compact keyed-list payloads could be produced in Rust, but the runtime host boundary did not carry them to the host operation.

**Approach:** add keyed-list patch binding metadata to the runtime plan, extend the host trait and ABI model with payload transport, and add a runtime dispatch path that validates the keyed-list target before calling the host.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-runtime-payload-host-transport-2026-08-06`.

| Field | Value |
|-------|-------|
| Runtime core | Rust |
| Core JS required | false |
| Payload crossing | explicit host boundary |
| ABI payload fields | `payload_ptr:u32`, `payload_len:u32` |
| Host order | `ensure_wasm_ready -> dispatch_handler -> apply_keyed_list_patch` |
| Unknown keyed target behavior | structured error, no host calls |
| `cargo test -p wex_runtime_wasm` | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** Wex now has a Rust runtime path that transports an exact compact keyed-list payload to the host after the handler dispatch. The ABI still exposes only numeric Wasm boundary params, while the Rust trait and fake host tests keep the payload semantics auditable.

**Tradeoff:** the runtime path accepts a compact payload from the caller; the next story should wire generated component state snapshots and generated keyed-list helper output into this dispatch path automatically.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- keyed-list binding metadata, payload host trait, ABI params and dispatch method.
- `crates/wex_runtime_wasm/tests/runtime_host.rs` -- host order and unknown keyed target tests.
- `crates/wex_runtime_wasm/tests/runtime_host_abi.rs` -- numeric payload pointer/length ABI test.
- `crates/wex_runtime_wasm/tests/runtime_engine.rs` -- existing non-keyed plan compatibility.
- `_bmad-output/benchmark-runs/keyed-list-runtime-payload-host-transport-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add keyed-list patch binding metadata to `RuntimeAdapterPlan`.
- [x] Extend `RuntimeHost::apply_keyed_list_patch` with compact payload text.
- [x] Model payload pointer/length in numeric host imports.
- [x] Add keyed-list dispatch method with strict host call order.
- [x] Cover valid order and unknown keyed-list rejection.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given a valid keyed-list payload, the host receives the exact compact payload after handler dispatch.
- Given an undeclared keyed-list target, no host call is made and a structured runtime error is returned.
- Given runtime host imports, all params remain numeric `u32`, including payload pointer and length.
- Given full tests, existing non-keyed dispatch behavior does not regress.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_runtime_wasm`
- `cargo test`
