---
title: "PRD Wex"
status: final
created: 2026-08-05
updated: 2026-08-05
---

# PRD: Wex v1 Component Rendering

## 0. Document Purpose

Ce PRD définit le premier vertical slice de Wex: le rendu de composants. Il s’adresse aux workflows PRD, architecture, epics/stories et implémentation. Il s’appuie sur le brief produit Wex, la SPEC Wex et les companions du dossier `spec-wex`; il ne remplace pas ces contrats.

## 1. Vision

Wex est un langage frontend Wasm-first pour produire des pages web plus rapides, plus légères et plus sûres que les implémentations JavaScript-heavy actuelles. Son core ne dépend pas de JavaScript: HTML et CSS sont émis directement, et l’interactivité passe par Wasm/Rust quand elle est nécessaire.

Le premier objectif n’est pas de couvrir tout le frontend. Le premier objectif est de prouver qu’un composant réaliste peut être écrit avec une syntaxe Wex claire, vérifié statiquement, compilé en HTML/CSS direct, et accompagné d’un rapport démontrant sécurité, accessibilité, performance et `js_dependency: []` pour le chemin core.

Le composant de preuve est `ProductCard`, car il force les problèmes réels du rendu de composants: props typées, image, texte, description optionnelle, bouton conditionnel, event handler, accessibilité, CSS scoped, compatibilité Tailwind, séparation statique/interactif.

## 2. Target User

### 2.1 Jobs To Be Done

- En tant que développeur frontend, je veux écrire des composants avec l’ergonomie du web moderne sans hériter des erreurs silencieuses de JavaScript/JSX.
- En tant que builder de langage/outillage, je veux un vertical slice petit mais complet pour valider la grammaire, l’AST, les checks et les sorties compiler.
- En tant qu’utilisateur d’agents IA, je veux une cible de génération contrainte où le compilateur refuse les composants plausibles mais dangereux.

### 2.2 Non-Users v1

- Développeurs cherchant un framework complet avec routing, forms, data loading et SSR dès v1.
- Équipes voulant uniquement une nouvelle surcouche React.
- Auteurs d’extensions communautaires JS non sandboxées.

### 2.3 Key User Journeys

- **UJ-1. Jojokes compile le premier ProductCard Wex.**
  - **Persona + contexte:** Jojokes construit le premier prototype du langage Wex.
  - **Entry state:** Un fichier Wex contient les types `Product`, `CartActions` et le composant `ProductCard`.
  - **Path:** Il lance le compiler, lit les diagnostics, corrige les erreurs éventuelles, puis relance.
  - **Climax:** Le compiler produit HTML, CSS, `.wasm` réel et rapport `js_dependency: []`.
  - **Resolution:** Le vertical slice est prêt pour architecture et stories.
  - **Edge case:** Si `href` peut devenir `javascript:`, le compiler bloque la sortie et explique la correction.

- **UJ-2. Un agent IA génère un composant invalide et Wex le refuse.**
  - **Persona + contexte:** Un agent génère une variante de `ProductCard`.
  - **Entry state:** Le composant semble correct visuellement mais contient un handler non typé, une image sans `alt`, ou un accès `Option` direct.
  - **Path:** Le compiler analyse le fichier, produit des erreurs structurées, et donne des hints correctifs.
  - **Climax:** L’erreur est détectée avant le navigateur.
  - **Resolution:** L’agent ou l’humain corrige sans deviner le problème runtime.

## 3. Glossary

- **Wex** — Langage frontend Wasm-first dont le core ne dépend pas de JavaScript.
- **Core Wex** — Langage, compiler, runtime standard et primitives UI standard. Le core vise `js_dependency: []`.
- **Component Rendering** — Premier vertical slice: parser, vérifier et compiler un composant Wex en HTML/CSS direct avec interactivité Wasm si nécessaire.
- **ProductCard** — Composant démo officiel du MVP.
- **View** — Bloc Wex qui décrit la structure HTML et le rendu conditionnel.
- **Style Scoped** — Bloc CSS attaché au composant, vérifiable par le compiler.
- **Wasm/Rust Runtime** — Runtime standard ciblé pour l’interactivité et les capacités manquantes côté Wasm.
- **Web API Binding** — Liaison minimale générée quand le navigateur impose un point d’entrée Web API.
- **JS Dependency** — Dépendance JavaScript requise par le chemin core; l’objectif du MVP est `[]`.

