---
title: '18-34 Generated Runtime Typed State Store'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-18-34-generated-runtime-typed-state-store.md'
---

# Story 18-34: Generated Runtime Typed State Store

## Résultat

Le Rust généré pour les composants avec keyed lists émet maintenant un premier store runtime typé et mutable :

- `OwnedKeyedListItem`
- `OwnedKeyedListState`
- `ComponentRuntimeState`
- helpers `keyed_list_n*_runtime_rows`
- helpers `replace_keyed_list_n*_runtime_rows`

Le store démarre depuis les snapshots compilés, possède ses lignes en mémoire Rust, expose une vue empruntée compatible avec `KeyedListSnapshot`, et permet de remplacer les lignes courantes sans JS core.

## Code Map

- `crates/wex_compiler/src/emit_wasm/mod.rs` -- génération du store owned runtime et des helpers de lecture/remplacement.
- `crates/wex_compiler/tests/emit_wasm.rs` -- assertions source générée, absence sur ProductCard, tests natifs de mutation dans la crate générée.

## Tests

- `cargo fmt --check`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test`

## Evidence

- `_bmad-output/benchmark-runs/generated-runtime-typed-state-store-2026-08-06/cargo-fmt-check-output.txt`
- `_bmad-output/benchmark-runs/generated-runtime-typed-state-store-2026-08-06/emit-wasm-test-output.txt`
- `_bmad-output/benchmark-runs/generated-runtime-typed-state-store-2026-08-06/cargo-test-output.txt`

## Design Notes

- Ce store est la première couche mémoire Rust/Wasm stable. Il ne change pas encore l'ABI navigateur.
- Les exports descriptor existants restent inchangés pour préserver la compatibilité host adapter.
- La prochaine étape naturelle est une ABI Wasm pour muter ce store depuis des bytes runtime et générer directement un descriptor depuis l'état courant.

## Task List

- [x] Generate owned keyed row/state structs in `emit_wasm`.
- [x] Generate `ComponentRuntimeState::from_compiled()`.
- [x] Generate per-list read and replace helpers.
- [x] Add generated-crate tests proving ownership and mutation.
- [x] Archive verification outputs and mark story done.
