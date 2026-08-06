---
title: '18-10 Keyed List Runtime Payload Host Transport'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-9-generated-rust-keyed-list-diff-bridge.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** generated Rust can produce compact keyed-list payloads, but the Rust runtime host boundary still models keyed-list patching without carrying the payload to the browser host. That leaves an implementation gap between Wasm-side diff production and DOM application.

**Approach:** extend the runtime plan and host boundary with keyed-list patch bindings and compact payload transport. The runtime must validate the target keyed list, dispatch the Wasm handler first, and then call the host keyed-list operation with the compact payload.

## Boundaries & Constraints

**Always:** keep host imports numeric at the Wasm ABI; keep payload ownership on the Rust/Wasm side until it crosses the explicit host boundary; reject unknown keyed-list targets before host calls; preserve ProductCard dispatch behavior.

**Ask First:** adding JS application logic, changing the browser host compact tuple format, or replacing payload transport with full-list re-render.

**Never:** silently apply a keyed payload to an undeclared list, require static ProductList to ship Wasm, or remove existing batch patch support.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Valid keyed payload dispatch | handler event plus declared keyed list and compact payload | host call order is `ensure_wasm_ready`, `dispatch_handler`, `apply_keyed_list_patch(payload)` | no error |
| Unknown keyed list | handler event plus undeclared keyed node/key type | no dispatch or host patch call occurs | returns `RuntimeError::KeyedListPatchMissing` |
| Existing ProductCard dispatch | component without keyed list patch payload | existing `dispatch_with_host` still calls `apply_patch_batch` | existing errors unchanged |

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- runtime plan, host trait, ABI imports and payload dispatch method.
- `crates/wex_runtime_wasm/tests/runtime_host.rs` -- fake host ordering and error tests.
- `crates/wex_runtime_wasm/tests/runtime_host_abi.rs` -- numeric host import contract.
- `_bmad-output/benchmark-runs/keyed-list-runtime-payload-host-transport-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_runtime_wasm/src/lib.rs` -- add keyed-list patch binding metadata to `RuntimeAdapterPlan` -- let the runtime validate keyed payload targets.
- [x] `crates/wex_runtime_wasm/src/lib.rs` -- extend `RuntimeHost::apply_keyed_list_patch` with compact payload text and model payload pointer/length in host imports -- transport Wasm-produced payloads across the boundary.
- [x] `crates/wex_runtime_wasm/src/lib.rs` -- add keyed-list dispatch method with strict host call order -- connect handler dispatch to keyed DOM payload application.
- [x] `crates/wex_runtime_wasm/tests/runtime_host.rs` -- cover valid order and unknown keyed-list rejection -- prevent silent unsafe DOM writes.
- [x] BMAD artifacts -- archive verification and mark story done -- keep progress traceable.

**Acceptance Criteria:**
- Given a valid keyed-list payload, when runtime dispatches through the host boundary, then the host receives the exact compact payload after handler dispatch.
- Given an undeclared keyed-list target, when runtime attempts keyed payload dispatch, then no host call is made and a structured runtime error is returned.
- Given runtime host imports, all params remain numeric `u32` ABI fields, including payload pointer and length.
- Given full tests, existing non-keyed dispatch behavior does not regress.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_runtime_wasm` -- expected: runtime host and ABI tests pass.
- `cargo test` -- expected: full workspace stays green.
