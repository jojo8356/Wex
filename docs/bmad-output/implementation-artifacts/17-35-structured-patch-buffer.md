---
title: '17-35 Structured Patch Buffer'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-35-structured-patch-buffer.md'
  - '_bmad-output/benchmark-runs/structured-patch-buffer-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** Wex needed `dom_apply_patch_batch` to consume compiler data, not adapter-local behavior.

**Approach:** add a structured patch buffer to the generated patch artifact and make the browser host adapter apply it.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/structured-patch-buffer-2026-08-06`.

| Field | Value |
|-------|-------|
| Wex core JS | 0 bytes |
| Host adapter JS | 2140 bytes |
| Runtime JSON | 874 bytes |
| Patch JSON | 429 bytes |
| Patch buffers | 1 |
| Ops per buffer | 1 |
| Patch op | `set_attribute` |
| Initial transfer | 594 bytes |
| Deferred interactivity transfer | 3570 bytes |
| Total static application transfer | 4164 bytes |
| Browser FCP median / p95 | 36 ms / 52 ms |
| Browser LCP median / p95 | 36 ms / 52 ms |
| Long tasks median | 0 |
| Host adapter DOM patch applied | true |
| Wasm instantiate median / p95 | 20.6 ms / 21 ms |
| Synthetic interaction latency median / p95 | 4.3 ms / 14.9 ms |

## Interpretation

**Proved:** `dom_apply_patch_batch` now applies a compiler-emitted patch buffer. The adapter is still a browser boundary, but the mutation data moved into Wex artifacts.

**Still open:** the patch buffer is JSON MVP, not yet a compact binary buffer.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/patch_plan/mod.rs` -- buffer model and JSON.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- buffer application.
- `crates/wexc/src/main.rs` -- strict verification.
- `crates/wex_compiler/tests/patch_plan.rs` -- buffer coverage.

## Tasks & Acceptance

**Execution:**
- [x] Emit structured patch buffer.
- [x] Consume patch buffer in adapter.
- [x] Verify structured patch presence.
- [x] Run real browser proof.

**Acceptance Criteria:**
- Given patch JSON, buffer operation is present and target-node based.
- Given browser interaction, patch is applied through host adapter.
- Given benchmark output, patch bytes are counted in deferred transfer.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test patch_plan --test browser_host_adapter`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --max-host-adapter-download-ms 50 --require-host-adapter-lazy-trigger pointerdown --require-host-adapter-dom-patch-applied _bmad-output/benchmark-runs/structured-patch-buffer-2026-08-06/browser-run.json`

