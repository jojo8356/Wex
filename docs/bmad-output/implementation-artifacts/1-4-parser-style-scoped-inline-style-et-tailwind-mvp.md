---
baseline_commit: NO_VCS
---

# Story 1.4: Parser `style scoped`, inline style et Tailwind MVP

Status: done

## Story

As a développeur Wex,
I want colocater CSS scoped, inline style et classes Tailwind dans le composant,
so that le compilateur puisse les valider avant génération CSS.

## Acceptance Criteria

1. **Given** `style scoped` contient des règles `productCard`, `buyButton:disabled` et `@media`  
   **When** le parser analyse le style  
   **Then** il produit des `StyleRule`, `StyleDeclaration` et `MediaRule`  
   **And** chaque déclaration conserve propriété, valeur, span et origine

2. **Given** un élément contient `style: { display: flex; gap: token(space.2); }`  
   **When** le parser analyse les attributs  
   **Then** il produit un `InlineStyleBlock`  
   **And** `style(...)` est rejeté avec un diagnostic indiquant que cette syntaxe est post-MVP

3. **Given** un élément contient `class: tw([ "grid gap-3" "opacity-50" when product.stock == 0 ])`  
   **When** le parser analyse la classe  
   **Then** il produit une structure Tailwind avec classes statiques et conditions associées

## Requirements

- FR4: parser `style scoped` avec règles CSS, pseudo-sélecteurs, media queries et `token()`.
- FR16: parser les classes Tailwind-compatible via `tw()` et conditions `when`.
- FR20: diagnostics structurés.
- NFR8: syntaxe inline style canonique MVP `style: { ... }`; `style(...)` différé post-MVP.
- AD-7: Tailwind via `tailwind_adapter`, sans court-circuiter CSS.
- AD-17: classes/styles normalisés avant émission.
- AD-25: grammaire style scoped, inline style, `token(...)`, pseudo selectors, media queries, `tw(...)`.

## Tasks / Subtasks

- [x] Étendre les tokens et diagnostics nécessaires au style. (AC: 1, 2, 3)
  - [x] Ajouter le token `@` pour `@media`.
  - [x] Ajouter un diagnostic `WEX0207_STYLE_CALL_POST_MVP`.
  - [x] Ajouter diagnostics ciblés pour style/Tailwind invalide si nécessaire.

- [x] Étendre l'AST style et attributs. (AC: 1, 2, 3)
  - [x] Remplacer `style_scoped: Option<BlockShell>` par `Option<StyleSheet>`.
  - [x] Ajouter `StyleSheet`, `StyleItem`, `StyleRule`, `MediaRule`, `StyleDeclaration`.
  - [x] Remplacer `Attribute.value: Expr` par `AttributeValue`.
  - [x] Ajouter `InlineStyleBlock`, `TailwindClassSet`, `TailwindClassItem`.

- [x] Parser `style scoped`. (AC: 1)
  - [x] Parser règles `selector { prop: value; }`.
  - [x] Parser pseudo-sélecteurs simples comme `buyButton:disabled`.
  - [x] Parser `@media ... { StyleRule* }`.
  - [x] Conserver les valeurs CSS comme texte tokenisé avec spans, sans validation CSS complète.

- [x] Parser inline style MVP. (AC: 2)
  - [x] Parser `style: { property: value; }` comme `InlineStyleBlock`.
  - [x] Rejeter `style(...)` avec diagnostic post-MVP.
  - [x] Conserver `token(space.2)` comme valeur CSS syntaxique brute pour validation future.

- [x] Parser Tailwind MVP. (AC: 3)
  - [x] Parser `class: tw([ ... ])`.
  - [x] Conserver les classes string statiques.
  - [x] Associer `when expr` au class item précédent.
  - [x] Ne pas valider les noms Tailwind dans cette story.

- [x] Mettre à jour fixtures, tests et validations. (AC: 1, 2, 3)
  - [x] Étendre `fixtures/ProductCard.wex` avec inline style, `tw(...)` et `style scoped`.
  - [x] Ajouter tests parser positifs style scoped/media.
  - [x] Ajouter tests parser positifs inline style et Tailwind.
  - [x] Ajouter test négatif `style(...)`.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story parse la syntaxe style/classes. Elle ne valide pas encore compatibilité navigateur, sécurité CSS dynamique, existence des classes scoped, expansion Tailwind ni génération CSS.

### Previous Story Intelligence

- Story 1.3 a introduit `Attribute.value: Expr`; Story 1.4 doit le généraliser vers `AttributeValue`.
- Le lexer accepte déjà `;`, `:`, `.`, `[`, `]`, strings et identifiants avec `-`.
- Le parser view sait appeler une logique spécialisée selon le nom de l'attribut.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 1.3](_bmad-output/implementation-artifacts/1-3-parser-le-bloc-view-avec-elements-attributs-et-conditions.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps style parsing separate from CSS semantic validation.
- Story preserves Wasm/zero-JS direction by not adding JS tooling.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test -p wex_compiler --test parser`
- `cargo test`

### Completion Notes List

- Ajout du token `At` pour `@media`.
- Ajout de l'AST style: `StyleSheet`, `StyleItem`, `StyleRule`, `MediaRule`, `StyleDeclaration`.
- Ajout de `AttributeValue` pour séparer expression, inline style et Tailwind.
- Ajout de `InlineStyleBlock`, `TailwindClassSet`, `TailwindClassItem`.
- Parser `style scoped`, inline `style: { ... }` et `class: tw([ ... when ... ])`.
- Rejet de `style(...)` via `WEX0207_STYLE_CALL_POST_MVP`.
- Fixture `ProductCard.wex` enrichie avec inline style, Tailwind et `style scoped`.
- Tests parser positifs/négatifs ajoutés; validation complète verte.

### File List

- `crates/wex_compiler/src/ast/mod.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/src/syntax/lexer.rs`
- `crates/wex_compiler/src/syntax/parser.rs`
- `crates/wex_compiler/src/syntax/token.rs`
- `crates/wex_compiler/tests/lexer.rs`
- `crates/wex_compiler/tests/parser.rs`
- `fixtures/ProductCard.wex`
- `fixtures/unknown-token.wex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/1-4-parser-style-scoped-inline-style-et-tailwind-mvp.md`

## Change Log

- 2026-08-05: Story 1.4 créée et mise en `ready-for-dev`.
- 2026-08-05: Parser style/Tailwind MVP terminé et story mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- Aucun finding ouvert.

### Review Summary

- Revue locale: syntaxe style/Tailwind, compatibilité ACs, absence de dépendance JS.
- La validation CSS/Tailwind reste volontairement hors scope et réservée aux stories aval.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
