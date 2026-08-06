---
stepsCompleted:
  - 1
  - 2
  - 3
  - 4
  - 5
  - 6
inputDocuments:
  - _bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md
  - _bmad-output/planning-artifacts/prds/prd-Wex-2026-08-05/prd.md
  - _bmad-output/planning-artifacts/epics.md
  - _bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md
workflowType: research
lastStep: synthesis
research_type: technical
research_topic: wex-runtime-and-loading-performance
research_goals: ensure Wex is faster at runtime and faster at loading than JavaScript-heavy frontend implementations
user_name: Jojokes
date: 2026-08-05
web_research_enabled: true
source_verification: true
---

# Research Report: Wex Runtime And Loading Performance

**Date:** 2026-08-05  
**Author:** Jojokes  
**Research Type:** technical

---

## Research Overview

Cette recherche définit comment Wex doit gagner en performance sur deux axes distincts: le chargement initial et le runtime interactif. Le point central est que Wex ne doit pas seulement "compiler en Wasm"; il doit produire moins de travail navigateur: HTML découvrable tôt, CSS compact, zéro runtime JS framework, Wasm chargé seulement pour les zones interactives, et mutations DOM planifiées au lieu d'une hydratation globale.

Les sources consultées confirment la direction produit Wex: les pages modernes sont lourdes, JavaScript porte un coût CPU supérieur à son poids réseau, l'hydratation peut retarder l'interactivité, et les Core Web Vitals mesurent directement les problèmes que Wex veut corriger. Elles confirment aussi une contrainte non négociable: aujourd'hui, dans le navigateur, Wasm ne manipule pas directement le DOM. Wex doit donc minimiser, déclarer et mesurer chaque binding hôte, au lieu de prétendre que la frontière n'existe pas.

Résultat recommandé: Wex doit être un compilateur HTML/CSS natif + Wasm islands, avec budgets CI obligatoires, capability report par feature, DOM patch plan typé, streaming Wasm quand nécessaire, et aucun JS applicatif dans le core.

---

## Executive Summary

Wex peut être plus rapide au loading que les approches JavaScript-heavy si le compilateur garde les parties statiques dans le HTML initial, rend les ressources critiques découvrables par le navigateur, évite l'hydratation globale, et empêche l'ajout accidentel de bundles JS ou CSS inutiles. Le Web Almanac 2025 montre que les pages médianes restent lourdes: environ 2.56 MB pour une homepage mobile et 2.86 MB sur desktop, avec environ 632 KB de JavaScript sur mobile et 697 KB sur desktop pour les homepages médianes. Cela donne à Wex une cible claire: battre le web courant en supprimant le coût de framework/hydration plutôt qu'en remplaçant naïvement chaque octet JS par un gros `.wasm`.

Wex peut être plus rapide au runtime si l'interactivité est compilée en unités bornées: handlers typés, effets déclarés, patchs DOM minimaux, batching des opérations DOM, cleanup déterministe, et moins de tâches longues. Les sources Core Web Vitals mettent l'accent sur LCP, INP et CLS: LCP doit viser <= 2.5 s, INP <= 200 ms, CLS <= 0.1, mesurés au 75e percentile. Le gain runtime de Wex doit donc être prouvé par INP, long tasks, temps d'initialisation Wasm, nombre d'appels host-boundary, mutations DOM et mémoire retenue après unmount.

La recommandation finale est stricte: Wasm-first ne veut pas dire "Wasm partout dès le premier paint". Pour le chargement, Wex doit charger le Wasm après le HTML/CSS critique sauf si l'interaction au-dessus de la ligne de flottaison est nécessaire immédiatement. Pour le runtime, Wex doit éviter un Virtual DOM général au MVP et générer des patch plans typés depuis `RenderIR/WexMIR`. JavaScript reste une cible optionnelle ou une extension hors core, mais le core doit conserver `js_dependency: []`, `js_dependency_bytes: 0`, et un rapport de performance vérifiable.

---

## Table of Contents

1. Sources et constats externes
2. Objectifs de performance Wex
3. Stratégie loading
4. Stratégie runtime
5. DOM et mémoire
6. Wasm, Rust et frontière hôte
7. Budgets compiler et gates CI
8. Benchmark à automatiser
9. Décisions recommandées
10. Roadmap d'epics
11. Risques et pièges à éviter
12. Sources

---

## 1. Sources et constats externes

### Core Web Vitals comme métriques produit

