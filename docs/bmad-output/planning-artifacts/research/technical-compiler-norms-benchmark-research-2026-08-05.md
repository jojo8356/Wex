---
stepsCompleted:
  - scope
  - web-research
  - benchmark
  - decisions
  - synthesis
inputDocuments:
  - _bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md
  - _bmad-output/planning-artifacts/epics.md
  - _bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md
workflowType: research
lastStep: synthesis
research_type: technical
research_topic: compiler-norms-and-web-standards-for-wex
research_goals: benchmark major compiler architectures and web standards, then turn recommendations into Wex decisions
user_name: Jojokes
date: 2026-08-05
web_research_enabled: true
source_verification: true
---

# Research Report: Compiler Norms And Web Standards For Wex

**Date:** 2026-08-05  
**Author:** Jojokes  
**Research Type:** technical

---

## Executive Summary

Le benchmark des grands langages confirme que Wex doit rester sur une architecture de compilateur sérieuse: plusieurs IRs, des passes typées, des artefacts vérifiables, des diagnostics structurés, et des gates avant émission. Rust, Swift, Go, Clang/LLVM, GCC, TypeScript, JVM, Zig et OCaml convergent tous vers une séparation claire entre syntaxe utilisateur, représentation sémantique, représentation optimisable, backend et sorties.

La recommandation n'est pas "copier Rust" ni "copier LLVM". La décision correcte pour Wex est un pipeline spécialisé frontend/web: `Source -> Tokens -> AST -> HIR -> TypedIR -> RenderIR -> WexMIR -> PatchPlan -> HtmlPlan/CssPlan/WasmPlan/BindingPlan/ReportPlan`. Les emitters ne doivent jamais lire l'AST brut, et chaque phase doit produire une preuve exploitable par `report.json`.

La conclusion opérationnelle est directe: Wex doit adopter un **pipeline de passes typé** comme norme du langage. Le MVP a déjà commencé cette direction; la suite doit solidifier les contrats entre IRs, ajouter des dumps de passes, versionner les schemas d'IR, puis intégrer un vrai runner de benchmark et des gates de compatibilité/performance.

---

## 1. Sources et Méthode

Cette recherche privilégie les sources primaires ou proches des projets:

- Rust compiler dev guide pour HIR, THIR, MIR, queries et monomorphization.
- LLVM/Clang docs pour AST, LLVM IR, pass/codegen, standards C/C++.
- Go compiler docs pour phases et SSA backend.
- Swift compiler docs pour AST, Sema, SIL, LLVM.
- TypeScript wiki pour Program, binder/checker/emitter et language services.
- GCC internals overview pour GIMPLE SSA et RTL.
- JVM specification pour class file et vérification.
- WebAssembly W3C pour validation, execution semantics et JS interface.
- OCaml/Flambda et Zig sources secondaires pour tendances IR modernes.

Le critère de benchmark est: "quelle norme d'architecture rend un langage robuste, optimisable, maintenable, rapide à compiler et vérifiable par tooling ?"

---

## 2. Grand Benchmark

| Référence | Pipeline dominant | Norme à reprendre dans Wex | Décision Wex |
|---|---|---|---|
| Rust `rustc` | tokens -> AST -> HIR -> THIR -> MIR -> LLVM IR -> codegen | Multi-IR, HIR désucré, MIR CFG typé, queries/incrémental, diagnostics forts | Wex garde HIR + ajoute TypedIR/WexMIR comme contrats stables |
| Rust MIR | HIR -> MIR CFG sans expressions imbriquées | Représentation simple pour analyses flow-sensitive, borrow/lifetime, optimisations | WexMIR doit être CFG-like pour handlers/effects/state/cleanup |
| LLVM | LLVM IR SSA + passes + backends | IR standard, pass manager, target separation | Wex ne génère pas LLVM au MVP, mais copie le modèle pass/gate/dump |
| Clang/C++ | preprocessing -> parse/sema AST -> LLVM IR -> asm/object/link | AST proche du standard pour tooling, flags de stage (`-fsyntax-only`, `-S`, `-c`) | Wex ajoute `--emit ast|hir|render-ir|wex-mir|patch|report` |
| Go | parse -> typecheck -> IR -> SSA -> machine code | Pipeline simple, backend SSA explicite, bonnes limites de complexité | Wex doit garder des IRs plus petits plutôt qu'un IR universel |
| Swift | parse -> Sema -> SILGen -> SIL passes -> LLVM | SIL retient la sémantique haut niveau avant LLVM | RenderIR/WexMIR doivent retenir les preuves HTML/CSS/DOM avant codegen |
| TypeScript | scanner/parser -> binder -> checker -> emitter + language services | séparation binder/checker/emitter, tooling central, diagnostics utiles | Wex doit ajouter un Binder/NameGraph explicite pour imports/composants |
| GCC | frontend -> GIMPLE SSA -> RTL -> target | IR haut niveau puis IR machine proche cible | Wex garde RenderIR haut niveau puis PatchPlan/WasmPlan plus bas niveau |
| JVM | source -> bytecode class file -> verifier -> execution | artefact vérifiable par machine, sécurité à la frontière runtime | Wex doit avoir un verifier de `report.json` et IR dump avant distribution |
| Zig | AST -> ZIR -> Sema -> AIR -> backend | IR non typé puis IR analysé typé, comptime séparé | Wex peut s'inspirer de ZIR/AIR pour séparer syntaxe ergonomique et sémantique |
| OCaml/Flambda | Parsetree -> Typedtree -> Lambda/Flambda/Cmm -> native | IR dédié aux optimisations du langage, pas IR générique trop tôt | Wex doit créer des optimisations web dans RenderIR/PatchPlan, pas dans Rust généré |
| WebAssembly | modules validés, types, memory/table, import/export, execution semantics | validation stricte, sandbox, host interface déclarée | Wex doit déclarer chaque host binding et refuser les imports non allowlistés |
| WHATWG HTML/W3C CSS | standards vivants, parsing et compatibilité navigateur | compatibilité réelle web, pas syntaxe JSX déguisée | Wex valide HTML/CSS par tables versionnées et émet du standard natif |

