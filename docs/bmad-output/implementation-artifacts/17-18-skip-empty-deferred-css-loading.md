# 17-18 — Skip Empty Deferred CSS Loading

Status: done
Date: 2026-08-05

## Intent

Remove the useless post-FCP network request for empty deferred CSS while preserving strict artifact consistency.

## Scope

- `benchmark-harness` now reads the deferred CSS artifact.
- If the artifact is empty or whitespace-only, generated benchmark HTML omits `loadDeferredCss`.
- The deferred CSS file is still copied and still appears in the report outputs.

## Key Result

Archived run: `_bmad-output/benchmark-runs/real-browser-skip-empty-deferred-2026-08-05`.

- Wex application transfer: `2161` bytes, down from `2461`.
- Wex application critical transfer: `1734` bytes, unchanged.
- Wex app transfer ratio: vanilla `1.041`, React `0.622`, Svelte `0.890`.

## Verification

- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness` passed.
- Real browser archive passed strict app transfer and ratio gates.
