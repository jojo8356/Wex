---
title: '17-33 Runtime DOM Memory Table'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-33-runtime-dom-memory-table.md'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning runtime tests">

## Intent

**Problem:** the runtime needed explicit memory/accounting proof for DOM lifecycle instead of only counting attached listeners.

**Approach:** add a Rust-only memory table for opaque DOM handles, active listeners and transient patch buffers, with blocking cleanup validation.

## Evidence Summary

| Field | Value |
|-------|-------|
| Runtime core language | Rust |
| JS core added | No |
| DOM references in Wasm memory | No, opaque IDs only |
| Mount memory | 2 DOM handles, 1 listener, 0 patch buffers |
| Dispatch retention | 0 patch buffers retained |
| Unmount memory | 0 handles, 0 listeners, 0 patch buffers |
| Missing `listener.detach` | rejected |
| Missing `component.unmount` | rejected |
| Targeted tests | `cargo test -p wex_runtime_wasm` passed |

## Interpretation

**Proved:** Wex now has a concrete Rust-side model for DOM memory ownership and cleanup. The browser still owns actual DOM nodes; Wex owns only stable IDs and lifecycle obligations.

**Still true:** this is not a full browser DOM adapter yet. It is the memory/lifecycle invariant that the browser adapter must satisfy.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- memory table and validation.
- `crates/wex_runtime_wasm/tests/runtime_engine.rs` -- memory lifecycle and failure cases.
- `crates/wex_runtime_wasm/tests/runtime_host.rs` -- host-call path memory checks.

## Tasks & Acceptance

**Execution:**
- [x] Runtime memory table added.
- [x] Public memory stats added.
- [x] Mount/dispatch/unmount memory tests added.
- [x] Cleanup validation tests added.
- [x] Host path memory tests added.

**Acceptance Criteria:**
- Given runtime mount, memory stats expose active opaque resources.
- Given runtime dispatch, transient patch buffer is released.
- Given runtime unmount, no resources remain retained.
- Given incomplete cleanup plan, validation fails before host calls attach listeners.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_runtime_wasm`

