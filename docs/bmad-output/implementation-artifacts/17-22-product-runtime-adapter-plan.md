# 17-22 — Product Runtime Adapter Plan

Status: done
Date: 2026-08-06

## Intent

Add a product runtime adapter artifact that ties lazy Wasm loading, listener attachment, handler dispatch, patch batching and cleanup into one verifiable plan.

## Scope

- New artifact: `ProductCard.runtime.json`.
- New report output: `outputs.runtime_adapter`.
- New inspect target: `runtime-adapter`.
- `verify --strict` validates the adapter lifecycle and lazy click listener contract.

## Key Result

Archived proof: `_bmad-output/benchmark-runs/product-runtime-adapter-plan-2026-08-06`.

- Strategy: `rust_wasm_host_adapter`.
- Core JS required: `false`.
- Trigger events: `pointerdown`, `focusin`, `click`.
- Runtime phases: attach listeners, ensure Wasm ready, dispatch handler, apply patch batch, cleanup listeners.
- Zero JS core: true.

## Verification

- Runtime adapter unit tests passed.
- Build, inspect, harness and strict verify CLI tests passed.
- Archived dist passes `wexc verify --strict`.