---

## 3. Ce Que Les Grands Compilateurs Ont En Commun

### 3.1 Plusieurs IRs, chacun avec une responsabilité

Rust documente explicitement plusieurs IRs: AST proche de la source, HIR désucré, THIR pleinement typé, MIR sous forme CFG, puis LLVM IR. Swift utilise SIL comme IR haut niveau adapté aux analyses et optimisations Swift. GCC sépare GIMPLE SSA et RTL. Go a une couche SSA backend. TypeScript sépare binder, checker et emitter.

Décision Wex:

```text
Source
-> Tokens
-> AST
-> HIR
-> NameGraph
-> TypedIR
-> RenderIR
-> WexMIR
-> PatchPlan
-> HtmlPlan + CssPlan + WasmPlan + BindingPlan + ReportPlan
-> outputs
```

Règle: aucun emitter ne lit l'AST brut. Toute sortie doit venir d'un plan vérifié.

### 3.2 Une IR haut niveau reste nécessaire avant backend

Les compilateurs performants ne sautent pas directement du parser au codegen. Rust utilise MIR pour emprunt, dataflow, optimisation et codegen. Swift utilise SIL pour garder les concepts Swift avant LLVM. OCaml/Flambda existe parce que les IRs précédentes limitaient certaines optimisations.

Décision Wex:

`RenderIR` et `WexMIR` ne sont pas optionnels. Ce sont les couches où Wex garde ce que Rust généré ne sait pas naturellement exprimer:

- nœuds HTML;
- preuves sécurité/accessibilité;
- statique/dynamique/interactif;
- frontières DOM;
- effet autorisé;
- ownership composant;
- cleanup listener/handle;
- stratégie de fallback par feature.

### 3.3 Les passes doivent être inspectables

Clang expose des modes par étape (`-fsyntax-only`, `-S`, `-c`) et des dumps AST. Rust expose des vues HIR/MIR via flags internes/nightly. Les gros compilateurs ont besoin de dumps pour debugging, tests, tooling et maintenance.

Décision Wex:

Ajouter une commande:

```text
wexc inspect --emit tokens|ast|hir|name-graph|typed-ir|render-ir|wex-mir|patch|html-plan|css-plan|wasm-plan|bindings|report <file>
```

Le format par défaut doit être JSON stable pour les agents IA, avec option pretty text pour humains.

### 3.4 Les gates bloquants appartiennent au compilateur

Rust fait borrow-checking et checks flow-sensitive au MIR. JVM vérifie le class file avant exécution. WebAssembly définit validation et execution semantics. TypeScript centralise diagnostics sémantiques dans le checker. Wex doit suivre cette norme: sécurité et compatibilité ne sont pas de simples warnings.

Décision Wex:

Gates bloquants:

```text
syntax invalid -> no lower
type/effect invalid -> no RenderIR
security/a11y invalid -> no HtmlPlan/CssPlan/WasmPlan
unsupported capability -> no output
unapproved binding -> no report
JS core dependency -> build fail
budget exceeded -> build fail
```

### 3.5 Les backends doivent être remplaçables

Clang/LLVM, Swift/LLVM, Rust/LLVM, Go SSA et GCC montrent qu'un frontend robuste ne doit pas être prisonnier d'un seul backend. Même si Wex génère Rust pour Wasm au MVP, l'architecture doit permettre plus tard un backend WAT/Wasm direct.

Décision Wex:

Le contrat stable est `WasmPlan`, pas "Rust source". Rust est le backend MVP:

```text
WasmPlan -> generated Rust runtime crate -> wasm32-unknown-unknown
```

Backend futur possible:

```text
WasmPlan -> WAT/Wasm direct
```

