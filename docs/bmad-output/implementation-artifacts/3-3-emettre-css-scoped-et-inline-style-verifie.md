---
baseline_commit: NO_VCS
---

# Story 3.3: Émettre CSS scoped et inline style vérifié

Status: done

## Story

As a développeur frontend,
I want générer du CSS direct depuis `style scoped` et `style: { ... }`,
so that le style ne dépende pas d'un runtime JavaScript.

## Acceptance Criteria

1. **Given** `CssPlan` contient `productCard` et `buyButton:disabled`  
   **When** `emit_css` s'exécute  
   **Then** il produit une sortie CSS scoped stable  
   **And** les pseudo-sélecteurs et media queries sont conservés

2. **Given** une classe scoped référencée dans `view` n'existe ni dans `style scoped` ni dans Tailwind  
   **When** `CssPlan` est construit  
   **Then** le compilateur signale la classe manquante

3. **Given** un inline style a été validé par les checks Epic 2  
   **When** `emit_css` sérialise le style selon la stratégie MVP  
   **Then** seules les déclarations checked sont émises

## Requirements

- FR15: émettre CSS scoped direct.
- FR17: préserver la séparation statique/interactif.
- NFR8/NFR10: compatibilité CSS baseline et stabilité de sortie.
- AD-6: sémantique CSS alignée navigateur.
- AD-10: sortie finale dérivée d'un plan vérifié.
- AD-17/AD-25: classes/styles normalisés et preuves CSS avant émission.

## Tasks / Subtasks

- [x] Ajouter le module `emit_css`. (AC: 1, 2, 3)
  - [x] Définir `CssPlan`.
  - [x] Définir `CssRulePlan`, `CssDeclarationPlan`, `InlineStylePlan`.
  - [x] Exposer `plan_css(&RenderComponent) -> Result<CssPlan, CssEmitError>`.
  - [x] Exposer `emit_css(&CssPlan) -> String`.

- [x] Générer CSS scoped direct. (AC: 1)
  - [x] Consommer `RenderComponent.styles`, pas l'AST brut.
  - [x] Émettre règles scoped stables depuis `style scoped`.
  - [x] Préserver pseudo-sélecteurs comme `:disabled`.
  - [x] Préserver `@media`.

- [x] Gérer inline style vérifié. (AC: 3)
  - [x] Collecter `InlineStyleBlock` depuis `RenderNode.inline_style`.
  - [x] Émettre uniquement déclarations déjà validées par checker.
  - [x] Ne pas réintroduire `url(...)`/`javascript:` ni valeurs unsafe.

- [x] Détecter classes scoped manquantes. (AC: 2)
  - [x] Vérifier les classes simples non Tailwind référencées par `class`.
  - [x] Signaler une classe absente avec `CssEmitError`.
  - [x] Laisser les classes Tailwind pures à Story 3.4.

- [x] Tests et validations. (AC: 1, 2, 3)
  - [x] Test `ProductCard` émet `productCard`, `buyButton:disabled`, `@media`.
  - [x] Test inline style `display: grid; gap: token(space.2);` présent dans `CssPlan`.
  - [x] Test classe scoped manquante produit `CssEmitError`.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story ajoute le plan CSS et l'émission CSS directe. Elle ne finalise pas encore l'adapter Tailwind ni la classification statique/interactif complète de Story 3.4.

### Implementation Guidance

- `CssPlan` doit venir de `RenderComponent`, jamais de raw source.
- `style scoped` reste attaché au composant dans `RenderIR`; l'émetteur peut le lire via `RenderComponent.styles`.
- Les noms CSS MVP restent tels que déclarés (`productCard`, `buyButton:disabled`) pour snapshot stable; un vrai hashing/scoping pourra venir plus tard.
- Les inline styles peuvent être exposés dans `CssPlan.inline_styles` pour preuve et future stratégie d'émission.
- Les classes Tailwind dans `tw()` ne doivent pas déclencher l'erreur classe scoped manquante dans cette story.

### Previous Story Intelligence

- Story 3.1 transporte `style_scoped` et `InlineStyleBlock` dans `RenderIR`.
- Story 3.2 garde `style` hors HTML final; cette story récupère donc la responsabilité CSS.
- Epic 2 bloque déjà inline CSS unsafe.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 3.2](_bmad-output/implementation-artifacts/3-2-emettre-html-direct-sans-hydratation-statique.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps Tailwind full adapter out of scope until 3.4.
- Story requires `CssPlan` before final CSS string.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test emit_css` rouge initial: module/types CSS absents.
- `cargo test -p wex_compiler --test emit_css`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- `emit_css` ajouté avec `CssPlan`, `CssRulePlan`, `CssDeclarationPlan`, `InlineStylePlan`, `CssEmitError`.
- `style scoped` est planifié et émis depuis `RenderComponent.styles`.
- Pseudo-sélecteurs et `@media` sont conservés.
- Inline styles vérifiés sont collectés depuis `RenderNode.inline_style`.
- Les classes scoped string manquantes produisent `CssEmitError`; les classes Tailwind restent hors scope 3.3.

### File List

- `crates/wex_compiler/src/emit_css/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/emit_css.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/3-3-emettre-css-scoped-et-inline-style-verifie.md`

## Change Log

- 2026-08-05: Story 3.3 créée et mise en `ready-for-dev`.
- 2026-08-05: CssPlan et émission CSS directe implémentés.
- 2026-08-05: Story revue et mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- Aucun finding ouvert.

### Review Summary

- Revue locale: consommation RenderIR, plan avant string CSS, pseudo/media préservés, inline styles collectés, classe scoped manquante couverte.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
