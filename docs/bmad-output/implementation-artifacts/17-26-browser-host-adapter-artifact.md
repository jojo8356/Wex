---
title: '17-26 Browser Host Adapter Artifact'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-26-browser-host-adapter-artifact.md'
  - '_bmad-output/benchmark-runs/browser-host-adapter-artifact-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning build and verify">

## Intent

**Problem:** the browser host bridge was a known requirement but not a generated distribution artifact.

**Approach:** emit a declared `ProductCard.host.js` adapter and wire it into report outputs, strict verification, inspection and benchmark harness generation.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-host-adapter-artifact-2026-08-06`.

| Field | Value |
|-------|-------|
| Build | passed |
| Strict verify | passed |
| Compiler tests | passed |
| CLI tests | passed |
| Host adapter | `ProductCard.host.js` |
| Host adapter size | 1409 bytes |
| Wasm size | 127 bytes |
| Core JS required | false |
| Host module | `wex_browser_host` |
| Host imports | 6 |

## Interpretation

**Proved:** Wex now emits the browser host adapter as an auditable artifact rather than relying on hidden glue.

**Still true:** `report.core.js_dependency` remains empty; the adapter is declared as platform host surface, not language core or framework runtime.

**Next target:** reduce adapter bytes and wire the host adapter into the real browser metric path so benchmark accounting separates host adapter transfer from application/core JS.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- adapter plan and JS emitter.
- `crates/wex_compiler/src/report/mod.rs` -- report output declaration.
- `crates/wexc/src/main.rs` -- build/inspect/verify/harness wiring.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- adapter contract tests.
- `crates/wexc/tests/cli.rs` -- CLI integration tests.
- `_bmad-output/benchmark-runs/browser-host-adapter-artifact-2026-08-06/summary.json` -- archived proof.

## Tasks & Acceptance

**Execution:**
- [x] Add browser host adapter compiler module.
- [x] Emit `ProductCard.host.js` during build.
- [x] Add report output field.
- [x] Add inspect emission.
- [x] Add strict verify gate.
- [x] Add harness inclusion.
- [x] Archive proof.

**Acceptance Criteria:**
- Given a ProductCard build, when dist is inspected, then `ProductCard.host.js` exists and is referenced by report outputs.
- Given strict verification, when `ProductCard.host.js` is missing, then verification fails.
- Given harness generation, when `index.html` is inspected, then the host adapter is included as declared adapter JS.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test browser_host_adapter --test report`
- `cargo test -p wexc --test cli`
- `cargo run -q -p wexc -- build --out _bmad-output/benchmark-runs/browser-host-adapter-artifact-2026-08-06/dist fixtures/ProductCard.wex`
- `cargo run -q -p wexc -- verify --strict _bmad-output/benchmark-runs/browser-host-adapter-artifact-2026-08-06/dist`

