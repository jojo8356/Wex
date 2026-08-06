---
title: '18-11 Generated Keyed List State Snapshots'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-10-keyed-list-runtime-payload-host-transport.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** generated Rust has a low-level keyed-list diff helper, and the runtime can transport compact payloads to the host, but generated code still lacks a named state snapshot contract that packages payload metadata for that transport path.

**Approach:** generate typed keyed-list snapshot and transport structs when a WexMIR keyed list exists. Each keyed list should expose a snapshot-to-transport function that returns `render_node_id`, `key_type`, and compact payload together.

## Boundaries & Constraints

**Always:** keep keyed state processing in generated Rust; keep ProductCard free of keyed-list snapshot code; keep generated keyed crates buildable for `wasm32-unknown-unknown`; preserve the existing compact payload helper.

**Ask First:** changing the browser host tuple format, adding serialization dependencies, or exporting raw JS-facing application state.

**Never:** move snapshot diffing into host JS, require static ProductList to ship Wasm, or hide generated snapshot functions from WasmPlan metadata.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Keyed list old/new snapshots | generated keyed list with old rows and new rows | generated transport function returns node id, key type, and compact payload | duplicate keys propagate `KeyedListDiffError` |
| Component without keyed lists | ProductCard WexMIR | no snapshot structs or transport entrypoints are generated | existing runtime stays compact |
| Interactive keyed generated crate | WexMIR with handler and keyed list | generated code compiles to real Wasm | build failure returns existing structured error |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- WasmPlan keyed metadata and generated Rust snapshot/transport code.
- `crates/wex_compiler/tests/emit_wasm.rs` -- generated source and real Wasm build tests.
- `_bmad-output/benchmark-runs/generated-keyed-list-state-snapshots-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- add snapshot and transport entrypoint metadata to keyed-list WasmPlan -- make generated state bridge inspectable.
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- generate `KeyedListSnapshot` and `KeyedListPatchTransport` structs only for keyed-list crates -- avoid non-keyed bloat.
- [x] `crates/wex_compiler/src/emit_wasm/mod.rs` -- generate per-list `*_transport_from_snapshots` functions -- package payload with DOM target metadata.
- [x] `crates/wex_compiler/tests/emit_wasm.rs` -- verify generated source, JSON metadata, no ProductCard bloat and real Wasm build -- prove behavior.
- [x] BMAD artifacts -- archive verification and mark story done -- keep progress traceable.

**Acceptance Criteria:**
- Given an interactive keyed WexMIR, when WasmPlan is emitted, then keyed-list metadata includes diff and transport entrypoints.
- Given generated keyed source, when old/new snapshots are passed to the transport function, then it uses the compact diff helper and includes `render_node_id` plus `key_type`.
- Given ProductCard, generated source does not contain keyed snapshot or transport structs.
- Given full workspace tests, no current compiler/runtime/CLI behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wex_compiler --test emit_wasm` -- expected: generated snapshot bridge tests pass.
- `cargo test` -- expected: full workspace stays green.
