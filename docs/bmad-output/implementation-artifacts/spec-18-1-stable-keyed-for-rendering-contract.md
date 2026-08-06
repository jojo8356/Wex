---
title: '18-1 Stable Keyed For Rendering Contract'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/specs/spec-wex/component-rendering-cases.md'
  - '_bmad-output/specs/spec-wex/component-rendering-mvp.md'
  - '_bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Wex already parses `for`, but a dynamic list without a stable identity would reproduce a known JSX/VDOM failure: unstable or missing keys causing incorrect DOM identity after inserts, deletes or reorders.

**Approach:** make stable list identity part of the Wex language contract with syntax `for item in items key item.id { ... }`. The checker rejects dynamic `for` without `key`, and RenderIR exposes the typed `repeat_key` for later keyed DOM patching.

## Boundaries & Constraints

**Always:** require a stable key on dynamic list rendering; type-check the key in the loop binding scope; expose key evidence in HIR/RenderIR JSON; keep this independent from any JS framework runtime.

**Ask First:** allowing implicit index keys, allowing keyless dynamic lists, or changing the syntax to JSX-style `key:` attributes.

**Never:** silently fall back to index identity; hide list identity from compiler reports/IR dumps; claim keyed DOM diff runtime is complete in this story.

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/syntax/token.rs` -- `key` keyword token.
- `crates/wex_compiler/src/syntax/lexer.rs` -- keyword recognition.
- `crates/wex_compiler/src/syntax/parser.rs` -- optional `key <expr>` on `for`.
- `crates/wex_compiler/src/ast/mod.rs` -- AST `ForNode.key` and JSON evidence.
- `crates/wex_compiler/src/hir/mod.rs` -- HIR `HirForNode.key` and JSON evidence.
- `crates/wex_compiler/src/check/mod.rs` -- missing-key compile-time rejection and key expression typing.
- `crates/wex_compiler/src/ir/mod.rs` -- `RenderNode.repeat_key` JSON evidence.
- `crates/wex_compiler/src/lower/mod.rs` -- key lowering into RenderIR.
- `fixtures/ProductList.wex` -- canonical keyed list fixture.

## Tasks & Acceptance

**Execution:**
- [x] Parse `for product in products key product.id { ... }`.
- [x] Reject dynamic `for` without key.
- [x] Type-check the key after the loop binding enters scope.
- [x] Lower typed key evidence to RenderIR.
- [x] Update language/spec examples to the canonical Wex syntax.

**Acceptance Criteria:**
- Given `fixtures/ProductList.wex`, when `inspect --emit render-ir` runs, then the repeated node includes `repeat_key` typed as `ProductId`.
- Given a dynamic `for` without `key`, when checked, then compilation fails with `WEX0310_MISSING_STABLE_KEY`.
- Given the parser and HIR emitters, when inspecting the loop, then `key_kind` is visible instead of hidden in source text.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test for_rendering`
- `cargo run -q -p wexc -- inspect --emit render-ir fixtures/ProductList.wex`
- `cargo test -p wexc --test cli`
