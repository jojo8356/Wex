---
stepsCompleted:
  - step-01-validate-prerequisites
  - step-02-design-epics
  - step-03-create-stories
  - step-04-final-validation
inputDocuments:
  - _bmad-output/planning-artifacts/prds/prd-Wex-2026-08-05/prd.md
  - _bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md
extractionStatus: confirmed
epicStructureStatus: approved
storiesStatus: generated
validationStatus: passed
---

# Wex - Epic Breakdown

## Overview

This document provides the complete epic and story breakdown for Wex, decomposing the requirements from the PRD and Architecture requirements into implementable stories.

## Requirements Inventory

### Functional Requirements

FR1: Parser les déclarations `type` avec champs stricts `field: Type`, types de base et types domaine.

FR2: Parser un `client component` avec paramètres typés, bloc `view` obligatoire et bloc `style scoped` optionnel.

FR3: Parser les nœuds `view`: appels d'éléments, attributs, children, `text()`, `fragment`, `if/else`, `match`, classes conditionnelles et handlers.

FR4: Parser `style scoped` avec identifiants de classes, déclarations CSS, pseudo-sélecteurs, media queries et `token()`.

FR5: Vérifier les props et accès champs contre les types déclarés.

FR6: Forcer l'ouverture explicite de `Option<T>` avant usage dans le rendu.

FR7: Vérifier les attributs HTML typés, notamment les booléens comme `disabled`.

FR8: Vérifier que les event handlers sont des lambdas compatibles et rejeter les actions exécutées pendant le render.

FR9: Vérifier les effets déclarés et autorisés dans les zones runtime, notamment côté `client component`.

FR10: Bloquer le HTML brut non déclaré comme `unsafe html` avec type trusted/sanitized.

FR11: Bloquer les URLs dangereuses dans `href` et `src`, notamment `javascript:`.

FR12: Vérifier l'accessibilité minimale: `img alt` et nom accessible des contrôles interactifs.

FR13: Bloquer les styles inline susceptibles d'injecter des tokens CSS unsafe.

FR14: Émettre HTML statique direct pour les parties non interactives de `ProductCard`.

FR15: Émettre CSS scoped direct depuis `style scoped` sans runtime JavaScript.

FR16: Supporter les classes Tailwind-compatible via `tw()` et `tw([... when condition])`.

FR17: Séparer les nœuds statiques des nœuds interactifs.

FR18: Émettre l'event handler `cart.add(product.id)` en `.wasm` réel via Rust/Wasm runtime.

FR19: Générer uniquement les Web API bindings nécessaires, visibles dans le rapport.

FR20: Produire des diagnostics structurés avec code, message, localisation, contrat violé, cause et suggestion.

FR21: Produire un rapport couvrant outputs, sécurité, accessibilité, performance, compatibilité et dépendance JS.

### NonFunctional Requirements

NFR1: Les checks de sécurité sont bloquants; aucune sortie HTML/CSS/Wasm valide ne doit accompagner une violation critique.

NFR2: Le compiler doit mesurer ou estimer le poids initial, la taille CSS, la taille Wasm, l'hydratation et la dépendance JS.

NFR3: Les erreurs d'accessibilité minimales du composant sont des erreurs compile-time dans le MVP.

NFR4: Le chemin core doit produire `js_dependency: []`; JavaScript est seulement une cible optionnelle ou une extension hors core déclarée.

NFR5: Les diagnostics doivent être structurés pour être consommables par des agents IA.

NFR6: Le baseline navigateur MVP est Chrome/Edge/Firefox >=120, Safari/iOS Safari >=17 et Chrome Android >=120.

NFR7: La compatibilité post-MVP visée est Chrome/Edge/Firefox >=100, Safari >=15 et iOS Safari >=15.

NFR8: La syntaxe inline style canonique MVP est `style: { ... }`; `style(...)` est différé post-MVP.

NFR9: Le MVP doit produire un `.wasm` réel pour l'interactivité, pas seulement un plan runtime.

NFR10: La compatibilité HTML/CSS doit être fondée sur tables versionnées et validation dédiée, pas sur parsing de strings.

### Additional Requirements