Interdiction: mettre de la logique produit seulement dans le générateur Rust si elle devrait vivre dans `WexMIR` ou `PatchPlan`.

---

## 4. Décisions Architecturales Pour Wex

### AD-COMP-1: Pipeline de passes typé obligatoire

Décision:

```text
Wex adopte le pipeline de passes typé comme architecture canonique.
```

Conséquence:

- chaque phase a un input/output typé;
- chaque phase peut produire un dump;
- chaque phase peut être testée seule;
- chaque phase peut refuser la suite;
- chaque phase garde des `SourceSpan` et `NodeId`.

### AD-COMP-2: Ajouter `NameGraph`

TypeScript montre l'importance du binder; Rust/Go/Swift font aussi résolution de noms avant checks complets. Wex doit ajouter une couche dédiée.

Pipeline ajusté:

```text
HIR -> NameGraph -> TypedIR
```

`NameGraph` contient:

- composants déclarés;
- types déclarés/importés;
- props;
- bindings locaux;
- noms CSS scoped;
- tokens Tailwind;
- handlers;
- imports locaux;
- conflits de noms;
- visibilité.

### AD-COMP-3: Ajouter `TypedIR`

Wex a déjà check/lower, mais il faut une IR typée explicite, pas seulement des résultats de checker dispersés.

`TypedIR` contient:

- expressions typées;
- effet par expression;
- ownership mémoire logique;
- décisions `Option<T>`;
- conditions normalisées;
- classes/styles typés;
- diagnostics attachables.

### AD-COMP-4: Garder `RenderIR` comme IR web haut niveau

`RenderIR` reste la source de vérité pour:

- structure HTML;
- classification `Static | Dynamic | Interactive`;
- preuves sécurité/accessibilité;
- `NodeId`;
- styles/classes normalisés;
- handlers explicites.

Il ne doit pas devenir un backend Wasm. Il reste web/component semantic.

### AD-COMP-5: `WexMIR` devient CFG-like pour l'interactivité

Inspiré par MIR/SSA/SIL, `WexMIR` doit devenir plus bas niveau:

```text
BasicBlock
Statement
Terminator
Effect
StateSlot
DomHandle
Cleanup
```

But:

- vérifier effets;
- borner travail handler;
- séparer compute et DOM patch;
- optimiser chemins interactifs;
- prouver cleanup.

### AD-COMP-6: `PatchPlan` est la norme DOM

Wex ne doit pas générer une suite d'appels DOM atomiques. Le standard runtime est:

```text
WexMIR computes
-> PatchPlan lists possible DOM updates
-> PatchBuffer batches runtime ops
-> dom.apply_patch_batch applies host mutations
```

### AD-COMP-7: Report verifier obligatoire

Comme JVM/Wasm, Wex doit avoir un outil de vérification d'artefact:

```text
wexc verify report.json
wexc verify --strict dist/
```

Le verify doit contrôler:

- schema version;
- JS core zero;
- bindings allowlist;
- outputs présents;
- budgets;
- compatibility table versions;
- Wasm loading manifest;
- PatchPlan cohérent avec bindings.

---

## 5. Benchmark Détaillé Par Langage

### Rust

Constat:

- Rust baisse AST vers HIR, puis THIR, puis MIR.
- MIR est un CFG, avec types explicites et statements simplifiés.
- MIR sert aux checks flow-sensitive, borrow checking, optimisations et codegen.
- Rust utilise aussi un query system pour éviter de refaire du travail inutile en compilation incrémentale.

Décision Wex:

- ne pas étendre la syntaxe sans HIR stable;
- déplacer les checks sécurité/DOM/effects vers TypedIR/WexMIR;
- prévoir une forme de cache incrémental par composant plus tard.

Source: https://rustc-dev-guide.rust-lang.org/overview.html  
Source: https://rustc-dev-guide.rust-lang.org/mir/index.html

### Swift

Constat:

- Swift type-checke l'AST puis génère SIL.
- SIL est un IR haut niveau spécifique à Swift, utilisé avant LLVM.
- SIL garde assez de sémantique pour faire diagnostics et optimisations que LLVM ne connaît pas.

Décision Wex:

- `RenderIR` et `WexMIR` doivent garder les concepts web; ne pas les perdre dans Rust/Wasm trop tôt;
- les optimisations de rendu doivent se faire avant codegen Rust.

Source: https://www.swift.org/documentation/swift-compiler/  
Source: https://github.com/swiftlang/swift/blob/main/docs/SIL/SIL.md

### Go

Constat:

- Go documente un compiler split en phases.
- Son SSA backend est une composante explicite pour optimisation/codegen.
- Go garde une architecture relativement directe, moins ambitieuse que Rust/Swift côté type system.

Décision Wex:

- garder les modules simples et lisibles;
- éviter un méga-pass central;
- préférer plusieurs petites passes testables.

