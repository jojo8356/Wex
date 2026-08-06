---
baseline_commit: NO_VCS
---

# Story 4.4: Valider ProductCard de bout en bout en CI

Status: done

## Story

As a mainteneur Wex,
I want une validation end-to-end du vertical slice,
so that les régressions de syntaxe, sécurité, performance ou JS core soient bloquées.

## Acceptance Criteria

1. **Given** les fixtures `ProductCard` valides et invalides existent  
   **When** la suite de tests s'exécute  
   **Then** elle couvre lexer snapshots, parser snapshots, typed AST checks, `RenderIR` snapshots, HTML/CSS snapshots, Wasm smoke test et report snapshot

2. **Given** une règle sécurité/a11y bloquante est violée  
   **When** la CI exécute les fixtures négatives  
   **Then** le build échoue avec le diagnostic attendu

3. **Given** `report.json` contient une dépendance JS core non vide ou un binding non approuvé  
   **When** la CI vérifie les policy gates  
   **Then** le build échoue

4. **Given** `ProductCard` compile de bout en bout  
   **When** la CI termine  
   **Then** les sorties HTML, CSS, `.wasm` et `report.json` existent et le rapport prouve `js_dependency: []`

## Requirements

- FR18: compiler l'interactivité vers Wasm.
- FR19: générer uniquement les Web API bindings nécessaires.
- FR20: produire diagnostics structurés.
- FR21: produire rapport de compilation.
- NFR1/NFR3/NFR4/NFR9: performance, sécurité, interop minimale, validation automatisée.
- AD-13: vertical slice ProductCard.
- AD-21: policy gates CI.
- AD-27: binding allowlist.
- AD-30: aucun fallback JS implicite.

## Tasks / Subtasks

- [x] Ajouter les policy gates report. (AC: 3)
  - [x] Échouer si `core.js_dependency` est non vide.
  - [x] Échouer si `core.js_dependency_bytes` est non zéro.
  - [x] Échouer si JS applicatif ou runtime framework JS est requis.
  - [x] Échouer si un binding n'est pas approuvé.

- [x] Ajouter fixtures négatives sécurité/a11y. (AC: 2)
  - [x] Fixture `javascript:` dans `href`.
  - [x] Fixture bouton icon-only sans accessible name.
  - [x] Tests diagnostics attendus.

- [x] Ajouter test end-to-end ProductCard. (AC: 1, 4)
  - [x] Parser/check/lower le fixture.
  - [x] Planifier HTML, CSS, Tailwind, interactivité, Wasm, bindings, report.
  - [x] Construire un `.wasm` réel.
  - [x] Écrire HTML, CSS, `.wasm`, `report.json` dans un dossier temporaire.
  - [x] Vérifier existence des sorties et preuve zéro JS.

- [x] Tests et validations. (AC: 1, 2, 3, 4)
  - [x] `cargo fmt --check`.
  - [x] `cargo check`.
  - [x] `cargo test`.

## Dev Notes

### Scope

Cette story valide le vertical slice en tests automatisés. Elle ne transforme pas encore la CLI `wexc` en commande de build multi-artefacts; ce sera une extension naturelle après le MVP validé.

### Implementation Guidance

- Réutiliser les plans existants plutôt que dupliquer la pipeline.
- Les policy gates doivent se baser sur `ReportPlan`, pas sur une recherche texte fragile dans JSON.
- Pour l'artefact Wasm final, construire via `build_wasm_plan`, puis copier le `.wasm` produit vers le nom attendu par `report.json`.

### Previous Story Intelligence

- Story 4.1 fournit le build Wasm réel.
- Story 4.2 fournit les bindings allowlistés.
- Story 4.3 fournit `ReportPlan` et `report.json`.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 4.3](_bmad-output/implementation-artifacts/4-3-emettre-report-json-prouvant-zero-js-core.md)

## Validation Checklist Result

- Story has explicit status `done`.
- Story closes Epic 4's CI validation scope.
- Story keeps CLI build UX out of scope.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test e2e_product_card` rouge initial: export `validate_report_policy` absent.
- `cargo test -p wex_compiler --test e2e_product_card`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Policy gate `validate_report_policy` ajouté: échoue sur dépendance JS core, octets JS non zéro, JS applicatif, runtime framework JS ou binding non approuvé.
- Fixtures négatives `dangerous-href.wex` et `icon-button-no-name.wex` ajoutées pour couvrir sécurité URL et accessibilité interactive.
- Test end-to-end ProductCard ajouté: parse/check/lower, plans HTML/CSS/Tailwind/interactivité/Wasm/bindings/report, build Wasm réel, écriture des artefacts HTML/CSS/Wasm/report.
- La validation finale prouve que `report.json` garde `js_dependency: []` et `js_dependency_bytes: 0`.

### File List

- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/e2e_product_card.rs`
- `crates/wexc/tests/cli.rs`
- `fixtures/dangerous-href.wex`
- `fixtures/icon-button-no-name.wex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/4-4-valider-productcard-de-bout-en-bout-en-ci.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- The end-to-end test exercises the real compiler stages instead of asserting isolated mocks.
- Report policy gates operate on `ReportPlan`, which is less fragile than text matching against emitted JSON.
- Security/a11y negative fixtures are now part of the automated validation surface.
- CLI multi-artifact build UX remains intentionally deferred; the MVP CI proof exists in tests.

## Change Log

- 2026-08-05: Story 4.4 créée et mise en `in-progress`.
- 2026-08-05: Story 4.4 implémentée, revue et passée en `done`.
