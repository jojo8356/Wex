---
baseline_commit: NO_VCS
---

# Story 1.2: Parser les types stricts et le shell `client component`

Status: done

## Story

As a développeur Wex,
I want parser les types et la déclaration `client component`,
so that `ProductCard` ait une structure syntaxique fiable avant les checks.

## Acceptance Criteria

1. **Given** un fichier contient un champ invalide `type Product = { id ProductId }`  
   **When** le parser lit la déclaration  
   **Then** il rejette le champ sans `:` avec un diagnostic indiquant la syntaxe attendue `field: Type`  
   **And** aucune AST complète n'est produite pour ce programme invalide

2. **Given** un fichier contient `type Product = { id: ProductId name: String }`  
   **When** le parser lit le fichier  
   **Then** il produit un nœud `TypeDecl` avec noms de champs, types et spans  
   **And** il accepte `client component ProductCard(product: Product, cart: CartActions) { ... }`

3. **Given** un composant client n'a pas de bloc `view`  
   **When** le parser termine le `ComponentBody`  
   **Then** il produit un diagnostic explicite indiquant que `view` est obligatoire

## Requirements

- FR1: parser les déclarations `type` avec champs stricts `field: Type`, types de base et types domaine.
- FR2: parser un `client component` avec paramètres typés, bloc `view` obligatoire et bloc `style scoped` optionnel.
- FR20: produire diagnostics structurés avec code, message, localisation, contrat violé, cause et suggestion.
- AD-1: pipeline `source -> tokens -> AST -> typed AST -> checked IR -> RenderIR -> plans -> outputs`.
- AD-4: parser Wex écrit à la main en Rust, diagnostics précis, spans et récupération locale.
- AD-5: séparation lexer, parser, semantic analysis et lowering.
- AD-9: frontières internes `syntax` et `ast`.
- AD-22: grammaire MVP limitée à `ProductCard`.
- AD-31: syntaxe stricte des champs `field_name: TypeExpr`.

## Tasks / Subtasks

- [x] Ajouter l'AST non typé minimal dans `wex_compiler`. (AC: 1, 2, 3)
  - [x] Créer `crates/wex_compiler/src/ast/mod.rs`.
  - [x] Définir `Program`, `Item`, `TypeDecl`, `FieldDecl`, `TypeExpr`, `ClientComponentDecl`, `ParamDecl`, `ComponentBody`.
  - [x] Conserver des spans sur les nœuds principaux et sur les identifiants critiques.
  - [x] Re-exporter les types AST nécessaires depuis `lib.rs`.

- [x] Ajouter le parser recursive descent dans `syntax`. (AC: 1, 2, 3)
  - [x] Créer `crates/wex_compiler/src/syntax/parser.rs`.
  - [x] Ajouter `parse_source(source: &SourceFile) -> Result<Program, Diagnostic>`.
  - [x] Réutiliser `lex_source`; ne pas relire la source brute ni dupliquer le lexer.
  - [x] Parser le top-level `TypeDecl*` et `ClientComponentDecl`.
  - [x] Parser `type Name = { field: TypeExpr* }` avec champs whitespace-separated et sans virgules obligatoires.
  - [x] Parser `client component Name(param: TypeExpr, ...) { view { ... } style scoped { ... }? }`.
  - [x] Pour cette story, stocker les blocs `view` et `style scoped` comme shells avec spans sans parser leurs enfants.

- [x] Étendre les diagnostics structurés pour les erreurs parser. (AC: 1, 3)
  - [x] Ajouter codes stables comme `WEX0201_EXPECTED_TOKEN`, `WEX0202_EXPECTED_TYPE_FIELD_COLON`, `WEX0203_MISSING_VIEW_BLOCK`.
  - [x] Les diagnostics doivent inclure span, contrat, cause et hint.
  - [x] L'erreur champ sans `:` doit mentionner explicitement `field: Type`.
  - [x] L'erreur composant sans `view` doit mentionner `view` obligatoire dans `client component`.

- [x] Mettre à jour le CLI minimal sans élargir le scope. (AC: 1, 2, 3)
  - [x] Après lexing valide, appeler `parse_source`.
  - [x] Sur succès parser, afficher une représentation debug stable de l'AST non typé.
  - [x] Sur erreur parser, retourner non-zéro et diagnostic structuré.
  - [x] Ne pas appeler type checking, lowering, RenderIR ou emitters.

- [x] Ajouter fixtures et tests parser/CLI. (AC: 1, 2, 3)
  - [x] Ajouter un test parser positif pour `type Product = { id: ProductId name: String }`.
  - [x] Ajouter un test parser positif pour `client component ProductCard(product: Product, cart: CartActions) { view { } }`.
  - [x] Ajouter un test négatif pour `type Product = { id ProductId }`.
  - [x] Ajouter un test négatif pour `client component ProductCard(product: Product) { }`.
  - [x] Mettre à jour le test CLI happy path pour vérifier qu'une sortie AST est produite.
  - [x] Vérifier `cargo fmt --check`.
  - [x] Vérifier `cargo check`.
  - [x] Vérifier `cargo test`.

## Dev Notes

### Scope

