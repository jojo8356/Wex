# 17-20 — Lazy Wasm Interaction Trigger Benchmark

Status: done
Date: 2026-08-06

## Intent

Prove Wex can delay Wasm startup until an interaction signal instead of starting it automatically after FCP.

## Scope

- Browser harness no longer uses `requestIdleCallback` for Wasm.
- Wasm starts on `pointerdown`, `focusin`, or `click`.
- Runner snapshots pre-interaction resources before triggering Wasm.
- Added verifier gate `--require-wasm-lazy-trigger`.

## Key Result

Archived run: `_bmad-output/benchmark-runs/real-browser-lazy-interaction-2026-08-06`.

- Wex lazy trigger: `pointerdown`.
- Wex app critical transfer: `1734` bytes.
- Wex app total transfer: `2161` bytes.
- Wex post-FCP transfer: `427` bytes.
- Wasm download/compile/instantiate: `5.6 ms`.
- Synthetic interaction latency: `14.9 ms`.

## Verification

- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness` passed.
- `cargo test -p wexc --test cli benchmark_browser_verify` passed with `14 passed`.
- Real browser archive passed strict budget and lazy-trigger gates.
