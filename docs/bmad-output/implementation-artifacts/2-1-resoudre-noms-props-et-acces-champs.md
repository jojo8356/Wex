---
baseline_commit: NO_VCS
---

# Story 2.1: Résoudre noms, props et accès champs

Status: done

## Story

As a développeur Wex,
I want vérifier les props et accès champs de `ProductCard`,
so that les erreurs de nom ou de type soient détectées avant le navigateur.

## Acceptance Criteria

1. **Given** `Product` déclare `name: String`  
   **When** le checker analyse `product.name`  
   **Then** l'accès est accepté avec type `String`  
   **And** le `CheckedExpr` conserve le type et le span source

2. **Given** le code référence `product.unknown`  
   **When** le checker résout l'accès champ  
   **Then** il produit un diagnostic structuré indiquant le type `Product`, le champ manquant et une suggestion si possible

3. **Given** un composant reçoit une prop non déclarée ou de type incompatible  
   **When** le checker analyse les paramètres et expressions du composant  
   **Then** la compilation échoue avant `RenderIR`

## Requirements

- FR5: vérifier les props et accès champs contre les types déclarés.
- FR20: produire diagnostics structurés avec code, message, localisation, contrat violé, cause et suggestion.
- AD-1: respecter `AST -> typed AST -> checked IR`; cette story commence le `typed AST`.
- AD-5: garder semantic analysis séparé du parser.
- AD-9: créer le module logique `check`.
- AD-10: ne produire aucun plan aval si le checking échoue.
- AD-24: toute expression doit être typée et checked avant lowering.

## Tasks / Subtasks

- [x] Créer le module `check` minimal. (AC: 1, 2, 3)
  - [x] Ajouter `crates/wex_compiler/src/check/mod.rs`.
  - [x] Ajouter `check_program(program: &Program) -> Result<CheckedProgram, Diagnostic>`.
  - [x] Re-exporter l'API checker depuis `lib.rs`.
  - [x] Ne pas modifier le parser pour faire des checks sémantiques.

- [x] Construire la table de types et le scope composant. (AC: 1, 3)
  - [x] Indexer les `TypeDecl` par nom.
  - [x] Indexer les champs de chaque type par nom.
  - [x] Indexer les paramètres de `client component` par nom et type déclaré.
  - [x] Rejeter les paramètres dont le type n'est pas déclaré, sauf types builtin autorisés.
  - [x] Rejeter les références à une prop non déclarée.

- [x] Vérifier les expressions view/attributs/Tailwind syntaxiques. (AC: 1, 2, 3)
  - [x] Parcourir `ViewBlock`, `ViewNode`, `AttributeValue`, `TailwindClassItem.condition` et expressions texte.
  - [x] Résoudre `Identifier` depuis le scope composant.
  - [x] Résoudre `FieldAccess` depuis le type de l'expression base.
  - [x] Produire `CheckedExpr` avec type et span.
  - [x] Laisser `Option<T>`, attributs HTML typés, handlers et effets aux stories suivantes.

- [x] Ajouter diagnostics checker. (AC: 2, 3)
  - [x] Ajouter `WEX0301_UNKNOWN_PROP`.
  - [x] Ajouter `WEX0302_UNKNOWN_FIELD`.
  - [x] Ajouter `WEX0303_UNKNOWN_TYPE`.
  - [x] Les diagnostics doivent mentionner le type, le champ ou la prop en cause avec hint utile.

- [x] Mettre à jour CLI et tests. (AC: 1, 2, 3)
  - [x] Après `parse_source`, appeler `check_program`.
  - [x] Sur succès, afficher une représentation debug stable du programme checké.
  - [x] Sur erreur checker, retourner non-zéro et diagnostic structuré.
  - [x] Ajouter tests checker positifs pour `product.name`.
  - [x] Ajouter tests checker négatifs pour `product.unknown`, prop inconnue et type inconnu.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story introduit uniquement la résolution de noms et champs. Elle ne doit pas vérifier `Option<T>`, conditions booléennes, types d'attributs HTML, handlers, effets, sécurité URL/CSS, accessibilité, RenderIR, plans ou émissions.

### Architecture Compliance

- `syntax` et `ast` restent syntaxiques.
- `check` consomme l'AST et produit une représentation typée minimale.
- Aucun emitter ne doit être introduit.
- Aucune dépendance JavaScript ou runtime JS ne doit être ajoutée.

### Previous Story Intelligence

- Epic 1 est `done`.
- `parse_source` produit un AST riche couvrant `view`, expressions, inline style, Tailwind et `style scoped`.
- `ProductCard.wex` est la fixture verticale parser.
- Les styles sont syntaxiques: ne pas les valider ici.

### Builtins MVP

Types builtin acceptés pour cette story:

```text
String
Int
Bool
Unit
Url
OptionText
ProductId
CartActions
```

`CartActions` reste autorisé comme type domaine stub pour permettre le handler existant; le typage d'appel handler arrive à Story 2.3.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 1.4](_bmad-output/implementation-artifacts/1-4-parser-style-scoped-inline-style-et-tailwind-mvp.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story defines exact checker scope and defers later semantic checks.
- Story includes previous parser intelligence and code boundaries.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test` rouge initial: `check_program` et diagnostics `WEX03xx` absents.
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Ajout du module `check` avec `check_program`.
- Ajout de `CheckedProgram`, `CheckedComponent`, `CheckedExpr`.
- Résolution des types déclarés, builtins MVP et scope des paramètres de composant.
- Résolution des expressions `Identifier` et `FieldAccess` dans `view`, attributs et conditions Tailwind.
- Diagnostics checker ajoutés: `WEX0301_UNKNOWN_PROP`, `WEX0302_UNKNOWN_FIELD`, `WEX0303_UNKNOWN_TYPE`.
- CLI branché sur `parse_source -> check_program`.
- Stub domaine strict `CartActions.add` conservé pour ne pas implémenter le typage handler de Story 2.3.
- Correction review: validation des types de champs déclarés et restauration des bindings locaux après scopes `Some(...)`/lambda.

### File List

- `crates/wex_compiler/src/check/mod.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/check.rs`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `fixtures/unknown-field.wex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/2-1-resoudre-noms-props-et-acces-champs.md`

## Change Log

- 2026-08-05: Story 2.1 créée et mise en `ready-for-dev`.
- 2026-08-05: Checker noms/champs implémenté et story mise en `review`.
- 2026-08-05: Code review patches appliqués; story mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- [x] [Review][Patch] Rejeter les types inconnus dans les champs de `TypeDecl` — corrigé avec `TypeTable::validate_field_types`.
- [x] [Review][Patch] Restaurer les bindings de scope après `Some(...)` et lambda handler — corrigé avec sauvegarde/restauration du binding précédent.

### Review Summary

- Revue locale: boundaries parser/checker, diagnostics FR20, cas de scope, maintien de `ProductCard`.
- Aucun finding ouvert après patch.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
