---
baseline_commit: NO_VCS
---

# Story 3.2: Émettre HTML direct sans hydratation statique

Status: done

## Story

As a développeur frontend,
I want générer le HTML statique de `ProductCard`,
so that la page soit plus légère et ne paie pas de runtime inutile.

## Acceptance Criteria

1. **Given** `RenderIR` contient des nodes statiques pour image, titre et texte  
   **When** `HtmlPlan` est généré  
   **Then** il produit un fragment HTML direct avec escaping correct  
   **And** les nodes statiques sont marqués `hydration: none` pour le rapport futur

2. **Given** un attribut HTML contient une valeur sûre  
   **When** `emit_html` sérialise le fragment  
   **Then** la valeur est échappée ou marquée trusted selon son evidence

3. **Given** `RenderIR` contient un handler interactif  
   **When** `HtmlPlan` est généré  
   **Then** le HTML ne réhydrate pas les nodes statiques par défaut

## Requirements

- FR14: émettre HTML statique.
- FR17: séparer statique et interactif.
- NFR2: objectif performance, HTML direct et hydratation inutile évitée.
- AD-10: sortie finale dérivée d'un plan vérifié.
- AD-28/AD-30: HTML direct, escaping et séparation statique/runtime.

## Tasks / Subtasks

- [x] Ajouter le module `emit_html`. (AC: 1, 2, 3)
  - [x] Définir `HtmlPlan`.
  - [x] Définir `HtmlNodePlan` et metadata `HydrationStrategy`.
  - [x] Exposer `plan_html(&RenderComponent) -> Result<HtmlPlan, HtmlEmitError>`.
  - [x] Exposer `emit_html(&HtmlPlan) -> String`.

- [x] Générer un plan HTML depuis `RenderIR`. (AC: 1, 3)
  - [x] Consommer uniquement `RenderComponent`/`RenderNode`, jamais l'AST brut.
  - [x] Inclure les nodes statiques et textes sérialisables.
  - [x] Préserver les nodes interactifs comme HTML normal sans runtime JS.
  - [x] Marquer les nodes statiques `HydrationStrategy::None`.

- [x] Sérialiser HTML avec escaping. (AC: 1, 2)
  - [x] Échapper texte et attributs.
  - [x] Ne pas sérialiser `onClick` comme attribut HTML exécutable.
  - [x] Ne pas émettre style inline ou classes CSS finalisées hors scope 3.3/3.4 sauf valeurs HTML sûres déjà présentes.
  - [x] Supporter tags vides MVP comme `img`.

- [x] Tests et validations. (AC: 1, 2, 3)
  - [x] Test `ProductCard` produit un fragment contenant `article`, `img`, titre et boutons.
  - [x] Test les nodes statiques ont hydration none dans `HtmlPlan`.
  - [x] Test escaping texte et attribut.
  - [x] Test `onClick` absent du HTML émis.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story ajoute le plan HTML et l'émission HTML directe. Elle ne produit pas encore CSS scoped final, Tailwind adapter complet, `.wasm`, Web API bindings ou `report.json`.

### Implementation Guidance

- Le plan HTML doit être une étape explicite avant la string HTML finale.
- Un emitter ne doit jamais relire la source et ne doit pas consommer l'AST brut.
- Les expressions dynamiques MVP peuvent être rendues comme placeholders échappés lisibles pour snapshots, tant que les handlers ne deviennent jamais des strings exécutables.
- Les nodes conditionnels peuvent sérialiser leurs branches dans l'ordre pour prouver le fragment MVP; le runtime dynamique plus fin sera traité dans les stories suivantes.
- `HydrationStrategy::None` doit être visible dans le plan pour les nodes `Static`.

### Previous Story Intelligence

- Story 3.1 fournit `RenderIR` avec `NodeId`, spans, staticness, attributs, classes, inline style, a11y/security evidence.
- `onClick` est représenté comme `CheckedAttributeValue::EventHandler`; il ne doit pas apparaître comme attribut HTML.
- Les checks Epic 2 garantissent déjà URLs dangereuses, HTML unsafe, CSS unsafe et accessibilité minimale.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 3.1](_bmad-output/implementation-artifacts/3-1-abaisser-le-composant-verifie-en-renderir.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps CSS/Wasm/report out of scope.
- Story requires `HtmlPlan` before final HTML string.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test emit_html` rouge initial: module/types HTML absents.
- `cargo test -p wex_compiler --test emit_html` rouge intermédiaire: texte et expressions non conservés dans `RenderIR`; hydratation dynamique trop stricte.
- `cargo test -p wex_compiler --test emit_html`
- `cargo test -p wex_compiler --test lower`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- `emit_html` ajouté avec `HtmlPlan`, `HtmlNodePlan`, `HydrationStrategy`, `plan_html` et `emit_html`.
- L'émetteur HTML consomme `RenderComponent`/`RenderNode`, pas l'AST brut.
- Texte et attributs sont échappés; expressions dynamiques sûres sont émises comme placeholders lisibles `{{product.name}}`.
- `onClick`/`EventHandler` n'est jamais sérialisé comme attribut HTML.
- `Static` et `Dynamic` non interactifs sont marqués `HydrationStrategy::None`; seuls les nodes `Interactive` deviennent `RuntimeBoundary`.

### File List

- `crates/wex_compiler/src/emit_html/mod.rs`
- `crates/wex_compiler/src/ir/mod.rs`
- `crates/wex_compiler/src/lower/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/emit_html.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/3-2-emettre-html-direct-sans-hydratation-statique.md`

## Change Log

- 2026-08-05: Story 3.2 créée et mise en `ready-for-dev`.
- 2026-08-05: HtmlPlan et émission HTML directe implémentés.
- 2026-08-05: Story revue et mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- Aucun finding ouvert.

### Review Summary

- Revue locale: plan avant string HTML, consommation RenderIR, escaping texte/attributs, absence de handler exécutable, hydratation none pour statique/dynamique non interactif.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
