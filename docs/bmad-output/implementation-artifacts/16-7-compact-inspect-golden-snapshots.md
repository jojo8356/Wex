# 16-7 — Compact Inspect Golden Snapshots

Status: done
Date: 2026-08-05

## Intent

Protect compact compiler pass outputs from silent drift by comparing full CLI stdout to committed golden JSON snapshots.

## Scope

- Added snapshots for `typed-ir`, `wex-mir`, `patch-plan`, and `wasm-plan`.
- Added one CLI regression test that runs `wexc inspect --emit <pass>` and compares exact output to the snapshot.
- Kept existing marker tests for larger outputs.

## Code Map

- `crates/wexc/tests/cli.rs`
- `crates/wexc/tests/snapshots/inspect-productcard.typed-ir.json`
- `crates/wexc/tests/snapshots/inspect-productcard.wex-mir.json`
- `crates/wexc/tests/snapshots/inspect-productcard.patch-plan.json`
- `crates/wexc/tests/snapshots/inspect-productcard.wasm-plan.json`

## Verification

- `cargo test -p wexc --test cli`

## Remaining Work

- Snapshot larger outputs after deciding whether to pretty-print inspect JSON.
- Add browser/runtime benchmark execution rather than only benchmark planning.
