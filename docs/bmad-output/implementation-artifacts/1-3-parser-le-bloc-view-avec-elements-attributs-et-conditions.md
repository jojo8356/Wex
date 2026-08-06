---
baseline_commit: NO_VCS
---

# Story 1.3: Parser le bloc `view` avec éléments, attributs et conditions

Status: done

## Story

As a développeur Wex,
I want écrire la structure HTML-like de `ProductCard` dans `view`,
so that le compilateur voie les éléments, attributs et branches sans JSX ni HTML brut.

## Acceptance Criteria

1. **Given** `view` contient `article(...) { ... }`, `img(...)`, `div(...)`, `button(...)`  
   **When** le parser analyse le bloc  
   **Then** il produit des `ElementNode` avec tag, attributs nommés, children et spans  
   **And** les attributs `data-*`, `aria-*`, `class`, `disabled`, `href`, `src`, `alt` sont conservés comme attributs nommés

2. **Given** `view` contient `if/else`, `match product.description`, `Some(description)` et `None`  
   **When** le parser analyse le bloc  
   **Then** il produit des `IfNode` et `MatchNode` distincts  
   **And** chaque branche conserve ses children et spans

3. **Given** un arbre d'éléments est mal fermé ou contient une accolade manquante  
   **When** le parser analyse le bloc  
   **Then** il produit un diagnostic localisé  
   **And** il récupère assez pour signaler les erreurs syntaxiques pertinentes dans le bloc courant

## Requirements

- FR3: parser les nœuds `view`: appels d'éléments, attributs, children, `text()`, `fragment`, `if/else`, `match`, classes conditionnelles et handlers.
- FR20: diagnostics structurés avec code, message, localisation, contrat violé, cause et suggestion.
- AD-4: parser Wex écrit à la main en Rust avec diagnostics précis et spans.
- AD-16: conditions comme expressions conservées pour checks aval.
- AD-22: grammaire MVP ProductCard-first.
- AD-23: éléments HTML-like comme appels typés avec attributs nommés et children en blocs.
- AD-24: expressions Wex, pas JavaScript arbitraire.

## Tasks / Subtasks

- [x] Étendre l'AST view dans `ast`. (AC: 1, 2)
  - [x] Remplacer `ComponentBody.view: BlockShell` par une structure `ViewBlock`.
  - [x] Ajouter `ViewNode`, `ElementNode`, `Attribute`, `TextNode`, `FragmentNode`, `IfNode`, `MatchNode`, `MatchArm`.
  - [x] Ajouter un AST d'expression syntaxique minimal: identifiant, accès champ, string, int, bool, comparaison, appel, lambda handler.
  - [x] Conserver les spans sur nodes, attributs, branches et expressions.

- [x] Parser les éléments et attributs dans `view`. (AC: 1)
  - [x] Parser `tag(attribute: value, ...)` comme `ElementNode`.
  - [x] Parser children optionnels via `{ ViewNode* }`.
  - [x] Accepter `article`, `img`, `div`, `button` sans les valider sémantiquement.
  - [x] Conserver les noms d'attributs tels que `data-product-id`, `aria-label`, `class`, `disabled`, `href`, `src`, `alt`.
  - [x] Ne pas implémenter encore les tables `html_semantics`.

- [x] Parser les nœuds texte et fragments. (AC: 1)
  - [x] Parser `text("...")` comme `TextNode`.
  - [x] Parser `fragment { ... }` comme `FragmentNode`.
  - [x] Rejeter les strings nues si elles ne sont pas encore supportées comme `TextExpr`.

- [x] Parser conditions et match dans `view`. (AC: 2)
  - [x] Parser `if condition { ... } else { ... }` comme `IfNode`.
  - [x] Parser `match expr { Some(name) { ... } None { ... } }` comme `MatchNode`.
  - [x] Conserver chaque branche avec ses children et spans.
  - [x] Ne pas vérifier encore que `Option<T>` est ouvert correctement; Story 2.2 le fera.

- [x] Ajouter diagnostics parser ciblés pour view. (AC: 3)
  - [x] Ajouter codes stables pour erreur de nœud view, accolade/bloc manquant et pattern match invalide.
  - [x] Produire un diagnostic localisé sur accolade manquante ou nœud inattendu.
  - [x] Garder les diagnostics structurés compatibles CLI.

- [x] Mettre à jour CLI, fixtures et tests. (AC: 1, 2, 3)
  - [x] Étendre `fixtures/ProductCard.wex` avec `article`, `img`, `div`, `button`, attributs nommés, `if/else` et `match`.
  - [x] Ajouter tests parser positifs pour éléments/attributs.
  - [x] Ajouter tests parser positifs pour `if/else` et `match Some/None`.
  - [x] Ajouter tests négatifs pour accolade manquante ou nœud view inattendu.
  - [x] Vérifier `cargo fmt --check`.
  - [x] Vérifier `cargo check`.
  - [x] Vérifier `cargo test`.

