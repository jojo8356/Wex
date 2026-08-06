---
title: '18-9 Generated Rust Keyed List Diff Bridge'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-8-keyed-list-rust-diff-payload.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the Rust runtime crate can now diff keyed lists, but generated component runtime crates still do not reference that capability. The compiler therefore cannot prove that a component with a keyed list is on a Rust/Wasm-first path for payload production.

**Approach:** extend the Wasm plan with keyed-list metadata from WexMIR, generate Rust support functions that call `wex_runtime_wasm::diff_keyed_list`, and include the runtime dependency only when a generated crate needs keyed-list diff support.

## Boundaries & Constraints

**Always:** keep generated application core JS at zero; keep the browser host as the only DOM boundary; make keyed-list support visible in `WasmPlan` JSON; build generated Rust successfully for `wasm32-unknown-unknown`.

**Ask First:** changing the host tuple ABI, adding `serde` or `wasm-bindgen`, or requiring handler-free static lists to ship Wasm.

**Never:** implement keyed diff in generated JS, hide keyed-list metadata from inspect output, or break existing ProductCard Wasm size gates.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Interactive keyed component | WexMIR contains at least one handler and one keyed list | generated crate depends on `wex_runtime_wasm`, exposes keyed-list metadata, and includes a helper that calls `diff_keyed_list` + compact payload emission | build failure is returned as existing structured `WasmBuildError::BuildFailed` |
| Static keyed component | WexMIR contains keyed lists but no handlers | static build still emits no Wasm and no host adapter | existing `NoHandlers` path remains for explicit Wasm planning |
| Component without keyed lists | ProductCard-style WexMIR | generated crate remains compact and does not pull keyed diff dependency unnecessarily | existing tests and budgets stay valid |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- Wasm plan, generated Cargo.toml, generated Rust source.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated Rust and wasm build tests.
- `crates/wex_runtime_wasm/src/lib.rs` -- keyed diff API used by generated Rust.
- `_bmad-output/benchmark-runs/generated-rust-keyed-list-diff-bridge-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- add keyed-list metadata to `WasmPlan` and generated JSON -- prove compiler carries the runtime bridge contract.
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- generate a path dependency on `wex_runtime_wasm` only when keyed lists exist -- avoid unnecessary ProductCard size risk.
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- generate Rust helper code that calls `diff_keyed_list` and compact payload emission -- move payload production onto the Rust/Wasm path.
- [x] `crates/wex_compiler/tests/emit_wasm.rs` -- add an interactive keyed-list WexMIR test that builds real Wasm -- verify the bridge compiles for `wasm32-unknown-unknown`.
- [x] BMAD artifacts -- archive test evidence and mark story done -- keep implementation traceable.

**Acceptance Criteria:**
- Given an interactive WexMIR with a keyed list, when `plan_wasm_from_wex_mir` runs, then `WasmPlan` includes keyed-list metadata and generated Rust source references `wex_runtime_wasm::diff_keyed_list`.
- Given that generated keyed-list runtime crate, when `build_wasm_plan` runs, then a non-empty `.wasm` is produced.
- Given ProductCard, when its Wasm plan is generated, then it has zero keyed-list runtime dependencies in generated source.
- Given full workspace tests, no existing compiler/runtime/CLI behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test emit_wasm` -- expected: generated Rust bridge tests pass.
- `cargo test` -- expected: full workspace stays green.
