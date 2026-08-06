---
title: '17-19 Split Initial and Deferred Loading Budgets'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-18-skip-empty-deferred-css-loading.md'
  - '_bmad-output/benchmark-runs/benchmark-run-split-loading-2026-08-06/benchmark-run.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** `benchmark-run` counted `html + css + deferred_css + wasm` as `initial_transfer_bytes` even when the report declared `wasm_blocks_first_render:false`. That made the local loading budget stricter than the actual loading model and hid the difference between first render and deferred interactivity.

**Approach:** split benchmark-run metrics into:

- `initial_transfer_bytes` and `initial_request_count` for first render.
- `deferred_interactivity_transfer_bytes` and `deferred_interactivity_request_count` for Wasm/deferred CSS work that does not block first render.
- `total_application_transfer_bytes` and `total_application_request_count` for full artifact accounting.

Also make generated runtime crates workspace-safe by adding an empty `[workspace]` table to their generated `Cargo.toml`. This prevents `wexc build --out <path-inside-workspace>` from failing when Cargo tries to attach `.wex-wasm-build` to the parent Wex workspace.

## Evidence Summary

Archived local run: `_bmad-output/benchmark-runs/benchmark-run-split-loading-2026-08-06`.

| Metric | Value |
|--------|-------|
| Initial transfer | 412 bytes |
| Initial requests | 2 |
| Deferred interactivity transfer | 127 bytes |
| Deferred interactivity requests | 1 |
| Total application transfer | 539 bytes |
| Total application requests | 3 |
| JS bytes | 0 |
| Wasm blocks first render | false |

## Interpretation

**Proved:** Wex now has a truthful local loading budget: first render is measured separately from deferred Wasm interactivity. The benchmark can block regressions in either phase without mixing them.

**Proved:** building into a directory under the Wex workspace no longer breaks generated Wasm crates.

**Next target:** implement and benchmark a production runtime strategy that fetches/instantiates Wasm only when the first relevant interaction is imminent or triggered, while keeping interaction latency within budget.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/benchmark/mod.rs` -- new benchmark metrics emitted in JSON.
- `crates/wexc/src/main.rs` -- benchmark-run calculation and `--max-deferred-interactivity-bytes` gate.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- generated Cargo.toml now includes `[workspace]`.
- `crates/wex_compiler/tests/benchmark.rs` -- JSON coverage for split loading metrics.
- `crates/wex_compiler/tests/emit_wasm.rs` -- nested workspace build coverage.
- `crates/wexc/tests/cli.rs` -- CLI coverage for split loading budgets.
- `_bmad-output/benchmark-runs/benchmark-run-split-loading-2026-08-06/benchmark-run.json` -- archived local evidence.

## Tasks & Acceptance

**Execution:**
- [x] Split first-render transfer from deferred interactivity transfer.
- [x] Split first-render request count from deferred interactivity request count.
- [x] Keep total application transfer/request metrics.
- [x] Add `--max-deferred-interactivity-bytes`.
- [x] Make generated runtime crates safe inside the parent workspace.
- [x] Archive a benchmark-run proof inside `_bmad-output`.

**Acceptance Criteria:**
- Given ProductCard has deferred Wasm, when `benchmark-run` emits metrics, then `initial_transfer_bytes` excludes Wasm bytes.
- Given ProductCard has deferred Wasm, when `benchmark-run` emits metrics, then `deferred_interactivity_transfer_bytes` includes Wasm bytes.
- Given `--max-deferred-interactivity-bytes 1`, when `benchmark-run` runs on ProductCard, then it fails and writes no report.
- Given `wexc build --out _bmad-output/.../dist`, when the runtime crate is generated under `.wex-wasm-build`, then Cargo builds it without parent workspace errors.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test benchmark`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wexc --test cli benchmark_run`
- `wexc build --out _bmad-output/benchmark-runs/benchmark-run-split-loading-2026-08-06/dist fixtures/ProductCard.wex`
- `wexc benchmark-run --max-initial-transfer-bytes 500 --max-initial-requests 2 --max-js-bytes 0 --max-host-boundary-calls 1 --max-patch-ops 1 --max-deferred-interactivity-bytes 200 _bmad-output/benchmark-runs/benchmark-run-split-loading-2026-08-06/dist`

