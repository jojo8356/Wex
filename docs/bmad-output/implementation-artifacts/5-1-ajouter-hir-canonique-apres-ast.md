---
baseline_commit: NO_VCS
---

# Story 5.1: Ajouter HIR canonique après AST

Status: done

## Story

As a mainteneur Wex,
I want une couche HIR entre AST et les passes aval,
so that les prochaines syntaxes ergonomiques puissent être normalisées sans dupliquer le désucrage dans checker, lowerer et emitters.

## Acceptance Criteria

1. **Given** `ProductCard.wex` parse avec succès  
   **When** le programme est abaissé en HIR  
   **Then** les types et composants sont séparés dans des collections dédiées

2. **Given** un composant contient un bloc `view`  
   **When** le HIR est produit  
   **Then** la racine view est un fragment canonique avec spans conservés

3. **Given** un handler `onClick` existe dans le composant  
   **When** le HIR est produit  
   **Then** un fait handler HIR référence l'event et son span

4. **Given** `wexc build --out` compile `ProductCard`  
   **When** le build s'exécute  
   **Then** la phase HIR est exécutée avant les checks et artefacts existants

## Requirements

- AD-34: HIR avant expansion de syntaxe.
- AD-36: CLI build artefacts.
- Préparation post-MVP: `for`, styles ergonomiques, helpers HTML et WexMIR.

## Tasks / Subtasks

- [x] Ajouter le module `hir`. (AC: 1, 2, 3)
  - [x] Définir `HirProgram`.
  - [x] Définir `HirTypeDecl`, `HirFieldDecl`.
  - [x] Définir `HirComponent`, `HirParam`.
  - [x] Définir `HirViewNode` et noeuds HIR associés.

- [x] Ajouter lowering AST -> HIR. (AC: 1, 2, 3)
  - [x] Séparer types et composants.
  - [x] Normaliser la racine `view` en fragment.
  - [x] Préserver spans.
  - [x] Collecter les faits handler.

- [x] Brancher le HIR dans le build CLI. (AC: 4)
  - [x] Exécuter `lower_program_to_hir` dans `wexc build`.
  - [x] Échouer si aucun composant HIR n'existe.

- [x] Tests et validations. (AC: 1, 2, 3, 4)
  - [x] Tests HIR dédiés.
  - [x] Test e2e ProductCard couvre la phase HIR.
  - [x] `cargo fmt --check`.
  - [x] `cargo check`.
  - [x] `cargo test`.

## Dev Notes

### Scope

Cette story crée une première couche HIR réelle et l'insère dans le build, mais ne migre pas encore tout le checker/lowerer pour consommer exclusivement HIR. La migration complète doit être une tranche suivante pour limiter le risque.

### Implementation Guidance

- Garder HIR léger et proche du besoin immédiat.
- Ne pas ajouter de dépendance.
- Ne pas introduire encore la syntaxe `for`; HIR prépare seulement sa normalisation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test hir` rouge initial: API HIR absente.
- `cargo test -p wex_compiler --test hir`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Module `hir` ajouté avec programme, types, composants, view nodes et handler facts.
- `lower_program_to_hir` sépare types/composants, normalise la racine view en fragment et préserve spans.
- `wexc build --out` exécute maintenant HIR avant la suite de pipeline existante.
- L'e2e ProductCard vérifie explicitement qu'un composant HIR est produit.

### File List

- `crates/wex_compiler/src/hir/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/hir.rs`
- `crates/wex_compiler/tests/e2e_product_card.rs`
- `crates/wexc/src/main.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/5-1-ajouter-hir-canonique-apres-ast.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- HIR is intentionally small and keeps the existing stable pipeline intact.
- The CLI executes HIR, so this is not dead architecture.
- Full checker/lowerer migration is deferred because doing it together with introducing HIR would create avoidable risk.

## Change Log

- 2026-08-05: Story 5.1 créée, implémentée, revue et passée en `done`.
