---
title: '19-1 DOM Ref Lifetime Check'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md'
---

# Story 19-1: DOM Ref Lifetime Check

## Intent

L'architecture Wex dit que le DOM reste une ressource navigateur externe, accessible seulement via handles opaques et bindings hôte déclarés. Le MVP ne doit donc pas accepter des attributs de ref DOM façon JSX qui pourraient sortir de la durée de vie du composant.

<frozen-after-approval>
Ajouter un diagnostic compile-time dédié quand un élément déclare une ref DOM directe, sans introduire de runtime JS ni de stockage de noeud DOM en mémoire Wasm.
</frozen-after-approval>

## Acceptance Criteria

1. Given `view { button(ref: something) { ... } }`, when `check_program` runs, then it fails with a dedicated DOM lifetime diagnostic.
2. Given `view { div(dom-ref: something) { ... } }`, when `check_program` runs, then it fails with the same DOM lifetime diagnostic.
3. Given normal `data-*`, `aria-*`, `onClick`, `href/src`, `style: { ... }` and `class: tw(...)` attributes, when checks run, then existing behavior remains unchanged.
4. Given diagnostics are serialized, when the error is inspected, then code, contract, cause and hint explain that DOM handles must be opaque and component-owned.
5. Given full tests, when run, then the suite remains green.

## Tasks

- [x] Add a dedicated diagnostic code for DOM refs escaping component lifetime.
- [x] Reject direct DOM ref attributes in the checker before generic attribute value checking.
- [x] Add checker tests for `ref` and `dom-ref`.
- [x] Archive verification outputs and mark story done.
