---
baseline_commit: NO_VCS
---

# Story 5.2: Migrer checker et lowerer sur HIR

Status: done

## Story

As a mainteneur Wex,
I want le checker et le lowerer consomment HIR,
so that HIR devienne la représentation canonique réelle avant les passes aval.

## Acceptance Criteria

1. **Given** un `Program` AST valide  
   **When** `check_program` est appelé  
   **Then** il passe par AST -> HIR -> checker HIR sans changer l'API publique

2. **Given** un `HirProgram` valide  
   **When** `check_hir_program` est appelé  
   **Then** il produit les mêmes `CheckedProgram` attendus

3. **Given** un `HirProgram` et un `CheckedProgram` cohérents  
   **When** `lower_hir_to_render_ir` est appelé  
   **Then** il produit le `RenderIR` attendu avec handlers, styles, props et spans

4. **Given** les tests existants parser/check/lower/e2e  
   **When** la suite s'exécute  
   **Then** le comportement historique reste stable

## Requirements

- AD-34: HIR avant expansion de syntaxe.
- Préparation post-MVP: `for`, helpers HTML/CSS, WexMIR.

## Tasks / Subtasks

- [x] Migrer checker vers HIR. (AC: 1, 2, 4)
  - [x] Ajouter `check_hir_program`.
  - [x] Garder `check_program` comme façade compatible.
  - [x] Construire la table de types depuis `HirProgram`.
  - [x] Traverser `HirViewNode`.

- [x] Migrer lowerer vers HIR. (AC: 3, 4)
  - [x] Ajouter `lower_hir_to_render_ir`.
  - [x] Garder `lower_program_to_render_ir` comme façade compatible.
  - [x] Produire les mêmes props, styles, handlers, `NodeId`, staticness et evidence.

- [x] Tests et validations. (AC: 1, 2, 3, 4)
  - [x] Test HIR checker + lowerer.
  - [x] Tests checker existants.
  - [x] Tests lower existants.
  - [x] Test e2e ProductCard.
  - [x] `cargo fmt --check`.
  - [x] `cargo check`.
  - [x] `cargo test`.

## Dev Notes

### Scope

Cette migration rend HIR opérationnel pour les deux grosses passes aval actuelles. Elle ne crée pas encore WexMIR et n'ajoute pas encore de nouvelle syntaxe.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test check`
- `cargo test -p wex_compiler --test hir`
- `cargo test -p wex_compiler --test lower`
- `cargo test -p wex_compiler --test e2e_product_card`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- `check_program` abaisse maintenant AST -> HIR puis appelle `check_hir_program`.
- `check_hir_program` vérifie types, attributs, sécurité, a11y, handlers et expressions depuis HIR.
- `lower_program_to_render_ir` abaisse maintenant AST -> HIR puis appelle `lower_hir_to_render_ir`.
- `lower_hir_to_render_ir` produit le RenderIR existant sans changer les plans aval.

### File List

- `crates/wex_compiler/src/check/mod.rs`
- `crates/wex_compiler/src/lower/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/hir.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/5-2-migrer-checker-et-lowerer-sur-hir.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- The public APIs remain backward-compatible while HIR becomes the actual internal input to checker and lowerer.
- Existing behavioral tests cover the migration because they still call the old APIs and pass unchanged.
- The next high-value step is WexMIR; adding `for` should come after event/state semantics are isolated.

## Change Log

- 2026-08-05: Story 5.2 créée, implémentée, revue et passée en `done`.