Source: https://go.dev/src/cmd/compile/README  
Source: https://go.dev/src/cmd/compile/internal/ssa/README

### LLVM / Clang / C / C++

Constat:

- Clang sépare driver, preprocessing, parsing/sema, LLVM generation/optimization, assembler, linker.
- Clang expose des flags de stage et standards (`-std=...`, `-fsyntax-only`, `-S`, `-c`).
- Clang AST est proche du code et du standard C++, ce qui aide le tooling.
- LLVM IR est SSA, typé, bas niveau, conçu pour passes et backends.

Décision Wex:

- ajouter modes `inspect`/`emit` par phase;
- ajouter `--standard wex2026` plus tard;
- garder AST proche de la syntaxe pour tooling, mais pas pour emission;
- ne pas essayer de faire un backend bas niveau direct tant que les IRs web ne sont pas solides.

Source: https://clang.llvm.org/docs/CommandGuide/clang.html  
Source: https://clang.llvm.org/docs/IntroductionToTheClangAST.html  
Source: https://llvm.org/docs/LangRef.html

### GCC

Constat:

- GCC utilise des représentations intermédiaires successives, notamment GIMPLE SSA puis RTL.
- GIMPLE est utile pour les optimisations haut niveau; RTL est plus proche machine.

Décision Wex:

- séparer clairement IR web haut niveau (`RenderIR`) et IR runtime/DOM plus bas niveau (`WexMIR/PatchPlan`);
- ne pas chercher un IR unique qui porte à la fois syntaxe, HTML, CSS, DOM et Wasm.

Source: https://gcc-python-plugin.readthedocs.io/en/latest/gcc-overview.html

### TypeScript

Constat:

- TypeScript sépare `Program`, binder, type checker et emitter.
- Le checker centralise types, symbol relationships et diagnostics sémantiques.
- Le compiler API alimente aussi le language service.

Décision Wex:

- ajouter `NameGraph/Binder`;
- garder diagnostics structurés comme API stable;
- prévoir language server/agent tooling dès que les IR dumps sont stables.

Source: https://github.com/microsoft/TypeScript/wiki/Architectural-Overview/1afea54fbb7a4af15d613708ac0d1951f73aca14

### JVM

Constat:

- Le class file est un artefact portable.
- La JVM vérifie le format et les contraintes avant exécution.
- La sécurité ne repose pas uniquement sur la confiance dans le compilateur source.

Décision Wex:

- ajouter `wexc verify`;
- considérer `report.json + bindings + wasm manifest + patch plan` comme bundle vérifiable;
- refuser un bundle où les artefacts ne concordent pas.

Source: https://docs.oracle.com/javase/specs/jvms/se7/html/jvms-4.html

### Zig

Constat:

- Zig distingue AST, ZIR, Sema, AIR, backend.
- AIR est une représentation analysée/typée après sémantique.
- Les sources récentes montrent que les compilateurs modernes continuent de réorganiser leurs IRs pour simplifier type resolution et incremental compilation.

Décision Wex:

- garder HIR non typé/normalisé puis TypedIR typé;
- ne pas mélanger syntaxe ergonomique et sémantique finale;
- isoler plus tard `comptime`/const-eval si Wex ajoute des macros ou calcul compile-time.

Sources:

- https://mitchellh.com/zig/sema
- https://mlugg.co.uk/posts/incremental-compilation-internals/
- https://ziglang.org/devlog/2026/

### OCaml / Flambda

Constat:

- OCaml/Flambda montre qu'un IR dédié à l'optimisation du langage peut être plus pertinent qu'un IR générique.
- Flambda vise à permettre du code idiomatique sans pénalité runtime.

Décision Wex:

- optimiser les patterns web au niveau Wex, pas dans Rust généré;
- permettre une syntaxe ergonomique mais compiler vers une forme plus directe et légère.

Sources:

- https://ocaml.org/manual/flambda.html
- https://ocamlpro.com/blog/2024_03_18_the_flambda2_snippets_0/

### WebAssembly

Constat:

- La spec WebAssembly définit instruction set, binary encoding, validation et execution semantics.
- La JS interface formalise le modèle `Module`, `Instance`, imports/exports.
- Wasm valide du code, mais ne donne pas magiquement accès à toutes les Web APIs sans environnement hôte.

Décision Wex:

- chaque import host doit venir de `BindingPlan`;
- chaque binding est allowlisté;
- les fonctionnalités absentes du standard Wasm doivent être implémentées en Rust/Wasm quand possible, sinon déclarées comme host binding minimal;
- aucune logique applicative JS dans le core.

Source: https://www.w3.org/TR/wasm-core-2/  
Source: https://www.w3.org/TR/wasm-js-api-1/

---

## 6. Recommandations Transformées En Réponses

### Réponse 1: Wex doit suivre Option A, Pipeline de passes typé

Décision finale:

```text
Option A — Pipeline de passes typé est la norme Wex.
```

