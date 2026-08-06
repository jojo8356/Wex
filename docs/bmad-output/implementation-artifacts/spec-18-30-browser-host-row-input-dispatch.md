---
title: '18-30 Browser Host Row Input Dispatch'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-29-wasm-row-input-descriptor-abi.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** generated Wasm can parse row input bytes, but the browser host adapter does not yet know how to transport those bytes into Wasm memory and call the row-input descriptor export automatically.

**Approach:** extend the compact browser host dispatch path so a runtime dispatch binding may carry an opaque row input string. The adapter encodes it as UTF-8 bytes, writes it to Wasm memory, passes pointer/length into the configured Wasm export, then applies the returned descriptor as before.

## Boundaries & Constraints

**Always:** JS may transport bytes only; Rust/Wasm owns row parsing and descriptor generation; preserve existing no-arg and pointer descriptor dispatch; preserve the descriptor memory ABI.

**Ask First:** adding JSON props semantics, changing row wire format, or introducing allocator/import dependencies.

**Never:** parse rows in JS, make JS the core data owner, or require a JS framework runtime.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- compact host adapter byte transport into Wasm memory.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- real Wasm/browser host dispatch proof using `descriptor_from_rows`.

## Tasks & Acceptance

**Execution:**
- [x] Add browser host helper that writes opaque UTF-8 payload bytes to Wasm memory.
- [x] Route dispatch binding string payloads into `(ptr,len)` Wasm calls.
- [x] Preserve existing no-arg descriptor and descriptor pointer paths.
- [x] Verify real generated Wasm inserts rows via host-provided row bytes.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given runtime dispatch binding payload row bytes, when `handler_dispatch` runs, then the adapter writes bytes to Wasm memory and calls `descriptor_from_rows(ptr,len)`.
- Given generated Wasm parses those bytes, then DOM insertion contains the runtime rows.
- Given existing descriptor paths, no behavior regresses.
- Given full workspace tests, no behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
