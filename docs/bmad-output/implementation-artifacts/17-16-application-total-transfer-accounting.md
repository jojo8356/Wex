# 17-16 — Application Total Transfer Accounting

Status: done
Date: 2026-08-05

## Intent

Separate raw browser transfer from estimated application transfer so benchmark tooling bytes do not pollute total-size comparisons.

## Scope

- Added browser metrics:
  - `application_transfer_estimate_bytes`
  - `benchmark_tooling_total_bytes`
- Added verifier gate:
  - `--max-application-transfer-bytes`
- Archived real browser evidence under `_bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05`.

## Key Result

Wex raw transfer: `5311` bytes. Wex estimated application transfer: `2461` bytes. Wex estimated application critical transfer remains `1734` bytes.

## Verification

- Targeted browser verify tests passed.
- Real browser archive passed `benchmark-browser-verify --max-application-transfer-bytes 2500`.
