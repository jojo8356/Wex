---
title: '17-32 Compact Host Adapter JS'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-32-compact-host-adapter-js.md'
  - '_bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** lazy interactivity still had an avoidable host adapter payload.

**Approach:** reduce the generated adapter to a compact audited contract artifact and enforce the new size ceiling in compiler and CLI tests.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06`.

| Field | Value |
|-------|-------|
| Previous host adapter | 1409 bytes |
| Compact host adapter | 703 bytes |
| Reduction | 706 bytes / 50.1% |
| Wex core JS | 0 bytes |
| Initial transfer | 412 bytes |
| Initial requests | 2 |
| Deferred interactivity transfer | 830 bytes |
| Total static application transfer | 1242 bytes |
| Browser run count | 2 |
| Browser FCP median / p95 | 36 ms / 60 ms |
| Browser LCP median / p95 | 36 ms / 60 ms |
| CLS median | 0 |
| Long tasks median | 0 |
| Host adapter trigger | `pointerdown` |
| Host adapter download range | 5.9 ms to 14.9 ms |
| Wasm trigger | `pointerdown` |
| Wasm instantiate median / p95 | 10.5 ms / 27.9 ms |
| Synthetic interaction latency median / p95 | 9.6 ms / 17.2 ms |

## Interpretation

**Proved:** the host adapter can stay outside the core, stay lazy, stay auditable, and fit below a 900 byte ceiling.

**Still true:** this is a browser host bridge artifact, not Wex core JS. It is measured separately so the compiler can continue reporting what still depends on browser JS host glue.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- compact JS emitter.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- adapter marker, numeric boundary, and size tests.
- `crates/wexc/tests/cli.rs` -- CLI size and benchmark budget tests.
- `_bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/browser-run.json` -- real browser proof.
- `_bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/traces/` -- trace proof.

## Tasks & Acceptance

**Execution:**
- [x] Compact emitter.
- [x] Keep strict verify compatibility.
- [x] Add size guard.
- [x] Rebuild ProductCard.
- [x] Run artifact benchmark with host adapter budget.
- [x] Run Playwright browser benchmark with traces.
- [x] Run browser verify with lazy trigger and download gates.

**Acceptance Criteria:**
- Given compact output, `ProductCard.host.js` is 703 bytes and below 900 bytes.
- Given artifact benchmark, Wex core JS remains 0 bytes.
- Given browser verification, host adapter and Wasm triggers are both `pointerdown`.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo run -q -p wexc -- verify --strict _bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/dist`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --max-fcp-ms 100 --max-lcp-ms 120 --max-cls 0.01 --max-long-tasks 0 --max-total-blocking-ms 1 --max-interaction-latency-ms 20 --max-wasm-instantiate-ms 60 --require-wasm-lazy-trigger pointerdown --max-host-adapter-download-ms 30 --require-host-adapter-lazy-trigger pointerdown --max-application-critical-transfer-bytes 2000 --max-application-transfer-bytes 5000 _bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/browser-run.json`

