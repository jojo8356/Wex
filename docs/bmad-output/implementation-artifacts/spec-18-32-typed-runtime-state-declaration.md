---
title: '18-32 Typed Runtime State Declaration'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-18-31-runtime-row-input-binding-plan.md'
---

# Story 18-32: Typed Runtime State Declaration

## Intent

Wex doit déclarer explicitement l'état runtime typé d'un composant au lieu de déduire le contrat d'entrée des listes dynamiques uniquement depuis les fixtures. Cette story ajoute une déclaration top-level `state Component target: Type`, la conserve dans AST/HIR, et propage sa source typée jusqu'aux plans de rendu, WexMir, patch et runtime adapter.

<frozen-after-approval>
Ajouter une déclaration Wex stable :

```wex
state ProductList products: Array<Product>
```

La déclaration décrit l'état runtime appartenant au composant `ProductList`, cible `products`, type `Array<Product>`. Les fixtures restent des données de snapshot/dev, mais les plans interactifs doivent pouvoir prouver que la liste keyed est alimentée par une source d'état typée.
</frozen-after-approval>

## Acceptance Criteria

1. Given a source containing `state ProductList products: Array<Product>`, when the parser runs, then AST contains `Item::State` with component `ProductList`, target `products`, and type `Array<Product>`.
2. Given `fixtures/ProductList.wex`, when HIR JSON is emitted, then it includes a `states` array containing the typed state declaration while preserving the two fixture rows.
3. Given a keyed `for product in products key product.id`, when RenderIR/WexMir/PatchPlan are emitted, then the keyed list carries `row_input_source` or equivalent metadata proving `state ProductList products: Array<Product>`.
4. Given the runtime adapter audit JSON, when keyed list patches are emitted, then row input metadata includes the state source and state type without adding JS core dependency.
5. Given existing ProductCard static/interactivity paths, when the test suite runs, then they remain compatible and all compact budgets still pass.

## Implementation Plan

- `crates/wex_compiler/src/syntax/token.rs` and `lexer.rs`: add `KeywordState` and map the `state` keyword.
- `crates/wex_compiler/src/ast/mod.rs`: add `StateDecl`, `Item::State`, and AST JSON output.
- `crates/wex_compiler/src/syntax/parser.rs`: parse `state Component target: TypeExpr` as a top-level item.
- `crates/wex_compiler/src/hir/mod.rs` and `src/lib.rs`: lower/export `HirStateDecl`, include `states` in HIR JSON.
- `crates/wex_compiler/src/lower/mod.rs` and `src/ir/mod.rs`: pass component states to `RepeatSource` and attach state metadata when the iterable target matches.
- `crates/wex_compiler/src/wex_mir/mod.rs`, `patch_plan/mod.rs`, and `runtime_adapter/mod.rs`: propagate row input state source/type in inspectable audit structures.
- `fixtures/ProductList.wex`: declare the `products` state.
- Tests: parser, HIR, RenderIR, WexMir, patch plan, runtime adapter, browser host adapter, and full cargo test.

## Tasks

- [x] Add parser/AST/HIR support for top-level `state`.
- [x] Add typed state source metadata to keyed repeat lowering.
- [x] Propagate row input source/type through WexMir, patch plan, and runtime adapter audit JSON.
- [x] Update ProductList fixture and tests.
- [x] Archive verification outputs and mark story done.

## Risk Notes

- This story must not replace runtime data mutation yet. It only creates the typed declaration channel needed for the next runtime-memory increment.
- Compact runtime dispatch payloads stay focused on row bytes; verbose audit JSON carries the new state metadata to avoid increasing loading size.
