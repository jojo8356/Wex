---
title: '18-14 Browser Host Keyed Payload ABI Alignment'
type: 'bugfix'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-13-generated-transport-runtime-host-dispatch.md'
  - '_bmad-output/implementation-artifacts/18-10-keyed-list-runtime-payload-host-transport.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the Rust runtime host ABI declares keyed-list payload memory fields, but the generated browser host adapter still advertises `dom_apply_keyed_list_patch` with only the render node and key type ids. This makes the browser adapter metadata contradict the runtime contract before the real Wasm-to-DOM keyed-list path is completed.

**Approach:** align the browser host adapter import declaration with `wex_runtime_wasm::RUNTIME_HOST_IMPORTS` by exposing `payload_ptr:u32` and `payload_len:u32`. Keep the existing compact JavaScript adapter behavior intact so direct payload tests continue to prove DOM operations while the next story wires real Wasm memory payload decoding.

## Boundaries & Constraints

**Always:** preserve `core_js_required: false`; keep the ABI explicit and numeric; keep keyed DOM mutation inside the browser host adapter method; keep ProductCard static behavior unchanged.

**Ask First:** changing the compact keyed payload shape, adding a JS framework/runtime dependency, or changing the runtime Rust ABI names.

**Never:** fake payload support by hiding it from adapter metadata, require JS in Wex core, or remove the existing browser DOM operation proof.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| ABI metadata alignment | generated ProductCard host adapter | header params include `payload_ptr:u32` and `payload_len:u32` for keyed-list patch import | test fails if either field is missing |
| Existing browser payload ops | direct adapter call with compact keyed payload arrays | insert, move, update and delete still mutate the fake DOM correctly | returns false for missing target/list as before |
| Static ProductCard | component with no keyed list patches | adapter still declares available host import contract but does not add keyed generated component state | existing tests cover absence in generated Wasm source |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- browser host adapter import metadata and emitted compact JS header.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- adapter contract and Node DOM execution tests.
- `crates/wex_runtime_wasm/src/lib.rs` -- authoritative Rust runtime host import ABI.
- `_bmad-output/benchmark-runs/browser-host-keyed-payload-abi-alignment-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/browser_host_adapter.rs` -- add `payload_ptr:u32` and `payload_len:u32` to the `dom_apply_keyed_list_patch` import params -- align browser metadata with Rust runtime ABI.
- [x] `crates/wex_compiler/tests/browser_host_adapter.rs` -- assert keyed-list payload memory params appear in generated adapter metadata -- lock the contract.
- [x] `crates/wex_compiler/tests/browser_host_adapter.rs` -- keep the existing Node fake-DOM keyed payload execution green -- prove DOM behavior did not regress.
- [x] BMAD artifacts -- archive verification outputs and mark story done -- keep traceability.

**Acceptance Criteria:**
- Given generated browser host adapter JS, when its metadata header is inspected, then `payload_ptr:u32` and `payload_len:u32` are present.
- Given the browser host adapter executes compact keyed payload arrays, when insert/move/update/delete are applied, then the final DOM row remains `<article data-wex-key="b">B2</article>`.
- Given full workspace tests, no existing runtime, compiler, CLI, or artifact behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test browser_host_adapter` -- expected: browser host ABI and DOM tests pass.
- `cargo test` -- expected: full workspace stays green.