- Le pipeline compiler est `source -> tokens -> AST -> typed AST -> checked IR -> RenderIR -> HtmlPlan/CssPlan/WasmPlan/ReportPlan -> outputs`.
- Les emitters ne consomment jamais l'AST brut ni des raw source strings.
- Le parser Wex est écrit à la main en Rust avec séparation lexer/parser/semantic/lowering.
- HTML/CSS sont validés contre `html_semantics` et `css_semantics`, alignés WHATWG HTML et W3C CSS Syntax.
- Le workspace Rust MVP contient `wexc`, `wex_compiler`, `wex_runtime_wasm` et `wex_test_support`.
- Les modules internes requis sont `syntax`, `ast`, `types`, `check`, `html_semantics`, `css_semantics`, `tailwind_adapter`, `ir`, `lower`, `emit_html`, `emit_css`, `emit_wasm` et `report`.
- `RenderIR` doit contenir `NodeId`, `SourceSpan`, classification `Static | Dynamic | Interactive`, attributs typés, preuves sécurité/a11y, classes/styles normalisés et handlers explicites.
- Les handlers sont représentés par `HandlerBinding`, jamais comme strings exécutables.
- `WasmPlan` génère une crate runtime Rust compilée via `cargo build --target wasm32-unknown-unknown`.
- `report.json` est versionné `wex.report.v1`, machine-readable et traçable vers les `RenderIR NodeId`.
- La CI doit échouer sur JS core non nul, sécurité/a11y failed, `.wasm` manquant ou binding Web API non approuvé.
- Les Web API bindings MVP autorisés sont `click.event`, `listener.attach`, `listener.detach`, `dom.handle` et `component.unmount`.
- Les mutations DOM MVP sont event-driven et détenues par le runtime Rust/Wasm; HTML statique n'est pas réhydraté par défaut.
- Chaque feature déclare une stratégie: `native_html`, `native_css`, `wasm`, `rust_runtime`, `wasm+web_api_binding`, `adapter`, `optional_javascript` ou `rejected`.
- Une feature core MVP ne peut pas exiger `optional_javascript`.
- Les tables de compatibilité sont maintenues en JSON généré et maps Rust statiques.
- `for` list rendering est hors `ProductCard` MVP et devient la première extension de rendu post-ProductCard.

### UX Design Requirements

No dedicated UX design contract was found in `planning-artifacts`; no UX-DR entries are extracted for this step.

### FR Coverage Map

FR1: Epic 1 - Parser les déclarations `type`.

FR2: Epic 1 - Parser un `client component`.

FR3: Epic 1 - Parser les nœuds `view`.

FR4: Epic 1 - Parser `style scoped`.

FR5: Epic 2 - Vérifier props et accès champs.

FR6: Epic 2 - Forcer l'ouverture explicite de `Option<T>`.

FR7: Epic 2 - Vérifier les attributs HTML typés.

FR8: Epic 2 - Vérifier les event handlers.

FR9: Epic 2 - Vérifier les effets.

FR10: Epic 2 - Bloquer HTML brut unsafe.

FR11: Epic 2 - Bloquer URLs dangereuses.

FR12: Epic 2 - Vérifier l'accessibilité minimale.

FR13: Epic 2 - Bloquer CSS inline unsafe.

FR14: Epic 3 - Émettre HTML statique direct.

FR15: Epic 3 - Émettre CSS scoped direct.

FR16: Epic 3 - Supporter Tailwind-compatible classes.

FR17: Epic 3 - Séparer statique et interactif.

FR18: Epic 4 - Émettre l'event handler en `.wasm` réel.

FR19: Epic 4 - Générer les Web API bindings nécessaires.

FR20: Epics 1-2 - Produire diagnostics structurés depuis parsing et checks.

FR21: Epic 4 - Produire le rapport de compilation.

## Epic List

### Epic 1: Écrire et parser le premier composant Wex

Un développeur peut écrire `ProductCard.wex`, lancer `wexc`, et obtenir un AST/diagnostic fiable pour la syntaxe MVP.

**FRs covered:** FR1, FR2, FR3, FR4, FR20

### Epic 2: Refuser les composants dangereux ou ambigus

