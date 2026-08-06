---
title: '18-2 Keyed List Patch Contract'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/18-1-stable-keyed-for-rendering-contract.md'
  - '_bmad-output/benchmark-runs/keyed-list-patch-contract-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** `repeat_key` existed in RenderIR, but no lower runtime contract carried keyed lists toward DOM patching. That left keyed list rendering as a checker-only rule instead of an executable compiler artifact.

**Approach:** collect keyed repeated nodes into WexMIR, expose them in PatchPlan, and encode them in the compact patch artifact under `k`. The host binding is explicitly declared as `dom.apply_keyed_list_patch` and registered in `web_api_bindings.v1`.

## Boundaries & Constraints

**Always:** keep keyed list identity visible in WexMIR and PatchPlan; keep host bindings allowlisted; keep ProductCard zero JS core and under transfer budgets; do not require Wasm planning for `inspect --emit wex-mir|patch-plan` on handler-free components.

**Ask First:** executing keyed DOM diff in the browser host adapter, changing compact patch binary layout, or adding implicit index fallback.

**Never:** hide keyed list DOM work behind framework JS; accept a patch binding not declared in capabilities; make `ProductList` inspection fail just because it has no event handlers.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/wex_mir/mod.rs` -- collects `WexMirKeyedList`.
- `crates/wex_compiler/src/patch_plan/mod.rs` -- emits audit `keyed_lists` and compact `k`.
- `crates/wex_compiler/src/capabilities/mod.rs` -- registers `dom.apply_keyed_list_patch`.
- `crates/wexc/src/main.rs` -- lightweight `wex-mir`/`patch-plan` inspect path without forced Wasm planning.
- `crates/wex_compiler/tests/wex_mir.rs` -- WexMIR keyed list coverage.
- `crates/wex_compiler/tests/patch_plan.rs` -- patch contract and compact `k` coverage.
- `crates/wexc/tests/cli.rs` -- handler-free ProductList inspect coverage.

## Tasks & Acceptance

**Execution:**
- [x] Collect keyed repeated nodes into WexMIR.
- [x] Emit keyed list patch contract in audit PatchPlan.
- [x] Emit compact keyed list table in patchc JSON.
- [x] Register keyed list patch host binding in capabilities.
- [x] Let `inspect --emit wex-mir|patch-plan` work for handler-free `ProductList`.
- [x] Measure ProductCard transfer impact.

**Acceptance Criteria:**
- Given `fixtures/ProductList.wex`, when inspected as WexMIR, then `keyed_lists[0].key_type = ProductId`.
- Given `fixtures/ProductList.wex`, when inspected as PatchPlan, then `diff_strategy = stable_keyed_dom_patch`.
- Given compact patch JSON for ProductList, then `k` contains the compact keyed list binding `kl`.
- Given ProductCard benchmark-run, then core JS remains 0 and deferred transfer remains under 3800 bytes.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test capabilities --test wex_mir --test patch_plan`
- `cargo test -p wexc --test cli inspect_command_emits_keyed_list_patch_plan_without_wasm_handlers`
- `cargo run -q -p wexc -- inspect --emit patch-plan fixtures/ProductList.wex`
- `cargo run -q -p wexc -- benchmark-run --out /tmp/wex-keyed-patch-contract/benchmark-run.json --max-js-bytes 0 --max-host-adapter-js-bytes 2800 --max-deferred-interactivity-bytes 3800 /tmp/wex-keyed-patch-contract`
