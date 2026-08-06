---
title: '17-25 Browser Host Import ABI'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-25-browser-host-import-abi.md'
  - '_bmad-output/benchmark-runs/browser-host-import-abi-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning runtime tests">

## Intent

**Problem:** direct DOM access from portable browser Wasm remains unavailable in current mainstream WebAssembly browser integration. Wex needed a concrete contract that avoids hidden JS semantics while still making a browser adapter possible.

**Approach:** declare a Rust-owned host import ABI with one module and six operations covering listener attach/detach, Wasm readiness, handler dispatch, patch batch and component unmount.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-host-import-abi-2026-08-06`.

| Field | Value |
|-------|-------|
| Runtime crate | `wex_runtime_wasm` |
| Runtime tests | passed |
| Host ABI tests | 3 |
| Host module | `wex_browser_host` |
| Import count | 6 |
| Boundary params | `u32` only |
| JS core module/name | none |

## Interpretation

**Proved:** Wex now has an explicit ABI between the Wasm runtime core and the browser platform adapter.

**Decision:** the Wex core owns semantics; a platform host only satisfies declared imports. Any JS used by a browser today is an adapter implementation detail that must remain generated, auditable, measured and declared outside the language core.

**Next target:** generate or hand-build the first browser adapter implementation for this ABI and wire it into the benchmark harness.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- host ABI types and import table.
- `crates/wex_runtime_wasm/tests/runtime_host_abi.rs` -- ABI contract tests.
- `_bmad-output/benchmark-runs/browser-host-import-abi-2026-08-06/runtime-test-output.txt` -- archived test output.
- `_bmad-output/benchmark-runs/browser-host-import-abi-2026-08-06/summary.json` -- machine-readable proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add `RuntimeHostOperation`.
- [x] Add `RuntimeHostImport`.
- [x] Add `RUNTIME_HOST_IMPORT_MODULE`.
- [x] Add `RUNTIME_HOST_IMPORTS`.
- [x] Test operation completeness.
- [x] Test non-JS module/name.
- [x] Test numeric boundary params.
- [x] Archive proof.

**Acceptance Criteria:**
- Given `runtime_host_imports()`, when tests inspect it, then all six MVP host operations are present.
- Given ABI imports, when tests scan module and name, then no import is named as JS core.
- Given ABI params, when tests scan them, then they are all `u32`.

## Verification

**Commands:**
- `cargo test -p wex_runtime_wasm`

