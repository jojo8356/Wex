---
baseline_commit: NO_VCS
---

# Story 9.1: Local imports and component selection

Status: done

## Story

As a développeur Wex,
I want importer des fichiers `.wex` locaux et sélectionner le composant à builder,
so that Wex sorte du composant unique `ProductCard` sans ajouter de runtime JavaScript.

## Acceptance Criteria

1. **Given** un fichier importe `./shared-types.wex`  
   **When** `wexc build` s'exécute  
   **Then** les types importés sont disponibles pendant les checks.

2. **Given** un fichier contient `ProductCard` et `MiniCard`  
   **When** `--component MiniCard` est passé  
   **Then** les artefacts générés sont `MiniCard.*`.

3. **Given** un import local manque  
   **When** `wexc build` s'exécute  
   **Then** le build échoue avec diagnostic fichier manquant.

4. **Given** un composant demandé n'existe pas  
   **When** `wexc build --component Missing` s'exécute  
   **Then** le build échoue avec une erreur claire.

## Requirements

- PRD: évoluer d'un vertical slice mono-composant vers un langage frontend utilisable.
- AD-1: pipeline typé conservé après résolution des imports.
- AD-22: imports limités aux stubs/fichiers nécessaires au MVP.

## Tasks / Subtasks

- [x] Ajouter `ImportDecl`.
- [x] Lexer/parser `import`.
- [x] Ignorer les imports dans HIR après merge CLI.
- [x] Résoudre imports locaux récursifs dans `wexc build`.
- [x] Ajouter `--component <Name>`.
- [x] Ajouter fixtures et tests CLI.
- [x] Valider `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wexc --test cli`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Imports locaux `.wex` fonctionnels via string literal.
- Imports résolus relativement au fichier importeur.
- Sélection de composant disponible via `--component`.
- Les imports cycliques déjà vus sont ignorés pour éviter la récursion infinie.

### File List

- `crates/wex_compiler/src/ast/mod.rs`
- `crates/wex_compiler/src/syntax/token.rs`
- `crates/wex_compiler/src/syntax/lexer.rs`
- `crates/wex_compiler/src/syntax/parser.rs`
- `crates/wex_compiler/src/hir/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `fixtures/shared-types.wex`
- `fixtures/ImportedProductCard.wex`
- `fixtures/MultiComponent.wex`
- `fixtures/MissingImport.wex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/9-1-local-imports-and-component-selection.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

## Change Log

- 2026-08-05: Story créée, implémentée, revue et passée en `done`.
