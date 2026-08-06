---
baseline_commit: NO_VCS
---

# Story 1.1: Compiler CLI minimal et pipeline source vers tokens

Status: done

## Story

As a développeur Wex,
I want lancer `wexc` sur un fichier `.wex`,
so that je puisse obtenir une première sortie structurée ou des diagnostics avant d'implémenter les phases aval.

## Acceptance Criteria

1. **Given** le dépôt Wex ne contient pas encore le workspace Rust MVP  
   **When** Story 1.1 est implémentée  
   **Then** le workspace contient `crates/wexc`, `crates/wex_compiler`, `crates/wex_runtime_wasm` et `crates/wex_test_support`  
   **And** `cargo check` passe sur le squelette minimal

2. **Given** un fichier `ProductCard.wex` valide existe  
   **When** je lance `wexc ProductCard.wex`  
   **Then** le compilateur lit le fichier et produit une représentation de tokens avec spans stables  
   **And** une erreur de fichier manquant produit un diagnostic structuré avec code, message et emplacement quand disponible

3. **Given** un fichier contient un caractère ou token non reconnu  
   **When** je lance `wexc`  
   **Then** le lexer rejette l'entrée avec un diagnostic structuré  
   **And** aucune phase parser/lowering/emitter n'est exécutée

## Requirements

- FR20: diagnostics structurés avec code, message, localisation, contrat violé, cause et suggestion.
- NFR5: diagnostics consommables par des agents IA.
- AD-1: pipeline `source -> tokens -> AST -> typed AST -> checked IR -> RenderIR -> plans -> outputs`.
- AD-5: séparation lexer, parser, semantic analysis et lowering.
- AD-8: workspace Rust MVP réduit.
- AD-9: modules compiler stricts.

## Tasks / Subtasks

- [x] Créer le workspace Rust MVP. (AC: 1)
  - [x] Ajouter `Cargo.toml` racine avec `[workspace]` et membres `crates/wexc`, `crates/wex_compiler`, `crates/wex_runtime_wasm`, `crates/wex_test_support`.
  - [x] Créer `crates/wexc` comme binary crate.
  - [x] Créer `crates/wex_compiler` comme library crate.
  - [x] Créer `crates/wex_runtime_wasm` comme library crate placeholder pour futures sorties Wasm.
  - [x] Créer `crates/wex_test_support` comme library crate pour helpers de tests futurs.

- [x] Implémenter la couche source + spans dans `wex_compiler`. (AC: 2, 3)
  - [x] Ajouter `syntax/source.rs` ou équivalent avec `SourceFile`, `SourceId`, `SourceSpan`.
  - [x] Garantir que les spans utilisent des offsets byte stables.
  - [x] Prévoir une conversion ligne/colonne pour les diagnostics CLI.

- [x] Implémenter un lexer MVP dans `wex_compiler`. (AC: 2, 3)
  - [x] Ajouter `syntax/token.rs` avec `Token`, `TokenKind`, `TokenSpan`.
  - [x] Supporter les tokens nécessaires aux prochaines stories: identifiers, keywords, strings, ints, punctuation, braces, parens, colon, comma, dot, operators de base, comments.
  - [x] Rejeter les caractères inconnus avec un diagnostic structuré.
  - [x] Ne pas implémenter le parser dans cette story.

- [x] Implémenter diagnostics structurés MVP. (AC: 2, 3)
  - [x] Ajouter `diagnostic` ou `syntax/diagnostic` avec `Diagnostic`, `DiagnosticCode`, `Severity`, `SourceSpan`, `message`, `contract`, `cause`, `hint`.
  - [x] Prévoir une sérialisation debug ou JSON simple pour que le CLI puisse afficher une sortie stable.
  - [x] Utiliser des codes stables, par exemple `WEX0001_FILE_NOT_FOUND` et `WEX0101_UNKNOWN_TOKEN`.

