---
title: '17-33 Runtime DOM Memory Table'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/17-32-compact-host-adapter-js.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Wex had a Rust-first host lifecycle, but no explicit runtime memory table proving DOM handles, listeners and patch buffers are owned and released deterministically.

**Approach:** add a Rust runtime memory table that tracks opaque DOM handles, active listeners and transient patch buffers. Validate that every interactive listener has `listener.detach`, and every interactive component has `component.unmount`.

## Boundaries & Constraints

**Always:** DOM objects remain host-owned; Rust/Wasm stores opaque IDs only; cleanup validation is blocking; patch buffers must not stay retained after dispatch.

**Ask First:** changing generated runtime adapter JSON schema or adding browser DOM object storage to Wasm memory.

**Never:** store real DOM references in Rust memory; add JS core; allow interactive components without cleanup bindings.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- `RuntimeMemoryTable`, `RuntimeMemoryStats`, cleanup validation.
- `crates/wex_runtime_wasm/tests/runtime_engine.rs` -- pure Rust memory lifecycle and cleanup rejection tests.
- `crates/wex_runtime_wasm/tests/runtime_host.rs` -- host-boundary lifecycle memory tests.

## Tasks & Acceptance

**Execution:**
- [x] Add runtime memory stats for DOM handles, listeners, patch buffers and retained-after-unmount.
- [x] Track listener node handles and component root handles during mount.
- [x] Treat patch buffers as transient during dispatch.
- [x] Release all handles/listeners/buffers on unmount.
- [x] Reject listeners without matching `listener.detach`.
- [x] Reject interactive components without `component.unmount`.

**Acceptance Criteria:**
- Given ProductCard runtime mounts, when memory stats are inspected, then it has two DOM handles, one listener and zero patch buffers.
- Given dispatch runs, when memory stats are inspected, then patch buffers are not retained.
- Given unmount runs, when memory stats are inspected, then handles, listeners and buffers are all zero.
- Given a listener lacks detach cleanup, when the plan is validated, then validation fails.
- Given an interactive component lacks component unmount cleanup, when the plan is validated, then validation fails.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_runtime_wasm`

