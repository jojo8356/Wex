---
baseline_commit: NO_VCS
---

# Story 3.4: Adapter Tailwind et classifier statique/interactif

Status: done

## Story

As a développeur Wex,
I want utiliser `tw()` sans perdre le chemin CSS direct,
so that Tailwind reste optionnel et visible dans les rapports.

## Acceptance Criteria

1. **Given** `tw("rounded-md border")` ou `tw([ "grid gap-3" ])`  
   **When** le `tailwind_adapter` analyse la classe  
   **Then** les classes statiques sont conservées et reportées comme `adapter`

2. **Given** `tw([ "opacity-50" when product.stock == 0 ])`  
   **When** le lowering construit `RenderIR` puis l'adapter Tailwind  
   **Then** la condition reste attachée au `TailwindClassSet`

3. **Given** une classe Tailwind inconnue est rencontrée  
   **When** l'adapter ne peut pas la valider  
   **Then** le compilateur la signale sans l'accepter silencieusement

4. **Given** `ProductCard` contient un bouton `onClick`  
   **When** le static/interactivity split s'exécute  
   **Then** le bouton est classé `Interactive` et les textes statiques restent `Static`

## Requirements

- FR16: supporter Tailwind-compatible classes.
- FR17: séparer statique et interactif.
- AD-7: Tailwind via adapter, pas court-circuit CSS.
- AD-17: classes/styles normalisés.
- AD-30: HTML statique direct, runtime seulement pour l'interactivité.

## Tasks / Subtasks

- [x] Ajouter `tailwind_adapter`. (AC: 1, 2, 3)
  - [x] Définir `TailwindPlan`.
  - [x] Définir `TailwindClassPlan`.
  - [x] Exposer `plan_tailwind(&RenderComponent) -> Result<TailwindPlan, TailwindAdapterError>`.
  - [x] Préserver les conditions `CheckedExpr`.

- [x] Valider les classes Tailwind MVP. (AC: 1, 3)
  - [x] Accepter une allowlist MVP minimale utilisée par les fixtures.
  - [x] Signaler une classe inconnue avec erreur structurée.
  - [x] Ne pas générer CSS Tailwind complet dans cette story.

- [x] Ajouter split statique/interactif. (AC: 4)
  - [x] Définir `InteractivityPlan`.
  - [x] Exposer `split_interactivity(&RenderComponent)`.
  - [x] Classer nodes `Static`, `Dynamic`, `Interactive` depuis `RenderIR`.

- [x] Tests et validations. (AC: 1, 2, 3, 4)
  - [x] Test classes Tailwind statiques conservées.
  - [x] Test classe conditionnelle conserve `CheckedExpr`.
  - [x] Test classe inconnue produit erreur.
  - [x] Test bouton `onClick` interactive et textes statiques.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story rend Tailwind visible et validé comme adapter. Elle ne lance pas le compilateur Tailwind réel et ne génère pas tout CSS utilitaire.

### Implementation Guidance

- L'adapter consomme `RenderComponent`/`ClassBinding::Tailwind`, jamais source brute.
- Les classes restent dans un plan dédié pour futur `report.json`.
- L'allowlist MVP doit couvrir les classes utilisées par `ProductCard.wex`: `product-card`, `grid`, `gap-3`, `opacity-50`, plus quelques utilitaires de test (`rounded-md`, `border`).
- Les classes conditionnelles doivent conserver leur `CheckedExpr`.
- Le split interactivité doit rester déterministe par `NodeId`.

### Previous Story Intelligence

- Story 3.1 stocke les `TailwindClassSet` abaissés en `ClassBinding::Tailwind`.
- Story 3.2 utilise `HydrationStrategy::None` pour statique/dynamique non interactif.
- Story 3.3 laisse les classes Tailwind hors erreur scoped manquante.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 3.3](_bmad-output/implementation-artifacts/3-3-emettre-css-scoped-et-inline-style-verifie.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps full Tailwind compilation out of scope.
- Story completes Epic 3's static/interactivity split requirement.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test tailwind_adapter` rouge initial: modules/API absents.
- `cargo test -p wex_compiler --test tailwind_adapter`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- `tailwind_adapter` ajouté avec `TailwindPlan`, `TailwindClassPlan`, `TailwindAdapterError`.
- Classes Tailwind MVP validées via allowlist visible; inconnues rejetées.
- Conditions Tailwind conservées comme `CheckedExpr`.
- `interactivity` ajouté avec `InteractivityPlan`, `InteractivityNode`, `InteractivityKind`.
- Split statique/dynamique/interactif dérivé de `RenderIR`.

### File List

- `crates/wex_compiler/src/tailwind_adapter/mod.rs`
- `crates/wex_compiler/src/interactivity/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/tailwind_adapter.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/3-4-adapter-tailwind-et-classifier-statique-interactif.md`

## Change Log

- 2026-08-05: Story 3.4 créée et mise en `ready-for-dev`.
- 2026-08-05: Tailwind adapter et split statique/interactif implémentés.
- 2026-08-05: Story revue et mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- Aucun finding ouvert.

### Review Summary

- Revue locale: adapter Tailwind explicite, condition `CheckedExpr` préservée, classe inconnue rejetée, split interactivité déterministe par `NodeId`.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