Wex doit traiter les Core Web Vitals comme métriques produit, pas comme métriques marketing. web.dev définit le set courant autour de trois axes: LCP pour le chargement, INP pour l'interactivité, CLS pour la stabilité visuelle. Les seuils recommandés sont LCP <= 2.5 s, INP <= 200 ms, CLS <= 0.1, au 75e percentile mobile et desktop.

Implication Wex:

- `report.json` doit exposer les budgets qui influencent ces métriques.
- Les tests locaux doivent mesurer au moins LCP approximé, INP synthétique, CLS, long tasks et taille initiale.
- Une page qui "compile" mais dépasse les budgets de chargement ne doit pas être considérée comme réussie en CI.

Source: https://web.dev/articles/vitals

### Le web courant est lourd, surtout en JavaScript

Le Web Almanac 2025 donne un contexte utile: la homepage médiane pèse environ 2.56 MB sur mobile et 2.86 MB sur desktop. Sur les homepages médianes, JavaScript représente environ 632 KB mobile et 697 KB desktop. Le même rapport explique que JavaScript coûte plus que son poids réseau, car il doit être parsé, compilé et exécuté, ce qui consomme CPU et mémoire sur les appareils modestes.

Implication Wex:

- La promesse "plus léger" doit être mesurée contre la taille transférée et contre le coût CPU.
- Supprimer un bundle JS framework de plusieurs centaines de KB est un axe différenciant réaliste.
- Un `.wasm` trop gros peut ruiner le gain: Wasm doit être petit, routé par îlot/composant, et optionnel au premier render.

Source: https://almanac.httparchive.org/en/2025/page-weight

### Loading: HTML découvrable tôt, CSS critique compact

web.dev recommande de rendre la ressource LCP découvrable dans le HTML initial et de lui donner la bonne priorité. Il signale aussi que les ressources injectées par JavaScript ou cachées dans des strings JS sont découvertes tardivement. Pour CSS, la documentation rappelle que le CSS dans le `head` bloque le rendu par défaut: il doit rester utile, petit et critique.

Implication Wex:

- Le `HtmlPlan` doit émettre les images/textes critiques directement dans le HTML.
- Le `CssPlan` doit pouvoir distinguer `critical_css` et `non_critical_css`.
- Wex doit éviter `background-image` pour l'élément LCP sauf preload explicite.
- Wex doit pouvoir ajouter `fetchpriority="high"` sur une image probablement LCP, mais avec garde pour éviter de prioriser trop d'images.

Sources:

- https://web.dev/articles/optimize-lcp
- https://web.dev/learn/performance/understanding-the-critical-path
- https://web.dev/learn/performance/optimize-resource-loading
- https://web.dev/articles/fetch-priority

### Runtime: éviter les tâches longues

INP est sensible à l'input delay, au temps d'exécution des callbacks et au délai de présentation. web.dev insiste sur la réduction des scripts au startup, la réduction des tâches longues, et le fait de faire le minimum dans les callbacks d'interaction. Le seuil technique utile pour Wex est simple: toute tâche main thread > 50 ms doit devenir suspecte.

Implication Wex:

- Les handlers Wex doivent être courts par défaut.
- Les effets non visuels doivent être différés.
- Le runtime doit batcher les mutations DOM au lieu de pousser des opérations atomiques une par une.
- Le rapport doit lister les zones interactives et estimer le coût de patch.

Sources:

- https://web.dev/articles/optimize-inp
- https://web.dev/articles/optimize-long-tasks

### Hydratation globale: cible à éviter

web.dev décrit le compromis de la rehydration: FCP peut être bon grâce au HTML serveur, mais TBT/INP peuvent souffrir car le navigateur doit charger, exécuter et attacher les handlers avant que la page réponde réellement. Le même article recommande le rendu statique/serveur avec JavaScript minimal quand l'interactivité est faible.

Implication Wex:

- Wex ne doit pas hydrater tout l'arbre.
- `hydration: none_for_static_nodes` doit rester une preuve centrale.
- Les îlots interactifs doivent être explicitement listés et initialisés indépendamment.
- La présence d'un handler ne doit pas transformer tout le composant parent en zone interactive.

Source: https://web.dev/articles/rendering-on-the-web

### Wasm: efficace à charger, mais pas accès DOM direct

