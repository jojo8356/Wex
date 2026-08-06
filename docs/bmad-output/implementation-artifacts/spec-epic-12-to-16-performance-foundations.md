---
title: 'Epic 12-16: Performance foundations for runtime and loading'
status: done
created: 2026-08-05
updated: 2026-08-05
source_research:
  - _bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md
---

# Epic 12-16: Performance foundations for runtime and loading

## Intent

Implémenter les fondations issues de la recherche performance Wex pour rendre la promesse "plus rapide au runtime et au loading" vérifiable dans le compiler.

## Scope Implémenté

- Performance Report V2 additif dans `report.json`.
- Manifest de loading Wasm `.wexload.json`.
- PatchPlan DOM batché `.patch.json`.
- Binding hôte `dom.apply_patch_batch` allowlisté et reporté.
- Budgets CLI supplémentaires pour CSS critique, taille Wasm et appels frontière hôte.
- Split CSS critique/différé explicite dans les artefacts de build.
- Plan de benchmark machine-readable via `wexc benchmark-plan`.

## Acceptance Criteria

**Given** `ProductCard.wex` est compilé  
**When** `wexc build --out <dir> fixtures/ProductCard.wex` s'exécute  
**Then** le build écrit HTML, CSS, CSS différé, Wasm, bindings, PatchPlan, Wasm loading manifest et `report.json`.

**Given** le rapport est inspecté  
**When** on lit `performance`  
**Then** il contient hydration, initial transfer, loading, runtime et memory.

**Given** un composant interactif  
**When** le BindingPlan est généré  
**Then** `dom.apply_patch_batch` est allowlisté et visible dans les bindings.

**Given** les budgets CLI sont trop stricts  
**When** `--max-wasm-bytes 1` ou `--max-host-boundary-calls 0` est passé  
**Then** le build échoue sans écrire de `report.json`.

**Given** on veut préparer le benchmark  
**When** `wexc benchmark-plan --out <file>` est lancé  
**Then** un plan JSON liste les baselines, métriques et scénarios loading/runtime.

## Code Map

- `crates/wex_compiler/src/report/mod.rs` -- Performance Report V2 additif, sorties supplémentaires, gates de budget.
- `crates/wex_compiler/src/patch_plan/mod.rs` -- PatchPlan DOM batché depuis WexMIR.
- `crates/wex_compiler/src/wasm_loading/mod.rs` -- manifest de loading Wasm.
- `crates/wex_compiler/src/benchmark/mod.rs` -- plan de benchmark par défaut.
- `crates/wex_compiler/src/bindings/mod.rs` -- binding `dom.apply_patch_batch`.
- `crates/wex_compiler/src/capabilities/mod.rs` -- capability table mise à jour.
- `crates/wex_compiler/src/emit_css/mod.rs` -- émission CSS critique/différée.
- `crates/wexc/src/main.rs` -- écriture des nouveaux artefacts et nouveaux flags CLI.
- `crates/wex_compiler/tests/*.rs`, `crates/wexc/tests/cli.rs` -- couverture des nouveaux contrats.

## Verification

- `cargo fmt` -- passed.
- `cargo check` -- passed.
- `cargo test` -- passed.

## Design Notes

- Le schema reste `wex.report.v1`: les ajouts sont additifs pour éviter de casser les consommateurs existants.
- Le CSS différé est écrit comme artefact séparé, mais le MVP classe encore tout le CSS ProductCard en critique. Le vrai partitionnement selector/viewport reste une évolution future.
- Le PatchPlan MVP génère une opération batchée par handler. Il pose la frontière `dom.apply_patch_batch`, sans encore implémenter un format binaire de patch buffer.
- Le manifest Wasm déclare `instantiateStreaming`, MIME `application/wasm`, fallback `array_buffer_instantiate`, et `blocks_first_render:false`.
- Le benchmark est un plan machine-readable. L'exécution Playwright/Chrome trace reste à implémenter.

## Remaining Work

- Implémenter le vrai format runtime de `PatchBuffer`.
- Ajouter un runner benchmark Playwright qui consomme le plan JSON.
- Mesurer gzip/brotli au build au lieu de laisser `compressed_estimate.measured:false`.
- Ajouter un vrai algorithme de split CSS critique/différé.
- Ajouter les profils `--perf-profile loading|runtime|balanced` dans le build Wasm.

