# Audit: Data Change DOM Reload Behavior

Date: 2026-08-06

## Question

Quand les donnees changent, Wex recharge-t-il la page ?

## Verdict

Non pour le chemin runtime deja implemente. Le code actuel ne declenche pas de reload complet de page pour appliquer les changements issus des handlers ou des listes keyed. Le modele reel est:

1. evenement navigateur;
2. readiness Wasm;
3. dispatch vers export Wasm;
4. lecture du descriptor/payload depuis la memoire Wasm si necessaire;
5. patch DOM cible via host adapter.

## Evidence Code

- `crates/wex_runtime_wasm/src/lib.rs`
  - `dispatch_with_host` appelle `ensure_wasm_ready`, `dispatch_handler`, puis `apply_patch_batch`.
  - `dispatch_keyed_list_patch_with_host` appelle `apply_keyed_list_patch` au lieu de reconstruire la page.
- `crates/wex_compiler/src/browser_host_adapter.rs`
  - expose `handler_dispatch`, `dom_apply_patch_batch`, `dom_apply_keyed_list_patch`.
  - applique les listes keyed via `insertBefore`, `replaceWith`, `remove`.
  - ne contient pas `location.reload`, `window.location`, `document.location`, `history.go`, `document.write`, ni `replaceChildren`.
- `crates/wex_compiler/src/patch_plan/mod.rs`
  - produit un `PatchPlan` avec `single_host_call_per_interaction`.
  - les handlers simples produisent aujourd'hui seulement un patch `set_attribute`.
  - les listes keyed produisent le contrat insert/delete/move/update.
- `crates/wex_compiler/tests/browser_host_adapter.rs`
  - teste l'execution reelle des ops DOM keyed.
  - teste un vrai Wasm genere qui retourne un descriptor depuis sa memoire.
  - ajoute une garde explicite: `product_card_browser_host_adapter_does_not_reload_page_for_data_changes`.

## What Works Today

- Interaction handler sans reload.
- Lazy Wasm avant dispatch.
- Patch batch cible pour handler simple.
- Patch keyed list cible avec insert, delete, move, update.
- Descriptor retourne soit un tableau, soit un pointeur en memoire Wasm.
- Runtime state Wasm pour listes keyed: remplacement de rows et descriptor courant.
- Cleanup listeners/unmount sans reload.

## Limits Found

Le systeme ne fait pas de reload, mais il ne couvre pas encore tous les cas de donnees dynamiques.

1. Patch generique trop pauvre:
   - `PatchBufferOpPlan` ne modelise que `set_attribute`.
   - Il manque `set_text`, `set_class`, `set_style`, `remove_attribute`, `replace_node`, `insert_node`, `remove_node`.

2. Handler DOM dispatch trop global:
   - `listener_attach` appelle actuellement `handler_dispatch(0, ev)` puis `dom_apply_patch_batch(i)`.
   - Cela marche pour le MVP simple, mais plusieurs handlers par composant doivent router vers le bon dispatch index.

3. Liste keyed plus avancee que le reste:
   - Les listes ont un vrai contrat insert/move/update/delete.
   - Les props scalaires et textes dynamiques n'ont pas encore le meme niveau de patch.

4. HTML template parsing dans le host adapter:
   - Le host adapter utilise `template.innerHTML` pour materialiser une ligne keyed depuis un template HTML deja genere.
   - Ce n'est pas un reload de page, mais ca doit rester derriere les checks de securite Wex et etre remplace/encadre par un template op plus type si le modele devient plus strict.

## Product Rule To Keep

Un changement de donnees ne doit jamais imposer un reload complet par defaut.

Required contract:

```text
data mutation
-> Rust/Wasm state transition
-> typed patch descriptor
-> one host boundary call per batch
-> targeted DOM writes
```

Allowed page reloads must be explicit route/navigation behavior, not state/render behavior.

## Recommended Follow-Up Stories

1. Add typed scalar DOM patch ops:
   - `set_text`
   - `set_attribute`
   - `remove_attribute`
   - `set_class`
   - `set_style`
   - `replace_child`

2. Route host event dispatch by binding:
   - listener must call the dispatch index associated with its `render_node_id` and event.
   - forbid hardcoded dispatch index `0` in generated adapter.

3. Add signal-to-patch lowering:
   - map changed signal fields to exact `RenderNodeId` dependencies.
   - emit patch plan without full component re-render.

4. Add audit gate:
   - reject generated adapters containing page reload/navigation APIs for data updates.
   - allow navigation only through explicit route capability.

## Verification

Commands run:

```bash
cargo test -p wex_compiler --test browser_host_adapter --test runtime_adapter --test patch_plan --test emit_wasm
cargo test -p wex_runtime_wasm
cargo test -p wex_compiler --test browser_host_adapter
cargo test -p wex_compiler --test browser_host_adapter product_card_browser_host_adapter_does_not_reload_page_for_data_changes
cargo fmt --all --check
```

Result:

- `wex_compiler` targeted runtime/patch/browser tests passed.
- `wex_runtime_wasm` tests passed.
- New anti-reload test passed.
- Formatting check passed.
