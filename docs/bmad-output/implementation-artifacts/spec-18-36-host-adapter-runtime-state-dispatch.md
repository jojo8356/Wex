---
title: '18-36 Host Adapter Runtime State Dispatch'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-18-35-wasm-runtime-state-abi.md'
---

# Story 18-36: Host Adapter Runtime State Dispatch

## Intent

Le host adapter navigateur doit consommer automatiquement l'ABI runtime state générée en 18-35. Pour les row inputs, il doit écrire les bytes dans la mémoire Wasm, appeler `*_replace_runtime_rows(ptr,len)`, puis demander `*_runtime_descriptor()` et appliquer le patch DOM.

<frozen-after-approval>
Brancher les dispatch bindings de row input sur `replace_runtime_rows + runtime_descriptor`, tout en gardant les anciens exports descriptor compatibles.
</frozen-after-approval>

## Acceptance Criteria

1. Given a runtime adapter plan with keyed row input, when compact JSON is emitted, then the dispatch binding declares payload, runtime descriptor export and replace export.
2. Given the browser host adapter receives such a compact dispatch, when `handler_dispatch` runs, then it calls replace before descriptor.
3. Given real generated Wasm, when the host adapter dispatches row input, then the DOM patch reflects rows stored through runtime state.
4. Given an older descriptor-only dispatch, when the host adapter runs, then the previous behavior remains compatible.
5. Given full tests, when run, then compact budget and suite stay green.

## Tasks

- [x] Add optional runtime state replace entrypoint to `RuntimeDispatchBinding`.
- [x] Emit replace entrypoint in audit and compact runtime adapter JSON.
- [x] Update browser host adapter compact dispatch to call replace then descriptor.
- [x] Add real generated Wasm + host adapter test.
- [x] Archive verification outputs and mark story done.