## Dev Notes

### Scope

Cette story remplace le shell du bloc `view` par un vrai AST syntaxique. Elle ne doit pas faire de validation HTML/ARIA, type checking des expressions, vérification d'effets, sécurité URL, CSS scoped, inline style ou Tailwind. Les expressions sont syntaxiques seulement.

### Architecture Compliance

- Respecter AD-23: pas de JSX et pas de HTML brut; les éléments sont des appels Wex.
- Respecter AD-24: pas d'expression JavaScript arbitraire; parser seulement le sous-ensemble Wex prévu.
- Respecter AD-16: préserver les conditions comme AST pour checks/lowering aval.
- Respecter AD-5: parser uniquement; pas de semantic analysis dans cette story.

### Previous Story Intelligence

Story 1.2 a établi:

- `parse_source` réutilise `lex_source`.
- `ComponentBody` impose déjà l'ordre `view` puis `style scoped?`.
- `style scoped` reste un shell optionnel.
- Les diagnostics parser `WEX0201`, `WEX0202`, `WEX0203` existent.
- Le CLI affiche l'AST debug stable.

### Parser Contract

Syntaxe cible minimale:

```text
client component ProductCard(product: Product, cart: CartActions) {
  view {
    article(class: productCard, data-product-id: product.id) {
      img(src: product.imageUrl, alt: "Photo")
      div(class: productInfo) {
        text(product.name)
      }
      if product.stock == 0 {
        button(disabled: true) { text("Indisponible") }
      } else {
        button(onClick: event => cart.add(product.id)) { text("Ajouter") }
      }
      match product.description {
        Some(description) { text(description) }
        None { fragment { } }
      }
    }
  }
}
```

## Project Structure Notes

- Éditer principalement `crates/wex_compiler/src/ast/mod.rs` et `crates/wex_compiler/src/syntax/parser.rs`.
- Ne pas ajouter de dépendance externe.
- Garder les tests parser sous `crates/wex_compiler/tests/parser.rs`.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 1.2](_bmad-output/implementation-artifacts/1-2-parser-les-types-stricts-et-le-shell-client-component.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story includes role/action/benefit and testable acceptance criteria.
- Story separates syntax parsing from semantic HTML/CSS/security checks.
- Story includes previous story intelligence and file structure guardrails.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Remplacement du shell `view` par `ViewBlock` contenant des `ViewNode`.
- Ajout des AST syntaxiques `ElementNode`, `Attribute`, `TextNode`, `FragmentNode`, `IfNode`, `MatchNode`, `MatchArm`.
- Ajout d'un AST d'expressions syntaxiques minimal: identifiant, accès champ, string, int, bool, appel, comparaison et lambda handler.
- Parser view recursive descent ajouté pour éléments, attributs, children, `text`, `fragment`, `if/else`, `match Some/None`.
- Diagnostics view ajoutés: `WEX0204_UNEXPECTED_VIEW_NODE`, `WEX0205_MISSING_BLOCK_CLOSE`, `WEX0206_INVALID_MATCH_PATTERN`.
- Fixture `ProductCard.wex` enrichie avec attributs, branches conditionnelles et match.
- Tests parser positifs/négatifs ajoutés; le CLI continue d'afficher l'AST debug.
- Correction review: protection contre expression manquante en fin de fichier et span complet des éléments avec children.

### File List

- `crates/wex_compiler/src/ast/mod.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/src/syntax/parser.rs`
- `crates/wex_compiler/tests/parser.rs`
- `fixtures/ProductCard.wex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/1-3-parser-le-bloc-view-avec-elements-attributs-et-conditions.md`

## Change Log

- 2026-08-05: Story 1.3 créée et mise en `ready-for-dev`.
- 2026-08-05: Implémentation parser `view` terminée et mise en `review`.
- 2026-08-05: Code review patches appliqués; story mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- [x] [Review][Patch] Eviter un panic si une expression est attendue en fin de fichier — corrigé dans `parse_primary_expr` avec test `rejects_missing_attribute_value_without_panic`.
- [x] [Review][Patch] Faire couvrir le span d'un élément avec children jusqu'a l'accolade fermante — corrigé dans `parse_element_node` avec assertion dédiée.

### Review Summary

- Revue locale en couches: cohérence générale, edge cases parser, audit des ACs.
- Aucun finding ouvert après patch.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
