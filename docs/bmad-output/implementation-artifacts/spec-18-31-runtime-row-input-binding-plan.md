---
title: '18-31 Runtime Row Input Binding Plan'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-30-browser-host-row-input-dispatch.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** browser host dispatch can transport row input bytes, but runtime tests still provide the row payload manually instead of getting it from Wex-derived plan metadata.

**Approach:** make keyed-list patch plans carry an opaque row-input payload derived from compiled snapshot rows. Runtime adapter planning turns handler + keyed-list metadata into a dispatch binding that targets the generated `descriptor_from_rows` export and includes the payload for the host to transport into Wasm memory.

## Boundaries & Constraints

**Always:** row payload remains opaque to JS; Rust/Wasm owns parsing; preserve existing no-arg and pointer descriptor paths; keep payload format `key<TAB>html` internal to generated metadata.

**Ask First:** changing the wire format, adding JSON prop semantics, or removing fixture fallback.

**Never:** parse rows in JS or make JS the source of row semantics.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/patch_plan/mod.rs` -- row-input payload on keyed-list patch plans.
- `crates/wex_compiler/src/runtime_adapter/mod.rs` -- planned dispatch binding to `descriptor_from_rows`.
- `crates/wex_compiler/tests/runtime_adapter.rs` -- JSON/compact runtime metadata proof.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- real generated Wasm dispatch proof using planned runtime metadata.

## Tasks & Acceptance

**Execution:**
- [x] Add opaque row-input payload to keyed-list patch planning.
- [x] Emit row-input payload in runtime adapter JSON and compact dispatch bindings.
- [x] Generate descriptor-from-rows runtime dispatch binding from handler + keyed-list metadata.
- [x] Verify browser host consumes planned metadata with real generated Wasm.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given WexMIR keyed snapshot rows, patch/runtime plans expose an opaque row-input payload.
- Given a handler and keyed list exist, runtime compact JSON includes `descriptor_from_rows` with row payload.
- Given browser host loads that planned compact runtime, it inserts runtime rows via real generated Wasm.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test runtime_adapter`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
