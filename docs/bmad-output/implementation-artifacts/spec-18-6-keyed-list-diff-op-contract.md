---
title: '18-6 Keyed List Diff Op Contract'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/18-5-keyed-repeat-html-template-boundary.md'
  - '_bmad-output/benchmark-runs/keyed-list-diff-op-contract-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** keyed list patching declared only a generic `stable_keyed_dom_patch` strategy. The compiler did not yet expose the concrete operations the runtime must implement, so `insert/delete/move/update` were still implicit.

**Approach:** add explicit keyed-list diff op metadata to PatchPlan and RuntimeAdapterPlan. The audit JSON uses readable operations and field names; the compact patch/runtime JSON uses short symbols so the contract stays cheap to ship when a runtime consumes it.

## Boundaries & Constraints

**Always:** keep the strategy stable; keep key type visible; keep compact artifacts deterministic; keep ProductList zero JS/Wasm and no runtime delivery when handler-free.

**Ask First:** executing real DOM reorders in this story, adding state/data materialization, or changing the compact `k` table prefix.

**Never:** leave keyed diff semantics undocumented; make keyed lists depend on a JS framework; hide operation fields in prose-only documentation.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/patch_plan/mod.rs` -- `KeyedListDiffOpPlan`, audit JSON and compact op encoding.
- `crates/wex_compiler/src/runtime_adapter/mod.rs` -- runtime adapter propagation of diff op names.
- `crates/wex_compiler/tests/patch_plan.rs` -- audit/compact keyed diff contract tests.
- `crates/wex_compiler/tests/runtime_adapter.rs` -- runtime adapter diff op propagation tests.
- `_bmad-output/benchmark-runs/keyed-list-diff-op-contract-2026-08-06/summary.json` -- proof metrics.

## Tasks & Acceptance

**Execution:**
- [x] Add `insert/delete/move/update` diff op contract to keyed list patch plans.
- [x] Encode op fields: `key`, `to_index`, `html_template`.
- [x] Add compact aliases: `i/d/m/u` and `k/t/h`.
- [x] Propagate runtime adapter ops.
- [x] Keep static ProductList delivery zero JS/Wasm.

**Acceptance Criteria:**
- Given ProductList PatchPlan JSON, then it declares all four keyed list ops with fields.
- Given compact patch JSON, then it declares compact ops under `k`.
- Given RuntimeAdapterPlan JSON, then it carries `diff_ops:["insert","delete","move","update"]`.
- Given ProductList benchmark, then initial transfer remains HTML-only and deferred interactivity remains 0.
- Given full suite, ProductCard interactive behavior remains green.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test patch_plan --test runtime_adapter`
- `cargo test`
- `cargo run -q -p wexc -- build --out _bmad-output/benchmark-runs/keyed-list-diff-op-contract-2026-08-06/dist fixtures/ProductList.wex`
- `cargo run -q -p wexc -- verify --strict _bmad-output/benchmark-runs/keyed-list-diff-op-contract-2026-08-06/dist`
- `cargo run -q -p wexc -- benchmark-run --out _bmad-output/benchmark-runs/keyed-list-diff-op-contract-2026-08-06/benchmark-run.json --max-js-bytes 0 --max-host-adapter-js-bytes 0 --max-deferred-interactivity-bytes 0 _bmad-output/benchmark-runs/keyed-list-diff-op-contract-2026-08-06/dist`
