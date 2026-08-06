# 17-4 — Benchmark Baseline Fixtures

Status: done
Date: 2026-08-05

## Intent

Generate comparable browser benchmark baseline pages from the same Wex ProductCard output.

## Scope

- Added `--with-baselines` to `wexc benchmark-harness`.
- Generated `manual-html-css` baseline with no script.
- Generated `vanilla-js-minimal` baseline with a minimal event listener marked as baseline application JS.
- Added manifest baseline entries.
- Added CLI regression coverage.

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli`

## Remaining Work

- Add automated browser execution when a headless browser is available.
- Add React/Svelte baselines only after deciding to add a JS package manager/toolchain to the repo.
