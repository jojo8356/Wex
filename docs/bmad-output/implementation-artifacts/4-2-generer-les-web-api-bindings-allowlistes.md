---
baseline_commit: NO_VCS
---

# Story 4.2: Générer les Web API bindings allowlistés

Status: done

## Story

As a développeur Wex,
I want les bindings navigateur nécessaires au click soient minimaux et visibles,
so that l'interop ne devienne pas une dépendance JS cachée.

## Acceptance Criteria

1. **Given** un handler `onClick` est présent  
   **When** le binding plan est généré  
   **Then** il liste `click.event`, `listener.attach` et `listener.detach`  
   **And** chaque binding référence le `NodeId`, l'entrypoint Wasm, l'ownership et le cleanup requis

2. **Given** un binding hors allowlist est demandé  
   **When** le plan de bindings est validé  
   **Then** la compilation ou la CI échoue jusqu'à décision d'architecture

3. **Given** le composant est unmounted  
   **When** le runtime exécute cleanup  
   **Then** listeners et handles détenus par l'instance sont libérés

## Requirements

- FR19: générer uniquement les Web API bindings nécessaires.
- NFR4: frontière navigateur minimale et explicite.
- AD-11: DOM comme frontière hôte.
- AD-12: mémoire runtime détenue par l'instance.
- AD-26/AD-27/AD-28: bindings allowlistés, cleanup et pas de runtime JS applicatif.

## Tasks / Subtasks

- [x] Ajouter le module `bindings`. (AC: 1, 2, 3)
  - [x] Définir `BindingPlan`.
  - [x] Définir `WebApiBindingNeed`.
  - [x] Définir `BindingPlanError`.
  - [x] Exposer `plan_bindings(&RenderComponent, &WasmPlan) -> Result<BindingPlan, BindingPlanError>`.

- [x] Générer les bindings click allowlistés. (AC: 1)
  - [x] Générer `click.event`.
  - [x] Générer `listener.attach`.
  - [x] Générer `listener.detach`.
  - [x] Rattacher chaque binding au `NodeId` interactif et à l'entrypoint Wasm.

- [x] Valider l'allowlist. (AC: 2)
  - [x] Maintenir allowlist MVP.
  - [x] Rejeter tout binding inconnu.
  - [x] Exposer erreur structurée avec nom du binding refusé.

- [x] Modéliser ownership et cleanup. (AC: 1, 3)
  - [x] Déclarer `ownership: ComponentInstance`.
  - [x] Marquer `listener.detach` comme cleanup requis.
  - [x] Garder `component.unmount` dans l'allowlist MVP sans l'émettre tant qu'aucun besoin hôte ne l'exige.

- [x] Tests et validations. (AC: 1, 2, 3)
  - [x] Test `ProductCard` liste `click.event`, `listener.attach`, `listener.detach`.
  - [x] Test chaque binding référence `NodeId` et entrypoint.
  - [x] Test binding hors allowlist échoue.
  - [x] Test cleanup requis visible.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story planifie les bindings hôte. Elle ne génère pas de JavaScript applicatif et ne produit pas encore `report.json`; Story 4.3 listera ces bindings dans le rapport zéro JS.

### Implementation Guidance

- Consommer `RenderComponent` et `WasmPlan`.
- Trouver les nodes interactifs via attribut `EventHandler`.
- L'entrypoint vient de `WasmPlan.handlers`; le `NodeId` vient de `RenderNode`.
- Les bindings sont des besoins hôte déclaratifs; ils ne sont pas du code JS.
- Allowlist MVP: `click.event`, `listener.attach`, `listener.detach`, `dom.handle`, `component.unmount`.

### Previous Story Intelligence

- Story 4.1 fournit `WasmPlan` avec entrypoint stable.
- Story 3.4 fournit la classification `Interactive`.
- Story 3.2 interdit de sérialiser `onClick` dans le HTML.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 4.1](_bmad-output/implementation-artifacts/4-1-generer-la-crate-rust-runtime-pour-le-handler.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps report JSON out of scope until 4.3.
- Story forbids hidden JS runtime behavior.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test bindings` rouge initial: module/API `bindings` absents.
- `cargo test -p wex_compiler --test bindings`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Module `bindings` ajouté avec `BindingPlan`, `WebApiBindingNeed`, `BindingPlanError`, `plan_bindings` et validation d'allowlist.
- `ProductCard` émet les besoins hôte `click.event`, `listener.attach` et `listener.detach` à partir du `RenderIR` et du `WasmPlan`.
- Chaque binding référence le `NodeId`, l'entrypoint Wasm, l'ownership `ComponentInstance`, le statut cleanup et l'approbation architecture.
- Tout binding hors allowlist échoue avec une erreur structurée.
- `listener.detach` expose explicitement le cleanup requis; aucun JavaScript applicatif ou runtime JS core n'est généré.

### File List

- `crates/wex_compiler/src/bindings/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/bindings.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/4-2-generer-les-web-api-bindings-allowlistes.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- The implementation consumes `RenderIR` and `WasmPlan` directly, so bindings stay tied to checked component structure and stable Wasm entrypoints.
- The binding surface is allowlisted and rejects unknown browser needs before they can become hidden runtime behavior.
- Cleanup ownership is represented in the plan through `ComponentInstance` and `cleanup_required`.
- The module remains declarative and does not generate JavaScript.

## Change Log

- 2026-08-05: Story 4.2 créée et mise en `ready-for-dev`.
- 2026-08-05: Story 4.2 implémentée, revue et passée en `done`.
