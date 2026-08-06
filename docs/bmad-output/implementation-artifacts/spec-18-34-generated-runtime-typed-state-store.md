---
title: '18-34 Generated Runtime Typed State Store'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-18-33-wasm-typed-state-plan-metadata.md'
---

# Story 18-34: Generated Runtime Typed State Store

## Intent

Le Rust généré doit posséder un premier store runtime typé pour les keyed lists, au lieu de recréer seulement `ComponentDataState::from_compiled()` à chaque export. Cette story ajoute une structure mutable générée qui garde les lignes actuelles en mémoire Rust et permet une mutation contrôlée sans JS core.

<frozen-after-approval>
Ajouter un `ComponentRuntimeState` généré dans la crate Rust/Wasm quand le composant contient des keyed lists. Le store doit partir des snapshots compilés, exposer une lecture typée de l'état courant et permettre le remplacement de rows par liste avec validation existante via `KeyedListItem`.
</frozen-after-approval>

## Acceptance Criteria

1. Given generated keyed-list Rust, when compiled, then it exposes `ComponentRuntimeState` with one field per keyed list.
2. Given compiled snapshots, when `ComponentRuntimeState::from_compiled()` runs, then the store owns current rows in Rust memory.
3. Given new keyed rows, when the generated replace API is called, then current rows change and a `KeyedListSnapshot` view can be read back.
4. Given ProductCard without keyed lists, when generated, then no keyed runtime state store is emitted.
5. Given existing browser host descriptor paths, when tests run, then behavior stays unchanged and no JS core is added.

## Tasks

- [x] Generate owned keyed row/state structs in `emit_wasm`.
- [x] Generate `ComponentRuntimeState::from_compiled()`.
- [x] Generate per-list read and replace helpers.
- [x] Add generated-crate tests proving ownership and mutation.
- [x] Archive verification outputs and mark story done.

## Notes

- This is the first runtime-memory step. It uses Rust-owned vectors for native tests and Wasm-compatible generated code; a raw pointer ABI can be layered after this.
- The existing descriptor exports remain stable to avoid changing the browser host boundary in the same story.
