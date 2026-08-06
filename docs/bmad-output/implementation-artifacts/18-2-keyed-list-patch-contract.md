---
title: '18-2 Keyed List Patch Contract'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-18-2-keyed-list-patch-contract.md'
  - '_bmad-output/benchmark-runs/keyed-list-patch-contract-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning verification">

## Intent

**Problem:** keyed list identity needed to leave RenderIR and become a runtime patch contract.

**Approach:** carry keyed repeated nodes into WexMIR and PatchPlan, with audit JSON and compact runtime JSON evidence.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/keyed-list-patch-contract-2026-08-06`.

| Field | Value |
|-------|-------|
| ProductList handlers | 0 |
| ProductList keyed lists | 1 |
| Key type | `ProductId` |
| Host binding | `dom.apply_keyed_list_patch` |
| Diff strategy | `stable_keyed_dom_patch` |
| Compact keyed binding | `kl` |
| ProductCard core JS | 0 bytes |
| ProductCard compact patch | 113 bytes |
| ProductCard deferred transfer | 2907 bytes |
| ProductCard total transfer | 3501 bytes |

## Interpretation

**Proved:** Wex can inspect and lower keyed list DOM patch contracts without requiring JS or event-handler Wasm on the list component itself.

**Tradeoff:** keyed DOM diff execution is still the next story. This item establishes the compiler/runtime artifact contract needed to implement it without guessing later.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/wex_mir/mod.rs` -- keyed list collection.
- `crates/wex_compiler/src/patch_plan/mod.rs` -- audit and compact keyed list patch contract.
- `crates/wex_compiler/src/capabilities/mod.rs` -- capability registration.
- `crates/wexc/src/main.rs` -- handler-free inspect path.

## Tasks & Acceptance

**Execution:**
- [x] Add WexMIR keyed lists.
- [x] Add PatchPlan keyed list contract.
- [x] Add compact `k` table.
- [x] Add capability table entry.
- [x] Keep ProductList inspect working without Wasm handlers.
- [x] Check ProductCard budget impact.

**Acceptance Criteria:**
- Given ProductList, WexMIR and PatchPlan expose keyed list data.
- Given compact ProductList patch artifact, keyed list binding is compacted to `kl`.
- Given ProductCard, strict verify and benchmark budgets remain valid.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test capabilities --test wex_mir --test patch_plan`
- `cargo test -p wexc --test cli inspect_command_emits_keyed_list_patch_plan_without_wasm_handlers`
- `cargo test`