Un humain ou un agent IA reçoit des erreurs structurées quand le composant viole types, effets, sécurité ou accessibilité.

**FRs covered:** FR5, FR6, FR7, FR8, FR9, FR10, FR11, FR12, FR13, FR20

### Epic 3: Générer le web statique rapide et léger

Un `ProductCard` valide produit du HTML direct, du CSS scoped direct, une compatibilité Tailwind minimale, et une séparation statique/interactif.

**FRs covered:** FR14, FR15, FR16, FR17

### Epic 4: Produire l'interactivité Wasm et la preuve zéro JS core

Le bouton interactif sort en `.wasm` réel, les Web API bindings nécessaires sont allowlistés, et `report.json` prouve `js_dependency: []`.

**FRs covered:** FR18, FR19, FR21

## Epic 1: Écrire et parser le premier composant Wex

Un développeur peut écrire `ProductCard.wex`, lancer `wexc`, et obtenir un AST/diagnostic fiable pour la syntaxe MVP.

### Story 1.1: Compiler CLI minimal et pipeline source vers tokens

**Requirements:** FR20, NFR5, AD-1, AD-5, AD-8, AD-9

As a développeur Wex,
I want lancer `wexc` sur un fichier `.wex`,
So that je puisse obtenir une première sortie structurée ou des diagnostics avant d'implémenter les phases aval.

**Acceptance Criteria:**

**Given** le dépôt Wex ne contient pas encore le workspace Rust MVP
**When** Story 1.1 est implémentée
**Then** le workspace contient `crates/wexc`, `crates/wex_compiler`, `crates/wex_runtime_wasm` et `crates/wex_test_support`
**And** `cargo check` passe sur le squelette minimal

**Given** un fichier `ProductCard.wex` valide existe
**When** je lance `wexc ProductCard.wex`
**Then** le compilateur lit le fichier et produit une représentation de tokens avec spans stables
**And** une erreur de fichier manquant produit un diagnostic structuré avec code, message et emplacement quand disponible

**Given** un fichier contient un caractère ou token non reconnu
**When** je lance `wexc`
**Then** le lexer rejette l'entrée avec un diagnostic structuré
**And** aucune phase parser/lowering/emitter n'est exécutée

### Story 1.2: Parser les types stricts et le shell `client component`

**Requirements:** FR1, FR2, FR20, AD-4, AD-22, AD-24, AD-31

As a développeur Wex,
I want parser les types et la déclaration `client component`,
So that `ProductCard` ait une structure syntaxique fiable avant les checks.

**Acceptance Criteria:**

**Given** un fichier contient `type Product = { id: ProductId name: String }`
**When** le parser lit la déclaration
**Then** il rejette le champ sans `:` avec un diagnostic indiquant la syntaxe attendue `field: Type`
**And** aucune AST typée n'est produite pour cette déclaration invalide

**Given** un fichier contient `type Product = { id: ProductId name: String }` corrigé en champs stricts
**When** le parser lit le fichier
**Then** il produit des nœuds `TypeDecl` avec noms de champs, types et spans
**And** il accepte `client component ProductCard(product: Product, cart: CartActions) { ... }`

**Given** un composant client n'a pas de bloc `view`
**When** le parser termine le `ComponentBody`
**Then** il produit un diagnostic explicite indiquant que `view` est obligatoire

### Story 1.3: Parser le bloc `view` avec éléments, attributs et conditions

**Requirements:** FR3, FR20, AD-4, AD-16, AD-22, AD-23, AD-24

As a développeur Wex,
I want écrire la structure HTML-like de `ProductCard` dans `view`,
So that le compilateur voie les éléments, attributs et branches sans JSX ni HTML brut.

**Acceptance Criteria:**

**Given** `view` contient `article(...) { ... }`, `img(...)`, `div(...)`, `button(...)`
**When** le parser analyse le bloc
**Then** il produit des `ElementNode` avec tag, attributs nommés, children et spans
**And** les attributs `data-*`, `aria-*`, `class`, `disabled`, `href`, `src`, `alt` sont conservés comme attributs nommés

**Given** `view` contient `if/else`, `match product.description`, `Some(description)` et `None`
**When** le parser analyse le bloc
**Then** il produit des `IfNode` et `MatchNode` distincts
**And** chaque branche conserve ses children et spans

