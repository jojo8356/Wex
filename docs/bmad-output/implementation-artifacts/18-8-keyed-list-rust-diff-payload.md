---
title: '18-8 Keyed List Rust Diff Payload'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-18-8-keyed-list-rust-diff-payload.md'
  - '_bmad-output/benchmark-runs/keyed-list-rust-diff-payload-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** keyed list payload creation was still missing from the Rust-first runtime path.

**Approach:** implement a pure Rust diff and payload encoder so Wasm-side code can produce DOM patch operations without depending on JS for application logic.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-rust-diff-payload-2026-08-06`.

| Field | Value |
|-------|-------|
| Runtime core | Rust |
| Core JS required | false |
| Supported ops | `insert`, `delete`, `move`, `update` |
| Duplicate key handling | structured error |
| Compact sample payload | 97 bytes |
| Audit sample payload | 208 bytes |
| Compact saving | 111 bytes |
| Runtime keyed diff tests | 5 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** Wex now has a Rust runtime primitive that can generate keyed-list DOM patch payloads compatible with the host adapter. This keeps the application logic on the Wasm/Rust side and leaves JS as a thin browser boundary only.

**Tradeoff:** this is a runtime primitive, not yet compiler-wired generated component state. The next work is to connect generated Rust component state changes to this diff API.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- Rust keyed diff and payload emission.
- `crates/wex_runtime_wasm/tests/keyed_list_diff.rs` -- coverage for operation order, duplicate keys and JSON escaping.
- `_bmad-output/benchmark-runs/keyed-list-rust-diff-payload-2026-08-06/runtime-keyed-diff-test-output.txt` -- targeted test proof.
- `_bmad-output/benchmark-runs/keyed-list-rust-diff-payload-2026-08-06/cargo-test-output.txt` -- full workspace test proof.

## Tasks & Acceptance

**Execution:**
- [x] Implement keyed diff in Rust runtime core.
- [x] Emit audit and compact payloads.
- [x] Verify host-compatible compact update shape.
- [x] Add duplicate-key rejection tests.
- [x] Run targeted and full tests.
- [x] Archive BMAD proof.

**Acceptance Criteria:**
- Given list state changes, Rust emits a valid sequential patch payload.
- Given malformed duplicate key state, Rust refuses to produce an ambiguous payload.
- Given full test suite, no current Wex compiler/runtime behavior regresses.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_runtime_wasm --test keyed_list_diff`
- `cargo test`