Cette story ajoute uniquement `tokens -> AST` pour les déclarations de types et le shell de composant. Elle ne doit pas parser l'intérieur de `view`, les éléments HTML-like, conditions, handlers, CSS scoped détaillé, Tailwind, semantic analysis, RenderIR ou sorties HTML/CSS/Wasm. Ces sujets commencent à Story 1.3 et après.

### Architecture Compliance

- Respecter AD-1: cette story s'arrête à l'AST non typé.
- Respecter AD-4: parser écrit à la main en Rust, pas de regex ou parsing string.
- Respecter AD-5: ne pas mélanger syntaxe avec checks sémantiques.
- Respecter AD-9: AST dans `ast`, parser dans `syntax`.
- Respecter AD-22: accepter seulement `type`, `client component`, `view`, `style scoped` optionnel et commentaires déjà gérés par lexer.
- Respecter AD-31: `field_name: TypeExpr` est obligatoire.

### Previous Story Intelligence

Story 1.1 a établi:

- `SourceFile`, `SourceSpan` et `LineColumn` existent; les spans sont des byte offsets.
- `lex_source` retourne `Vec<Token>` ou un `Diagnostic`.
- `Diagnostic` possède déjà `code`, `severity`, `span`, `message`, `contract`, `cause`, `hint` et `to_cli_string`.
- Le CLI actuel affiche les tokens; Story 1.2 peut changer la sortie happy path vers AST debug stable.
- Les tests existants attendent que le lexer reste isolé et que les erreurs lexicales arrêtent les phases aval.

### Recommended File Structure

Expected new files:

```text
crates/wex_compiler/src/ast/mod.rs
crates/wex_compiler/src/syntax/parser.rs
crates/wex_compiler/tests/parser.rs
```

Expected updates:

```text
crates/wex_compiler/src/lib.rs
crates/wex_compiler/src/diagnostic.rs
crates/wex_compiler/src/syntax/mod.rs
crates/wexc/src/main.rs
crates/wexc/tests/cli.rs
fixtures/ProductCard.wex
```

### Parser Contract

Minimum accepted syntax:

```text
type Product = { id: ProductId name: String }

client component ProductCard(product: Product, cart: CartActions) {
  view {
  }
}
```

`ComponentBody` only needs to detect top-level `view { ... }` and optional `style scoped { ... }`. It can skip nested block content by balancing braces so Story 1.3 can replace the shell with real `ViewNode` parsing.

### Testing Requirements

- Preserve all Story 1.1 tests.
- Parser tests must assert AST shape, not only success.
- Negative parser tests must assert diagnostic codes and useful hints.
- CLI parser error tests must assert non-zero exit and structured diagnostic output.

## Project Structure Notes

- No JavaScript core dependency may be introduced.
- Do not add frontend application files.
- Do not introduce parser-generator dependencies for this MVP story.
- Keep the parser deterministic and easy to extend for Story 1.3.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [PRD](_bmad-output/planning-artifacts/prds/prd-Wex-2026-08-05/prd.md)
- [Story 1.1](_bmad-output/implementation-artifacts/1-1-compiler-cli-minimal-et-pipeline-source-vers-tokens.md)
- Rust Cargo workspaces: https://doc.rust-lang.org/cargo/reference/workspaces.html

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story includes role/action/benefit and testable acceptance criteria.
- Story corrects the ambiguous source AC by separating invalid `id ProductId` from valid `id: ProductId`.
- Story references FR/NFR/AD requirements.
- Story includes previous story intelligence and current code guardrails.
- Story defines file structure and strict scope exclusions.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test` rouge initial: exports `parse_source`, `Item`, `TypeExpr` et diagnostics parser absents.
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Ajout d'un AST non typé minimal pour `Program`, `TypeDecl`, champs typés stricts et shell `client component`.
- Ajout d'un parser recursive descent réutilisant `lex_source`.
- Ajout de diagnostics parser structurés `WEX0201_EXPECTED_TOKEN`, `WEX0202_EXPECTED_TYPE_FIELD_COLON`, `WEX0203_MISSING_VIEW_BLOCK`.
- Le CLI appelle maintenant `parse_source` et affiche l'AST debug stable sur succès.
- Les blocs `view` et `style scoped` sont reconnus comme shells balancés; leur contenu reste hors scope pour Story 1.3.
- Tests parser et CLI ajoutés pour les cas positifs et négatifs de Story 1.2.
- Correction review: le parser impose désormais l'ordre canonique `view` puis `style scoped?`.

### File List

- `crates/wex_compiler/src/ast/mod.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/src/syntax/mod.rs`
- `crates/wex_compiler/src/syntax/parser.rs`
- `crates/wex_compiler/tests/parser.rs`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `fixtures/missing-view.wex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/1-2-parser-les-types-stricts-et-le-shell-client-component.md`

## Change Log

- 2026-08-05: Story 1.2 créée et mise en `ready-for-dev`.
- 2026-08-05: Implémentation parser/AST Story 1.2 terminée et mise en `review`.
- 2026-08-05: Code review patch appliqué sur l'ordre `ComponentBody`; story mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- [x] [Review][Patch] Imposer l'ordre `ComponentBody = view + style scoped?` — corrigé dans `syntax/parser.rs` avec test `parses_client_component_shell_with_optional_style_scoped`.

### Review Summary

- Revue locale en couches: cohérence générale, edge cases parser, audit des ACs.
- Aucun finding ouvert après patch.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
