---
title: '18-35 Wasm Runtime State ABI'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-18-34-generated-runtime-typed-state-store.md'
---

# Story 18-35: Wasm Runtime State ABI

## Intent

Le store runtime généré en 18-34 doit devenir accessible par ABI Wasm. Le navigateur/host doit pouvoir écrire des bytes de rows dans la mémoire Wasm, demander au runtime Rust de remplacer l'état courant, puis demander un descriptor DOM construit depuis cet état.

<frozen-after-approval>
Ajouter des exports Rust/Wasm générés pour initialiser le store runtime, remplacer les rows d'une keyed list depuis `(payload_ptr, payload_len)`, et produire un descriptor depuis l'état courant.
</frozen-after-approval>

## Acceptance Criteria

1. Given generated keyed-list Rust, when compiled, then it exports `wex_component_runtime_state_init`.
2. Given row bytes in the existing `key<TAB>html` format, when the generated replace export runs, then the Rust-owned runtime store is updated without JS core.
3. Given a mutated runtime store, when the generated runtime descriptor export runs, then the descriptor payload reflects the current runtime rows.
4. Given malformed bytes, when the replace export runs, then it returns `0` and keeps the current store unchanged.
5. Given existing descriptor/browser host paths, when tests run, then compatibility and full test suite remain green.

## Tasks

- [x] Generate a crate-local global runtime state initialized from compiled data.
- [x] Generate `wex_component_runtime_state_init`.
- [x] Generate per-list `*_replace_runtime_rows(ptr,len)` exports.
- [x] Generate per-list `*_runtime_descriptor()` exports.
- [x] Test mutation, descriptor output, malformed input and full suite.
- [x] Archive verification outputs and mark story done.

## Notes

- This story keeps the payload format already used by `descriptor_from_rows`.
- It deliberately does not modify the browser host adapter yet; that can be a following integration story once the ABI is proven.
