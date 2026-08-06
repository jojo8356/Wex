---
title: '19-3 Runtime DOM Handle Policy Validation'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-19-2-opaque-dom-handle-plan.md'
---

# Story 19-3: Runtime DOM Handle Policy Validation

## Intent

Le rapport et le `BindingPlan` déclarent maintenant une politique de handles DOM opaques. Le runtime Rust doit valider cette même politique au montage, au lieu de déduire des handles implicites depuis les listeners et les cleanups.

<frozen-after-approval>
Ajouter une policy runtime explicite pour les DOM handles, valider qu'elle est opaque/non exportée/component-owned, et faire dépendre la table mémoire runtime de cette policy.
</frozen-after-approval>

## Acceptance Criteria

1. Given an interactive runtime plan with one root DOM handle policy, when mounted, then memory stats report exactly one DOM handle.
2. Given unmount, when memory stats are inspected, then DOM handles, listeners and patch buffers are released.
3. Given a DOM handle policy with `opaque:false`, `exported:true`, non-component owner, non-component lifetime, or missing cleanup binding, when `validate_plan` runs, then it fails.
4. Given an interactive plan without DOM handle policy, when `validate_plan` runs, then it fails.
5. Given full tests, when run, then runtime host and compiler suites remain green.

## Tasks

- [x] Add runtime DOM handle policy struct to `RuntimeAdapterPlan`.
- [x] Validate opaque/non-exported/component lifetime policy.
- [x] Make `RuntimeMemoryTable` count declared DOM handle policies.
- [x] Update runtime tests and host tests.
- [x] Archive verification outputs and mark story done.
