---
title: '19-4 Runtime Adapter DOM Handle Policy Propagation'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-19-3-runtime-dom-handle-policy-validation.md'
---

# Story 19-4: Runtime Adapter DOM Handle Policy Propagation

## Intent

`BindingPlan.dom_handles` et `ReportPlan.performance.memory.dom_handle_policy` prouvent les handles opaques, et le runtime Rust sait maintenant valider une policy. Il manque la propagation automatique dans le runtime adapter généré.

<frozen-after-approval>
Faire porter au runtime adapter audit et compact la policy de handles DOM venant de `BindingPlan.dom_handles`, afin que le plan runtime généré contienne la même preuve que les bindings et le rapport.
</frozen-after-approval>

## Acceptance Criteria

1. Given `ProductCard`, when `plan_runtime_adapter` runs, then it carries one DOM handle policy copied from `BindingPlan.dom_handles`.
2. Given runtime adapter audit JSON, when inspected, then `dom_handle_policies` declares opaque/non-exported/component-owned cleanup policy.
3. Given compact runtime adapter JSON, when inspected, then it carries compact DOM handle policies without duplicating `readiness_contract`.
4. Given static `ProductList`, when runtime adapter emits, then DOM handle policies remain empty.
5. Given full tests, when run, then compiler and CLI suites remain green.

## Tasks

- [x] Add runtime adapter DOM handle policy struct.
- [x] Copy policies from `BindingPlan.dom_handles`.
- [x] Emit audit JSON and compact JSON policy fields.
- [x] Remove duplicate compact readiness field emission.
- [x] Add runtime adapter tests and archive verification.
