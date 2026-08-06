---
baseline_commit: NO_VCS
---

# Story 4.1: Générer la crate Rust runtime pour le handler

Status: done

## Story

As a builder Wex,
I want abaisser `HandlerBinding` vers une crate Rust runtime générée,
so that l'interactivité de `ProductCard` produise un `.wasm` réel.

## Acceptance Criteria

1. **Given** `RenderIR` contient `onClick -> ProductCard_on_click_*`  
   **When** `WasmPlan` est construit  
   **Then** il génère une source Rust avec entrypoint Wasm stable pour le handler  
   **And** l'appel `cart.add(product.id)` est représenté sans string exécutable

2. **Given** la crate générée est présente  
   **When** le build lance `cargo build --target wasm32-unknown-unknown`  
   **Then** un `.wasm` réel est produit pour le composant interactif

3. **Given** le build Wasm échoue  
   **When** le compilateur collecte le résultat  
   **Then** il produit une erreur structurée et aucun succès Wasm n'est émis

## Requirements

- FR18: émettre l'event handler en Wasm/Rust.
- NFR9: zéro dépendance JS core.
- AD-3: Wasm via crate runtime Rust générée.
- AD-10: `WasmPlan` dérive de `RenderIR`.
- AD-15: handler typé, pas string exécutable.

## Tasks / Subtasks

- [x] Ajouter le module `emit_wasm`. (AC: 1, 3)
  - [x] Définir `WasmPlan`.
  - [x] Définir `WasmHandlerPlan`.
  - [x] Définir `WasmBuildError`.
  - [x] Exposer `plan_wasm(&RenderComponent) -> Result<WasmPlan, WasmBuildError>`.

- [x] Générer une crate Rust runtime autonome. (AC: 1)
  - [x] Produire `Cargo.toml`.
  - [x] Produire `src/lib.rs`.
  - [x] Générer un entrypoint stable `ProductCard_onClick_*`.
  - [x] Représenter l'effet `storage` comme enum/record Rust, pas comme code string.

- [x] Compiler un `.wasm` réel. (AC: 2, 3)
  - [x] Exposer `build_wasm_plan(&WasmPlan, out_dir)`.
  - [x] Lancer `cargo build --target wasm32-unknown-unknown`.
  - [x] Retourner chemin `.wasm` si succès.
  - [x] Retourner `WasmBuildError` si échec.

- [x] Tests et validations. (AC: 1, 2, 3)
  - [x] Test `ProductCard` génère un `WasmPlan` avec handler stable.
  - [x] Test source Rust ne contient pas `cart.add` comme string exécutable.
  - [x] Test smoke build `.wasm` réel si target disponible.
  - [x] Test erreur build structurée sur crate invalide.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story génère la crate Rust/Wasm du handler. Les Web API bindings navigateur (`click.event`, attach/detach) sont Story 4.2. Le rapport zéro JS final est Story 4.3/4.4.

### Implementation Guidance

- Le plan consomme `RenderComponent.handlers`, jamais du raw source ni un handler string.
- L'entrypoint peut être dérivé du composant, de l'événement et de l'ordre du handler pour rester stable MVP.
- La crate générée doit être autonome et minimale: `cdylib`, sans dépendance JS.
- Le runtime MVP peut exposer un entrypoint vide/stub qui encode déjà l'effet prévu; le wiring navigateur vient ensuite.
- Si la cible Rust Wasm manque localement, tenter `rustup target add wasm32-unknown-unknown` avant de conclure.

### Previous Story Intelligence

- Story 2.3 produit `HandlerBinding` avec event, payload et effect.
- Story 3.1 rattache handlers au `RenderComponent`.
- Story 3.4 prouve le bouton interactif dans `InteractivityPlan`.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 3.4](_bmad-output/implementation-artifacts/3-4-adapter-tailwind-et-classifier-statique-interactif.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps Web API bindings and report out of scope.
- Story requires real Rust/Wasm build where target is available.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `rustup target add wasm32-unknown-unknown`
- `cargo test -p wex_compiler --test emit_wasm` rouge initial: module/API Wasm absents.
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- `emit_wasm` ajouté avec `WasmPlan`, `WasmHandlerPlan`, `WasmBuildOutput`, `WasmBuildError`.
- `plan_wasm` génère `Cargo.toml` et `src/lib.rs` pour une crate Rust `cdylib` autonome.
- Entry point stable généré pour `ProductCard` et `onClick`.
- L'effet `storage` est représenté par `RuntimeEffect::Storage` et `HandlerSpec`, pas par une string exécutable `cart.add`.
- `build_wasm_plan` lance `cargo build --target wasm32-unknown-unknown --release` et retourne le chemin `.wasm`.
- Un test compile réellement un `.wasm` non vide.

### File List

- `crates/wex_compiler/src/emit_wasm/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/emit_wasm.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/4-1-generer-la-crate-rust-runtime-pour-le-handler.md`

## Change Log

- 2026-08-05: Story 4.1 créée et mise en `ready-for-dev`.
- 2026-08-05: WasmPlan, crate Rust générée et smoke build `.wasm` implémentés.
- 2026-08-05: Story revue et mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- Aucun finding ouvert.

### Review Summary

- Revue locale: crate Rust autonome, pas de string handler exécutable, build `.wasm` réel, erreur build structurée.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.
