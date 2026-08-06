---
title: '17-21 Product Runtime Lazy Wasm Contract'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-20-lazy-wasm-interaction-trigger-benchmark.md'
  - '_bmad-output/benchmark-runs/product-runtime-lazy-contract-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning build/verify">

## Intent

**Problem:** Story 17-20 proved lazy Wasm interaction in the benchmark harness, but the product artifacts only said `loading:"defer_until_interactive"`. They did not declare the actual trigger events or the readiness contract that a production runtime must satisfy.

**Approach:** make the lazy runtime contract explicit in product artifacts:

- `.wexload.json` now declares `trigger_events:["pointerdown","focusin","click"]`.
- `.wexload.json` now declares `readiness_contract:"wasm_ready_before_handler_dispatch"`.
- `report.json` mirrors those values under `performance.loading`.
- `wexc verify --strict` rejects missing trigger events or readiness contract.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/product-runtime-lazy-contract-2026-08-06`.

| Artifact | Proof |
|----------|-------|
| `ProductCard.wexload.json` | `loading:"defer_until_interactive"`, `blocks_first_render:false`, trigger events and readiness contract present |
| `report.json` | zero JS core, parser-blocking JS `0`, same lazy trigger events and readiness contract |
| `wexc verify --strict` | passes on the archived dist |

## Interpretation

**Proved:** the product build now carries a machine-readable lazy Wasm runtime contract. This is still not a JS runtime implementation; it is the compiler/runtime contract that any product runtime must honor while keeping JS out of Wex core.

**Next target:** implement a real host/runtime adapter that consumes this contract and attaches event listeners with the Rust/Wasm-owned lifecycle model.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/wasm_loading/mod.rs` -- lazy trigger events and readiness contract in `WasmLoadingManifest`.
- `crates/wex_compiler/src/report/mod.rs` -- mirrored loading contract in `report.json`.
- `crates/wexc/src/main.rs` -- strict verification of runtime lazy contract.
- `crates/wex_compiler/tests/wasm_loading.rs` -- manifest coverage.
- `crates/wex_compiler/tests/report.rs` -- report coverage.
- `crates/wexc/tests/cli.rs` -- build output and strict verify coverage.
- `_bmad-output/benchmark-runs/product-runtime-lazy-contract-2026-08-06/summary.json` -- archived proof.

## Tasks & Acceptance

**Execution:**
- [x] Add trigger events to `.wexload.json`.
- [x] Add readiness contract to `.wexload.json`.
- [x] Mirror both fields into `report.performance.loading`.
- [x] Make `verify --strict` enforce both fields.
- [x] Archive a strict-verified product dist proof.

**Acceptance Criteria:**
- Given ProductCard is built, when `ProductCard.wexload.json` is inspected, then it declares `pointerdown`, `focusin`, and `click`.
- Given ProductCard is built, when `report.json` is inspected, then it mirrors the same trigger events.
- Given `ProductCard.wexload.json` is missing `pointerdown`, when `wexc verify --strict` runs, then it fails.
- Given the archived dist, when `wexc verify --strict` runs, then it passes with zero JS core.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test wasm_loading`
- `cargo test -p wex_compiler --test report report_declares_performance_hydration_and_transfer_sizes`
- `cargo test -p wexc --test cli verify_strict`
- `wexc build --out _bmad-output/benchmark-runs/product-runtime-lazy-contract-2026-08-06/dist fixtures/ProductCard.wex`
- `wexc verify --strict _bmad-output/benchmark-runs/product-runtime-lazy-contract-2026-08-06/dist`