MDN confirme que `WebAssembly.instantiateStreaming()` compile et instancie directement depuis un flux et le décrit comme la méthode optimisée pour charger du Wasm. web.dev recommande aussi les APIs asynchrones et streaming pour éviter de bloquer le main thread, avec MIME `application/wasm`. La doc Rust/Wasm rappelle que réduire la taille `.wasm` accélère le téléchargement, mais que la taille seule ne suffit pas: il faut mesurer le temps jusqu'à interaction. Elle recommande LTO, optimisations de taille, `wasm-opt`, et compression gzip/brotli, tout en rappelant de mesurer les compromis taille/runtime.

MDN indique aussi la limite principale: Wasm ne peut pas actuellement accéder directement au DOM; l'accès aux Web APIs passe par des appels hôtes. Le standard W3C WebAssembly JavaScript Interface décrit aussi le modèle import/export et l'`importObject`.

Implication Wex:

- Wex ne doit pas promettre "zéro JS navigateur absolu" pour toute interaction DOM tant que les navigateurs imposent une frontière hôte.
- Wex peut garder "zéro JS applicatif/framework dans le core" et générer un binding hôte minimal, auditable, non applicatif.
- Chaque feature doit déclarer sa stratégie: `native_html`, `native_css`, `wasm`, `rust_runtime`, `wasm+web_api_binding`, `adapter`, `optional_javascript`, ou `rejected`.
- Les appels hôtes doivent être rares, batchés, typés, et visibles dans `report.json`.

Sources:

- https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/instantiateStreaming_static
- https://web.dev/articles/loading-wasm
- https://developer.mozilla.org/en-US/docs/WebAssembly/Guides/Concepts
- https://www.w3.org/TR/wasm-js-api-1/
- https://rustwasm.github.io/book/reference/code-size.html

---

## 2. Objectifs de performance Wex

### Objectif loading

Wex doit viser un chargement initial où le navigateur peut afficher du contenu utile sans attendre un runtime framework.

Contrat recommandé:

```json
{
  "performance": {
    "loading_goal": {
      "critical_html_discoverable": true,
      "critical_css_inline_or_first_request": true,
      "lcp_resource_discoverable_from_initial_html": true,
      "core_js_bytes": 0,
      "framework_runtime_js_bytes": 0,
      "wasm_blocks_first_render": false
    }
  }
}
```

Pour `ProductCard`, cela veut dire:

- titre, prix, image, catégorie et état du bouton sont dans le HTML initial;
- CSS scoped nécessaire au premier rendu est émis directement;
- Wasm sert seulement à l'action `onClick`;
- l'absence de JS core est prouvée par le rapport;
- l'image principale peut être marquée comme candidate LCP si le composant est au-dessus de la ligne de flottaison.

### Objectif runtime

Wex doit viser un runtime où les interactions font moins de travail que les frameworks qui réexécutent un rendu trop large.

Contrat recommandé:

```json
{
  "performance": {
    "runtime_goal": {
      "global_hydration": false,
      "static_nodes_rehydrated": false,
      "event_handlers_are_typed": true,
      "dom_patch_plan": "typed_minimal_patch",
      "host_boundary_calls": "bounded_and_reported",
      "long_task_budget_ms": 50,
      "inp_budget_ms": 200
    }
  }
}
```

Wex ne gagne pas automatiquement parce que Wasm existe. Il gagne si le compilateur réduit le volume de travail: moins de code au démarrage, moins de listeners, moins de diff runtime, moins de mutations DOM, moins de sérialisation entre Wasm et l'hôte.

---

## 3. Stratégie Loading

### Règle 1: HTML direct d'abord

Le `HtmlPlan` doit rester le premier outil de performance. Toute donnée visible au premier affichage doit être dans le HTML ou dans un attribut HTML standard, pas dans une string que le runtime reconstruit.

Décision:

```text
Visible at first render -> HtmlPlan
Visual styling needed for first render -> CssPlan.critical
Interaction after first render -> WasmPlan island
Non-critical enhancement -> lazy Wasm/capability module
```

### Règle 2: CSS critique petit, CSS non critique différable

Le `CssPlan` doit produire deux classes de sortie:

- `critical_css`: règles nécessaires au rendu initial et au LCP;
- `deferred_css`: règles de zones non visibles, media non applicable ou états avancés.

Pour le MVP, si on ne veut pas encore multiplier les fichiers, le rapport doit au moins distinguer ces tailles. Ensuite, `wexc build` pourra émettre:

```text
ProductCard.css
ProductCard.noncritical.css
```

Gate recommandé:

```text
critical_css_bytes <= 14_000
css_request_count_initial <= 1
unused_scoped_css_bytes == 0
```

