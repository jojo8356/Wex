---
baseline_commit: NO_VCS
---

# Story 2.2: Vérifier `Option<T>` et conditions typées

Status: done

## Story

As a développeur Wex,
I want que l'absence soit traitée explicitement,
so that Wex évite les erreurs silencieuses de type `undefined/null`.

## Acceptance Criteria

1. **Given** `product.description: Option<String>`  
   **When** le rendu utilise `match product.description { Some(description) { ... } None { ... } }`  
   **Then** le checker accepte l'usage de `description` comme `String` dans la branche `Some`

2. **Given** le rendu utilise `product.description.length` sans unwrap vérifié  
   **When** le checker analyse l'expression  
   **Then** il rejette l'accès avec un diagnostic indiquant qu'un `Option<T>` doit être ouvert explicitement

3. **Given** une condition de classe ou de `if` ne produit pas un `Bool`  
   **When** le checker analyse la condition  
   **Then** il produit un diagnostic typé et bloque le lowering

## Requirements

- FR6: forcer l'ouverture explicite de `Option<T>` avant usage dans le rendu.
- FR20: diagnostics structurés.
- AD-16: conditional rendering checked.
- AD-24: toute expression est typée et checked avant lowering.
- AD-5: ne pas mélanger parser et semantic analysis.

## Tasks / Subtasks

- [x] Étendre les types syntaxiques pour `Option<T>`. (AC: 1, 2)
  - [x] Parser `TypeExpr` générique minimal `Name<Arg>`.
  - [x] Conserver les spans de `TypeExpr`.
  - [x] Garder compatibilité avec les types simples existants.

- [x] Étendre le checker de types. (AC: 1, 2, 3)
  - [x] Représenter `Option<T>` comme type connu.
  - [x] Dans `match expr`, si `expr` est `Option<T>`, typer `Some(binding)` comme `T`.
  - [x] Rejeter l'accès champ direct sur `Option<T>`.
  - [x] Ne pas implémenter encore une analyse exhaustive complète post-MVP.

- [x] Vérifier les conditions typées. (AC: 3)
  - [x] Forcer `if condition` à `Bool`.
  - [x] Forcer `TailwindClassItem.condition` après `when` à `Bool`.
  - [x] Garder les comparaisons comme `Bool`.

- [x] Ajouter diagnostics. (AC: 2, 3)
  - [x] Ajouter `WEX0304_OPTION_MUST_BE_MATCHED`.
  - [x] Ajouter `WEX0305_EXPECTED_BOOL_CONDITION`.
  - [x] Les diagnostics doivent inclure type reçu, emplacement et hint.

- [x] Ajouter tests et validations. (AC: 1, 2, 3)
  - [x] Test positif `match product.description` avec `Some(description)` typé `String`.
  - [x] Test négatif `product.description.length`.
  - [x] Test négatif `if product.name`.
  - [x] Test négatif `tw([ "x" when product.name ])`.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story ajoute les bases de `Option<T>` et des conditions typées. Elle ne doit pas vérifier les attributs HTML, handlers, effets, sécurité URL/CSS, accessibilité, RenderIR ou émissions.

### Previous Story Intelligence

- Story 2.1 a introduit `check_program`, `CheckedExpr`, résolution de props/champs et diagnostics `WEX0301-0303`.
- Le checker a déjà une gestion temporaire `CartActions.add` pour laisser Story 2.3 typer les handlers proprement.
- Le parser TypeExpr actuel est simple et doit être étendu sans casser les tests existants.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 2.1](_bmad-output/implementation-artifacts/2-1-resoudre-noms-props-et-acces-champs.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps Option/condition checks separate from handlers/security/a11y.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test check` rouge initial: diagnostics `OptionMustBeMatched` et `ExpectedBoolCondition` absents.
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- `TypeExpr` supporte maintenant un argument générique minimal via `Option<String>`.
- Ajout de `TypeExpr::display_name`.
- Checker étendu pour typer `Option<T>`, binder `Some(name)` comme `T` et rejeter accès champ direct sur `Option<T>`.
- Conditions `if` et Tailwind `when` forcées à `Bool`.
- Diagnostics ajoutés: `WEX0304_OPTION_MUST_BE_MATCHED`, `WEX0305_EXPECTED_BOOL_CONDITION`.
- Fixture `ProductCard.wex` migrée de `OptionText` vers `Option<String>`.
- Correction review: `match Some/None` sur non-option est rejeté.

### File List

- `crates/wex_compiler/src/ast/mod.rs`
- `crates/wex_compiler/src/check/mod.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/syntax/parser.rs`
- `crates/wex_compiler/tests/check.rs`
- `crates/wex_compiler/tests/parser.rs`
- `fixtures/ProductCard.wex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/2-2-verifier-option-t-et-conditions-typees.md`

## Change Log

- 2026-08-05: Story 2.2 créée et mise en `ready-for-dev`.
- 2026-08-05: Checks `Option<T>` et conditions typées implémentés; story mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- [x] [Review][Patch] Rejeter `match Some/None` sur un type non-`Option` — corrigé avec test `rejects_option_match_on_non_option_type`.

### Review Summary

- Revue locale: generic TypeExpr, accès optionnel, conditions Bool et régressions ProductCard.
- Aucun finding ouvert après patch.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
