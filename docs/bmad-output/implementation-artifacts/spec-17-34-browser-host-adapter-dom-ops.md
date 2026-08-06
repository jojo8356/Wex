---
title: '17-34 Browser Host Adapter DOM Ops'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/17-33-runtime-dom-memory-table.md'
  - '_bmad-output/benchmark-runs/browser-host-adapter-dom-ops-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the browser host adapter declared the ABI but did not yet execute DOM lifecycle operations in a real browser.

**Approach:** emit stable `data-wex-node-id` handles in HTML, generate a minimal browser host adapter that initializes from `runtime.json` and `patch.json`, attaches/detaches listeners, waits for Wasm readiness, dispatches the handler boundary, and applies a visible bounded DOM patch.

## Boundaries & Constraints

**Always:** Wex core JS remains zero; host adapter bytes are measured separately; runtime and patch JSON loaded by the adapter are counted in deferred interactivity transfer.

**Ask First:** moving application behavior into the host adapter or making host adapter JS part of the language core.

**Never:** hide runtime/patch JSON transfer; inline the host adapter into the initial HTML; reintroduce hydration framework behavior.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_html/mod.rs` -- stable DOM node IDs and hydration boundary attributes.
- `crates/wex_compiler/src/browser_host_adapter.rs` -- functional browser host adapter emitter.
- `crates/wexc/src/main.rs` -- harness init, DOM patch metric, browser verify gate, deferred transfer accounting.
- `crates/wexc/tests/cli.rs` -- CLI budget and browser verify gate coverage.
- `_bmad-output/benchmark-runs/browser-host-adapter-dom-ops-2026-08-06/summary.json` -- archived proof.

## Tasks & Acceptance

**Execution:**
- [x] Emit stable DOM handles in HTML.
- [x] Generate host adapter `init`, listener attach/detach, Wasm-ready, handler dispatch and patch batch operations.
- [x] Initialize adapter lazily from the benchmark harness.
- [x] Count runtime adapter JSON and patch plan JSON in deferred interactivity transfer.
- [x] Add `--require-host-adapter-dom-patch-applied`.
- [x] Run real browser benchmark with traces and DOM patch gate.

**Acceptance Criteria:**
- Given generated HTML, when inspected, then element nodes expose `data-wex-node-id`.
- Given the host adapter loads, when initialized, then it reads runtime and patch artifacts and attaches listener bindings.
- Given a synthetic click, when browser metrics are collected, then `host_adapter_dom_patch_applied` is `true`.
- Given benchmark-run metrics, when inspected, then runtime JSON and patch JSON bytes are counted in deferred interactivity.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test browser_host_adapter --test emit_html`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo test -p wexc --test cli benchmark_browser_verify_accepts_browser_runner_output`
- `cargo test -p wexc --test cli benchmark_browser_verify_rejects_missing_host_adapter_dom_patch`
- `cargo run -q -p wexc -- benchmark-browser-verify --min-runs 2 --require-traces --require-host-adapter-dom-patch-applied _bmad-output/benchmark-runs/browser-host-adapter-dom-ops-2026-08-06/browser-run.json`

