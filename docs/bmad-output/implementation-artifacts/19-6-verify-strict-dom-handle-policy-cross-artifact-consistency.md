# Story 19-6: Verify Strict DOM Handle Policy Cross Artifact Consistency

Status: done
Date: 2026-08-06

## Implementation

- `wexc verify --strict` now extracts comparable DOM handle policy keys from:
  - `ProductCard.bindings.json` field `dom_handles`;
  - `report.json` field `performance.memory.dom_handle_policy`;
  - `ProductCard.runtime.json` field `dom_handle_policies`;
  - `ProductCard.runtimec.json` compact field `h`.
- The strict verifier normalizes each policy to `(handle_id, render_node_id)`.
- Interactive builds now fail if report, runtime audit, or compact runtime policies differ from bindings.
- Empty DOM handle policy lists now fail the cross-artifact consistency gate for Wasm components.
- Static builds without Wasm remain outside this runtime artifact gate.
- Added strict CLI regressions for mismatched report, bindings, and compact runtime policies.

## Files

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/spec-19-6-verify-strict-dom-handle-policy-cross-artifact-consistency.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/benchmark-runs/verify-strict-dom-handle-policy-cross-artifact-consistency-2026-08-06/summary.json`

## Verification

- `cargo fmt`
- `cargo test -p wexc --test cli dom_handle_policy`
- `cargo test -p wexc --test cli`
- `cargo test`

All verification commands passed.

## Design Notes

- Bindings remain the reference because they are the compiler's explicit host-boundary contract.
- Runtime audit JSON and compact JSON can still use different schemas, but strict verification now proves both preserve the same DOM handle identity and render node.
- The check stays focused on opaque handle identity, while the runtime policy shape gate from story 19-5 still validates ownership, opacity, export, lifetime, and cleanup invariants.