Pourquoi:

- correspond aux grands compilateurs;
- réduit les bugs de codegen;
- permet diagnostics précis;
- permet benchmarks par phase;
- permet futures cibles Rust/Wasm, WAT/Wasm direct ou JS optionnel sans réécrire le frontend.

### Réponse 2: HIR et WexMIR sont obligatoires

Décision finale:

```text
HIR normalise la syntaxe.
TypedIR vérifie types/effects.
RenderIR garde la sémantique web.
WexMIR porte l'interactivité.
PatchPlan porte la mutation DOM.
```

### Réponse 3: Ajouter NameGraph maintenant

Décision finale:

```text
Le prochain chantier compiler structurant est NameGraph/Binder.
```

Raison:

- imports locaux déjà présents;
- composants multiples déjà présents;
- futurs modules/packages auront besoin d'un modèle stable;
- TypeScript montre que binder/checker séparés sont utiles au tooling.

### Réponse 4: Ajouter `wexc inspect`

Décision finale:

```text
wexc inspect --emit <phase> est nécessaire avant d'élargir fortement le langage.
```

Phases:

```text
tokens
ast
hir
name-graph
typed-ir
render-ir
wex-mir
patch-plan
html-plan
css-plan
wasm-plan
bindings
report
```

### Réponse 5: Ajouter `wexc verify`

Décision finale:

```text
wexc verify report.json
wexc verify --strict dist/
```

Le verify doit devenir le gate de distribution.

### Réponse 6: Ne pas générer WAT/Wasm direct maintenant

Décision finale:

```text
Rust generated runtime crate reste le backend MVP.
WAT/Wasm direct reste post-MVP.
```

Raison:

- les grands compilateurs montrent qu'un backend bas niveau coûte cher;
- Wex doit d'abord solidifier IRs, verifier, PatchPlan, benchmark;
- Rust est cohérent avec l'objectif "si Wasm manque, on crée en Rust".

### Réponse 7: Standardiser les artefacts

Décision finale:

```text
Chaque artefact Wex doit avoir schema_version + component + source + node mapping.
```

Artefacts:

```text
.html
.css
.deferred.css
.wasm
.bindings.json
.patch.json
.wexload.json
report.json
benchmark-plan.json
```

---

## 7. Roadmap Recommandée

### Epic 13: NameGraph / Binder

Objectif: séparer résolution de noms et checking.

Stories:

1. Créer `name_graph` avec types, composants, props, locals, imports.
2. Brancher imports locaux sur `NameGraph`.
3. Détecter collisions type/component/local.
4. Exposer `wexc inspect --emit name-graph`.
5. Migrer checker pour consommer `NameGraph`.

### Epic 14: TypedIR

Objectif: rendre la sortie du checker explicite.

Stories:

1. Créer `TypedProgram`, `TypedComponent`, `TypedExpr`.
2. Porter types/effects/Option facts dans TypedIR.
3. Migrer `lower` vers TypedIR.
4. Ajouter dumps JSON.
5. Ajouter tests snapshot-like sans dépendance externe.

### Epic 15: WexMIR V2 CFG

---

## 8. Addendum 2026-08-05: Benchmark Sourcé Des Normes Compiler/Web

Cette section consolide la recherche web actuelle demandée sur les normes des grands langages et des meilleurs moteurs web. Les recommandations ci-dessous sont prises comme réponses pour Wex, pas comme options à rediscuter.

### 8.1 Sources Primaires Retenues

| Domaine | Source utilisée | Signal retenu pour Wex |
|---|---|---|
| Rust | `rustc-dev-guide` overview + THIR/MIR | HIR/THIR/MIR confirment le besoin d'IRs successives, typées, inspectables. |
| LLVM | LLVM New Pass Manager + LLVM pass docs | Les passes sont des unités explicites d'analyse/transformation sur IR. |
| Clang/C/C++ | Clang AST docs + user/command docs | AST proche source pour tooling, modes par étape, dumps d'AST. |
| Go | `cmd/compile/README` + SSA backend README | Pipeline simple: parsing, type checking, IR/noding, SSA, codegen. |
| Swift | Swift compiler docs + SIL docs | SIL est une IR SSA haut niveau qui conserve la sémantique langage avant LLVM. |
| TypeScript | TypeScript Architectural Overview | `Program`, binder, checker et emitter doivent rester séparés. |
| GCC | GCC internals overview | GIMPLE SSA puis RTL confirment le découpage haut niveau vers bas niveau. |
| WebAssembly | W3C Wasm Core + Wasm JS/Web API | Wasm impose validation/exécution strictes, mais les Web APIs restent des imports hôte. |
| HTML | WHATWG HTML parsing | Parsing HTML réel = tokenization puis tree construction, pas simple template string. |
| CSS | W3C CSS Syntax Level 3 | CSS doit être tokenisé/parsée/validée comme langage, y compris style attributes. |
| Browser compat | Web Platform Baseline / MDN Baseline | Les features web doivent être classées par disponibilité navigateur, pas supposées. |