**Given** un arbre d'éléments est mal fermé ou contient une accolade manquante
**When** le parser analyse le bloc
**Then** il produit un diagnostic localisé et récupère assez pour signaler les erreurs suivantes pertinentes

### Story 1.4: Parser `style scoped`, inline style et Tailwind MVP

**Requirements:** FR4, FR16, FR20, NFR8, AD-4, AD-7, AD-17, AD-25

As a développeur Wex,
I want colocater CSS scoped, inline style et classes Tailwind dans le composant,
So that le compilateur puisse les valider avant génération CSS.

**Acceptance Criteria:**

**Given** `style scoped` contient des règles `productCard`, `buyButton:disabled` et `@media`
**When** le parser analyse le style
**Then** il produit des `StyleRule`, `StyleDeclaration` et `MediaRule`
**And** chaque déclaration conserve propriété, valeur, span et origine

**Given** un élément contient `style: { display: flex; gap: token(space.2); }`
**When** le parser analyse les attributs
**Then** il produit un `InlineStyleBlock`
**And** `style(...)` est rejeté avec un diagnostic indiquant que cette syntaxe est post-MVP

**Given** un élément contient `class: tw([ "grid gap-3" "opacity-50" when product.stock == 0 ])`
**When** le parser analyse la classe
**Then** il produit une structure Tailwind avec classes statiques et conditions associées

## Epic 2: Refuser les composants dangereux ou ambigus

Un humain ou un agent IA reçoit des erreurs structurées quand le composant viole types, effets, sécurité ou accessibilité.

### Story 2.1: Résoudre noms, props et accès champs

**Requirements:** FR5, FR20, AD-5, AD-9, AD-10

As a développeur Wex,
I want vérifier les props et accès champs de `ProductCard`,
So that les erreurs de nom ou de type soient détectées avant le navigateur.

**Acceptance Criteria:**

**Given** `Product` déclare `name: String`
**When** le checker analyse `product.name`
**Then** l'accès est accepté avec type `String`
**And** le `CheckedExpr` conserve le type et le span source

**Given** le code référence `product.unknown`
**When** le checker résout l'accès champ
**Then** il produit un diagnostic structuré indiquant le type `Product`, le champ manquant et une suggestion si possible

**Given** un composant reçoit une prop non déclarée ou de type incompatible
**When** le checker analyse les paramètres
**Then** la compilation échoue avant `RenderIR`

### Story 2.2: Vérifier `Option<T>` et conditions typées

**Requirements:** FR6, FR20, AD-16, AD-24

As a développeur Wex,
I want que l'absence soit traitée explicitement,
So that Wex évite les erreurs silencieuses de type `undefined/null`.

**Acceptance Criteria:**

**Given** `product.description: Option<String>`
**When** le rendu utilise `match product.description { Some(description) => ... None => ... }`
**Then** le checker accepte l'usage de `description` comme `String` dans la branche `Some`

**Given** le rendu utilise `product.description.length` sans unwrap vérifié
**When** le checker analyse l'expression
**Then** il rejette l'accès avec un diagnostic indiquant qu'un `Option<T>` doit être ouvert explicitement

**Given** une condition de classe ou de `if` ne produit pas un `Bool`
**When** le checker analyse la condition
**Then** il produit un diagnostic typé et bloque le lowering

### Story 2.3: Vérifier attributs HTML, handlers et effets

**Requirements:** FR7, FR8, FR9, FR20, AD-6, AD-15, AD-24

As a développeur Wex,
I want que les attributs HTML et handlers soient typés,
So that les actions ne s'exécutent pas pendant le render et que les effets restent déclarés.

**Acceptance Criteria:**

**Given** `disabled: product.stock == 0`
**When** le checker analyse l'attribut
**Then** l'attribut est accepté comme `Bool`

**Given** `disabled: "false"`
**When** le checker analyse l'attribut
**Then** il rejette la valeur avec un diagnostic indiquant type attendu `Bool`, type reçu `String`

**Given** `onClick: event => cart.add(product.id)`
**When** le checker analyse le handler
**Then** il crée un handler typé avec payload event, effet `storage` et appel compatible

