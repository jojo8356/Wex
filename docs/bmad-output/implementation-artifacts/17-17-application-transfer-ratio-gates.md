# 17-17 — Application Transfer Ratio Gates

Status: done
Date: 2026-08-05

## Intent

Enforce Wex performance against baselines using application-only transfer bytes, so benchmark tooling cannot distort framework comparisons.

## Scope

- Added verifier gates:
  - `--max-application-transfer-ratio-to <baseline:ratio>`
  - `--max-application-critical-transfer-ratio-to <baseline:ratio>`
- Added pass/fail CLI tests for both gates.
- Verified the gates against the real archived Playwright run.

## Key Result

On `_bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05/browser-run.json`, Wex passes:

- App total transfer ratio: vanilla `<= 1.2`, React `<= 0.8`, Svelte `<= 1.05`.
- App critical transfer ratio: vanilla `<= 0.9`, React `<= 0.6`, Svelte `<= 0.8`.

## Verification

- `cargo test -p wexc --test cli benchmark_browser_verify` passed with `13 passed`.
- Real browser archive passed the new application ratio gates.
