# 17-23 — Rust Runtime Engine Lazy Dispatch

Status: done
Date: 2026-08-06

## Intent

Turn the runtime adapter plan into an executable Rust lifecycle model.

## Scope

- `wex_runtime_wasm` now contains runtime plan structs and `RuntimeEngine`.
- The engine mounts listener bindings, ensures Wasm readiness before dispatch, applies patch batches, and runs cleanup.
- Runtime plans requiring core JS are rejected.
- Generated runtime adapter dispatch now normalizes `onClick` to DOM event `click`.

## Key Result

Archived proof: `_bmad-output/benchmark-runs/rust-runtime-engine-lazy-dispatch-2026-08-06`.

- Runtime tests passed.
- Listener event: `click`.
- Dispatch event: `click`.
- Wasm entrypoint: `ProductCard_onClick_n1`.
- Patch host binding: `dom.apply_patch_batch`.
- Core JS required: `false`.

## Verification

- `cargo test -p wex_runtime_wasm` passed with `5 passed`.
- `cargo test -p wex_compiler --test runtime_adapter` passed.
- Generated `runtime-adapter` inspect output is coherent with the runtime engine.
