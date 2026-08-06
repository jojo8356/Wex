---
baseline_commit: NO_VCS
---

# Story 4.3: Émettre `report.json` prouvant zéro JS core

Status: done

## Story

As a développeur Wex ou agent IA,
I want lire un rapport machine-readable,
so that je sache exactement ce qui dépend de HTML, CSS, Wasm, bindings hôte ou JS optionnel.

## Acceptance Criteria

1. **Given** `ProductCard` compile avec succès  
   **When** `ReportPlan` est émis  
   **Then** `report.json` contient `schema_version: "wex.report.v1"`  
   **And** il liste `html`, `css`, `wasm` et `bindings`

2. **Given** le chemin core ne dépend pas de JS  
   **When** le rapport est généré  
   **Then** il contient `core.js_dependency: []`, `core.js_dependency_bytes: 0`, `uses_application_js: false` et `uses_js_framework_runtime: false`

3. **Given** un node ou handler apparaît dans le rapport  
   **When** son evidence est sérialisée  
   **Then** elle référence un `RenderIR NodeId`

## Requirements

- FR21: produire un rapport de compilation machine-readable.
- NFR2: preuve de légèreté par absence de dépendance JS core.
- NFR4: frontière navigateur minimale et explicite.
- NFR6: rapport exploitable par CI et agents IA.
- AD-18: rapport versionné depuis `ReportPlan`.
- AD-19: gate zéro JS core.
- AD-20: entrées traçables vers `RenderIR NodeId`.
- AD-29/AD-33: tables de capacités versionnées et inspectables.
- AD-30: fallback déclaratif par feature, sans JS implicite.

## Tasks / Subtasks

- [x] Ajouter le module `report`. (AC: 1, 2, 3)
  - [x] Définir `ReportPlan`.
  - [x] Définir les sorties HTML/CSS/Wasm/bindings.
  - [x] Définir le bloc `core`.
  - [x] Exposer `plan_report(...)`.
  - [x] Exposer `emit_report_json(&ReportPlan) -> String`.

- [x] Prouver zéro JS core. (AC: 2)
  - [x] Sérialiser `core.js_dependency: []`.
  - [x] Sérialiser `core.js_dependency_bytes: 0`.
  - [x] Sérialiser `uses_application_js: false`.
  - [x] Sérialiser `uses_js_framework_runtime: false`.
  - [x] Lister les extensions JS communautaires comme optionnelles et hors core.

- [x] Lister les artefacts et targets. (AC: 1)
  - [x] Lister `html`, `css`, `wasm`, `bindings`.
  - [x] Déclarer les stratégies `native_html`, `native_css`, `wasm`, `wasm+web_api_binding`.
  - [x] Inclure les versions de capacités `html_capabilities.v1`, `css_capabilities.v1`, `web_api_bindings.v1`, `browser_baseline.v1`.

- [x] Ajouter la trace `NodeId`. (AC: 3)
  - [x] Référencer les `NodeId` HTML.
  - [x] Référencer les `NodeId` CSS inline.
  - [x] Référencer les `NodeId` bindings.
  - [x] Référencer le `NodeId` de chaque handler Wasm.

- [x] Tests et validations. (AC: 1, 2, 3)
  - [x] Test `ProductCard` sérialise `schema_version`.
  - [x] Test les sorties HTML/CSS/Wasm/bindings existent.
  - [x] Test les champs zéro JS core sont exacts.
  - [x] Test les entrées node-level contiennent `render_node_id`.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story émet un rapport stable et machine-readable. Elle ne met pas encore en place la commande CLI de build end-to-end ni les gates CI finaux; Story 4.4 validera ProductCard de bout en bout.

### Implementation Guidance

- Consommer `HtmlPlan`, `CssPlan`, `WasmPlan`, `BindingPlan`, `TailwindPlan` et `InteractivityPlan`.
- Garder le rapport déterministe pour faciliter les tests CI.
- Ne pas ajouter de dépendance JS ni de fallback JS dans le chemin core.
- Les extensions JS communautaires peuvent être listées comme optionnelles, mais doivent rester hors `core.js_dependency`.

### Previous Story Intelligence

- Story 4.1 fournit `WasmPlan` et l'entrypoint handler stable.
- Story 4.2 fournit `BindingPlan` avec bindings hôte allowlistés.
- Story 3.2/3.3/3.4 fournissent `HtmlPlan`, `CssPlan`, `TailwindPlan` et `InteractivityPlan`.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 4.2](_bmad-output/implementation-artifacts/4-2-generer-les-web-api-bindings-allowlistes.md)

## Validation Checklist Result

- Story has explicit status `done`.
- Story keeps final CLI/CI packaging out of scope until 4.4.
- Story preserves zero JS core as a hard invariant.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test report` rouge initial: exports `plan_report` et `emit_report_json` absents.
- `cargo test -p wex_compiler --test report` rouge intermédiaire: ordre de preuve handler moins direct pour `event -> render_node_id`.
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Module `report` ajouté avec `ReportPlan`, `ReportPlanError`, `plan_report` et `emit_report_json`.
- `report.json` sérialise `schema_version: "wex.report.v1"` et les sorties `ProductCard.html`, `ProductCard.css`, `ProductCard.wasm`, `ProductCard.bindings.json`.
- Le bloc `core` prouve l'invariant zéro JS: dépendance vide, 0 octet, pas de JS applicatif, pas de runtime framework JS.
- Les extensions JS communautaires sont explicitement autorisées comme optionnelles mais hors core.
- Les stratégies déclaratives `native_html`, `native_css`, `wasm`, `wasm+web_api_binding` et les tables de capacités versionnées sont listées.
- Les preuves HTML, CSS inline, Tailwind, handlers, bindings et interactivité référencent des `RenderIR NodeId`; un handler non traçable échoue avec `ReportPlanError`.

### File List

- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/report.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/4-3-emettre-report-json-prouvant-zero-js-core.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- The report contract is deterministic and dependency-free, which keeps the compiler core small for the MVP.
- The zero JS core gate is explicit in serialized output and separated from optional community JS extension policy.
- Handler evidence fails closed if it cannot be linked back to a `RenderIR NodeId`.
- Final CLI/CI wiring remains correctly deferred to Story 4.4.

## Change Log

- 2026-08-05: Story 4.3 créée et mise en `in-progress`.
- 2026-08-05: Story 4.3 implémentée, revue et passée en `done`.
