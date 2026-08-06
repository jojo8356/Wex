---
title: '18-3 Keyed List Host Execution ABI'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-18-3-keyed-list-host-execution-abi.md'
  - '_bmad-output/benchmark-runs/keyed-list-host-exec-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** keyed list patching needed an executable host boundary, not just compiler metadata.

**Approach:** add a Rust/browser host operation for keyed list patches and verify that existing ProductCard runtime behavior still works in a real browser.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-host-exec-2026-08-06`.

| Field | Value |
|-------|-------|
| New ABI operation | `ApplyKeyedListPatch` |
| Browser host method | `dom_apply_keyed_list_patch` |
| Host adapter JS | 2600 bytes |
| Runtime audit JSON | 898 bytes |
| Runtime compact JSON | 314 bytes |
| Compact patch JSON | 113 bytes |
| Wex core JS | 0 bytes |
| Initial transfer | 594 bytes |
| Deferred interactivity transfer | 3154 bytes |
| Total runtime application transfer | 3748 bytes |
| Browser FCP median | 36 ms |
| Browser LCP median | 36 ms |
| Long tasks median | 0 |
| Host adapter DOM patch applied | true |
| Lazy host/Wasm trigger | `pointerdown` |

## Interpretation

**Proved:** keyed list patching now has a declared ABI operation in Rust and an executable browser host method, while ProductCard remains zero-core-JS and passes real browser regression gates.

**Tradeoff:** this is not yet the full keyed reorder/insert/delete algorithm. The next step is generating and applying concrete keyed list patch payloads from state/list changes.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- Rust ABI operation.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- browser execution method.
- `crates/wexc/src/main.rs` -- strict marker verification.
- `_bmad-output/benchmark-runs/keyed-list-host-exec-2026-08-06/summary.json` -- proof.

## Tasks & Acceptance

**Execution:**
- [x] Extend Rust host ABI.
- [x] Extend browser host adapter.
- [x] Verify generated JS syntax.
- [x] Preserve ProductCard lazy runtime behavior.
- [x] Archive benchmark/browser proof.

**Acceptance Criteria:**
- Given runtime ABI tests, keyed list host operation is present.
- Given generated host adapter JS, syntax is valid.
- Given browser benchmark, DOM patch remains applied.
- Given benchmark metrics, core JS remains 0.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test runtime_adapter --test browser_host_adapter`
- `cargo test -p wex_runtime_wasm --test runtime_host --test runtime_host_abi`
- `cargo test -p wexc --test cli`
- `cargo test`
