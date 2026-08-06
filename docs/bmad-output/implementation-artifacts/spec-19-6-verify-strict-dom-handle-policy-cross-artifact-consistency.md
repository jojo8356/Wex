---
title: '19-6 Verify Strict DOM Handle Policy Cross Artifact Consistency'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-19-5-verify-strict-runtime-dom-handle-policy-gate.md'
---

# Story 19-6: Verify Strict DOM Handle Policy Cross Artifact Consistency

## Intent

Les preuves de handles DOM opaques existent maintenant dans `bindings`, `report`, `runtime_adapter` et `runtime_adapter_compact`. `verify --strict` doit refuser un build si ces artifacts ne racontent pas le même contrat.

<frozen-after-approval>
Ajouter un cross-check strict qui compare les handles DOM déclarés entre bindings, report memory, runtime adapter audit et runtime adapter compact.
</frozen-after-approval>

## Acceptance Criteria

1. Given a valid `ProductCard` build, when strict verify runs, then matching DOM handle policies across artifacts pass.
2. Given `report.performance.memory.dom_handle_policy` missing or inconsistent with bindings/runtime, when strict verify runs, then it fails.
3. Given `ProductCard.bindings.json` DOM handle id or node id inconsistent with runtime/report, when strict verify runs, then it fails.
4. Given `ProductCard.runtimec.json` compact `h` inconsistent with audit/report, when strict verify runs, then it fails.
5. Given full tests, when run, then compiler and CLI suites remain green.

## Tasks

- [x] Extract comparable DOM handle keys from bindings, report, runtime audit and runtime compact.
- [x] Add strict cross-artifact equality checks.
- [x] Add CLI negative tests for report and bindings inconsistencies.
- [x] Run targeted and full tests.
- [x] Archive verification outputs and mark story done.