## 4. Features

### 4.1 Parser de composants Wex

**Description:** Le parser accepte le sous-ensemble de langage nécessaire à `ProductCard`: types, `client component`, `view`, `style scoped`, expressions de base, `Option`, `match`, `if/else`, classes conditionnelles, handlers, et compatibilité Tailwind. Réalise UJ-1.

**Functional Requirements:**

#### FR-1: Parser les déclarations de types

Le système peut parser des déclarations `type` avec champs nommés et types de base ou types domaine.

**Conséquences testables:**
- `type Product = { id: ProductId name: String }` est accepté.
- Un champ sans nom, sans type ou avec accolade non fermée produit un diagnostic structuré.

#### FR-2: Parser un `client component`

Le système peut parser un composant client avec paramètres typés, bloc `view` et bloc `style scoped`.

**Conséquences testables:**
- `client component ProductCard(product: Product, cart: CartActions)` est accepté.
- Un composant sans `view` produit une erreur explicite.

#### FR-3: Parser les nœuds `view`

Le système peut parser les appels d’éléments, attributs, children, `text()`, `fragment`, `if/else`, `match`, classes avec `when`, et handlers.

**Conséquences testables:**
- `button(disabled: product.stock == 0) { text("Ajouter") }` est accepté.
- Un arbre d’éléments mal fermé est rejeté avec localisation.

#### FR-4: Parser `style scoped`

Le système peut parser des règles CSS scoped avec identifiants de classes, déclarations CSS, pseudo-sélecteurs, media queries et `token()`.

**Conséquences testables:**
- `buyButton:disabled { opacity: .5 }` est accepté.
- Une déclaration CSS sans valeur est rejetée.

### 4.2 Type checking et effets

**Description:** Le compiler vérifie les types, l’absence explicite, les erreurs, les handlers, les effets et les frontières client/server. Réalise UJ-1 et UJ-2.

**Functional Requirements:**

#### FR-5: Vérifier les props et accès champs

Le système peut valider que les props passées à un composant existent et que les accès champs correspondent au type déclaré.

**Conséquences testables:**
- `product.name` est accepté si `Product.name: String`.
- `product.unknown` est rejeté.

#### FR-6: Forcer `Option` dans le rendu

Le système peut empêcher l’accès direct à une valeur `Option<T>` sans `match`, `if is Some`, ou équivalent explicite.

**Conséquences testables:**
- `product.description` dans un `match` est accepté.
- `product.description.length` hors unwrap explicite est rejeté.

#### FR-7: Vérifier les attributs HTML typés

Le système peut vérifier les types d’attributs HTML courants.

**Conséquences testables:**
- `disabled: product.stock == 0` est accepté.
- `disabled: "false"` est rejeté.

#### FR-8: Vérifier les event handlers

Le système peut vérifier qu’un event attribute reçoit un handler compatible.

**Conséquences testables:**
- `onClick: event => cart.add(product.id)` est accepté si `cart.add` est déclaré.
- `onClick: cart.add(product.id)` est rejeté si l’expression exécute l’action pendant le render.

#### FR-9: Vérifier les effets

Le système peut vérifier que les effets utilisés par render, computed values et handlers sont déclarés et autorisés dans la zone runtime.

**Conséquences testables:**
- `CartActions.add: function(ProductId): Unit uses storage` est accepté côté client.
- Un effet `secret` ou `database` dans `client component` est rejeté.

### 4.3 Sécurité et accessibilité compile-time

**Description:** Le compiler bloque les sorties dangereuses avant émission HTML/CSS/Wasm. La sécurité prime sur l’ergonomie. Réalise UJ-2.

**Functional Requirements:**

#### FR-10: Bloquer HTML brut unsafe

Le système peut rejeter tout HTML brut qui n’est pas déclaré via `unsafe html` et type trusted/sanitized.

**Conséquences testables:**
- `unsafe html TrustedMarketingSnippet = sanitize(rawCmsHtml)` est accepté.
- Une insertion brute non typée est rejetée.

