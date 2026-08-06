---
title: '18-30 Browser Host Row Input Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-30-browser-host-row-input-dispatch.md'
  - '_bmad-output/benchmark-runs/browser-host-row-input-dispatch-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** Wasm could parse row bytes, but the browser host adapter did not yet transport those bytes into Wasm memory during normal dispatch.

**Approach:** extend compact `handler_dispatch` so a runtime dispatch binding can carry an opaque UTF-8 row payload. The adapter writes those bytes to Wasm memory, passes `(ptr,len)` into the configured Wasm export, then applies the returned descriptor through the existing DOM path.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-host-row-input-dispatch-2026-08-06`.

| Field | Value |
|-------|-------|
| Generated export | `Inventory_onClick_n1_keyed_list_n4_descriptor_from_rows` |
| Runtime payload | `product-44<TAB>...`, `product-45<TAB>...` |
| JS row parsing | none |
| Browser host inserted rows | two runtime rows |
| Descriptor ABI changed | no |
| Host adapter JS budget | `5000` bytes |
| Deferred interactivity budget | `5500` bytes |
| `cargo fmt --check` | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** the browser host can now transport row input bytes into Wasm memory and dispatch a Rust/Wasm-owned row parser/descriptor path. JS still does not parse row semantics; it only encodes bytes and applies the descriptor result.

**Remaining gap:** row input payloads are still hand-supplied runtime strings. The next story should make runtime adapter plans declare typed row-input bindings from component props/state metadata instead of ad hoc dispatch payload strings.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- memory writer and payload-aware dispatch.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- real generated Wasm, memory write, descriptor dispatch and DOM insertion proof.
- `crates/wexc/tests/cli.rs` -- updated compact host/deferred transfer budgets.
- `_bmad-output/benchmark-runs/browser-host-row-input-dispatch-2026-08-06/summary.json` -- verification summary.

## Tasks & Acceptance

**Execution:**
- [x] Add browser host helper that writes opaque UTF-8 payload bytes to Wasm memory.
- [x] Route dispatch binding string payloads into `(ptr,len)` Wasm calls.
- [x] Preserve existing no-arg descriptor and descriptor pointer paths.
- [x] Verify real generated Wasm inserts rows via host-provided row bytes.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given runtime dispatch binding payload row bytes, `handler_dispatch` writes bytes to Wasm memory and calls `descriptor_from_rows(ptr,len)`.
- Given generated Wasm parses those bytes, DOM insertion contains the runtime rows.
- Given existing descriptor paths, no behavior regresses.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
