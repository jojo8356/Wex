---
title: '18-7 Keyed List Host DOM Execution'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-18-7-keyed-list-host-dom-execution.md'
  - '_bmad-output/benchmark-runs/keyed-list-host-dom-exec-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** keyed list diff ops were machine-readable but not executed by the browser host adapter.

**Approach:** make the declared browser host operation apply compact/audit keyed payloads to DOM rows anchored at the Wex template boundary.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-host-dom-exec-2026-08-06`.

| Field | Value |
|-------|-------|
| Host method | `dom_apply_keyed_list_patch` |
| Supported ops | `insert`, `delete`, `move`, `update` |
| Row identity | `data-wex-key` |
| Node execution test | pass |
| Host adapter JS | 3582 bytes |
| Runtime compact JSON | 314 bytes |
| Patch compact JSON | 113 bytes |
| Wasm bytes | 127 |
| Core JS bytes | 0 |
| Initial transfer | 594 bytes |
| Deferred interactivity transfer | 4136 bytes |
| Total application transfer | 4730 bytes |
| `cargo test` | pass |

## Interpretation

**Proved:** Wex now has an executable browser-side keyed list host operation. The core app still ships 0 JS, and the host adapter remains an explicit platform boundary rather than framework runtime.

**Tradeoff:** payload production from real state changes is still future work. This story proves host execution once payloads exist.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- DOM execution logic.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- Node DOM execution test.
- `crates/wexc/tests/cli.rs` -- budget updates.
- `_bmad-output/benchmark-runs/keyed-list-host-dom-exec-2026-08-06/benchmark-run.json` -- metrics.

## Tasks & Acceptance

**Execution:**
- [x] Implement keyed insert/delete/move/update.
- [x] Support compact single-op payloads.
- [x] Add Node execution test.
- [x] Preserve ProductCard benchmark gates.
- [x] Archive proof.

**Acceptance Criteria:**
- Given test payloads, host adapter mutates DOM to the expected keyed row.
- Given benchmark, core JS stays 0.
- Given full tests, all pass.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo test`