Les valeurs sont des budgets MVP à ajuster après mesures réelles. L'idée n'est pas de figer 14 KB comme loi universelle; c'est un garde-fou pour empêcher Wex de recréer une dérive CSS.

### Règle 3: Wasm ne bloque pas le premier paint par défaut

Le Wasm doit être chargé selon le niveau d'interactivité:

| Niveau | Exemple | Loading |
|---|---|---|
| `static` | texte, image, prix | aucun Wasm |
| `interactive_noncritical` | bouton sous la fold, filtre secondaire | lazy après first paint |
| `interactive_critical` | bouton CTA au-dessus de la fold | preload/fetch tôt, mais sans bloquer HTML/CSS |
| `compute_critical` | calcul visuel nécessaire au rendu | Wasm peut devenir critique, doit être déclaré |

Le rapport doit dire explicitement:

```json
{
  "wasm_loading": {
    "blocks_first_render": false,
    "strategy": "defer_until_interactive_island_visible",
    "instantiate": "instantiateStreaming",
    "mime_required": "application/wasm"
  }
}
```

### Règle 4: streaming Wasm, fallback mesuré

Quand le serveur sert correctement `.wasm` en `application/wasm`, Wex doit utiliser `WebAssembly.instantiateStreaming(fetch(...), importObject)`. Si le MIME est absent ou si l'environnement bloque le streaming, Wex peut retomber sur `arrayBuffer + instantiate`, mais ce fallback doit être visible dans le rapport.

Important: ce fallback est une stratégie de chargement Wasm, pas une dépendance JS applicative. Le core reste sans runtime JS framework.

### Règle 5: découpage par route/îlot

Un seul gros `.wasm` global est dangereux pour le loading. Wex doit pouvoir générer:

```text
/assets/wex/runtime-core.wasm
/assets/wex/ProductCard.wasm
/assets/wex/CartDrawer.wasm
```

Règle MVP pragmatique:

- tant que le runtime est minuscule, un `.wasm` par composant est acceptable;
- quand plusieurs composants partagent du code, ajouter un `runtime-core.wasm` cachable;
- ne jamais charger un Wasm de route B pour afficher la route A.

---

## 4. Stratégie Runtime

### Règle 1: pas de Virtual DOM général au MVP

Un Virtual DOM général recrée une partie du coût que Wex veut éviter: allocation d'arbres, diff runtime, sérialisation d'état, et invalidation large. Le MVP doit générer un `PatchPlan` typé depuis `RenderIR/WexMIR`.

Exemple:

```text
button disabled depends on product.stock
text price depends on product.price
class opacity-50 depends on product.stock == 0
onClick calls cart.add(product.id)
```

devient:

```text
PatchPlan {
  watched_values: [product.stock, product.price],
  patches: [
    SetBoolAttr(node_12, "disabled", product.stock == 0),
    SetText(node_8, format_price(product.price)),
    ToggleClass(node_12, "opacity-50", product.stock == 0)
  ],
  handlers: [
    OnClick(node_12, ProductCard_onClick_n12)
  ]
}
```

Ce plan est plus limité qu'un framework général, mais c'est justement l'avantage MVP: Wex sait statiquement ce qui peut changer.

### Règle 2: handlers courts et effets séparés

Un handler Wex doit produire une mise à jour visible vite, puis reporter le travail non visible.

Pattern recommandé:

```text
onClick:
  1. validate event and component state
  2. update local visual state if needed
  3. schedule/dispatch effect
  4. return to host
```

Le compiler doit refuser ou signaler:

- boucle longue dans handler;
- parsing massif dans handler UI;
- requête réseau synchrone impossible;
- mutation DOM répétée non batchée;
- effet non visible bloquant le feedback visuel.

### Règle 3: batch DOM

Chaque appel Wasm -> host pour le DOM doit être coûteux conceptuellement, même si le coût exact varie selon navigateur et binding. Le bon modèle Wex est donc:

```text
Wasm computes patch list
-> one host call apply_patches(patch_buffer_handle)
-> host applies DOM writes in a grouped phase
```

Au lieu de:

```text
Wasm -> setAttribute
Wasm -> classList.add
Wasm -> textContent
Wasm -> removeAttribute
```

Cette règle protège aussi la performance quand les composants grossissent.

### Règle 4: lire puis écrire, jamais alterner

Le runtime DOM doit séparer:

```text
Measure phase: read layout/style if absolutely needed
Compute phase: pure Wasm/Rust
Mutate phase: apply DOM writes
```

