---
title: '18-14 Browser Host Keyed Payload ABI Alignment'
type: 'bugfix'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-14-browser-host-keyed-payload-abi-alignment.md'
  - '_bmad-output/benchmark-runs/browser-host-keyed-payload-abi-alignment-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** the Rust runtime ABI already required keyed-list payload memory fields, while the browser host adapter metadata still exposed only render node and key type ids.

**Approach:** align the browser host adapter import params with the runtime host ABI and keep existing compact payload DOM execution behavior unchanged.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-host-keyed-payload-abi-alignment-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | Rust runtime ABI + browser host adapter metadata |
| Core JS required | false |
| Host import | `dom_apply_keyed_list_patch` |
| Payload ABI fields | `payload_ptr:u32`, `payload_len:u32` |
| Browser DOM proof | Node fake-DOM keyed insert/move/update/delete |
| `cargo test -p wex_compiler --test browser_host_adapter` | 4 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** the generated browser host adapter now advertises the same payload memory contract as the Rust runtime host imports. Existing compact keyed-list DOM operations still execute successfully in the browser adapter test.

**Tradeoff:** this story aligns the ABI metadata; the next story still needs to decode/pass the real Wasm memory payload through the actual exported browser handler path.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/browser_host_adapter.rs` -- keyed-list browser host import params.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- metadata and DOM execution assertions.
- `_bmad-output/benchmark-runs/browser-host-keyed-payload-abi-alignment-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Align browser host keyed-list import params with runtime payload ABI.
- [x] Assert payload pointer and length params in generated adapter metadata.
- [x] Preserve existing compact payload DOM execution behavior.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given generated browser host adapter JS, when its metadata header is inspected, then `payload_ptr:u32` and `payload_len:u32` are present.
- Given compact keyed payload arrays, browser adapter insert/move/update/delete leaves final row `<article data-wex-key="b">B2</article>`.
- Given full workspace tests, no existing runtime, compiler, CLI, or artifact behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wex_compiler --test browser_host_adapter`
- `cargo test`
