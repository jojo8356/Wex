---
title: '17-22 Product Runtime Adapter Plan'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-21-product-runtime-lazy-wasm-contract.md'
  - '_bmad-output/benchmark-runs/product-runtime-adapter-plan-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning build/verify">

## Intent

**Problem:** Product artifacts declared the lazy Wasm loading contract, but there was no dedicated machine-readable runtime adapter plan that ties bindings, lazy readiness, handler dispatch, patch batching and cleanup together.

**Approach:** add `ProductCard.runtime.json`, a zero-JS-core runtime adapter plan. It describes the host/runtime lifecycle:

- `attach_listeners`
- `ensure_wasm_ready`
- `dispatch_handler`
- `apply_patch_batch`
- `cleanup_listeners`

The plan consumes the existing binding plan, patch plan and `.wexload.json` contract. `wexc verify --strict` now requires and validates it.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/product-runtime-adapter-plan-2026-08-06`.

| Field | Value |
|-------|-------|
| Output | `ProductCard.runtime.json` |
| Strategy | `rust_wasm_host_adapter` |
| Core JS required | `false` |
| Wasm loading | `defer_until_interactive` |
| Trigger events | `pointerdown`, `focusin`, `click` |
| Readiness contract | `wasm_ready_before_handler_dispatch` |
| Listener bindings | 1 |
| Dispatch bindings | 1 |
| Cleanup bindings | 2 |
| Zero JS core | true |

## Interpretation

**Proved:** Wex now emits a product runtime adapter contract that can be consumed by a future host implementation without inventing behavior outside the compiler. The plan keeps JavaScript out of the core and makes listener lifecycle, Wasm readiness and patch dispatch auditable.

**Next target:** implement the actual runtime host against this plan, preferably in Rust/Wasm first, with any JS host surface treated as an explicit browser binding rather than language core.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/runtime_adapter/mod.rs` -- RuntimeAdapterPlan and JSON emitter.
- `crates/wex_compiler/src/lib.rs` -- public exports.
- `crates/wex_compiler/src/report/mod.rs` -- `outputs.runtime_adapter`.
- `crates/wexc/src/main.rs` -- build, inspect, harness copy and strict verification.
- `crates/wex_compiler/tests/runtime_adapter.rs` -- adapter lifecycle coverage.
- `crates/wexc/tests/cli.rs` -- build, inspect, harness and strict verify coverage.
- `_bmad-output/benchmark-runs/product-runtime-adapter-plan-2026-08-06/summary.json` -- archived proof.

## Tasks & Acceptance

**Execution:**
- [x] Add `RuntimeAdapterPlan`.
- [x] Emit `ProductCard.runtime.json` from `wexc build`.
- [x] Add `outputs.runtime_adapter` to `report.json`.
- [x] Add `inspect --emit runtime-adapter`.
- [x] Copy runtime adapter into benchmark harnesses.
- [x] Make `verify --strict` validate runtime adapter schema, phases, lazy trigger events and listener contract.
- [x] Archive a strict-verified product runtime adapter proof.

**Acceptance Criteria:**
- Given ProductCard is built, when the dist is inspected, then `ProductCard.runtime.json` exists.
- Given `report.json` is inspected, then it references `ProductCard.runtime.json`.
- Given `inspect --emit runtime-adapter`, then it emits machine-readable JSON and not Rust debug output.
- Given the runtime adapter loses the lazy click listener contract, when `wexc verify --strict` runs, then it fails.
- Given the archived dist, when `wexc verify --strict` runs, then it passes with zero JS core.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test runtime_adapter`
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts`
- `cargo test -p wexc --test cli verify_strict`
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `wexc build --out _bmad-output/benchmark-runs/product-runtime-adapter-plan-2026-08-06/dist fixtures/ProductCard.wex`
- `wexc verify --strict _bmad-output/benchmark-runs/product-runtime-adapter-plan-2026-08-06/dist`

