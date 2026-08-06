---
title: '18-7 Keyed List Host DOM Execution'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/18-6-keyed-list-diff-op-contract.md'
  - '_bmad-output/benchmark-runs/keyed-list-host-dom-exec-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** keyed list patch ops existed as compiler metadata, but the browser host adapter still only marked a keyed list node. It did not execute `insert/delete/move/update` against a DOM boundary.

**Approach:** implement `dom_apply_keyed_list_patch(node_id, key_type_id, payload)` in the generated browser host adapter. The method accepts compact or audit-shaped ops, finds the keyed `<template>` boundary by `data-wex-node-id`, inserts rows from `html_template`, marks rows with `data-wex-key`, and then supports keyed delete, move and update.

## Boundaries & Constraints

**Always:** keep application JS at 0; keep the host adapter as a declared boundary artifact; support compact single-op and batched payloads; preserve existing ProductCard click patch behavior.

**Ask First:** replacing the host ABI with object params, making browser DOM access part of Wasm memory, or adding a JS framework.

**Never:** silently ignore keyed op payloads; require ProductList static output to ship a host adapter; break strict verification.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- keyed DOM execution in generated host JS.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node-backed DOM execution proof.
- `crates/wexc/tests/cli.rs` -- updated host adapter and deferred interactivity budgets.
- `_bmad-output/benchmark-runs/keyed-list-host-dom-exec-2026-08-06/summary.json` -- build/verify/benchmark evidence.

## Tasks & Acceptance

**Execution:**
- [x] Parse single compact op and batched compact/audit payloads.
- [x] Implement keyed insert from `html_template`.
- [x] Implement keyed delete.
- [x] Implement keyed move.
- [x] Implement keyed update.
- [x] Preserve zero core JS and strict build/verify gates.

**Acceptance Criteria:**
- Given generated host adapter JS, when Node executes insert/delete/move/update against a fake DOM, then the final row is the expected keyed row.
- Given ProductCard benchmark-run, then `js_bytes` remains 0 and `wasm_first_interactivity:true`.
- Given ProductCard benchmark-run, then host adapter JS remains under 3900 bytes and deferred interactivity under 4300 bytes.
- Given full tests, no existing rendering, patch, report or runtime gate regresses.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo test`
- `cargo run -q -p wexc -- build --out _bmad-output/benchmark-runs/keyed-list-host-dom-exec-2026-08-06/dist fixtures/ProductCard.wex`
- `cargo run -q -p wexc -- verify --strict _bmad-output/benchmark-runs/keyed-list-host-dom-exec-2026-08-06/dist`
- `cargo run -q -p wexc -- benchmark-run --out _bmad-output/benchmark-runs/keyed-list-host-dom-exec-2026-08-06/benchmark-run.json --max-js-bytes 0 --max-host-adapter-js-bytes 3900 --max-deferred-interactivity-bytes 4300 _bmad-output/benchmark-runs/keyed-list-host-dom-exec-2026-08-06/dist`
