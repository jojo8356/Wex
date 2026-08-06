---
title: '17-32 Compact Host Adapter JS'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-31-browser-host-adapter-gates.md'
  - '_bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the browser host adapter is intentionally outside Wex core JS, but its payload still affects lazy interactivity loading. The previous artifact was 1409 bytes and needed a tighter budget before extending the host boundary.

**Approach:** compact the generated adapter while preserving the auditable header, host module declaration, import names, numeric boundary parameter evidence, global adapter registration, and zero-JS core accounting.

## Boundaries & Constraints

**Always:** keep `core_js_required: false`; keep `globalThis.__WEX_BROWSER_HOST_ADAPTER__`; keep all MVP host imports visible to `verify --strict`; keep the host adapter lazily loaded after first interaction.

**Ask First:** changing the browser host ABI shape, removing the generated adapter artifact, or counting host adapter bytes as Wex core JS.

**Never:** hide host adapter bytes from performance reports; inline the adapter into initial HTML; introduce a runtime JS dependency in the Wex core.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- compact host adapter emitter.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- compact-size and host boundary evidence tests.
- `crates/wexc/tests/cli.rs` -- build artifact and benchmark budget coverage.
- `_bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/summary.json` -- archived benchmark proof.

## Tasks & Acceptance

**Execution:**
- [x] Compact generated `ProductCard.host.js`.
- [x] Preserve strict verification markers and import names.
- [x] Add compiler-level compactness test below 900 bytes.
- [x] Add CLI coverage proving emitted artifact remains below 900 bytes.
- [x] Run artifact benchmark with `--max-host-adapter-js-bytes 900`.
- [x] Run real browser benchmark and strict browser gates.

**Acceptance Criteria:**
- Given `ProductCard.wex`, when the browser host adapter is emitted, then it is below 900 bytes.
- Given `wexc verify --strict`, when run on the compact build, then the host adapter still satisfies the browser host contract.
- Given `wexc benchmark-run --max-host-adapter-js-bytes 900`, when run on the compact build, then the benchmark passes.
- Given the real browser harness, when run with two Playwright runs and traces, then host adapter and Wasm lazy triggers remain `pointerdown`.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo run -q -p wexc -- benchmark-run --out _bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/benchmark-run.json --max-js-bytes 0 --max-host-adapter-js-bytes 900 --max-initial-requests 2 --max-deferred-interactivity-bytes 900 _bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/dist`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --max-host-adapter-download-ms 30 --require-host-adapter-lazy-trigger pointerdown --require-wasm-lazy-trigger pointerdown _bmad-output/benchmark-runs/compact-host-adapter-real-run-2026-08-06/browser-run.json`