Alterner lecture layout puis écriture DOM peut provoquer du layout thrashing. Wex doit rendre cette alternance impossible dans les primitives standard.

### Règle 5: listes `for` post-MVP avec keyed patch obligatoire

Le `for` a été placé post-ProductCard. Pour préserver la performance, sa première implémentation doit être keyed par défaut:

```wex
for item in products key item.id {
  ProductCard(product: item, cart: cart)
}
```

Règles:

- `key` requis pour liste dynamique;
- pas d'index implicite comme identité durable;
- patchs générés: insert, remove, move, update;
- budget sur nombre de nœuds touchés par update.

---

## 5. DOM et Mémoire

### Ownership DOM

Wex doit traiter le DOM comme une ressource externe détenue par le navigateur. Wasm ne stocke pas directement des références DOM arbitraires en mémoire linéaire. Il stocke des handles opaques validés par `BindingPlan`.

Modèle recommandé:

```text
RenderNodeId -> DomHandleId -> Host DOM node
```

Le runtime Rust/Wasm possède:

- l'état typé du composant;
- les handlers;
- les tables de dépendances;
- les patch buffers;
- les obligations de cleanup.

L'hôte possède:

- les vrais objets DOM;
- les listeners navigateur;
- les APIs Web;
- la résolution des handles.

### Table de mémoire Wex

Structure logique:

```text
ComponentInstance {
  component_id
  root_dom_handle
  props_snapshot
  state_slots
  handler_table
  dependency_table
  cleanup_list
}

PatchBuffer {
  patches: [PatchOp]
  string_table: [String]
  handle_refs: [DomHandleId]
}
```

Le `PatchBuffer` est la frontière principale. Il évite de sérialiser de grands objets JS et évite des centaines d'appels hôtes.

### Cleanup obligatoire

Chaque composant interactif doit déclarer son cleanup:

```json
{
  "cleanup": {
    "listeners": ["click:n12"],
    "dom_handles": ["n12", "n1"],
    "timers": [],
    "subscriptions": []
  }
}
```

Gate recommandé:

```text
interactive_component requires component.unmount binding
all listener.attach must have matching listener.detach
all external handles must be released on unmount
```

### Mémoire: règles Rust/Wasm

Le runtime Rust doit éviter les allocations invisibles dans les chemins chauds:

- préallouer les buffers de patch quand possible;
- réutiliser `String`/tables d'identifiants pour classes et attributs;
- préférer enums compactes pour `PatchOp`;
- ne pas sérialiser JSON pour les patchs internes;
- réserver JSON au rapport compiler, pas au runtime chaud.

---

## 6. Wasm, Rust et frontière hôte

### Génération Rust reste la bonne stratégie MVP

La décision AD-3 reste cohérente: `WasmPlan -> Rust runtime crate -> cargo wasm32-unknown-unknown -> .wasm`.

Raisons:

- Rust donne typage, ownership et modèle mémoire strict;
- l'outillage Wasm existe déjà;
- LTO, `opt-level`, `panic = "abort"` et `wasm-opt` sont exploitables;
- Wex peut construire les capacités manquantes en Rust sans intégrer JS dans le core.

### Profils de build recommandés

Pour le loading:

```toml
[profile.release]
lto = true
opt-level = "s"
codegen-units = 1
panic = "abort"
strip = true
```

Puis post-traitement:

```text
wasm-opt -Os
```

Pour le runtime CPU-heavy:

```toml
[profile.release]
lto = true
opt-level = 3
codegen-units = 1
panic = "abort"
strip = true
```

Puis benchmark:

```text
wasm-opt -O3
```

Décision: Wex doit supporter au moins deux profils:

- `--perf-profile loading`: taille et time-to-interactive priorisés;
- `--perf-profile runtime`: vitesse handler/compute priorisée.

Par défaut MVP recommandé: `loading`, parce que l'objectif premier déclaré est pages plus rapides et plus légères.

### Ce que Wex appelle "JS zéro"

Formulation précise à garder:

```text
Zéro JavaScript applicatif et zéro framework JS dans le core.
```

Formulation à éviter:

```text
Zéro octet de JavaScript possible dans tous les navigateurs pour toute interactivité DOM.
```

Raison: les navigateurs exposent les Web APIs via une frontière hôte. Tant que Wasm ne peut pas appeler le DOM directement partout, Wex doit assumer un binding minimal. Ce binding ne doit pas porter la logique applicative.

