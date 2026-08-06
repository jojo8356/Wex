---
title: '17-27 Host Adapter Transfer Accounting'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-26-browser-host-adapter-artifact.md'
  - '_bmad-output/benchmark-runs/host-adapter-transfer-accounting-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** `ProductCard.host.js` was generated and verified, but its transfer cost was not included in `benchmark-run`. This made loading numbers too optimistic.

**Approach:** add `host_adapter_js_bytes` as a first-class benchmark metric, include it in initial transfer and request count, keep `js_bytes` as zero core/application JS, and expose a CLI budget gate `--max-host-adapter-js-bytes`.

## Boundaries & Constraints

**Always:** host adapter bytes are measured separately from core/application JS; initial transfer includes the adapter because the harness loads it with `defer`; `zero_js_core` remains based on core JS and parser-blocking JS, not on the declared host adapter.

**Ask First:** changing adapter loading from initial `defer` to lazy interaction loading, or counting the adapter as core JS dependency.

**Never:** do not hide host adapter transfer from total application transfer; do not weaken `--max-js-bytes 0`.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/benchmark/mod.rs` -- benchmark metric schema and JSON emission.
- `crates/wexc/src/main.rs` -- benchmark-run metric calculation and host adapter budget gate.
- `crates/wex_compiler/tests/benchmark.rs` -- benchmark schema tests.
- `crates/wexc/tests/cli.rs` -- CLI budget and metric tests.

## Tasks & Acceptance

**Execution:**
- [x] Add `host_adapter_js_bytes` metric.
- [x] Include host adapter bytes in initial transfer.
- [x] Include host adapter request in initial request count.
- [x] Add `--max-host-adapter-js-bytes`.
- [x] Add negative budget test.
- [x] Archive benchmark-run proof.

**Acceptance Criteria:**
- Given ProductCard dist, when `benchmark-run` executes, then `host_adapter_js_bytes` reports `ProductCard.host.js` size.
- Given `--max-js-bytes 0`, when host adapter exists, then benchmark still passes because core/application JS is zero.
- Given `--max-host-adapter-js-bytes 1`, when host adapter is larger, then benchmark fails and writes no report.
- Given benchmark-run output, when inspected, then total application transfer includes HTML, CSS, host adapter and deferred Wasm.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test benchmark`
- `cargo test -p wexc --test cli benchmark_run`
- `wexc benchmark-run --out _bmad-output/benchmark-runs/host-adapter-transfer-accounting-2026-08-06/benchmark-run.json --max-js-bytes 0 --max-host-adapter-js-bytes 2000 --max-initial-requests 3 --max-deferred-interactivity-bytes 200 _bmad-output/benchmark-runs/host-adapter-transfer-accounting-2026-08-06/dist`

