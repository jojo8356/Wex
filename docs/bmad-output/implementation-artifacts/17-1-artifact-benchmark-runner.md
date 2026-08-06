# 17-1 — Artifact Benchmark Runner

Status: done
Date: 2026-08-05

## Intent

Create the first executable benchmark artifact for Wex loading/runtime performance, before introducing real browser timing.

## Scope

- Added `BenchmarkRunReport` with loading/runtime metrics and verdicts.
- Added `wexc benchmark-run --out <file> <dist-dir>`.
- The runner validates `report.json`, measures built artifact byte sizes, counts nonzero initial transfer artifacts, and reports zero-JS / Wasm-first verdicts.
- Added compiler and CLI tests.

## Code Map

- `crates/wex_compiler/src/benchmark/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/benchmark.rs`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wex_compiler --test benchmark`
- `cargo test -p wexc --test cli`

## Remaining Work

- Add a browser runner for actual FCP/LCP/INP/long task timing.
- Add comparison fixtures for manual HTML/CSS, vanilla JS, React hydrated, and Svelte compiled.
- Add budget gates over benchmark-run output.
