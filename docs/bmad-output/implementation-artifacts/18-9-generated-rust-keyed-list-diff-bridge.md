---
title: '18-9 Generated Rust Keyed List Diff Bridge'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-9-generated-rust-keyed-list-diff-bridge.md'
  - '_bmad-output/benchmark-runs/generated-rust-keyed-list-diff-bridge-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** generated Wasm runtime crates did not yet use the Rust keyed-list diff primitive.

**Approach:** carry keyed-list metadata into `WasmPlan`, conditionally generate a `wex_runtime_wasm` dependency, and emit Rust helper functions that produce compact keyed-list payloads through the runtime crate.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/generated-rust-keyed-list-diff-bridge-2026-08-06`.

| Field | Value |
|-------|-------|
| Generated core path | Rust/Wasm |
| Core JS required | false |
| ProductCard keyed dependency | absent |
| Keyed helper runtime call | `diff_keyed_list` |
| Payload format | compact JSON |
| Interactive keyed generated Wasm build | pass |
| `cargo test -p wex_compiler --test emit_wasm` | 9 passed |
| `cargo test` | pass |

## Interpretation

**Proved:** an interactive WexMIR containing a keyed list now generates a Rust runtime crate that can call the Rust keyed diff API and compile to real Wasm. Components without keyed lists keep the dependency out of generated source.

**Tradeoff:** the bridge exposes the generated helper but does not yet wire real component state mutation into handler dispatch. The next story should connect handler state snapshots to these helpers and hand the payload buffer to the host boundary.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- WasmPlan keyed metadata and generated Rust bridge.
- `crates/wex_compiler/tests/emit_wasm.rs` -- compile proof and no-unneeded-dependency guard.
- `crates/wexc/tests/snapshots/inspect-productcard.wasm-plan.json` -- updated inspect snapshot with explicit empty `keyed_lists`.
- `_bmad-output/benchmark-runs/generated-rust-keyed-list-diff-bridge-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Add keyed-list metadata to `WasmPlan`.
- [x] Emit keyed-list metadata in WasmPlan JSON.
- [x] Generate `wex_runtime_wasm` path dependency only when keyed lists exist.
- [x] Generate Rust helper code that calls `diff_keyed_list` and compact payload emission.
- [x] Add interactive keyed-list WexMIR test that builds real Wasm.
- [x] Archive test evidence and mark story done.

**Acceptance Criteria:**
- Given an interactive WexMIR with a keyed list, `plan_wasm_from_wex_mir` includes keyed-list metadata and generated Rust references `diff_keyed_list`.
- Given the generated keyed-list runtime crate, `build_wasm_plan` produces a non-empty `.wasm`.
- Given ProductCard, generated source does not depend on `wex_runtime_wasm` for keyed-list support.
- Given full workspace tests, no existing compiler/runtime/CLI behavior regresses.

## Verification

**Commands:**
- `cargo fmt`
- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wexc --test cli inspect_command_matches_compact_golden_snapshots`
- `cargo test`
