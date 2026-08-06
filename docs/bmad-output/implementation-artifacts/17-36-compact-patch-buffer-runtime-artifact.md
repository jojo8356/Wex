---
title: '17-36 Compact Patch Buffer Runtime Artifact'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-36-compact-patch-buffer-runtime-artifact.md'
  - '_bmad-output/benchmark-runs/compact-patch-buffer-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** the host adapter should not load the heavier audit patch JSON when a smaller runtime patch artifact is enough.

**Approach:** add `ProductCard.patchc.json`, load it from the host adapter, and account for it as the runtime patch transfer.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/compact-patch-buffer-2026-08-06`.

| Field | Value |
|-------|-------|
| Wex core JS | 0 bytes |
| Audit patch JSON | 429 bytes |
| Runtime compact patch | 106 bytes |
| Patch size reduction | 323 bytes / 75.3% |
| Host adapter JS | 2278 bytes |
| Runtime JSON | 874 bytes |
| Initial transfer | 594 bytes |
| Deferred interactivity transfer | 3385 bytes |
| Total runtime application transfer | 3979 bytes |
| Browser FCP median / p95 | 36 ms / 56 ms |
| Browser LCP median / p95 | 36 ms / 56 ms |
| Long tasks median | 0 |
| Host adapter DOM patch applied | true |
| Wasm instantiate median / p95 | 40.8 ms / 42.5 ms |

## Interpretation

**Proved:** Wex now keeps the patch artifact auditable while using a smaller runtime artifact for browser loading.

**Tradeoff:** the host adapter grew from 2140 to 2278 bytes to support compact and audit shapes, but runtime patch transfer dropped from 429 to 106 bytes. Net deferred transfer improved from 3570 to 3385 bytes.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/patch_plan/mod.rs` -- compact emitter.
- `crates/wex_compiler/src/report/mod.rs` -- output declaration.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- compact patch consumption.
- `crates/wexc/src/main.rs` -- CLI build/verify/benchmark integration.

## Tasks & Acceptance

**Execution:**
- [x] Emit compact runtime patch.
- [x] Preserve audit patch JSON.
- [x] Benchmark compact patch transfer.
- [x] Verify browser DOM patch still applies.

**Acceptance Criteria:**
- Given build output, compact patch exists.
- Given strict verify, compact patch schema is accepted.
- Given browser interaction, DOM patch remains true.
- Given benchmark, deferred transfer uses compact patch bytes.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --max-host-adapter-download-ms 50 --require-host-adapter-lazy-trigger pointerdown --require-host-adapter-dom-patch-applied _bmad-output/benchmark-runs/compact-patch-buffer-2026-08-06/browser-run.json`

