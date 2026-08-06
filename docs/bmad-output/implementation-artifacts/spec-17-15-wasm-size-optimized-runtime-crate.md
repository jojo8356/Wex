---
title: '17-15 Wasm Size Optimized Runtime Crate'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-14-browser-critical-path-transfer-accounting.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** After critical-path accounting, Wex's remaining excess transfer was mostly post-FCP Wasm/artifact cost. The generated Rust runtime crate used Cargo defaults for release builds instead of an explicit size profile.

**Approach:** Add a size-optimized `[profile.release]` to generated runtime crates: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, and `strip = true`.

## Evidence Summary

| Metric | Before | After |
|--------|--------|-------|
| ProductCard.wasm bytes | 438 | 127 |
| Wex total transfer bytes | 5622 | 5311 |
| Wex post-FCP transfer bytes | 1038 | 727 |
| Wex app critical estimate bytes | 1734 | 1734 |

Archived optimized run: `_bmad-output/benchmark-runs/real-browser-size-opt-2026-08-05`.

## Boundaries & Constraints

**Always:** The generated runtime crate remains Rust/Wasm-first and has no JS core dependency. Size optimization must not remove exported handler entrypoints.

**Ask First:** Adding external binary optimizers such as `wasm-opt` or toolchain-specific post-processing belongs in a later story.

**Never:** Do not trade Wasm-first core for JS fallback to reduce bytes.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated Cargo release profile.
- `crates/wex_compiler/tests/emit_wasm.rs` -- release profile assertions.
- `_bmad-output/benchmark-runs/real-browser-size-opt-2026-08-05/browser-run.json`
- `_bmad-output/benchmark-runs/real-browser-size-opt-2026-08-05/summary.json`

## Tasks & Acceptance

**Execution:**
- [x] Add size-oriented release profile to generated runtime crate.
- [x] Assert generated Cargo manifest contains the size profile.
- [x] Rebuild ProductCard and verify Wasm byte reduction.
- [x] Run and archive real browser benchmark after optimization.
- [x] Verify optimized archive with evidence and transfer gates.

**Acceptance Criteria:**
- Given ProductCard builds, when Wasm artifact size is inspected, then it is lower than the previous 438-byte artifact.
- Given optimized browser evidence, when `benchmark-browser-verify` runs with `--max-transfer-bytes 5500`, then it passes.
- Given Wex critical-path accounting, when app critical estimate is inspected, then it remains below vanilla/React/Svelte baselines.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo run -q -p wexc -- build --out <tmp> fixtures/ProductCard.wex`
- `node collect-browser-metrics.mjs --runs 2 --trace-dir traces-size-opt > browser-run-size-opt.json`
- `wexc benchmark-browser-verify --min-runs 2 --require-traces --max-transfer-bytes 5500 ... _bmad-output/benchmark-runs/real-browser-size-opt-2026-08-05/browser-run.json`
- `cargo fmt && cargo test`
