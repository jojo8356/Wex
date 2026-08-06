---
title: '18-35 Wasm Runtime State ABI'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-18-35-wasm-runtime-state-abi.md'
---

# Story 18-35: Wasm Runtime State ABI

## Résultat

Le Rust/Wasm généré expose maintenant une première ABI runtime state :

- `wex_component_runtime_state_init`
- `{Component}_keyed_list_n{N}_replace_runtime_rows(ptr, len)`
- `{Component}_keyed_list_n{N}_runtime_descriptor`

Le store runtime global généré utilise `OnceLock<Mutex<ComponentRuntimeState>>` au lieu de `static mut`, ce qui évite l'UB dans les tests natifs et garde l'état possédé côté Rust. Le host peut écrire des bytes `key<TAB>html` dans la mémoire Wasm, demander un remplacement d'état, puis demander un descriptor DOM issu de l'état courant.

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- génération du global runtime state, exports init/replace/descriptor et helper payload partagé.
- `crates/wex_compiler/tests/emit_wasm.rs` -- tests de source générée, mutation, malformed input et descriptor runtime.
- `crates/wex_compiler/tests/browser_host_adapter.rs` -- test Node/vrai Wasm qui écrit dans `memory`, appelle l'ABI runtime state et vérifie le descriptor.

## Tests

- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm --test browser_host_adapter`
- `cargo test`

## Evidence

- `_bmad-output/benchmark-runs/wasm-runtime-state-abi-2026-08-06/cargo-fmt-check-output.txt`
- `_bmad-output/benchmark-runs/wasm-runtime-state-abi-2026-08-06/targeted-tests-output.txt`
- `_bmad-output/benchmark-runs/wasm-runtime-state-abi-2026-08-06/cargo-test-output.txt`

## Design Notes

- L'ABI navigateur n'est pas encore routée automatiquement par le host adapter compact; elle est prouvée par un test WebAssembly réel.
- `OnceLock<Mutex<...>>` est un choix pragmatique MVP pour éviter l'UB de `static mut`; une allocation plus compacte pourra être benchmarkée plus tard.
- Les anciens exports descriptor restent compatibles.

## Task List

- [x] Generate a crate-local global runtime state initialized from compiled data.
- [x] Generate `wex_component_runtime_state_init`.
- [x] Generate per-list `*_replace_runtime_rows(ptr,len)` exports.
- [x] Generate per-list `*_runtime_descriptor()` exports.
- [x] Test mutation, descriptor output, malformed input and full suite.
- [x] Archive verification outputs and mark story done.