### Binding hôte minimal

Binding MVP:

```text
click.event
listener.attach
listener.detach
dom.handle
component.unmount
dom.apply_patch_batch
```

`dom.apply_patch_batch` est la prochaine extension à ajouter. Elle remplace les bindings DOM atomiques non scalables.

---

## 7. Budgets Compiler et Gates CI

### Budgets à ajouter dans `report.json`

Le rapport actuel mesure déjà `html_bytes`, `css_bytes`, `wasm_bytes`, `js_bytes`, hydratation et initial transfer. Il faut l'étendre en métriques actionnables:

```json
{
  "performance": {
    "initial_transfer": {
      "html_bytes": 258,
      "critical_css_bytes": 154,
      "deferred_css_bytes": 0,
      "wasm_bytes": 438,
      "js_bytes": 0,
      "compressed_estimate": {
        "brotli_bytes": null,
        "gzip_bytes": null,
        "measured": false
      }
    },
    "loading": {
      "lcp_candidate_node_id": 4,
      "lcp_resource_discoverable_from_html": true,
      "lcp_resource_fetchpriority": "high",
      "render_blocking_css_bytes": 154,
      "parser_blocking_script_bytes": 0,
      "wasm_blocks_first_render": false
    },
    "runtime": {
      "interactive_nodes": [12],
      "event_listener_count": 1,
      "host_boundary_call_sites": 1,
      "patch_ops_max_per_interaction": 3,
      "long_task_budget_ms": 50,
      "inp_budget_ms": 200
    },
    "memory": {
      "component_instances": 1,
      "dom_handles": 2,
      "listener_cleanup_complete": true,
      "patch_buffer_reused": true
    }
  }
}
```

### Gates CI recommandés

Gates bloquants:

```text
core.js_dependency == []
core.js_dependency_bytes == 0
uses_application_js == false
uses_js_framework_runtime == false
parser_blocking_script_bytes == 0
lcp_resource_discoverable_from_html == true
static_nodes_hydration == none
all_bindings_allowlisted == true
all_listener_attach_has_detach == true
wasm_blocks_first_render == false unless explicitly justified
```

Gates avec seuils MVP:

```text
initial_transfer_bytes <= user CLI budget
critical_css_bytes <= configurable budget
wasm_bytes <= configurable budget
event_listener_count <= configurable budget
host_boundary_call_sites <= configurable budget
patch_ops_max_per_interaction <= configurable budget
```

### CLI recommandé

```text
wexc build ProductCard.wex \
  --out dist \
  --max-initial-bytes 20_000 \
  --max-critical-css-bytes 14_000 \
  --max-wasm-bytes 50_000 \
  --max-host-boundary-calls 3 \
  --perf-profile loading
```

---

## 8. Benchmark à Automatiser

### Objectif du benchmark

Le benchmark ne doit pas prouver que Wex bat toujours tout. Il doit prouver que Wex bat les coûts que Wex promet de supprimer:

- pas d'hydratation globale;
- pas de framework runtime JS;
- ressources critiques découvrables dans HTML;
- Wasm petit et non bloquant;
- handlers et patchs bornés.

### Matrice de comparaison

| Cas | But | Pourquoi |
|---|---|---|
| HTML/CSS statique manuel | baseline absolue | Wex ne doit pas être beaucoup plus lourd qu'un fichier optimal |
| Wex ProductCard statique | overhead compiler | mesure le coût minimal Wex |
| Wex ProductCard interactif Wasm | MVP réel | mesure Wasm + bindings |
| JS minimal vanilla | adversaire sérieux | permet de ne pas se raconter d'histoire |
| React/Next hydraté | cible JS-heavy | montre le gain contre hydratation/framework |
| Svelte/compiled component | cible compilée moderne | comparaison plus juste |

### Métriques lab

Avec Playwright + Chrome trace:

```text
TTFB
FCP
LCP
CLS
INP synthétique
Total Blocking Time
Long tasks count
JS parse/compile/execute ms
Wasm download/compile/instantiate ms
DOM nodes count
Event listeners count
Initial requests count
Initial transfer bytes
```

### Métriques field simulées

Profils à tester:

```text
desktop fast CPU / fast network
mobile mid CPU / 4G
mobile low CPU / slow 4G
repeat visit warm cache
cold cache
```

### Scénarios

```text
S1: render ProductCard above fold
S2: click Add to cart immediately after first paint
S3: render 50 ProductCards
S4: update stock/price for 50 cards
S5: unmount/remount list
S6: route with zero interactivity
S7: route with one island below fold
```