Sources:

- https://rustc-dev-guide.rust-lang.org/overview.html
- https://rustc-dev-guide.rust-lang.org/thir.html
- https://rustc-dev-guide.rust-lang.org/mir/index.html
- https://llvm.org/docs/NewPassManager.html
- https://llvm.org/docs/WritingAnLLVMNewPMPass.html
- https://clang.llvm.org/docs/IntroductionToTheClangAST.html
- https://clang.llvm.org/docs/UsersManual.html
- https://go.dev/src/cmd/compile/README
- https://go.dev/src/cmd/compile/internal/ssa/README
- https://swift.org/documentation/swift-compiler/
- https://github.com/swiftlang/swift/blob/main/docs/SIL/SIL.md
- https://github.com/microsoft/TypeScript/wiki/Architectural-Overview/1afea54fbb7a4af15d613708ac0d1951f73aca14
- https://gcc-python-plugin.readthedocs.io/en/latest/gcc-overview.html
- https://www.w3.org/TR/wasm-core-2/
- https://www.w3.org/TR/wasm-js-api-2/
- https://www.w3.org/TR/wasm-web-api-2/
- https://html.spec.whatwg.org/multipage/parsing.html
- https://www.w3.org/TR/css-syntax-3/
- https://web.dev/baseline
- https://developer.mozilla.org/en-US/docs/Glossary/Baseline/Compatibility

### 8.2 Benchmark Architecture Compiler

| Critère | Rust | C/C++ Clang/LLVM | GCC | Go | Swift | TypeScript | Décision Wex |
|---|---|---|---|---|---|---|---|
| Séparation frontend/backend | Forte: AST/HIR/THIR/MIR/LLVM | Forte: AST/Sema/LLVM IR/backend | Forte: frontends/GIMPLE/RTL | Modérée mais claire | Forte: AST/Sema/SIL/LLVM | Forte: parser/binder/checker/emitter | Wex garde un frontend web indépendant du backend Rust/Wasm. |
| IR typée dédiée | THIR/MIR | LLVM IR typé, AST sema | GIMPLE SSA | SSA | SIL typée/SSA | Type graph/checker | `TypedIR` devient contrat obligatoire après checker. |
| IR de contrôle | MIR CFG | LLVM CFG/SSA | GIMPLE/RTL CFG | SSA CFG | SIL CFG | Control-flow analysis dans checker | `WexMIR` doit être CFG-like pour handlers, effets, cleanup. |
| Résolution de noms | Queries + HIR ids | Sema/symbol tables | Frontend symbol handling | Type checker | Sema | Binder/Symbols | `NameGraph` devient le binder Wex. |
| Tooling inspectable | dumps internes | `-ast-dump`, stage flags | dumps internes | SSA dumps | SIL dumps | compiler/language service API | `wexc inspect --emit <phase>` est requis. |
| Vérification bloquante | borrow/type/effect-like checks | sema/diagnostics | diagnostics/passes | typecheck | sema/ownership checks | semantic diagnostics | Les gates Wex bloquent émission HTML/CSS/Wasm. |
| Backend MVP recommandé | LLVM via rustc | LLVM direct possible | Non pertinent | Non pertinent | LLVM | JS emitter | Générer Rust puis Wasm reste le bon MVP. |
| Backend futur | Stable MIR/LLVM | backends multiples | targets multiples | machine targets | LLVM | multiple emits possibles | `WasmPlan` doit rester indépendant du backend Rust. |

Conclusion benchmark:

```text
Source -> Tokens -> AST -> HIR -> NameGraph -> TypedIR -> RenderIR -> WexMIR -> PatchPlan -> HtmlPlan/CssPlan/WasmPlan/BindingPlan/ReportPlan -> outputs
```

Cette chaîne est maintenant la norme Wex. Toute nouvelle feature doit déclarer l'étage où elle est validée et l'étage où elle est abaissée.

### 8.3 Benchmark Web: HTML/CSS/DOM/Wasm

| Sujet | Norme observée | Erreur classique JS/JSX | Décision Wex |
|---|---|---|---|
| HTML | WHATWG sépare tokenization et tree construction | JSX/templating laisse souvent passer des divergences HTML réelles ou des erreurs reportées runtime. | Wex valide les éléments/attributs avant émission et produit du HTML natif. |
| CSS | W3C CSS Syntax définit tokens, rules, declarations et style attribute parsing | CSS-in-JS peut déplacer parsing/erreurs au runtime ou gonfler le bundle. | Wex émet CSS direct, inline style typé, scoped CSS validé. |
| Tailwind | Classes = convention au-dessus de CSS réel | Les classes dynamiques opaques cassent extraction/purge et compatibilité. | Tailwind passe par `tailwind_adapter`; classes inconnues/dynamiques sont déclarées ou rejetées. |
| DOM | Web APIs restent hôte; Wasm ne possède pas le DOM directement | Hydratation complète et VDOM ajoutent JS, coût loading, coût runtime. | Wex génère `BindingPlan` minimal + `PatchPlan` batché. |
| Wasm | Wasm Core valide module, imports/exports; JS/Web API définissent l'embedding navigateur | Supposer que Wasm remplace automatiquement tout JS est faux: les bindings hôte existent. | Le core Wex reste Rust/Wasm; tout host binding est allowlisté et visible dans report. |
| Compatibilité | Baseline classe les features web par support multi-navigateurs | Dépendre d'une API récente sans gate casse l'universalité. | Tables `capabilities` versionnées + fallback par fonctionnalité. |

