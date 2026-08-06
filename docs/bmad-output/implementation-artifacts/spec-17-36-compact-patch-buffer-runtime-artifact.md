---
title: '17-36 Compact Patch Buffer Runtime Artifact'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/17-35-structured-patch-buffer.md'
  - '_bmad-output/benchmark-runs/compact-patch-buffer-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the structured patch buffer moved mutation data into compiler artifacts, but the JSON audit format was heavier than needed for runtime loading.

**Approach:** keep `ProductCard.patch.json` as the audit artifact and add `ProductCard.patchc.json` as compact runtime data. The browser host adapter loads the compact artifact and still supports the audit shape internally.

## Boundaries & Constraints

**Always:** keep the audit JSON available; count the compact runtime patch bytes in deferred interactivity; keep core JS at zero; preserve strict verification.

**Ask First:** switching to a binary patch format or removing the JSON audit artifact.

**Never:** hide patch bytes from benchmark-run; put app behavior into host adapter JS; break real browser DOM patch verification.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/patch_plan/mod.rs` -- compact patch buffer emitter.
- `crates/wex_compiler/src/report/mod.rs` -- `outputs.patch_buffer_compact`.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- compact runtime patch loading.
- `crates/wexc/src/main.rs` -- build, verify, harness and benchmark accounting for compact patch.
- `_bmad-output/benchmark-runs/compact-patch-buffer-2026-08-06/summary.json` -- archived proof.

## Tasks & Acceptance

**Execution:**
- [x] Emit `ProductCard.patchc.json`.
- [x] Declare compact patch output in `report.json`.
- [x] Copy compact patch into benchmark harness.
- [x] Make host adapter load compact patch artifact.
- [x] Count compact patch bytes in deferred interactivity.
- [x] Keep audit patch JSON available and strict-verified.
- [x] Run real browser proof.

**Acceptance Criteria:**
- Given ProductCard build, when inspected, then both `ProductCard.patch.json` and `ProductCard.patchc.json` exist.
- Given benchmark-run, when inspected, then compact patch bytes are reported and used for deferred transfer.
- Given browser run, when clicked, then DOM patch still applies.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test patch_plan --test report --test benchmark`
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts`
- `cargo run -q -p wexc -- verify --strict _bmad-output/benchmark-runs/compact-patch-buffer-2026-08-06/dist`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --require-host-adapter-dom-patch-applied _bmad-output/benchmark-runs/compact-patch-buffer-2026-08-06/browser-run.json`

