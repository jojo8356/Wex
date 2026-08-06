---
title: '18-33 Wasm Typed State Plan Metadata'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-18-32-typed-runtime-state-declaration.md'
---

# Story 18-33: Wasm Typed State Plan Metadata

## Intent

La déclaration `state Component target: Type` ajoutée en 18-32 doit atteindre le backend Wasm. Le WasmPlan et le Rust généré doivent prouver quelle source d'état typée alimente une keyed list, afin de préparer la future table mémoire Wasm typée sans dépendance JS core.

<frozen-after-approval>
Propager `row_input_source` et `row_input_type` depuis WexMir vers `WasmKeyedListPlan`, l'audit JSON WasmPlan et le `KeyedListSpec` généré en Rust.
</frozen-after-approval>

## Acceptance Criteria

1. Given a keyed list from `state ProductList products: Array<Product>`, when WasmPlan is built, then keyed list metadata contains the typed state source and type.
2. Given WasmPlan JSON, when emitted, then each keyed list exposes `state_source` and `state_type`.
3. Given generated Rust source, when keyed list specs are emitted, then `KeyedListSpec` includes `state_source` and `state_type` string fields.
4. Given static ProductList and interactive Inventory paths, when tests run, then generated Wasm behavior and compact host adapter behavior remain unchanged.

## Tasks

- [x] Add state metadata fields to `WasmKeyedListPlan`.
- [x] Copy WexMir row input source/type in interactive and static Wasm planning.
- [x] Emit state metadata in WasmPlan JSON and generated Rust `KeyedListSpec`.
- [x] Add tests for plan struct, JSON, generated Rust and full suite.
- [x] Archive verification outputs and mark story done.

## Notes

- This story is metadata/provenance only. Actual Wasm memory ownership and mutation will be a later runtime-memory story.
- The compact browser path remains unchanged to protect loading budgets.
