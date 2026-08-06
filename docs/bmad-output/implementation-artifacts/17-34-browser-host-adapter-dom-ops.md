---
title: '17-34 Browser Host Adapter DOM Ops'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-34-browser-host-adapter-dom-ops.md'
  - '_bmad-output/benchmark-runs/browser-host-adapter-dom-ops-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning browser benchmark">

## Intent

**Problem:** Wex needed a browser host adapter that does real DOM work instead of only exposing an ABI marker.

**Approach:** add stable DOM node handles, make the adapter initialize from generated runtime/patch artifacts, attach real listeners and apply a visible DOM patch after interaction.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-host-adapter-dom-ops-2026-08-06`.

| Field | Value |
|-------|-------|
| Wex core JS | 0 bytes |
| Host adapter JS | 2007 bytes |
| Runtime JSON loaded by host | 874 bytes |
| Patch JSON loaded by host | 255 bytes |
| Initial transfer | 594 bytes |
| Deferred interactivity transfer | 3263 bytes |
| Total static application transfer | 3857 bytes |
| Browser run count | 2 |
| Browser FCP median / p95 | 36 ms / 52 ms |
| Browser LCP median / p95 | 36 ms / 52 ms |
| CLS median | 0 |
| Long tasks median | 0 |
| Host adapter trigger | `pointerdown` |
| Host adapter DOM patch applied | true |
| Wasm trigger | `pointerdown` |
| Wasm instantiate median / p95 | 35.6 ms / 39.3 ms |
| Synthetic interaction latency median / p95 | 16.5 ms / 17.3 ms |

## Interpretation

**Proved:** Wex can keep the language/runtime core free of JS while using a measured browser host adapter for the DOM operations browsers currently expose through the host boundary.

**Tradeoff:** compared with the compact declarative adapter, deferred transfer increases because this adapter now does real work and fetches runtime/patch artifacts. The increase is reported rather than hidden.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_html/mod.rs` -- DOM handle attributes.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- DOM-capable adapter.
- `crates/wexc/src/main.rs` -- benchmark harness, CDP parity, browser verify gate, transfer accounting.
- `crates/wexc/tests/cli.rs` -- gate and budget tests.

## Tasks & Acceptance

**Execution:**
- [x] Emit DOM handles.
- [x] Implement adapter init and DOM operations.
- [x] Count all adapter-consumed artifacts in deferred transfer.
- [x] Verify real browser DOM patch.
- [x] Archive benchmark evidence.

**Acceptance Criteria:**
- Given real browser run, host adapter lazy trigger is `pointerdown`.
- Given real browser run, host adapter DOM patch is applied.
- Given benchmark-run, JS core remains zero and adapter costs are explicit.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test browser_host_adapter --test emit_html`
- `cargo test -p wexc --test cli benchmark_browser_verify_rejects_missing_host_adapter_dom_patch`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --max-host-adapter-download-ms 50 --require-host-adapter-lazy-trigger pointerdown --require-host-adapter-dom-patch-applied _bmad-output/benchmark-runs/browser-host-adapter-dom-ops-2026-08-06/browser-run.json`

