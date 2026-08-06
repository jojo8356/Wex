# 17-19 — Split Initial and Deferred Loading Budgets

Status: done
Date: 2026-08-06

## Intent

Make local performance budgets truthful for loading: first render and deferred Wasm interactivity are now measured separately.

## Scope

- `benchmark-run` now emits:
  - `deferred_interactivity_transfer_bytes`
  - `deferred_interactivity_request_count`
  - `total_application_transfer_bytes`
  - `total_application_request_count`
- `initial_transfer_bytes` now excludes Wasm when `wasm_blocks_first_render:false`.
- Added `--max-deferred-interactivity-bytes`.
- Generated runtime crates now include `[workspace]`, so builds inside the Wex workspace do not fail.

## Key Result

Archived run: `_bmad-output/benchmark-runs/benchmark-run-split-loading-2026-08-06`.

- Initial render: `412` bytes, `2` requests.
- Deferred interactivity: `127` bytes, `1` request.
- Total application: `539` bytes, `3` requests.
- JS core: `0` bytes.

## Verification

- `cargo test -p wex_compiler --test benchmark` passed.
- `cargo test -p wex_compiler --test emit_wasm` passed.
- `cargo test -p wexc --test cli benchmark_run` passed.
- Archive build under `_bmad-output/.../dist` passed, proving the generated Cargo workspace fix.
