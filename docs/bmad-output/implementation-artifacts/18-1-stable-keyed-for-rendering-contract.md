---
title: '18-1 Stable Keyed For Rendering Contract'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-18-1-stable-keyed-for-rendering-contract.md'
  - '_bmad-output/specs/spec-wex/component-rendering-cases.md'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning verification">

## Intent

**Problem:** keyless list rendering would preserve one of the main JS/TS UI footguns Wex is supposed to remove.

**Approach:** add a required stable key contract for dynamic `for` rendering and carry it into RenderIR.

## Evidence Summary

| Field | Value |
|-------|-------|
| Canonical syntax | `for product in products key product.id { ... }` |
| Missing key diagnostic | `WEX0310_MISSING_STABLE_KEY` |
| Key fixture | `fixtures/ProductList.wex` |
| RenderIR evidence | `repeat_key.type_name = ProductId` |
| Core JS dependency | unchanged: no JS core path added |

## Interpretation

**Proved:** Wex now rejects dynamic list rendering without stable identity before any DOM/runtime work can be generated.

**Tradeoff:** this story only establishes the compiler contract. Runtime keyed patch buffers and DOM diff for inserts/reorders remain a follow-up story.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/syntax/parser.rs` -- parses `key` on `for`.
- `crates/wex_compiler/src/check/mod.rs` -- rejects missing stable key.
- `crates/wex_compiler/src/lower/mod.rs` -- lowers key to RenderIR.
- `crates/wex_compiler/src/ir/mod.rs` -- emits `repeat_key`.
- `crates/wex_compiler/tests/for_rendering.rs` -- positive and negative coverage.

## Tasks & Acceptance

**Execution:**
- [x] Add keyed `for` syntax.
- [x] Add missing stable key diagnostic.
- [x] Carry key to RenderIR.
- [x] Add fixture and tests.
- [x] Update Wex spec examples.

**Acceptance Criteria:**
- Given a keyed dynamic list, RenderIR contains a typed `repeat_key`.
- Given a keyless dynamic list, compile/check fails with `WEX0310_MISSING_STABLE_KEY`.
- Given `ProductCard`, existing component rendering and CLI tests remain green.

## Verification

**Commands:**
- `cargo fmt`
- `cargo test -p wex_compiler --test for_rendering --test parser --test hir --test lower`
- `cargo test -p wexc --test cli`