### Success criteria MVP

Wex doit passer:

```text
core_js_bytes == 0
framework_js_bytes == 0
no hydration for static nodes
ProductCard interactive initial bytes <= configured budget
Wasm instantiate does not block first render
click feedback under INP budget in lab
no leaked listener after unmount test
```

Wex doit battre React/Next hydraté sur:

```text
initial JS bytes
script evaluation time
TBT
time until HTML content is visible
static node hydration work
```

Wex doit rester proche de HTML/CSS manuel sur:

```text
HTML bytes
CSS bytes
LCP
CLS
request count
```

Wex n'est pas obligé de battre vanilla JS minimal sur chaque micro-interaction. Ce serait une promesse fragile. Le vrai avantage produit est: garanties compiler + zéro framework runtime + sécurité + perf gates.

---

## 9. Décisions Recommandées

### Decision P-1: Performance contract dans le langage

Chaque composant Wex doit porter un contrat de performance implicite:

```text
static by default
interactive by declaration
Wasm by need
host binding by allowlist
JS optional only outside core
```

### Decision P-2: `PatchPlan` devient un artefact compiler

Ajouter un plan explicite entre `WexMIR` et `BindingPlan`:

```text
WexMIR -> PatchPlan -> BindingPlan + WasmPlan
```

`PatchPlan` doit contenir:

- dépendances de données;
- opérations DOM possibles;
- nombre maximal de patches par interaction;
- handles nécessaires;
- stratégie de batching;
- cleanup.

### Decision P-3: `dom.apply_patch_batch` comme binding standard

Wex doit ajouter un binding hôte unique pour appliquer plusieurs mutations DOM:

```text
dom.apply_patch_batch(buffer_ptr, buffer_len)
```

Les détails binaires peuvent évoluer, mais le principe doit être stable: un appel hôte par interaction visuelle normale.

### Decision P-4: CSS critique traçable

`CssPlan` doit distinguer:

```text
critical
deferred
conditional
tailwind_adapter
inline_style
```

Le rapport doit dire si une règle CSS bloque le rendu initial.

### Decision P-5: Wasm loading manifest

Ajouter:

```text
ProductCard.wexload.json
```

Contenu:

```json
{
  "wasm": "ProductCard.wasm",
  "loading": "defer_until_interactive",
  "instantiate": "instantiateStreaming",
  "mime": "application/wasm",
  "preload": false,
  "fallback": "array_buffer_instantiate",
  "blocks_first_render": false
}
```

Ce manifest sert aux bundlers, serveurs et tests.

### Decision P-6: Profils de performance

Ajouter:

```text
--perf-profile loading
--perf-profile runtime
--perf-profile balanced
```

Par défaut:

```text
loading
```

Réponse à la question "est-ce que ça ralentit le dev, le runtime ou le loading ?":

- `lto`, `codegen-units=1`, `wasm-opt` ralentissent surtout le build de release.
- `opt-level=s/z` peut parfois ralentir un peu le runtime, mais accélère souvent le loading par réduction de taille.
- `opt-level=3` peut accélérer le runtime mais grossir le Wasm, donc ralentir le loading.
- Wex doit laisser choisir par profil et mesurer, pas imposer un seul compromis.

---

## 10. Roadmap d'Epics

### Epic 12: Performance Report V2

But: rendre le loading et le runtime mesurables par le compiler.

Stories:

1. Ajouter `critical_css_bytes`, `deferred_css_bytes`, `parser_blocking_script_bytes`, `render_blocking_css_bytes`.
2. Ajouter `wasm_loading.blocks_first_render`, `instantiate_strategy`, `mime_required`.
3. Ajouter `runtime.event_listener_count`, `host_boundary_call_sites`, `patch_ops_max_per_interaction`.
4. Ajouter gates CLI pour `--max-critical-css-bytes`, `--max-wasm-bytes`, `--max-host-boundary-calls`.

### Epic 13: PatchPlan et DOM Batching

But: éviter que l'interactivité Wex devienne une suite d'appels DOM atomiques.

Stories:

1. Définir `PatchPlan`, `PatchOp`, `PatchBuffer`.
2. Générer patchs depuis `WexMIR`.
3. Ajouter `dom.apply_patch_batch`.
4. Vérifier cleanup attach/detach/handles.
5. Tester click, update, unmount.

### Epic 14: Wasm Loading Manifest