**Given** `onClick: cart.add(product.id)`
**When** le checker analyse le handler
**Then** il rejette l'expression parce qu'elle exécute une action pendant le render

**Given** un `client component` utilise un effet `secret` ou `database`
**When** le checker analyse l'effet
**Then** il bloque la compilation avec un diagnostic de frontière runtime

### Story 2.4: Bloquer HTML brut, URLs dangereuses et CSS unsafe

**Requirements:** FR10, FR11, FR13, FR20, NFR1, AD-6, AD-10, AD-17, AD-25

As a développeur Wex,
I want que les sorties dangereuses soient refusées par défaut,
So that Wex ne génère pas de HTML/CSS exploitable.

**Acceptance Criteria:**

**Given** un composant insère du HTML brut sans type trusted/sanitized
**When** le security checker analyse le rendu
**Then** il bloque la compilation avec un diagnostic `unsafe_html`

**Given** un `href` ou `src` peut produire `javascript:`
**When** le security checker analyse l'URL
**Then** il bloque la compilation avec un diagnostic `url_checks`

**Given** un inline style interpole une valeur utilisateur non validée
**When** le CSS security checker analyse `InlineStyleBlock`
**Then** il bloque la compilation avec un diagnostic `unsafe_css`

**Given** une valeur CSS passe par un type ou validateur `CssChecked`
**When** le checker analyse la déclaration
**Then** elle peut être abaissée vers `RenderIR`

### Story 2.5: Vérifier accessibilité minimale et diagnostics IA-ready

**Requirements:** FR12, FR20, NFR3, NFR5, AD-6, AD-10, AD-14

As a développeur Wex ou agent IA,
I want des diagnostics précis pour accessibilité et violations de contrat,
So that je puisse corriger sans deviner l'erreur runtime.

**Acceptance Criteria:**

**Given** un `img` n'a pas d'attribut `alt`
**When** l'a11y checker analyse le `RenderIR` candidat
**Then** il bloque la compilation avec diagnostic indiquant le `NodeId` ou span de l'image

**Given** un bouton icon-only ou vide n'a ni texte ni `aria-label`
**When** l'a11y checker analyse l'élément interactif
**Then** il produit un diagnostic `interactive_names`

**Given** n'importe quelle erreur bloquante survient
**When** le diagnostic est émis
**Then** il contient code, cause, localisation, contrat violé et hint de correction
**And** le format est sérialisable pour un agent IA

## Epic 3: Générer le web statique rapide et léger

Un `ProductCard` valide produit du HTML direct, du CSS scoped direct, une compatibilité Tailwind minimale, et une séparation statique/interactif.

### Story 3.1: Abaisser le composant vérifié en `RenderIR`

**Requirements:** FR17, AD-1, AD-2, AD-10, AD-14, AD-16, AD-17

As a builder Wex,
I want un `RenderIR` canonique après checks,
So that HTML, CSS, Wasm et rapport dérivent de la même preuve.

**Acceptance Criteria:**

**Given** `ProductCard` passe les checks de l'Epic 2
**When** le lowering s'exécute
**Then** il produit un `RenderComponent` avec props, root node, styles, handlers et evidence

**Given** un élément du rendu est abaissé
**When** son `RenderNode` est créé
**Then** il contient `NodeId`, `SourceSpan`, `kind`, `staticness`, attributs typés, classes, accessibilité et sécurité

**Given** une condition `product.stock == 0`
**When** elle apparaît dans un attribut, une classe ou un `if`
**Then** elle reste un `CheckedExpr` partagé par les plans aval

### Story 3.2: Émettre HTML direct sans hydratation statique

**Requirements:** FR14, FR17, NFR2, AD-10, AD-28, AD-30

As a développeur frontend,
I want générer le HTML statique de `ProductCard`,
So that la page soit plus légère et ne paie pas de runtime inutile.

**Acceptance Criteria:**

**Given** `RenderIR` contient des nodes statiques pour image, titre, catégorie et prix
**When** `HtmlPlan` est généré
**Then** il produit un fragment HTML direct avec escaping correct
**And** les nodes statiques sont marqués `hydration: none` pour le rapport

