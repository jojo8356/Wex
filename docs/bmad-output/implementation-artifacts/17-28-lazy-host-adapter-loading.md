---
title: '17-28 Lazy Host Adapter Loading'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-28-lazy-host-adapter-loading.md'
  - '_bmad-output/benchmark-runs/lazy-host-adapter-loading-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** host adapter JS was declared and measured, but loaded too early.

**Approach:** lazy-load host adapter on the same user-interaction trigger as Wasm and move its bytes into deferred interactivity accounting.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/lazy-host-adapter-loading-2026-08-06`.

| Field | Before 17-28 | After 17-28 |
|-------|--------------|-------------|
| Initial transfer | 1821 bytes | 412 bytes |
| Initial requests | 3 | 2 |
| Deferred interactivity transfer | 127 bytes | 1536 bytes |
| Deferred interactivity requests | 1 | 2 |
| Total application transfer | 1948 bytes | 1948 bytes |
| `js_bytes` | 0 | 0 |
| `host_adapter_js_bytes` | 1409 | 1409 |
| Zero JS core | true | true |

## Interpretation

**Proved:** Wex now keeps the host adapter out of the initial transfer path while still measuring it and including it in total application transfer.

**Known gap:** real Playwright browser collection was attempted but skipped by environment: Playwright is not installed.

**Next target:** install/use Playwright in the environment or add a dependency-free browser-run fallback, then verify `host_adapter_lazy_trigger` in a real browser run.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- lazy loading and benchmark-run accounting.
- `crates/wexc/tests/cli.rs` -- CLI and harness tests.
- `crates/wex_compiler/tests/benchmark.rs` -- benchmark JSON tests.
- `_bmad-output/benchmark-runs/lazy-host-adapter-loading-2026-08-06/benchmark-run.json` -- archived benchmark proof.

## Tasks & Acceptance

**Execution:**
- [x] Lazy load `ProductCard.host.js`.
- [x] Preserve strict host adapter artifact verification.
- [x] Move host adapter bytes to deferred interactivity metrics.
- [x] Update CLI tests.
- [x] Archive proof.

**Acceptance Criteria:**
- Given benchmark-run, when inspected, then initial transfer is reduced by exactly host adapter bytes.
- Given harness HTML, when inspected, then host adapter is dynamically loaded on trigger.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test benchmark`
- `cargo test -p wexc --test cli`