Décision: Wex ne doit pas reproduire JSX. Wex doit compiler vers le web natif: HTML direct, CSS direct, Wasm pour l'interactivité, bindings hôte minimaux et vérifiables.

### 8.4 Recommandations Adoptées

#### R1: Le backend MVP reste `WasmPlan -> Rust source -> cargo -> .wasm`

Adopté.

Raison: Rust donne sécurité mémoire, écosystème Wasm, typage système, et permet d'implémenter en Rust les primitives manquantes plutôt que de tomber vers JS. Générer WAT/Wasm direct trop tôt ferait construire un backend bas niveau avant d'avoir stabilisé le langage.

Règle Wex:

```text
Le core ne dépend pas de JS.
Le JS est seulement une cible optionnelle ou extension hors core.
Si Wasm manque une primitive, Wex tente d'abord Rust/Wasm + binding hôte minimal.
```

#### R2: `NameGraph` doit devenir source de vérité pour noms/imports

Adopté.

Le benchmark TypeScript/Rust/Swift montre que la résolution de noms ne doit pas rester dispersée dans le checker. Wex doit migrer progressivement:

```text
HIR -> NameGraph -> Checker -> TypedIR
```

#### R3: `TypedIR` devient contrat entre checker et lowerers

Adopté.

Les lowerers ne doivent plus dépendre directement de détails internes du checker. La cible:

```text
CheckedProgram aujourd'hui -> TypedIR stable demain -> RenderIR/WexMIR
```

#### R4: `WexMIR` doit rester spécifique web, pas devenir LLVM miniature

Adopté.

WexMIR doit modéliser seulement ce que Wex doit contrôler:

- events;
- effects;
- state slots;
- DOM handles;
- patch queues;
- cleanup;
- host imports.

Il ne doit pas devenir un IR généraliste de CPU.

#### R5: `PatchPlan` devient l'IR DOM canonique

Adopté.

Le DOM ne doit pas être muté par une suite d'appels improvisés. Le chemin standard:

```text
WexMIR -> PatchPlan -> PatchBuffer -> dom.apply_patch_batch
```

#### R6: `wexc inspect` et `wexc verify` sont des outils de langage, pas du debug temporaire

Adopté.

Comme Clang/Rust/Go/Swift exposent des étapes inspectables, Wex doit garder:

```text
wexc inspect --emit tokens|ast|hir|name-graph|typed-ir|render-ir|wex-mir|patch-plan|html-plan|css-plan|wasm-plan|bindings|report
wexc verify report.json
wexc verify --strict dist/
```

#### R7: Compatibilité universelle = fallback par fonctionnalité, mais jamais JS core obligatoire

Adopté.

Chaque feature déclare:

```text
strategy: native_html | native_css | wasm | rust_runtime | wasm+web_api_binding | adapter | optional_javascript | rejected
core_allowed: true | false
baseline: browser capability key
```

Règle stricte:

```text
Une feature core ne peut pas avoir optional_javascript.
Une feature hors baseline doit être rejetée ou déclarer une stratégie non-JS.
Le compilateur signale toute dépendance JS restante.
```

### 8.5 Impacts Directs Sur Les Epics

| Epic | Décision issue benchmark | Statut attendu |
|---|---|---|
| Epic 13 NameGraph/Binder | Obligatoire avant modules/packages sérieux. | Continuer migration checker vers NameGraph. |
| Epic 14 TypedIR | Obligatoire avant extension syntaxe/conditions avancées. | Migrer lowerer vers TypedIR. |
| Epic 15 WexMIR V2 | Obligatoire pour interactivité sûre, cleanup, state, memory. | Étendre blocks/statements vers state slots et effets typés. |
| Epic 16 Inspect/Verify | Obligatoire pour tooling, CI, agents IA, distribution sûre. | Passer tous les dumps critiques en JSON stable. |
| Performance/loading | HTML/CSS direct + Wasm deferred = avantage structurel Wex. | Garder gates budgets et benchmark plan. |
| Compatibilité | Baseline + capability tables + non-JS fallback. | Maintenir tables versionnées et report machine-readable. |

### 8.6 Réponse Finale De Recherche