**Given** un attribut HTML contient une interpolation sûre
**When** `emit_html` sérialise le fragment
**Then** la valeur est échappée ou marquée trusted selon son evidence

**Given** `RenderIR` contient un handler interactif
**When** `HtmlPlan` est généré
**Then** le HTML ne réhydrate pas les nodes statiques par défaut

### Story 3.3: Émettre CSS scoped et inline style vérifié

**Requirements:** FR15, FR17, NFR8, NFR10, AD-6, AD-10, AD-17, AD-25

As a développeur frontend,
I want générer du CSS direct depuis `style scoped` et `style: { ... }`,
So that le style ne dépende pas d'un runtime JavaScript.

**Acceptance Criteria:**

**Given** `CssPlan` contient `productCard`, `productImage` et `buyButton:disabled`
**When** `emit_css` s'exécute
**Then** il produit une sortie CSS scoped stable
**And** les pseudo-sélecteurs et media queries sont conservés

**Given** une classe référencée dans `view` n'existe ni dans `style scoped` ni dans Tailwind
**When** `CssPlan` est construit
**Then** le compilateur signale la classe manquante

**Given** un inline style a été validé par `css_semantics`
**When** `emit_css` ou `emit_html` le sérialise selon la stratégie retenue
**Then** seules les déclarations checked sont émises

### Story 3.4: Adapter Tailwind et classifier statique/interactif

**Requirements:** FR16, FR17, AD-7, AD-17, AD-30

As a développeur Wex,
I want utiliser `tw()` sans perdre le chemin CSS direct,
So that Tailwind reste optionnel et visible dans les rapports.

**Acceptance Criteria:**

**Given** `tw("rounded-md border")`
**When** le `tailwind_adapter` analyse la classe
**Then** les classes statiques sont conservées et reportées comme `adapter`

**Given** `tw([ "opacity-50" when product.stock == 0 ])`
**When** le lowering construit `RenderIR`
**Then** la condition reste attachée au `TailwindClassSet`

**Given** une classe Tailwind dynamique inconnue est rencontrée
**When** l'adapter ne peut pas la valider
**Then** le compilateur la signale dans les diagnostics ou le rapport, sans l'accepter silencieusement

**Given** `ProductCard` contient un bouton `onClick`
**When** le static/interactivity split s'exécute
**Then** le bouton est classé `Interactive` et les textes statiques restent `Static`

## Epic 4: Produire l'interactivité Wasm et la preuve zéro JS core

Le bouton interactif sort en `.wasm` réel, les Web API bindings nécessaires sont allowlistés, et `report.json` prouve `js_dependency: []`.

### Story 4.1: Générer la crate Rust runtime pour le handler

**Requirements:** FR18, NFR9, AD-3, AD-10, AD-15

As a builder Wex,
I want abaisser `HandlerBinding` vers une crate Rust runtime générée,
So that l'interactivité de `ProductCard` produise un `.wasm` réel.

**Acceptance Criteria:**

**Given** `RenderIR` contient `onClick -> ProductCard_on_click_n42`
**When** `WasmPlan` est construit
**Then** il génère une source Rust avec entrypoint Wasm stable pour le handler
**And** l'appel `cart.add(product.id)` est représenté sans string exécutable

**Given** la crate générée est présente
**When** le build lance `cargo build --target wasm32-unknown-unknown`
**Then** un `.wasm` réel est produit pour le composant interactif

**Given** le build Wasm échoue
**When** le compilateur collecte le résultat
**Then** il produit un diagnostic structuré et aucun rapport success n'est émis

### Story 4.2: Générer les Web API bindings allowlistés

**Requirements:** FR19, NFR4, AD-11, AD-12, AD-26, AD-27, AD-28

As a développeur Wex,
I want les bindings navigateur nécessaires au click soient minimaux et visibles,
So that l'interop ne devienne pas une dépendance JS cachée.

**Acceptance Criteria:**

**Given** un handler `onClick` est présent
**When** le binding plan est généré
**Then** il liste `click.event`, `listener.attach` et `listener.detach`
**And** chaque binding référence le `NodeId`, l'entrypoint Wasm, l'ownership et le cleanup requis