- [x] Implémenter `wexc` CLI minimal. (AC: 2, 3)
  - [x] Lire le chemin `.wex` depuis les arguments.
  - [x] En cas de fichier absent: retourner un code non-zéro et diagnostic structuré.
  - [x] En cas de succès lexical: afficher une représentation stable des tokens.
  - [x] En cas d'erreur lexicale: retourner un code non-zéro et ne pas appeler de phase parser/lowering/emitter.

- [x] Ajouter fixtures et tests. (AC: 1, 2, 3)
  - [x] Ajouter une fixture `ProductCard.wex` minimale dans un dossier de tests.
  - [x] Ajouter tests unitaires lexer pour tokens et spans.
  - [x] Ajouter test CLI pour fichier manquant.
  - [x] Ajouter test CLI ou unité pour caractère inconnu.
  - [x] Vérifier `cargo check`.
  - [x] Vérifier `cargo test`.

## Dev Notes

### Scope

Cette story ne doit construire que le socle compilateur minimal: workspace, CLI, lecture de fichier, lexer, spans, diagnostics. Elle ne doit pas implémenter `TypeDecl`, `client component`, `view`, `style scoped`, `RenderIR`, HTML/CSS/Wasm emitters ou `report.json`. Ces sujets appartiennent aux stories suivantes.

### Architecture Compliance

- Respecter le pipeline AD-1: cette story s'arrête à `source -> tokens`.
- Respecter AD-5: ne pas mélanger parseur et lexer.
- Respecter AD-8: créer exactement le workspace MVP `wexc`, `wex_compiler`, `wex_runtime_wasm`, `wex_test_support`.
- Respecter AD-9: placer le lexer dans le module logique `syntax`; ne pas mettre la logique compiler dans le binaire CLI.
- Respecter AD-13: snapshots/tests négatifs dès le premier incrément.
- Respecter AD-31: les prochaines stories exigent `field_name: TypeExpr`; ne pas ajouter de tolérance syntaxique future ici.

### Recommended File Structure

New files expected:

```text
Cargo.toml
crates/wexc/Cargo.toml
crates/wexc/src/main.rs
crates/wex_compiler/Cargo.toml
crates/wex_compiler/src/lib.rs
crates/wex_compiler/src/syntax/mod.rs
crates/wex_compiler/src/syntax/source.rs
crates/wex_compiler/src/syntax/token.rs
crates/wex_compiler/src/syntax/lexer.rs
crates/wex_compiler/src/diagnostic.rs
crates/wex_runtime_wasm/Cargo.toml
crates/wex_runtime_wasm/src/lib.rs
crates/wex_test_support/Cargo.toml
crates/wex_test_support/src/lib.rs
```

Test/fixture files expected, exact layout may follow Rust conventions:

```text
crates/wex_compiler/tests/lexer.rs
crates/wexc/tests/cli.rs
fixtures/ProductCard.wex
fixtures/unknown-token.wex
```

No UPDATE files currently exist in the source tree. The repository currently contains planning artifacts only, so this story initializes code rather than modifying an existing compiler implementation.

### CLI Guidance

Prefer a minimal standard-library CLI for this story unless a dependency is justified. `clap` is a strong Rust CLI option, but adding it in Story 1.1 is not required to satisfy the ACs. Avoid unnecessary dependencies until the compiler surface needs richer flags.

Suggested behavior:

```text
wexc <path-to-file.wex>
```

Successful lexical output can be debug-oriented and stable; it does not need to be final public UX.

### Diagnostic Contract

Diagnostics must be structured enough for future JSON/reporting even if the first CLI prints text. Minimum fields:

```text
code
severity
message
span?
contract
cause
hint
```

Examples:

- `WEX0001_FILE_NOT_FOUND`
- `WEX0101_UNKNOWN_TOKEN`

### Testing Requirements

