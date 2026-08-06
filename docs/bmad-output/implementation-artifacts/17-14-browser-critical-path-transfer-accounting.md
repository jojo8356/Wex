# 17-14 — Browser Critical Path Transfer Accounting

Status: done
Date: 2026-08-05

## Intent

Separate real application critical transfer from benchmark tooling overhead, and defer Wex Wasm/CSS work until after FCP in the browser harness.

## Scope

- Added critical-path browser metrics:
  - `critical_transfer_size_bytes`
  - `post_fcp_transfer_size_bytes`
  - `benchmark_tooling_inline_script_bytes`
  - `application_critical_transfer_estimate_bytes`
  - `critical_request_count`
- Added verify gates:
  - `--max-critical-transfer-bytes`
  - `--max-application-critical-transfer-bytes`
  - `--max-critical-requests`
- Archived corrected real browser evidence under `_bmad-output/benchmark-runs/real-browser-critical-2026-08-05`.

## Key Result

Wex estimated application critical transfer: `1734` bytes.

Baselines:
- manual HTML/CSS: `1705` bytes
- vanilla JS minimal: `2075` bytes
- React hydrated shell: `3473` bytes
- Svelte compiled shell: `2427` bytes

## Verification

- Targeted browser verify tests passed.
- Corrected real browser archive passed evidence and critical-path gates.
