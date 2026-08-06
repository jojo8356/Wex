---
title: '17-37 Compact Runtime Adapter Runtime Artifact'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-37-compact-runtime-adapter-runtime-artifact.md'
  - '_bmad-output/benchmark-runs/compact-runtime-adapter-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** the browser should not load the heavier audit runtime adapter JSON when a compact event/dispatch/cleanup table is enough.

**Approach:** add `ProductCard.runtimec.json`, make the browser host adapter fetch it, and keep `ProductCard.runtime.json` as the audit artifact.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/compact-runtime-adapter-2026-08-06`.

| Field | Value |
|-------|-------|
| Wex core JS | 0 bytes |
| Audit runtime JSON | 874 bytes |
| Runtime compact JSON | 307 bytes |
| Runtime size reduction | 567 bytes / 64.9% |
| Host adapter JS | 2360 bytes |
| Runtime compact patch | 106 bytes |
| Initial transfer | 594 bytes |
| Deferred interactivity transfer | 2900 bytes |
| Total runtime application transfer | 3494 bytes |
| Browser FCP median / p95 | 36 ms / 56 ms |
| Browser LCP median / p95 | 36 ms / 56 ms |
| Long tasks median | 0 |
| Host adapter DOM patch applied | true |
| Wasm instantiate median / p95 | 32.9 ms / 35.4 ms |

## Interpretation

**Proved:** Wex can keep a readable runtime adapter audit artifact while using a smaller browser-loaded runtime artifact.

**Tradeoff:** the host adapter remains slightly larger because it tolerates both compact and audit runtime shapes, but deferred interactivity transfer improves from 3385 to 2900 bytes.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/runtime_adapter/mod.rs` -- `emit_runtime_adapter_compact_json`.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- loads `ProductCard.runtimec.json`.
- `crates/wex_compiler/src/benchmark/mod.rs` -- `host_adapter_runtime_compact_bytes` metric.
- `crates/wexc/src/main.rs` -- build, verify, harness and benchmark integration.

## Tasks & Acceptance

**Execution:**
- [x] Emit compact runtime adapter.
- [x] Preserve audit runtime adapter JSON.
- [x] Benchmark compact runtime transfer.
- [x] Verify browser DOM patch still applies.

**Acceptance Criteria:**
- Given build output, compact runtime exists.
- Given strict verify, compact runtime schema is accepted.
- Given browser interaction, DOM patch remains true.
- Given benchmark, deferred transfer uses compact runtime bytes.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test runtime_adapter --test report --test benchmark --test browser_host_adapter`
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts`
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --max-host-adapter-download-ms 50 --require-host-adapter-lazy-trigger pointerdown --require-host-adapter-dom-patch-applied _bmad-output/benchmark-runs/compact-runtime-adapter-2026-08-06/browser-run.json`
