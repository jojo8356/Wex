---
baseline_commit: NO_VCS
---

# Story 2.5: Vérifier accessibilité minimale et diagnostics IA-ready

Status: done

## Story

As a développeur Wex ou agent IA,
I want des diagnostics précis pour accessibilité et violations de contrat,
so that je puisse corriger sans deviner l'erreur runtime.

## Acceptance Criteria

1. **Given** un `img` n'a pas d'attribut `alt`  
   **When** l'a11y checker analyse le rendu candidat  
   **Then** il bloque la compilation avec diagnostic indiquant le span de l'image

2. **Given** un bouton icon-only ou vide n'a ni texte ni `aria-label`  
   **When** l'a11y checker analyse l'élément interactif  
   **Then** il produit un diagnostic `interactive_names`

3. **Given** n'importe quelle erreur bloquante survient  
   **When** le diagnostic est émis  
   **Then** il contient code, cause, localisation, contrat violé et hint de correction  
   **And** le format est sérialisable pour un agent IA

## Requirements

- FR12: vérifier l'accessibilité minimale.
- FR20: produire diagnostics structurés.
- NFR3: les erreurs d'accessibilité minimales sont compile-time dans le MVP.
- NFR5: diagnostics exploitables par agents IA.
- AD-6: sémantique HTML alignée navigateur.
- AD-10: aucune sortie aval sans plan vérifié.
- AD-14: chaque node vérifié conserve les preuves nécessaires aux plans aval.

## Tasks / Subtasks

- [x] Ajouter diagnostics accessibilité. (AC: 1, 2)
  - [x] Ajouter `WEX0501_MISSING_IMG_ALT`.
  - [x] Ajouter `WEX0502_MISSING_INTERACTIVE_NAME`.
  - [x] Les diagnostics doivent utiliser le span du noeud HTML concerné.

- [x] Vérifier les images. (AC: 1)
  - [x] Rejeter `img` sans attribut `alt`.
  - [x] Accepter `img` avec `alt` explicite.
  - [x] Garder la règle dans le checker tant que `html_semantics`/`RenderIR` ne sont pas encore extraits.

- [x] Vérifier les noms accessibles des contrôles interactifs. (AC: 2)
  - [x] Rejeter `button` vide sans `aria-label`.
  - [x] Rejeter `button` icon-only sans `aria-label`.
  - [x] Accepter `button` avec texte lisible.
  - [x] Accepter `button` avec `aria-label`.

- [x] Durcir le contrat diagnostics IA-ready. (AC: 3)
  - [x] Ajouter un test commun prouvant qu'une erreur bloquante expose `code`, `message`, `span`, `contract`, `cause`, `hint`.
  - [x] Vérifier que les diagnostics accessibilité utilisent des codes stables et messages actionnables.
  - [x] Ne pas introduire de sortie JSON finale avant Story 4.4.

- [x] Tests et validations. (AC: 1, 2, 3)
  - [x] Test négatif `img` sans `alt`.
  - [x] Test positif `img` avec `alt`.
  - [x] Test négatif `button` vide sans nom accessible.
  - [x] Test négatif `button` icon-only sans nom accessible.
  - [x] Test positif `button` avec texte.
  - [x] Test positif `button` avec `aria-label`.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story reste dans `check`. Elle prépare les preuves d'accessibilité attendues par `RenderIR`, mais ne crée pas encore `RenderIR`, `NodeId`, `HtmlPlan`, `CssPlan`, `WasmPlan` ou `report.json`.

### Implementation Guidance

- Utiliser `ElementNode.span` pour localiser l'élément fautif.
- Le MVP peut traiter `img` et `button` explicitement avant l'extraction d'un module `html_semantics`.
- Un bouton a un nom accessible MVP si:
  - il possède un attribut `aria-label`, ou
  - il contient un enfant texte non vide, y compris sous fragment/condition simple.
- Un bouton icon-only doit être détecté comme sans nom accessible si ses enfants sont uniquement des éléments non textuels.
- Ne pas considérer les classes Tailwind, `style` ou `onClick` comme des noms accessibles.

### Previous Story Intelligence

- Story 2.4 a établi les diagnostics sécurité `WEX04xx` bloquants dans `check`.
- Les fonctions de traversal view existent déjà pour éléments, attributs, branches `if` et `match`.
- Le CLI affiche déjà les diagnostics structurés issus du parser/checker; cette story doit consolider leurs champs.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [PRD](_bmad-output/planning-artifacts/prds/prd-Wex-2026-08-05/prd.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 2.4](_bmad-output/implementation-artifacts/2-4-bloquer-html-brut-urls-dangereuses-et-css-unsafe.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story maps each AC to concrete tests.
- Story keeps final report JSON out of scope until Epic 4.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test check` rouge initial: codes `WEX05xx` absents.
- `cargo test -p wex_compiler --test check` rouge intermédiaire: fixtures sans `button(...)` incompatibles avec la grammaire actuelle.
- `cargo test -p wex_compiler --test check`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Diagnostics accessibilité ajoutés: `WEX0501_MISSING_IMG_ALT`, `WEX0502_MISSING_INTERACTIVE_NAME`.
- `img` sans `alt` est rejeté avec span de l'élément.
- `button` vide ou icon-only sans nom accessible est rejeté.
- `button` avec texte visible ou `aria-label` est accepté.
- Un test garantit les champs IA-ready des diagnostics bloquants: code, message, span, contract, cause, hint et sérialisation CLI.

### File List

- `crates/wex_compiler/src/check/mod.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/tests/check.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/2-5-verifier-accessibilite-minimale-et-diagnostics-ia-ready.md`

## Change Log

- 2026-08-05: Story 2.5 créée et mise en `ready-for-dev`.
- 2026-08-05: Checks accessibilité et diagnostics IA-ready implémentés.
- 2026-08-05: Story revue et mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- Aucun finding ouvert.

### Review Summary

- Revue locale: ordre des checks, spans diagnostics, cas `img`, `button` vide, icon-only, texte et `aria-label`.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
