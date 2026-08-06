---
baseline_commit: NO_VCS
---

# Story 3.1: Abaisser le composant vérifié en `RenderIR`

Status: done

## Story

As a builder Wex,
I want un `RenderIR` canonique après checks,
so that HTML, CSS, Wasm et rapport dérivent de la même preuve.

## Acceptance Criteria

1. **Given** `ProductCard` passe les checks de l'Epic 2  
   **When** le lowering s'exécute  
   **Then** il produit un `RenderComponent` avec props, root node, styles, handlers et evidence

2. **Given** un élément du rendu est abaissé  
   **When** son `RenderNode` est créé  
   **Then** il contient `NodeId`, `SourceSpan`, `kind`, `staticness`, attributs typés, classes, accessibilité et sécurité

3. **Given** une condition `product.stock == 0`  
   **When** elle apparaît dans un attribut, une classe ou un `if`  
   **Then** elle reste un `CheckedExpr` partagé par les plans aval

## Requirements

- FR17: séparer statique et interactif.
- AD-1/AD-2: Wasm-first et Rust-first restent les cibles aval; cette story ne génère pas encore Wasm.
- AD-10: aucune sortie finale sans plan vérifié.
- AD-14: preuves par node via `NodeId`, span, staticness, a11y, sécurité.
- AD-16: conditions conservées comme expressions vérifiées.
- AD-17: classes/style normalisés pour les emitters futurs.

## Tasks / Subtasks

- [x] Ajouter le module `ir`. (AC: 1, 2)
  - [x] Définir `RenderComponent`.
  - [x] Définir `RenderNode`, `NodeId`, `RenderNodeKind`, `Staticness`.
  - [x] Définir facts minimaux: attributs, classes, inline style, a11y, sécurité.

- [x] Ajouter le module `lower`. (AC: 1, 2, 3)
  - [x] Exposer `lower_program_to_render_ir(&Program, &CheckedProgram)`.
  - [x] Refuser implicitement les programmes non checkés via signature exigeant `CheckedProgram`.
  - [x] Abaisser uniquement les `client component` checkés.

- [x] Abaisser les nodes view. (AC: 2, 3)
  - [x] Conserver `SourceSpan` pour chaque node.
  - [x] Générer des `NodeId` stables en ordre de parcours.
  - [x] Marquer `button` avec handler comme `Interactive`.
  - [x] Marquer `if`, `match`, attributs conditionnels et classes conditionnelles comme `Dynamic`.
  - [x] Conserver les conditions sous forme `CheckedExpr`.

- [x] Abaisser attributs, classes, style et preuves. (AC: 1, 2)
  - [x] Stocker attributs typés ou expressions vérifiées.
  - [x] Stocker `TailwindClassSet` et inline style déjà validés.
  - [x] Ajouter evidence sécurité/a11y MVP issue des checks Epic 2.
  - [x] Rattacher handlers aux nodes interactifs.

- [x] Tests et validations. (AC: 1, 2, 3)
  - [x] Test `ProductCard` lowering produit un `RenderComponent`.
  - [x] Test chaque `RenderNode` élément contient `NodeId` et span.
  - [x] Test `button(onClick...)` devient `Interactive`.
  - [x] Test condition `product.stock == 0` reste disponible dans `RenderIR`.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story crée `RenderIR` et le lowering depuis AST checké. Elle ne produit pas encore `HtmlPlan`, `CssPlan`, `WasmPlan`, `ReportPlan`, HTML, CSS ou `.wasm`.

### Implementation Guidance

- Le lowering ne doit pas relire la source et ne doit pas consommer de raw strings hors données déjà présentes dans l'AST validé.
- La signature doit forcer l'appelant à fournir le `CheckedProgram` produit par `check_program`.
- Les expressions de condition peuvent être clonées en `CheckedExpr` à partir de leurs spans/types déjà collectés.
- Les `NodeId` MVP peuvent être locaux au composant et déterministes: `n1`, `n2`, etc.
- Les emitters futurs doivent pouvoir inspecter `RenderIR` sans refaire les règles Epic 2.

### Previous Story Intelligence

- Epic 2 garantit que le composant est typé, sans effets interdits, sans HTML/URL/CSS unsafe, et avec accessibilité minimale.
- `CheckedProgram` contient déjà `CheckedExpr` et `HandlerBinding`.
- Les nodes AST portent déjà leurs `SourceSpan`.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 2.5](_bmad-output/implementation-artifacts/2-5-verifier-accessibilite-minimale-et-diagnostics-ia-ready.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps output emission out of scope.
- Story prevents AST-brut emitters by requiring `CheckedProgram`.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test lower`
- `cargo test -p wex_compiler --test lower` rouge après durcissement: `onClick` devait être représenté comme handler vérifié, pas `CheckedExpr`.
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- `RenderIR` ajouté avec `RenderProgram`, `RenderComponent`, `RenderNode`, `NodeId`, `Staticness`, attributes/classes/style, a11y/security evidence.
- `lower_program_to_render_ir(&Program, &CheckedProgram)` ajouté avec `Result<RenderProgram, LoweringError>` pour forcer le passage par les checks avant lowering.
- `ProductCard` s'abaisse en composant rendu avec props, root, styles, handlers et evidence.
- Les nodes élément conservent `NodeId`, `SourceSpan`, facts a11y/security.
- `button(onClick...)` devient `Interactive` et stocke le handler comme valeur `EventHandler`; les conditions restent disponibles sous forme `CheckedExpr`.

### File List

- `crates/wex_compiler/src/ir/mod.rs`
- `crates/wex_compiler/src/lower/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/lower.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/3-1-abaisser-le-composant-verifie-en-renderir.md`

## Change Log

- 2026-08-05: Story 3.1 créée et mise en `ready-for-dev`.
- 2026-08-05: RenderIR et lowering checké implémentés.
- 2026-08-05: Revue locale, durcissement `LoweringError`, story mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- Résolu avant clôture: le lowering ne doit pas masquer une preuve manquante en `Unknown` ni ignorer un composant non checké. Correction: `lower_program_to_render_ir` retourne `Result<RenderProgram, LoweringError>`.
- Résolu avant clôture: `onClick` n'est pas un `CheckedExpr` complet; il est maintenant représenté comme `CheckedAttributeValue::EventHandler`.

### Review Summary

- Revue locale: signature checkée, absence de fallback `Unknown`, représentation handler, conservation des conditions, preuves a11y/security.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