**Given** un binding hors allowlist est demandé
**When** le plan de bindings est validé
**Then** la compilation ou la CI échoue jusqu'à décision d'architecture

**Given** le composant est unmounted
**When** le runtime exécute cleanup
**Then** listeners et handles détenus par l'instance sont libérés

### Story 4.3: Émettre `report.json` prouvant zéro JS core

**Requirements:** FR21, NFR2, NFR4, NFR6, AD-18, AD-19, AD-20, AD-29, AD-30, AD-33

As a développeur Wex ou agent IA,
I want lire un rapport machine-readable,
So that je sache exactement ce qui dépend de HTML, CSS, Wasm, bindings hôte ou JS optionnel.

**Acceptance Criteria:**

**Given** `ProductCard` compile avec succès
**When** `ReportPlan` est émis
**Then** `report.json` contient `schema_version: "wex.report.v1"`
**And** il liste `html`, `css`, `wasm` et `bindings`

**Given** le chemin core ne dépend pas de JS
**When** le rapport est généré
**Then** il contient `core.js_dependency: []`, `core.js_dependency_bytes: 0`, `uses_application_js: false` et `uses_js_framework_runtime: false`

**Given** un node ou handler apparaît dans le rapport
**When** son evidence est sérialisée
**Then** elle référence un `RenderIR NodeId`

### Story 4.4: Valider ProductCard de bout en bout en CI

**Requirements:** FR18, FR19, FR20, FR21, NFR1, NFR3, NFR4, NFR9, AD-13, AD-21, AD-27, AD-30

As a mainteneur Wex,
I want une validation end-to-end du vertical slice,
So that les régressions de syntaxe, sécurité, performance ou JS core soient bloquées.

**Acceptance Criteria:**

**Given** les fixtures `ProductCard` valides et invalides existent
**When** la suite de tests s'exécute
**Then** elle couvre lexer snapshots, parser snapshots, typed AST checks, `RenderIR` snapshots, HTML/CSS snapshots, Wasm smoke test et report snapshot

**Given** une règle sécurité/a11y bloquante est violée
**When** la CI exécute les fixtures négatives
**Then** le build échoue avec le diagnostic attendu

**Given** `report.json` contient une dépendance JS core non vide ou un binding non approuvé
**When** la CI vérifie les policy gates
**Then** le build échoue

**Given** `ProductCard` compile de bout en bout
**When** la CI termine
**Then** les sorties HTML, CSS, `.wasm` et `report.json` existent et le rapport prouve `js_dependency: []`

## Final Validation

### FR Coverage Validation

All FRs FR1-FR21 are covered by at least one story. FR20 is intentionally covered across parser/checker stories because diagnostics must exist before final reporting. FR21 is covered in Epic 4 where `report.json` is emitted.

### Architecture Implementation Validation

- No starter template is specified by the architecture, so no starter-template setup story is required.
- No database or persistent entity setup is required for the compiler MVP.
- Architecture decisions AD-1 through AD-33 are referenced across the stories.
- The Rust workspace and module requirements are covered by early compiler and pipeline stories.
- Web API binding, Wasm emission, zero core JS, and CI policy gates are covered in Epic 4.

### Story Quality Validation

- Each story is sized for a single dev agent session.
- Each story includes explicit `Requirements:` references.
- Each story has testable Given/When/Then acceptance criteria.
- No story depends on a future story within the same epic.

### Epic Structure Validation

- Epic 1 delivers parseable Wex source and diagnostics.
- Epic 2 delivers compiler rejection of unsafe or ambiguous components.
- Epic 3 delivers static HTML/CSS output and static/interactivity split.
- Epic 4 delivers Wasm interactivity, Web API binding visibility, report proof, and CI gates.
- File overlap is expected because this is a compiler vertical slice; the split is justified by risk boundary and feedback loop: syntax first, checks second, outputs third, Wasm/report proof fourth.

### Dependency Validation

- Epic 1 works independently as a parser/diagnostic milestone.
- Epic 2 builds only on Epic 1 parser output.
- Epic 3 builds only on Epic 1-2 checked output.
- Epic 4 builds only on Epic 1-3 `RenderIR` and output plans.

Validation verdict: ready for development story creation and implementation planning.
