---
title: '18-32 Typed Runtime State Declaration'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-18-32-typed-runtime-state-declaration.md'
---

# Story 18-32: Typed Runtime State Declaration

## Résultat

Wex supporte maintenant une déclaration top-level d'état runtime typé :

```wex
state ProductList products: Array<Product>
```

Cette déclaration traverse le pipeline AST -> HIR -> RenderIR -> WexMir -> PatchPlan -> RuntimeAdapter audit JSON. Les fixtures restent utilisées comme snapshots de développement, mais les keyed lists disposent désormais d'une provenance typed state explicite via `row_input_source` et `row_input_type`.

## Code Map

- `crates/wex_compiler/src/syntax/token.rs` et `lexer.rs` -- ajout du token `KeywordState`.
- `crates/wex_compiler/src/syntax/parser.rs` -- parsing `state Component target: TypeExpr`.
- `crates/wex_compiler/src/ast/mod.rs` -- ajout `StateDecl`, `Item::State`, sortie AST JSON.
- `crates/wex_compiler/src/hir/mod.rs` -- ajout `HirStateDecl`, collection `states`, sortie HIR JSON.
- `crates/wex_compiler/src/lower/mod.rs` et `ir/mod.rs` -- association composant/état avec `RepeatSource.state_source/state_type`.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- propagation `row_input_source/row_input_type`.
- `crates/wex_compiler/src/patch_plan/mod.rs` -- exposition de la source/type d'entrée de ligne.
- `crates/wex_compiler/src/runtime_adapter/mod.rs` -- audit runtime adapter enrichi sans augmenter le compact dispatch.
- `fixtures/ProductList.wex` -- déclaration explicite `state ProductList products: Array<Product>`.

## Tests

- `cargo fmt --check`
- `cargo test -p wex_compiler --test parser --test hir --test for_rendering --test wex_mir --test patch_plan --test runtime_adapter --test browser_host_adapter`
- `cargo test`

## Evidence

- `_bmad-output/benchmark-runs/typed-runtime-state-declaration-2026-08-06/cargo-fmt-check-output.txt`
- `_bmad-output/benchmark-runs/typed-runtime-state-declaration-2026-08-06/targeted-tests-output.txt`
- `_bmad-output/benchmark-runs/typed-runtime-state-declaration-2026-08-06/cargo-test-output.txt`

## Design Notes

- `state` est un contrat runtime typé, pas encore un mécanisme complet de mutation mémoire.
- Les JSON d'audit portent la provenance typed state; le JSON compact conserve le payload minimal pour protéger les budgets loading.
- La prochaine étape naturelle est de remplacer progressivement la donnée runtime issue des snapshots par une table mémoire Wasm typée.

## Task List

- [x] Add parser/AST/HIR support for top-level `state`.
- [x] Add typed state source metadata to keyed repeat lowering.
- [x] Propagate row input source/type through WexMir, patch plan, and runtime adapter audit JSON.
- [x] Update ProductList fixture and tests.
- [x] Archive verification outputs and mark story done.
