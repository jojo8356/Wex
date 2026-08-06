# 17-21 — Product Runtime Lazy Wasm Contract

Status: done
Date: 2026-08-06

## Intent

Move lazy Wasm interaction from benchmark-only proof into product build artifacts as a strict runtime contract.

## Scope

- `.wexload.json` declares:
  - `trigger_events:["pointerdown","focusin","click"]`
  - `readiness_contract:"wasm_ready_before_handler_dispatch"`
- `report.json` mirrors the same contract in `performance.loading`.
- `verify --strict` rejects missing lazy trigger events or readiness contract.

## Key Result

Archived proof: `_bmad-output/benchmark-runs/product-runtime-lazy-contract-2026-08-06`.

- JS core: `[]`, `0` bytes.
- Parser-blocking JS: `0`.
- Wasm blocks first render: `false`.
- Lazy triggers: `pointerdown`, `focusin`, `click`.
- Readiness contract: `wasm_ready_before_handler_dispatch`.

## Verification

- `cargo test -p wex_compiler --test wasm_loading` passed.
- `cargo test -p wex_compiler --test report report_declares_performance_hydration_and_transfer_sizes` passed.
- `cargo test -p wexc --test cli verify_strict` passed.
- Archived dist passes `wexc verify --strict`.