But: rendre la stratégie de chargement Wasm explicite et testable.

Stories:

1. Générer `.wexload.json`.
2. Déclarer `instantiateStreaming`.
3. Déclarer fallback `array_buffer_instantiate`.
4. Déclarer `blocks_first_render`.
5. Tester MIME `application/wasm` dans harness local.

### Epic 15: Benchmark Harness

But: prouver les gains et détecter les régressions.

Stories:

1. Ajouter fixtures Wex/vanilla/React/Svelte.
2. Ajouter Playwright trace.
3. Mesurer LCP/CLS/INP synthétique/TBT/requests/bytes.
4. Exporter `benchmark-report.json`.
5. Ajouter seuils CI non bloquants au départ, bloquants ensuite.

### Epic 16: CSS Critical Split

But: accélérer le rendu initial.

Stories:

1. Marquer règles CSS critiques dans `CssPlan`.
2. Émettre CSS critique séparé.
3. Émettre CSS différé.
4. Relier les classes Tailwind au split critique/différé.
5. Reporter CSS inutilisé.

---

## 11. Risques et Pièges à Éviter

### Piège 1: croire que Wasm suffit

Wasm ne garantit pas une UI plus rapide si chaque interaction traverse la frontière hôte plusieurs fois et déclenche de grosses mutations DOM. Le gain vient du plan compilé et de la réduction du travail, pas du format `.wasm` seul.

### Piège 2: remplacer 600 KB JS par 900 KB Wasm

Wex doit rester plus léger au loading. Si le runtime Rust grossit, il faut le découper, le partager, ou retarder son chargement.

### Piège 3: cacher du JS dans les bindings

Un binding hôte ne doit pas devenir un runtime applicatif déguisé. Il doit rester générique, petit, allowlisté, auditable.

### Piège 4: mesurer seulement les bytes bruts

Les bytes bruts sont utiles mais insuffisants. Il faut mesurer:

- bytes compressés;
- parse/compile/instantiate;
- main-thread blocking;
- time to first interaction;
- mémoire après unmount.

### Piège 5: trop optimiser avant les mesures

Wex doit ajouter les hooks de mesure avant d'ajouter trop d'optimisations. Sinon le projet risque de complexifier le compiler sans savoir quels choix améliorent vraiment loading/runtime.

---

## 12. Sources

- web.dev, Core Web Vitals thresholds: https://web.dev/articles/vitals
- web.dev, Optimize Interaction to Next Paint: https://web.dev/articles/optimize-inp
- web.dev, Optimize long tasks: https://web.dev/articles/optimize-long-tasks
- web.dev, Optimize Largest Contentful Paint: https://web.dev/articles/optimize-lcp
- web.dev, Critical rendering path: https://web.dev/learn/performance/understanding-the-critical-path
- web.dev, Optimize resource loading: https://web.dev/learn/performance/optimize-resource-loading
- web.dev, Fetch Priority API: https://web.dev/articles/fetch-priority
- web.dev, Rendering on the Web: https://web.dev/articles/rendering-on-the-web
- web.dev, Loading WebAssembly modules efficiently: https://web.dev/articles/loading-wasm
- MDN, WebAssembly.instantiateStreaming: https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/instantiateStreaming_static
- MDN, WebAssembly concepts and DOM limitation: https://developer.mozilla.org/en-US/docs/WebAssembly/Guides/Concepts
- W3C, WebAssembly JavaScript Interface: https://www.w3.org/TR/wasm-js-api-1/
- Rust and WebAssembly Book, Shrinking `.wasm` Code Size: https://rustwasm.github.io/book/reference/code-size.html
- HTTP Archive Web Almanac 2025, Page Weight: https://almanac.httparchive.org/en/2025/page-weight
- HTTP Archive Web Almanac 2025, Performance: https://almanac.httparchive.org/en/2025/performance

---

## Final Recommendation

Wex doit viser cette phrase opérationnelle:

```text
Wex est plus rapide parce qu'il livre le HTML/CSS critique directement,
ne charge aucun runtime JS framework, n'hydrate pas les nœuds statiques,
charge Wasm uniquement pour les îlots interactifs nécessaires,
et applique des patchs DOM typés, batchés et mesurés.
```

La prochaine priorité n'est donc pas une nouvelle syntaxe visible. La priorité est `Performance Report V2 + PatchPlan + Wasm Loading Manifest + Benchmark Harness`. Ces quatre blocs transforment la promesse "plus rapide et plus léger" en contrat vérifiable.

