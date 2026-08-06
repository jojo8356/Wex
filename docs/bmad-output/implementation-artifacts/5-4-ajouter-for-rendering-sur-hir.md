---
baseline_commit: NO_VCS
---

# Story 5.4: Ajouter `for` rendering sur HIR

Status: done

## Story

As a développeur Wex,
I want écrire `for item in items { ... }` dans `view`,
so that les listes simples deviennent possibles sans retomber dans JSX ou JavaScript.

## Acceptance Criteria

1. **Given** une source contient `for product in products { ... }`  
   **When** le parser s'exécute  
   **Then** l'AST contient `ViewNode::For`

2. **Given** le programme est abaissé en HIR  
   **When** le HIR est inspecté  
   **Then** il contient `HirViewNode::For` avec binding, iterable, body et spans

3. **Given** `products: Array<Product>`  
   **When** le checker vérifie `for product in products`  
   **Then** `product` est typé comme `Product` dans le body

4. **Given** un `for` sur une valeur non `Array<T>`  
   **When** le checker s'exécute  
   **Then** il échoue avec `WEX0309_EXPECTED_ITERABLE`

5. **Given** un `for` valide  
   **When** le lowerer produit `RenderIR`  
   **Then** il émet un noeud `RenderNodeKind::Repeated`

## Requirements

- AD-32: `for` première extension post-ProductCard.
- AD-34: nouvelle syntaxe normalisée via HIR.
- AD-30: fallback déclaratif, pas de JS implicite.

## Tasks / Subtasks

- [x] Ajouter syntaxe `for`. (AC: 1)
  - [x] Ajouter tokens `for` et `in`.
  - [x] Ajouter `ForNode` dans AST.
  - [x] Parser `for binding in iterable { view nodes }`.

- [x] Ajouter HIR `for`. (AC: 2)
  - [x] Ajouter `HirForNode`.
  - [x] Abaisser AST `ForNode` vers `HirViewNode::For`.
  - [x] Collecter handlers dans body de `for`.

- [x] Ajouter typage `Array<T>`. (AC: 3, 4)
  - [x] Reconnaître `Array<T>` dans les types connus.
  - [x] Binder l'item du `for` avec le type interne.
  - [x] Ajouter diagnostic `ExpectedIterable`.

- [x] Ajouter lowering RenderIR. (AC: 5)
  - [x] Ajouter `RenderNodeKind::Repeated`.
  - [x] Abaisser HIR `for` en noeud repeated dynamique.
  - [x] Adapter HTML/interactivity pour traiter `Repeated` comme wrapper non taggé.

- [x] Tests et validations.
  - [x] Tests parser/HIR `for`.
  - [x] Tests checker `Array<T>` et non-array.
  - [x] Tests lowerer `Repeated`.
  - [x] `cargo fmt --check`.
  - [x] `cargo check`.
  - [x] `cargo test`.

## Dev Notes

### Scope

Cette story ajoute la représentation et la validation de `for`. L'émission HTML reste un fragment statique/dynamique MVP; le runtime diff/liste keyed sera une future story WexMIR/runtime.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test for_rendering` rouge initial: `For`, `Repeated`, `ExpectedIterable` absents.
- `cargo test -p wex_compiler --test for_rendering`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Syntaxe `for item in items { ... }` ajoutée au parser.
- HIR représente `for` avec binding, iterable, body et spans.
- Checker supporte `Array<T>` et type l'item du loop dans le body.
- `for` sur non-array échoue avec `WEX0309_EXPECTED_ITERABLE`.
- RenderIR expose `RenderNodeKind::Repeated`; HTML/interactivity traitent ce noeud comme wrapper.

### File List

- `crates/wex_compiler/src/syntax/token.rs`
- `crates/wex_compiler/src/syntax/lexer.rs`
- `crates/wex_compiler/src/syntax/parser.rs`
- `crates/wex_compiler/src/ast/mod.rs`
- `crates/wex_compiler/src/hir/mod.rs`
- `crates/wex_compiler/src/check/mod.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/ir/mod.rs`
- `crates/wex_compiler/src/lower/mod.rs`
- `crates/wex_compiler/src/emit_html/mod.rs`
- `crates/wex_compiler/src/interactivity/mod.rs`
- `crates/wex_compiler/tests/for_rendering.rs`
- `crates/wex_compiler/tests/parser.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/5-4-ajouter-for-rendering-sur-hir.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- `for` is routed through HIR as intended by AD-34.
- The MVP lowering is intentionally conservative: repeated content is represented and typed, but runtime keyed diff is not faked.
- `Array<T>` support is narrow but enough to validate loop body field access.

## Change Log

- 2026-08-05: Story 5.4 créée, implémentée, revue et passée en `done`.
