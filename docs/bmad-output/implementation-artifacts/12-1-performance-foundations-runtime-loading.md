---
title: 'Story 12.1: Fondations performance runtime/loading'
status: done
created: 2026-08-05
updated: 2026-08-05
parent: spec-epic-12-to-16-performance-foundations.md
---

# Story 12.1: Fondations performance runtime/loading

## Résumé

Le compiler Wex produit maintenant les artefacts et métriques nécessaires pour vérifier loading, runtime, DOM batching, Wasm loading et budgets CI.

## Implémentation

- Ajout `PatchPlan` avec stratégie `single_host_call_per_interaction`.
- Ajout `WasmLoadingManifest` avec `instantiateStreaming`, MIME `application/wasm`, fallback et `blocks_first_render:false`.
- Ajout `PerformanceReport` enrichi: `loading`, `runtime`, `memory`, CSS critique/différé, estimation compression.
- Ajout `dom.apply_patch_batch` à la table de capabilities et aux bindings.
- Ajout `ProductCard.patch.json`, `ProductCard.wexload.json`, `ProductCard.deferred.css`.
- Ajout budgets CLI `--max-critical-css-bytes`, `--max-wasm-bytes`, `--max-host-boundary-calls`.
- Ajout `wexc benchmark-plan --out <file>`.

## Tests

- `cargo fmt`
- `cargo check`
- `cargo test`

Tous passés le 2026-08-05.

