---
title: '17-24 Rust Runtime Host Boundary'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-24-rust-runtime-host-boundary.md'
  - '_bmad-output/benchmark-runs/rust-runtime-host-boundary-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning runtime tests">

## Intent

**Problem:** le moteur runtime Rust pouvait exécuter le lifecycle abstrait, mais les opérations navigateur restaient implicites. Cela laissait trop de place à un adaptateur JS non contrôlé.

**Approach:** ajouter une frontière `RuntimeHost` dans `wex_runtime_wasm` et prouver avec un host fake que les appels Web API nécessaires sont explicitement pilotés par le moteur Rust.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/rust-runtime-host-boundary-2026-08-06`.

| Field | Value |
|-------|-------|
| Runtime crate | `wex_runtime_wasm` |
| Runtime tests | passed |
| Pure engine tests | 5 |
| Host boundary tests | 3 |
| Core JS required | false |
| Mount operation | `attach_listener` |
| Dispatch order | `ensure_wasm_ready`, `dispatch_handler`, `apply_patch_batch` |
| Cleanup operations | `component.unmount`, `listener.detach` |
| Missing dispatch host calls | 0 |

## Interpretation

**Proved:** the runtime core now owns the lifecycle order across the Web API boundary. A browser adapter can implement `RuntimeHost` without moving dispatch semantics into JS.

**Guarded:** invalid core-JS plans are rejected before listener attachment, and incomplete dispatch bindings fail before any dispatch-side host call.

**Next target:** implement the real browser adapter that maps `RuntimeHost` to `EventTarget`, DOM handles, Wasm module readiness and patch-batch application.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- `RuntimeHost`, host-aware mount/dispatch/unmount, shared dispatch resolution.
- `crates/wex_runtime_wasm/tests/runtime_engine.rs` -- unchanged pure lifecycle coverage.
- `crates/wex_runtime_wasm/tests/runtime_host.rs` -- fake host coverage for Web API boundary order and failure behavior.
- `_bmad-output/benchmark-runs/rust-runtime-host-boundary-2026-08-06/runtime-test-output.txt` -- archived runtime test output.
- `_bmad-output/benchmark-runs/rust-runtime-host-boundary-2026-08-06/summary.json` -- machine-readable proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add `RuntimeHost` trait.
- [x] Add `mount_with_host`, `dispatch_with_host`, and `unmount_with_host`.
- [x] Share listener/dispatch resolution between pure and host runtime paths.
- [x] Test host operation order with a fake host.
- [x] Test dispatch failure does not call host dispatch operations.
- [x] Test core JS rejection happens before host listener attachment.
- [x] Archive runtime proof.

**Acceptance Criteria:**
- Given a ProductCard-like runtime plan, when `mount_with_host` runs, then `attach_listener(8, "click")` is called and Wasm is still lazy.
- Given a click event, when `dispatch_with_host` runs, then host calls happen in readiness, handler, patch order.
- Given a missing dispatch binding, when `dispatch_with_host` fails, then no host dispatch operation runs.
- Given a plan requiring core JS, when mounted with host, then validation rejects it before host mutation.
- Given unmount, when `unmount_with_host` runs, then component and listener cleanup are applied.

## Verification

**Commands:**
- `cargo test -p wex_runtime_wasm`

