---
title: '18-3 Keyed List Host Execution ABI'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/18-2-keyed-list-patch-contract.md'
  - '_bmad-output/benchmark-runs/keyed-list-host-exec-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** keyed list patching had a compiler contract, but the runtime host ABI and browser adapter did not expose an executable operation for it.

**Approach:** add `dom_apply_keyed_list_patch` to the Rust runtime host ABI, add `dom_apply_keyed_list_patch` to the browser host adapter imports, and implement a browser host method that consumes compact patch table `k` and marks the keyed list node with stable key metadata.

## Boundaries & Constraints

**Always:** keep the operation as a declared host binding; keep all boundary params numeric in the Rust ABI; keep ProductCard lazy adapter, lazy Wasm and DOM patch proof passing; keep core application JS at zero.

**Ask First:** replacing the compact `k` table, implementing a full keyed reorder algorithm, or adding JS framework diffing.

**Never:** hide keyed list patching in undeclared JS; break existing `dom_apply_patch_batch`; skip browser proof after touching host adapter JS.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- `ApplyKeyedListPatch` ABI operation.
- `crates/wex_runtime_wasm/tests/runtime_host_abi.rs` -- ABI import count and operation coverage.
- `crates/wex_runtime_wasm/tests/runtime_host.rs` -- host trait implementation coverage.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- browser method `dom_apply_keyed_list_patch`.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- adapter marker and size coverage.
- `crates/wexc/src/main.rs` -- strict verify marker for the new host method.

## Tasks & Acceptance

**Execution:**
- [x] Add keyed list patch operation to Rust host ABI.
- [x] Keep host ABI numeric-only.
- [x] Add browser host adapter import and method.
- [x] Keep generated JS syntactically valid.
- [x] Run ProductCard browser proof after host adapter change.

**Acceptance Criteria:**
- Given `runtime_host_imports()`, then it includes `RuntimeHostOperation::ApplyKeyedListPatch`.
- Given generated ProductCard host adapter, then `node --check` passes and it contains `dom_apply_keyed_list_patch`.
- Given ProductCard browser benchmark, then DOM patch still applies and lazy host/Wasm triggers remain `pointerdown`.
- Given benchmark-run, then core JS remains 0 and deferred transfer remains under 4300 bytes.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test runtime_adapter --test browser_host_adapter`
- `cargo test -p wex_runtime_wasm --test runtime_host --test runtime_host_abi`
- `node --check _bmad-output/benchmark-runs/keyed-list-host-exec-2026-08-06/dist/ProductCard.host.js`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --require-host-adapter-dom-patch-applied _bmad-output/benchmark-runs/keyed-list-host-exec-2026-08-06/browser-run.json`
