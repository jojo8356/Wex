---
title: '17-27 Host Adapter Transfer Accounting'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-27-host-adapter-transfer-accounting.md'
  - '_bmad-output/benchmark-runs/host-adapter-transfer-accounting-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** host adapter JS transfer was not represented in benchmark-run metrics.

**Approach:** make host adapter transfer explicit, gateable and included in total transfer while preserving zero core JS accounting.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/host-adapter-transfer-accounting-2026-08-06`.

| Field | Value |
|-------|-------|
| Benchmark run | passed |
| `js_bytes` | 0 |
| `host_adapter_js_bytes` | 1409 |
| Initial transfer | 1821 |
| Initial requests | 3 |
| Deferred interactivity transfer | 127 |
| Total application transfer | 1948 |
| Total application requests | 4 |
| Zero JS core | true |
| Loading verdict | pass |
| Runtime verdict | pass |

## Interpretation

**Proved:** Wex no longer hides the browser host adapter cost. The adapter is measured separately and included in real transfer totals.

**Tradeoff exposed:** the current declared adapter is 1409 bytes, larger than the tiny ProductCard Wasm. Next optimization target is adapter minification/codegen compaction or lazy adapter loading.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/benchmark/mod.rs` -- metric schema.
- `crates/wexc/src/main.rs` -- benchmark-run accounting and gate.
- `crates/wex_compiler/tests/benchmark.rs` -- schema tests.
- `crates/wexc/tests/cli.rs` -- CLI budget tests.
- `_bmad-output/benchmark-runs/host-adapter-transfer-accounting-2026-08-06/benchmark-run.json` -- archived benchmark output.

## Tasks & Acceptance

**Execution:**
- [x] Add host adapter JS metric.
- [x] Add host adapter bytes to initial transfer.
- [x] Add host adapter request to initial request count.
- [x] Add host adapter budget gate.
- [x] Archive benchmark evidence.

**Acceptance Criteria:**
- Given benchmark-run output, when inspected, then `host_adapter_js_bytes` is present and `js_bytes` remains `0`.
- Given transfer totals, when inspected, then host adapter bytes are included in initial and total application transfer.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test benchmark`
- `cargo test -p wexc --test cli benchmark_run`

