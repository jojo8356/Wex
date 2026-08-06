---
title: "Wex Wasm DOM Host ABI Research"
created: 2026-08-06
status: decision
scope: "Runtime navigateur Wex"
---

# Wex Wasm DOM Host ABI Research

## Question

Comment brancher Wex au DOM navigateur tout en gardant le core du langage et du runtime hors JavaScript?

## Findings

- MDN WebAssembly concepts indique que WebAssembly seul ne peut pas actuellement accéder directement au DOM; pour appeler une Web API, Wasm doit passer par un appel hôte, typiquement JavaScript dans les navigateurs actuels. Source: https://developer.mozilla.org/en-US/docs/WebAssembly/Guides/Concepts
- La WebAssembly JavaScript API décrit le modèle navigateur courant: le module Wasm est chargé, compilé et instancié via l'API WebAssembly exposée côté JavaScript. Source: https://developer.mozilla.org/en-US/docs/WebAssembly/Guides/Using_the_JavaScript_API
- La spécification W3C WebAssembly JavaScript Interface définit un environnement hôte où une instance Wasm importe des objets/fonctions depuis un import object; elle ne donne pas au module un accès direct arbitraire à l'environnement navigateur. Source: https://www.w3.org/TR/wasm-js-api-1/
- `wasm-bindgen` reste l'écosystème Rust dominant pour générer les bindings DOM, mais il génère de la glue JavaScript selon les imports utilisés. Source: https://github.com/wasm-bindgen/wasm-bindgen
- Les discussions WebAssembly Component Model/Web API bindings montrent que l'accès Web API direct sans glue reste un sujet ouvert plutôt qu'un baseline navigateur portable. Source: https://github.com/WebAssembly/component-model/issues/371

## Decision

Pour Wex MVP, ne pas cacher cette limite derrière du JavaScript implicite. Le runtime Rust déclare une ABI host minimale et typée:

- `listener_attach(render_node_id:u32, event_id:u32)`
- `wasm_ensure_ready(entrypoint_id:u32)`
- `handler_dispatch(entrypoint_id:u32)`
- `dom_apply_patch_batch(patch_binding_id:u32)`
- `listener_detach(render_node_id:u32, event_id:u32)`
- `component_unmount(render_node_id:u32)`

Le core Wex reste Rust/Wasm-first: il décide l'ordre, la validation, le dispatch, les patches et le cleanup. Le navigateur fournit seulement les imports host nécessaires. Aujourd'hui ces imports peuvent être satisfaits par un shim minuscule, généré, auditable et déclaré dans le rapport; demain ils pourront être satisfaits par des bindings WebAssembly natifs si les standards navigateur les exposent.

## Recommendation

Continuer avec une architecture `Wasm core -> typed host ABI -> platform adapter`.

Ne pas utiliser `wasm-bindgen` comme abstraction core dans le langage. Si on l'utilise plus tard, le traiter comme backend/adaptateur optionnel, mesuré, déclaré et remplaçable, pas comme contrat Wex.