- `cargo check` must pass at workspace root.
- `cargo test` must pass at workspace root.
- Lexer tests must assert `TokenKind` and stable spans.
- Error tests must assert diagnostic code and that parser/lowering/emitter phases are not invoked.
- CLI missing-file test must assert non-zero exit and diagnostic output.

### Latest Technical Notes

- Cargo workspaces are the Rust-supported mechanism for managing related packages developed together. Use a workspace root and workspace members for the four MVP crates.
- `wasm32-unknown-unknown` is the planned future target for `wex_runtime_wasm`; this story only creates the placeholder crate and does not need to build Wasm yet.
- If `wasm32-unknown-unknown` is added locally during later stories, use `rustup target add wasm32-unknown-unknown`.

## Project Structure Notes

- There is no existing Rust source tree to preserve.
- Do not create application/frontend UI files.
- Do not create a package manager, routing, forms, SSR, Tailwind compiler integration, or JS output.
- Keep all implementation code under `crates/` and fixtures/tests in predictable Rust test locations.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [PRD](_bmad-output/planning-artifacts/prds/prd-Wex-2026-08-05/prd.md)
- [SPEC](_bmad-output/specs/spec-wex/SPEC.md)
- [Component Rendering MVP](_bmad-output/specs/spec-wex/component-rendering-mvp.md)
- Rust Cargo workspaces: https://doc.rust-lang.org/cargo/reference/workspaces.html
- Rust `wasm32-unknown-unknown`: https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html
- Clap derive docs, optional later CLI dependency: https://docs.rs/clap/latest/clap/_derive/index.html

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story includes role/action/benefit and testable acceptance criteria.
- Story references FR/NFR/AD requirements.
- Story gives file structure guardrails and scope exclusions.
- Story includes tests required for `cargo check` and `cargo test`.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

À renseigner par le dev agent pendant l'implémentation.

### Debug Log References

- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Implémentation du workspace Rust MVP avec les quatre crates demandées.
- Implémentation du lexer MVP dans `wex_compiler::syntax`, limité au périmètre `source -> tokens`.
- Implémentation de diagnostics structurés CLI avec codes stables `WEX0001_FILE_NOT_FOUND`, `WEX0101_UNKNOWN_TOKEN`, `WEX0102_UNTERMINATED_STRING`.
- Implémentation du binaire `wexc` minimal: lecture d'un fichier `.wex`, émission de tokens stable, erreurs structurées et non-zéro exit sur erreur.
- Ajout de fixtures et tests unitaires/integration couvrant happy path, fichier manquant, token inconnu et string non terminée.
- Correction review: ajout de `SourceFile::line_column` et test dédié pour satisfaire la sous-tâche ligne/colonne.

### File List

- `Cargo.toml`
- `Cargo.lock`
- `crates/wexc/Cargo.toml`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `crates/wex_compiler/Cargo.toml`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/syntax/mod.rs`
- `crates/wex_compiler/src/syntax/source.rs`
- `crates/wex_compiler/src/syntax/token.rs`
- `crates/wex_compiler/src/syntax/lexer.rs`
- `crates/wex_compiler/tests/lexer.rs`
- `crates/wex_runtime_wasm/Cargo.toml`
- `crates/wex_runtime_wasm/src/lib.rs`
- `crates/wex_test_support/Cargo.toml`
- `crates/wex_test_support/src/lib.rs`
- `fixtures/ProductCard.wex`
- `fixtures/unknown-token.wex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/1-1-compiler-cli-minimal-et-pipeline-source-vers-tokens.md`

## Change Log

- 2026-08-05: Implemented Story 1.1 and moved status to review.
- 2026-08-05: Code review patch applied for line/column mapping; story moved to done.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- [x] [Review][Patch] Ajouter l'API ligne/colonne annoncée par la story — corrigé avec `SourceFile::line_column` et test `maps_byte_offsets_to_line_columns`.

### Review Summary

Clean review after patch. `cargo fmt --check`, `cargo check`, and `cargo test` pass.
