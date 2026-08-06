---
title: '19-2 Opaque DOM Handle Plan'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-19-1-dom-ref-lifetime-check.md'
  - '_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md'
---

# Story 19-2: Opaque DOM Handle Plan

## Intent

Après avoir rejeté les refs DOM directes, Wex doit aussi produire une preuve positive: les interactions DOM utilisent des handles opaques détenus par l'instance de composant, non exportables et libérés avec `component.unmount`.

<frozen-after-approval>
Ajouter des métadonnées de handles DOM opaques aux plans de binding et au rapport, sans ajouter de syntaxe utilisateur `ref` et sans stocker de vrais noeuds DOM en mémoire Wasm.
</frozen-after-approval>

## Acceptance Criteria

1. Given `ProductCard` interactive, when `plan_bindings` runs, then it declares an opaque DOM handle for the component root.
2. Given bindings JSON, when inspected, then each DOM handle has stable id, render node id, owner `ComponentInstance`, lifetime `component`, `opaque:true`, and `exported:false`.
3. Given `report.json`, when inspected, then `performance.memory` includes DOM handle policy fields proving opaque non-exported component-owned handles.
4. Given static `ProductList`, when report runs, then it has zero DOM handles and an empty handle policy list.
5. Given full tests, when run, then all existing bindings/report/runtime gates remain green.

## Tasks

- [x] Add DOM handle metadata to `BindingPlan`.
- [x] Emit DOM handle metadata in bindings JSON.
- [x] Include DOM handle policy in report memory section.
- [x] Add bindings/report tests.
- [x] Archive verification outputs and mark story done.
