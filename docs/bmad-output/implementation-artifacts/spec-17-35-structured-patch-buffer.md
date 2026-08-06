---
title: '17-35 Structured Patch Buffer'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/17-34-browser-host-adapter-dom-ops.md'
  - '_bmad-output/benchmark-runs/structured-patch-buffer-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** `dom_apply_patch_batch` existed, but the actual browser DOM mutation was still hardcoded inside the host adapter.

**Approach:** emit a structured `buffers[]` section in `ProductCard.patch.json`, require it during strict verification, and make the browser host adapter apply `set_attribute` operations from that buffer.

## Boundaries & Constraints

**Always:** keep one host call per interaction; count patch JSON bytes in deferred interactivity; keep core JS at zero.

**Ask First:** switching from JSON patch buffers to a binary format, or adding stateful diffing semantics.

**Never:** put application logic in the host adapter; hide patch bytes; allow a patch plan without structured operations.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/patch_plan/mod.rs` -- structured `PatchBufferPlan`.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- adapter applies `patch.buffers[].ops`.
- `crates/wexc/src/main.rs` -- strict verify requires structured patch ops.
- `crates/wex_compiler/tests/patch_plan.rs` -- patch buffer tests.
- `_bmad-output/benchmark-runs/structured-patch-buffer-2026-08-06/summary.json` -- archived proof.

## Tasks & Acceptance

**Execution:**
- [x] Add `PatchBufferPlan`.
- [x] Emit `buffers[]` with `set_attribute` ops.
- [x] Make host adapter consume `buffers[]`.
- [x] Require structured patch ops in `verify --strict`.
- [x] Run browser benchmark proving DOM patch still applies.

**Acceptance Criteria:**
- Given ProductCard patch plan, when JSON is emitted, then it contains `buffers[].ops[]`.
- Given strict verify, when patch buffers are missing, then verification fails.
- Given browser click, when benchmark collects metrics, then `host_adapter_dom_patch_applied` is true.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test patch_plan --test browser_host_adapter`
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts`
- `cargo run -q -p wexc -- verify --strict _bmad-output/benchmark-runs/structured-patch-buffer-2026-08-06/dist`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --require-host-adapter-dom-patch-applied _bmad-output/benchmark-runs/structured-patch-buffer-2026-08-06/browser-run.json`