#### FR-11: Bloquer URLs dangereuses

Le système peut rejeter un `href` ou `src` qui peut devenir une URL dangereuse.

**Conséquences testables:**
- `href: "/products/{product.slug}"` est accepté si `slug` est typé.
- Une valeur pouvant produire `javascript:` est rejetée.

#### FR-12: Vérifier l’accessibilité minimale

Le système peut rejeter les images sans `alt` et les contrôles interactifs sans nom accessible.

**Conséquences testables:**
- `img(..., alt: "Photo de {product.name}")` est accepté.
- Un bouton icon-only sans `aria-label` est rejeté.

#### FR-13: Bloquer CSS inline unsafe

Le système peut rejeter les valeurs de style inline susceptibles d’injecter des tokens CSS unsafe.

**Conséquences testables:**
- `style: { display: flex }` est accepté.
- Une valeur style interpolée non validée depuis contenu utilisateur est rejetée.

### 4.4 Émission HTML/CSS directe

**Description:** Le compiler émet la structure statique en HTML direct et les styles en CSS direct sans hydratation inutile. Réalise UJ-1.

**Functional Requirements:**

#### FR-14: Émettre HTML statique

Le système peut émettre un fragment HTML pour les parties non interactives de `ProductCard`.

**Conséquences testables:**
- Le titre, catégorie, image et prix apparaissent dans le HTML émis.
- Les nœuds non interactifs sont marqués `hydration: none` dans le rapport.

#### FR-15: Émettre CSS scoped

Le système peut émettre CSS depuis `style scoped` sans dépendre d’un runtime JavaScript.

**Conséquences testables:**
- Les règles `productCard`, `productImage`, `buyButton:disabled` sont présentes dans la sortie CSS.
- Une classe référencée dans `view` mais absente du CSS scoped est signalée, sauf si elle vient de `tw()`.

#### FR-16: Supporter Tailwind-compatible classes

Le système peut accepter `tw()` et `tw([... when condition])` dans le rendu.

**Conséquences testables:**
- Les classes Tailwind statiques sont conservées dans la sortie.
- Les classes conditionnelles Tailwind sont associées à la condition correspondante.

### 4.5 Interactivité Wasm/Rust

**Description:** Le compiler isole l’interactivité de `ProductCard` dans une sortie `.wasm` réelle, avec Web API binding minimal si nécessaire. Réalise UJ-1.

**Functional Requirements:**

#### FR-17: Séparer statique et interactif

Le système peut distinguer les nœuds statiques des nœuds qui nécessitent un comportement runtime.

**Conséquences testables:**
- Le bouton `onClick` est marqué interactif.
- Les nœuds texte statiques ne déclenchent pas d’hydratation.

#### FR-18: Émettre l’event handler en Wasm/Rust

Le système peut produire une sortie `.wasm` réelle pour le handler `cart.add(product.id)`.

**Conséquences testables:**
- Le rapport liste `event.handler` sous `wasm` ou `rust_runtime`.
- Le rapport ne liste aucune dépendance JS applicative pour le handler.

#### FR-19: Générer uniquement les Web API bindings nécessaires

Le système peut produire une liaison Web API minimale pour l’événement click si le navigateur l’impose.

**Conséquences testables:**
- `click.event` apparaît sous `web_api_binding` si nécessaire.
- Le binding est visible dans le rapport de compatibilité.

### 4.6 Diagnostics et rapports

**Description:** Le compiler produit des diagnostics structurés et des rapports utilisables par humains et agents IA. Réalise UJ-1 et UJ-2.

**Functional Requirements:**

#### FR-20: Produire des diagnostics structurés

Le système peut produire chaque erreur avec code, message, localisation, contrat violé, cause et suggestion de correction.

**Conséquences testables:**
- Une erreur `disabled: "false"` indique type attendu `Bool`, type reçu `String`, emplacement, et correction.
- Une erreur d’accessibilité indique l’élément concerné et le nom accessible manquant.

#### FR-21: Produire un rapport de compilation

Le système peut produire un rapport couvrant outputs, sécurité, accessibilité, performance, compatibilité et dépendance JS.

