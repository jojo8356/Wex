---
title: '19-5 Verify Strict Runtime DOM Handle Policy Gate'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-19-4-runtime-adapter-dom-handle-policy-propagation.md'
---

# Story 19-5: Verify Strict Runtime DOM Handle Policy Gate

## Intent

Le compilateur génère maintenant `dom_handle_policies` dans le runtime adapter audit et `h` dans le runtime adapter compact. La CI stricte doit refuser un build interactif si cette preuve disparaît.

<frozen-after-approval>
Ajouter une gate `wexc verify --strict` qui exige une policy de handle DOM opaque dans le runtime adapter audit et compact des composants interactifs.
</frozen-after-approval>

## Acceptance Criteria

1. Given a valid `ProductCard` build, when `wexc verify --strict` runs, then it accepts runtime adapter DOM handle policies.
2. Given `ProductCard.runtime.json` with missing or invalid `dom_handle_policies`, when strict verify runs, then it fails with a runtime adapter DOM handle policy error.
3. Given `ProductCard.runtimec.json` with missing compact `h`, when strict verify runs, then it fails with a compact runtime adapter DOM handle policy error.
4. Given static `ProductList`, when strict verify runs, then the gate does not require runtime adapter artifacts.
5. Given full tests, when run, then compiler and CLI suites remain green.

## Tasks

- [x] Add audit runtime adapter DOM handle policy verifier.
- [x] Add compact runtime adapter DOM handle policy verifier.
- [x] Add CLI strict negative tests for audit and compact artifacts.
- [x] Run targeted and full tests.
- [x] Archive verification outputs and mark story done.
