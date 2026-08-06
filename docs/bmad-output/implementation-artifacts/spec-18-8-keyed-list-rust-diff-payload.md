---
title: '18-8 Keyed List Rust Diff Payload'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/18-7-keyed-list-host-dom-execution.md'
  - '_bmad-output/benchmark-runs/keyed-list-rust-diff-payload-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Wex could declare and execute keyed DOM operations at the browser host boundary, but the Rust runtime core did not yet produce keyed-list patch payloads from old/new list state.

**Approach:** add a dependency-free Rust diff primitive to `wex_runtime_wasm`. It validates key uniqueness, emits host-ordered `insert/delete/move/update` operations, and serializes the same operations as audit JSON or compact JSON.

## Boundaries & Constraints

**Always:** keep the logic in Rust runtime core; reject duplicate keys before diffing; keep compact payloads compatible with `dom_apply_keyed_list_patch`; keep JSON emission dependency-free.

**Ask First:** replacing keyed DOM patching with full-list re-render by default, adding serde to the runtime crate, or changing the browser host compact tuple shape.

**Never:** move keyed diff production into JS core, silently accept duplicate keys, or require a framework hydration layer.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- keyed-list item/op types, diff algorithm, JSON payload emitters.
- `crates/wex_runtime_wasm/tests/keyed_list_diff.rs` -- runtime diff, payload and duplicate-key tests.
- `_bmad-output/benchmark-runs/keyed-list-rust-diff-payload-2026-08-06/summary.json` -- evidence and payload size comparison.

## Tasks & Acceptance

**Execution:**
- [x] Add Rust keyed-list item and op contract.
- [x] Diff old/new keyed state into host-ordered operations.
- [x] Reject duplicate old and new keys.
- [x] Emit audit JSON payloads.
- [x] Emit compact JSON payloads compatible with the browser host adapter.
- [x] Preserve zero JS core and full workspace tests.

**Acceptance Criteria:**
- Given old `[a,b,c]` and new `[b,d,a]`, runtime emits `move`, `insert`, `update`, `delete` in an order that transforms the old DOM into the new DOM.
- Given duplicate keys in either old or new state, runtime returns a structured error before emitting payload.
- Given compact payload emission, update ops preserve the host tuple shape `["u", key, null, html]`.
- Given full tests, existing compiler, host adapter, benchmark and CLI gates do not regress.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_runtime_wasm --test keyed_list_diff`
- `cargo test`
