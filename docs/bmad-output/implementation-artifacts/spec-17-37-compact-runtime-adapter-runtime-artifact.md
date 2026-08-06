---
title: '17-37 Compact Runtime Adapter Runtime Artifact'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/17-36-compact-patch-buffer-runtime-artifact.md'
  - '_bmad-output/benchmark-runs/compact-runtime-adapter-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** `ProductCard.runtime.json` is useful for audit, but too verbose for the browser-loaded runtime contract.

**Approach:** keep `ProductCard.runtime.json` as the readable audit artifact and add `ProductCard.runtimec.json` as the compact runtime adapter artifact loaded by the browser host adapter.

## Boundaries & Constraints

**Always:** keep core language runtime free of application JS; keep the audit JSON available; count compact runtime bytes in deferred interactivity; validate both audit and compact runtime contracts.

**Ask First:** replacing the compact JSON with a binary runtime table, removing verbose audit JSON, or changing event binding semantics.

**Never:** count audit JSON as runtime transfer when the browser loads the compact artifact; hide JS transfer from benchmark reports; move component behavior into host adapter JS.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/runtime_adapter/mod.rs` -- compact runtime adapter emitter.
- `crates/wex_compiler/src/report/mod.rs` -- `outputs.runtime_adapter_compact`.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- compact runtime loading with audit-shape tolerance.
- `crates/wexc/src/main.rs` -- build, strict verify, harness and benchmark accounting.
- `_bmad-output/benchmark-runs/compact-runtime-adapter-2026-08-06/summary.json` -- archived proof.

## Tasks & Acceptance

**Execution:**
- [x] Emit `ProductCard.runtimec.json`.
- [x] Declare compact runtime output in `report.json`.
- [x] Copy compact runtime into benchmark harness.
- [x] Make host adapter load compact runtime artifact.
- [x] Count compact runtime bytes in deferred interactivity.
- [x] Keep verbose runtime JSON available and strict-verified.
- [x] Run real browser proof.

**Acceptance Criteria:**
- Given ProductCard build, then both `ProductCard.runtime.json` and `ProductCard.runtimec.json` exist.
- Given strict verify, then both runtime artifacts are schema-checked and contract-checked.
- Given benchmark-run, then deferred transfer uses compact runtime bytes.
- Given browser run, then lazy host adapter, lazy Wasm and DOM patch still pass.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test runtime_adapter --test report --test benchmark --test browser_host_adapter`
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts`
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo run -q -p wexc -- verify --strict _bmad-output/benchmark-runs/compact-runtime-adapter-2026-08-06/dist`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --require-host-adapter-dom-patch-applied _bmad-output/benchmark-runs/compact-runtime-adapter-2026-08-06/browser-run.json`