La recommandation complète est:

```text
Wex doit suivre une architecture de compilateur moderne multi-IR, inspirée de Rust/Swift/LLVM/GCC/Go/TypeScript, mais spécialisée web.

Le pipeline canonique est:
Source -> Tokens -> AST -> HIR -> NameGraph -> TypedIR -> RenderIR -> WexMIR -> PatchPlan -> HtmlPlan/CssPlan/WasmPlan/BindingPlan/ReportPlan -> outputs.

Le backend MVP est:
WasmPlan -> generated Rust runtime crate -> cargo wasm32-unknown-unknown -> .wasm.

Le backend direct WAT/Wasm reste post-MVP.

La compatibilité universelle se fait par capability tables + fallback par fonctionnalité, mais le core Wex ne peut jamais dépendre de JS.

HTML/CSS sont des langages validés, pas des strings.
Wasm pilote l'interactivité.
Le DOM est contrôlé via BindingPlan + PatchPlan, pas hydraté par un framework JS.
```

Objectif: rendre l'interactivité optimisable comme MIR/SIL/SSA.

Stories:

1. Ajouter `BasicBlock`, `Statement`, `Terminator`.
2. Représenter handlers comme CFG.
3. Ajouter `StateSlot`, `DomHandle`, `Cleanup`.
4. Générer PatchPlan depuis CFG.
5. Ajouter validation "read/compute/write phases".

### Epic 16: Inspect et Verify

Objectif: rendre les passes et artefacts auditables.

Stories:

1. Ajouter `wexc inspect --emit`.
2. Ajouter serializers JSON pour IRs.
3. Ajouter `wexc verify report.json`.
4. Ajouter `wexc verify --strict dist`.
5. Ajouter failures CI sur artefacts incohérents.

### Epic 17: Benchmark Runner

Objectif: transformer `benchmark-plan.json` en mesures réelles.

Stories:

1. Générer fixtures baseline.
2. Ajouter runner Playwright/Chrome trace.
3. Mesurer loading/runtime.
4. Comparer Wex vs manual HTML/CSS, vanilla JS, React, Svelte.
5. Exporter `benchmark-report.json`.

---

## 8. Contrat Wex Final Après Benchmark

Wex doit être défini comme:

```text
Un langage frontend compilé, typé, HTML/CSS natif, Wasm-first,
structuré comme les grands compilateurs modernes:
multi-IR, passes inspectables, gates bloquants, artefacts vérifiables,
backend Rust/Wasm MVP, backend direct Wasm futur,
et zéro JS applicatif dans le core.
```

La phrase produit reste:

```text
Wex est plus rapide parce qu'il compile le web statique en HTML/CSS direct,
limite l'interactivité à des îlots Wasm,
batch les mutations DOM,
et prouve chaque dépendance par un rapport machine-readable.
```

La phrase architecture devient:

```text
Wex gagne en robustesse parce qu'il ne fait jamais confiance à une phase aval:
chaque transformation baisse vers une IR plus vérifiée,
chaque sortie vient d'un plan,
et chaque plan peut être inspecté ou refusé.
```

---

## 9. Sources

- Rust compiler overview: https://rustc-dev-guide.rust-lang.org/overview.html
- Rust MIR: https://rustc-dev-guide.rust-lang.org/mir/index.html
- LLVM Language Reference: https://llvm.org/docs/LangRef.html
- Clang command guide: https://clang.llvm.org/docs/CommandGuide/clang.html
- Clang AST introduction: https://clang.llvm.org/docs/IntroductionToTheClangAST.html
- Go compiler README: https://go.dev/src/cmd/compile/README
- Go SSA backend: https://go.dev/src/cmd/compile/internal/ssa/README
- Swift compiler docs: https://www.swift.org/documentation/swift-compiler/
- Swift SIL docs: https://github.com/swiftlang/swift/blob/main/docs/SIL/SIL.md
- TypeScript architectural overview: https://github.com/microsoft/TypeScript/wiki/Architectural-Overview/1afea54fbb7a4af15d613708ac0d1951f73aca14
- GCC internals overview: https://gcc-python-plugin.readthedocs.io/en/latest/gcc-overview.html
- JVM class file specification: https://docs.oracle.com/javase/specs/jvms/se7/html/jvms-4.html
- WebAssembly core specification: https://www.w3.org/TR/wasm-core-2/
- WebAssembly JavaScript interface: https://www.w3.org/TR/wasm-js-api-1/
- Zig Sema/ZIR/AIR explanation: https://mitchellh.com/zig/sema
- Zig incremental compilation internals: https://mlugg.co.uk/posts/incremental-compilation-internals/
- Zig compiler devlog 2026: https://ziglang.org/devlog/2026/
- OCaml Flambda manual: https://ocaml.org/manual/flambda.html
- OCamlPro Flambda2 notes: https://ocamlpro.com/blog/2024_03_18_the_flambda2_snippets_0/