**Conséquences testables:**
- Le rapport contient `html`, `css` et `.wasm`.
- Le rapport contient `js_dependency: []` pour le chemin core.

## 5. Cross-Cutting NFRs

- **Security:** Les checks de sécurité sont bloquants; aucune sortie HTML/CSS/Wasm ne doit être émise pour un composant contenant une violation critique.
- **Performance:** Le compiler doit mesurer ou estimer le poids initial, la taille CSS, la taille Wasm, l’hydratation et la dépendance JS.
- **Accessibility:** Les erreurs d’accessibilité minimales du composant sont traitées comme erreurs compile-time pour le MVP.
- **Zero core JS:** Le chemin core doit produire `js_dependency: []`; JavaScript est seulement une cible optionnelle ou une extension hors core déclarée.
- **AI-readability:** Les diagnostics doivent être suffisamment structurés pour être consommés par un agent IA.
- **Browser baseline MVP:** Wex v1 cible Chrome/Edge/Firefox >=120, Safari >=17, iOS Safari >=17 et Chrome Android >=120.
- **Browser baseline post-MVP:** La compatibilité large visée ensuite est Chrome/Edge/Firefox >=100, Safari >=15 et iOS Safari >=15.
- **Inline style canonical syntax:** Wex v1 utilise `style: { ... }` comme syntaxe canonique; `style(...)` est seulement un sucre post-MVP potentiel.

## 6. Non-Goals

- Wex v1 ne couvre pas le routing complet.
- Wex v1 ne couvre pas les formulaires complets comme primitive de langage.
- Wex v1 ne couvre pas le chargement de données serveur.
- Wex v1 ne couvre pas le package manager.
- Wex v1 ne couvre pas les DevTools navigateur.
- Wex v1 ne garantit pas une intégration Tailwind complète; seulement compatibilité syntaxique et pass-through/checking minimal.
- Wex v1 ne couvre pas le state management cross-component.
- Wex v1 ne couvre pas le pipeline SSR/SSG complet.

## 7. MVP Scope

### 7.1 In Scope

- Parser pour `ProductCard`.
- Type checker minimal pour props, attributs, `Option`, handlers et effets.
- Security checker prioritaire.
- Accessibility checker minimal.
- Émission HTML directe.
- Émission CSS scoped directe.
- Séparation statique/interactif.
- Sortie `.wasm` réelle pour l’interactivité.
- Rapport de compilation complet.
- Baseline navigateur MVP: Chrome/Edge/Firefox >=120, Safari/iOS Safari >=17, Chrome Android >=120.
- Syntaxe inline style MVP: `style: { ... }`.

### 7.2 Out of Scope for MVP

- Multi-page app.
- Routing.
- Forms.
- Data fetching serveur.
- Optimiseur Wasm avancé.
- Runtime DOM complet.
- Extension ecosystem.
- Compatibilité large Option D; elle est différée après le MVP.
- Sucre syntaxique `style(...)`; il est différé après le MVP.

## 8. Success Metrics

**Primary**

- **SM-1:** ProductCard compile de bout en bout avec HTML, CSS, `.wasm` réel et rapport `js_dependency: []`. Valide FR-1 à FR-21.
- **SM-2:** Les 10 cas d’erreurs JS/TS identifiés dans `component-rendering-cases.md` sont rejetés ou corrigés par le modèle Wex. Valide FR-5 à FR-13 et FR-20.
- **SM-3:** Les nœuds statiques du composant sont émis sans hydratation. Valide FR-14 et FR-17.

**Secondary**

- **SM-4:** Les diagnostics sont lisibles par humain et structurés pour agent IA. Valide FR-20.
- **SM-5:** Le rapport identifie chaque dépendance Wasm, Rust runtime, Web API binding et JS optional target. Valide FR-21.

**Counter-metrics**

- **SM-C1:** Ne pas optimiser pour couvrir plus de syntaxe au détriment de la sécurité du vertical slice.
- **SM-C2:** Ne pas optimiser pour une sortie JavaScript rapide si elle introduit une dépendance JS core.

## 10. Assumptions Index

- [ASSUMPTION] Wex v1 cible le navigateur web, pas mobile natif ni desktop.
- [ASSUMPTION] `ProductCard` reste le composant démo officiel.
