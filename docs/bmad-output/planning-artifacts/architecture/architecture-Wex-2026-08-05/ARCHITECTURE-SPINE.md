---
title: "ARCHITECTURE-SPINE Wex"
status: final
created: 2026-08-05
updated: 2026-08-05
scope: "Wex v1 Component Rendering"
---

# ARCHITECTURE-SPINE: Wex v1 Component Rendering

## 1. Architectural Intent

Wex v1 doit prouver un vertical slice complet: compiler un composant `ProductCard` en HTML direct, CSS direct, `.wasm` réel pour l'interactivité, et rapport de compatibilité indiquant `js_dependency: []` pour le chemin core.

Le core Wex n'est pas un framework JavaScript. Le compilateur, le langage, le runtime standard et les primitives UI sont conçus en Rust/Wasm-first. JavaScript peut exister comme cible optionnelle ou extension communautaire sandboxée, mais pas comme dépendance du core.

## 2. Non-Negotiable Invariants

- Le PRD final gouverne l'architecture v1.
- Le premier composant de preuve est `ProductCard`.
- Le core Wex ne dépend pas de JavaScript applicatif ou d'un runtime framework JS.
- Les parties statiques sortent en HTML/CSS direct.
- L'interactivité sort en `.wasm` réel dès le MVP.
- Les erreurs de sécurité bloquent l'émission.
- Les emitters ne lisent jamais l'AST brut.
- Chaque sortie est dérivée d'un plan vérifié.
- Toute dépendance hôte, Web API ou extension est visible dans le rapport compiler.

## 3. Compiler Pipeline

Pipeline canonique:

```text
source.wex
  -> tokens
  -> AST
  -> HIR
  -> NameGraph
  -> TypedIR
  -> RenderIR
  -> WexMIR for interactive effects
  -> PatchPlan
  -> HtmlPlan + CssPlan + WasmPlan + BindingPlan + ReportPlan
  -> .html + .css + .deferred.css + .wasm + .bindings.json + .patch.json + .wexload.json + report.json
```

Règle centrale: les phases aval consomment uniquement la représentation vérifiée de la phase précédente. Cela empêche les emitters HTML/CSS/Wasm de réinterpréter chacun les composants avec leurs propres règles.

Le pipeline suit la norme observée dans les grands compilateurs: syntaxe proche source, IR canonique, résolution de noms séparée, IR typée, IR spécialisée pour le domaine, backend remplaçable et vérification d'artefacts. Pour Wex, cela donne:

- `NameGraph` est la source de vérité pour types, composants, imports, params, handlers, classes scoped et bindings locaux.
- `TypedIR` est le contrat entre checker et lowerers.
- `RenderIR` garde la sémantique web HTML/CSS/accessibilité/sécurité.
- `WexMIR` garde l'interactivité sous forme CFG-like: blocks, statements, terminators, effets, cleanup.
- `PatchPlan` est l'IR DOM canonique; les mutations runtime sont batchées.
- `WasmPlan` est le contrat backend; Rust généré est le backend MVP, pas le contrat du langage.

## 4. Parser Strategy

Wex utilise un parser écrit à la main en Rust pour le langage Wex, avec une approche recursive descent et parsing d'expressions adapté aux précédences. Ce choix suit la logique des grands compilateurs système: contrôle fin des erreurs, diagnostics précis, récupération locale, gestion propre des spans et messages conçus pour développeurs et agents IA.

HTML et CSS ne sont pas traités comme des strings opaques:

- Wex possède sa syntaxe de composants et son AST.
- Les noms d'éléments, attributs, règles de nesting, escaping et contraintes d'accessibilité sont validés par `html_semantics`.
- Les sélecteurs, déclarations, valeurs, at-rules, media queries et tokens sont validés par `css_semantics`.
- Tailwind est supporté par un `tailwind_adapter`, pas par une dérivation spéciale qui court-circuite CSS.

Références de compatibilité:

- WHATWG HTML parsing/tokenization/tree construction.
- W3C CSS Syntax.
- Comportement attendu des navigateurs modernes du baseline MVP.

## 5. MVP Grammar Contract

La grammaire MVP est `ProductCard`-first. Elle doit être assez complète pour prouver le rendu de composant, mais elle ne doit pas embarquer trop tôt tout le langage applicatif.

Top-level accepté:

```text
Program
  Item*

Item
  TypeDecl
  ClientComponentDecl
  ImportDecl?
  Comment
```

Déclarations acceptées:

```text
TypeDecl
  "type" TypeName "=" ObjectType

ObjectType
  "{" FieldDecl* "}"

FieldDecl
  fieldName ":" TypeExpr

ClientComponentDecl
  "client" "component" ComponentName "(" ParamList? ")" ComponentBody

ComponentBody
  "{" ViewBlock StyleScopedBlock? "}"
```

Règles:

- `server component`, routing, data loading, forms complètes et package declarations sont hors MVP.
- `ImportDecl` est optionnel et limité aux stubs nécessaires au demo.
- Les champs utilisent toujours la forme stricte `name: Type`; l'absence de `:` est rejetée.

`view` accepté:

```text
ViewBlock
  "view" Block

ViewNode
  ElementCall
  TextExpr
  TextCall
  FragmentBlock
  IfBlock
  MatchBlock

ElementCall
  HtmlTag "(" AttributeList? ")" Block?

Attribute
  AttributeName ":" AttributeValue

ClassValue
  ScopedClassRef
  "[" ClassItem* "]"
  "tw" "(" TailwindValue ")"

ClassItem
  ScopedClassRef ("when" CheckedCondition)?
```

Règles:

- les éléments `article(...) { ... }`, `button(...) { ... }`, `img(...)` sont des appels HTML typés;
- les enfants valides sont éléments, texte, `text(...)`, `fragment`, `if/else`, `match`;
- `for` reste hors `ProductCard` MVP et devient la première extension de rendu post-ProductCard;
- les attributs `data-*` sont acceptés mais typés comme sérialisation HTML sûre;
- les attributs ARIA sont acceptés via table `html_semantics`;
- les handlers sont acceptés uniquement sous forme lambda, par exemple `onClick: event => cart.add(product.id)`;
- une expression qui exécute une action pendant le render n'est pas un handler valide.

Expressions acceptées:

```text
Expr
  Identifier
  FieldAccess
  StringLiteral
  InterpolatedString
  IntLiteral
  BoolLiteral
  EqualityExpr
  ComparisonExpr
  UnaryNot
  FunctionCall
  HandlerLambda
  IfExpr?
  MatchExpr

Pattern
  Some(identifier)
  None
```

Règles:

- pas d'expression JavaScript arbitraire;
- `Option<T>` doit être ouvert par `match`, `if is Some`, ou mécanisme explicitement vérifié;
- les conditions de classe, attribut et rendu restent des `CheckedExpr`;
- les appels de fonction portent un `EffectSet` vérifié.

`style scoped` accepté:

```text
StyleScopedBlock
  "style" "scoped" "{" StyleItem* "}"

StyleItem
  StyleRule
  MediaRule

StyleRule
  ScopedSelector "{" CssDeclaration* "}"

CssDeclaration
  CssProperty ":" CssValue ";"

CssValue
  CssLiteral
  TokenCall
  CheckedInterpolation?
```

Inline style accepté:

```wex
div(
  style: {
    display: flex;
    gap: token(space.2);
  }
) { ... }
```

Tailwind accepté:

```wex
div(
  class: tw([
    "grid gap-3 rounded-md border"
    "opacity-50" when product.stock == 0
  ])
) { ... }
```

Règles:

- `style: { ... }` est la syntaxe canonique MVP;
- `style(...)` est différé post-MVP;
- CSS scoped, inline style et Tailwind passent par validation dédiée avant `RenderIR`;
- toute valeur CSS dynamique issue de contenu utilisateur doit être validée ou rejetée;
- Tailwind dynamique inconnu est reporté, pas silencieusement accepté.

## 6. Rust Workspace Shape

Structure physique MVP:

```text
wex/
  crates/
    wexc/              # CLI compiler
    wex_compiler/      # parser, checks, IR, emitters
    wex_runtime_wasm/  # runtime Rust/Wasm standard + template généré
    wex_test_support/  # helpers snapshots/fixtures
```

Structure logique dans `wex_compiler`:

```text
syntax              # source files, spans, lexer, tokens, parser
ast                 # AST non typé
hir                 # AST désucré canonique avant typage avancé
name_graph          # binder: types, composants, imports, params, handlers, locals
typed_ir            # sortie typée vérifiée du checker
types               # types Wex, Option, functions, effects
check               # type checking, effect checking, security gates
html_semantics      # éléments/attributs HTML, URL, a11y, escaping
css_semantics       # CSS syntax, scoped CSS, inline style safety
tailwind_adapter    # validation et extraction des classes tw()
ir                  # checked IR + RenderIR
wex_mir             # IR interactivité: events, effects, state, ownership, cleanup
patch_plan          # mutations DOM possibles, batchées et traçables
lower               # AST typé -> RenderIR -> plans
capabilities        # tables HTML/CSS/Web API/baseline en JSON inspectable et maps Rust statiques
emit_html           # HtmlPlan -> HTML direct
emit_css            # CssPlan -> CSS direct
emit_wasm           # WasmPlan -> Rust runtime crate -> .wasm
bindings            # BindingPlan -> .bindings.json
wasm_loading        # manifest de chargement Wasm différé/non bloquant
report              # ReportPlan -> report.json / diagnostics
```

## 6.1 Compiler Tooling Normatif

Wex expose les phases du compilateur comme API de diagnostic et de tooling:

```text
wexc inspect --emit tokens|ast|hir|name-graph|typed-ir|render-ir|wex-mir|patch-plan|html-plan|css-plan|wasm-plan|bindings|report <file.wex>
wexc verify report.json
wexc verify --strict dist/
```

Ces commandes ne sont pas du debug temporaire. Elles sont le mécanisme standard pour agents IA, CI, benchmark, audits sécurité et compatibilité.

On garde peu de crates au MVP pour éviter la friction. Les modules internes ont déjà des frontières strictes; ils pourront devenir des crates séparées quand le langage grandira.

## 7. RenderIR Contract

`RenderIR` est l'arbre canonique vérifié qui relie le langage Wex aux sorties HTML, CSS, Wasm et rapport. Il n'est pas du HTML avec des métadonnées. Il garde les preuves nécessaires pour que les emitters n'aient pas à refaire les décisions de sécurité, typage, accessibilité ou compatibilité.

Forme conceptuelle:

```text
RenderComponent
  id: ComponentId
  name: "ProductCard"
  props: CheckedProps
  root: RenderNode
  styles: CheckedStyleSheet
  handlers: HandlerBinding[]
  evidence: ComponentEvidence
```

`RenderNode` minimal:

```text
RenderNode
  node_id: NodeId
  span: SourceSpan
  kind: Element | Text | Fragment | Conditional | Match
  staticness: Static | Dynamic | Interactive
  html: HtmlElementFacts
  attrs: CheckedAttribute[]
  classes: ClassBinding[]
  inline_style: InlineStyleBlock?
  children: RenderNode[]
  accessibility: A11yFacts
  security: SecurityEvidence
```

`CheckedAttribute` minimal:

```text
CheckedAttribute
  name: HtmlAttributeName
  value: ConstValue | CheckedExpr
  value_type: WexType
  escaping: Escaped | Trusted | UrlChecked | CssChecked
  required_by_a11y: bool
```

`HandlerBinding` minimal:

```text
HandlerBinding
  node_id: NodeId
  event: Click | Input | Submit | ...
  payload_type: EventPayloadType
  effect_set: EffectSet
  wasm_entrypoint: WasmSymbol
  host_bindings: WebApiBindingNeed[]
  cleanup_owner: ComponentInstance
```

Classes et styles:

```text
ClassBinding =
  ScopedClassRef(name, condition?)
  | TailwindClassSet(classes, condition?)

InlineStyleBlock
  declarations: CheckedCssDeclaration[]
  source: StaticOnly | DynamicChecked
```

Règles:

- chaque `RenderNode` a un `NodeId` stable pour snapshots, rapports et bindings;
- les handlers ne sont jamais stockés comme strings exécutables;
- les conditions restent des expressions vérifiées;
- les branches conditionnelles sont abaissées séparément;
- les classes scoped, Tailwind et styles inline partagent les mêmes preuves CSS;
- `SecurityEvidence` doit être complet avant émission;
- un `RenderIR` incomplet ne peut produire aucun plan.

Exemple simplifié pour le bouton `ProductCard`:

```text
RenderNode button#n42
  staticness: Interactive
  attrs:
    type = "button" : String
    disabled = product.stock == 0 : Bool
    aria-label = "Ajouter {product.name} au panier" : AccessibleName
  classes:
    ScopedClassRef(buyButton)
    ScopedClassRef(disabled, condition: product.stock == 0)
  children:
    Conditional(
      condition: product.stock == 0,
      then: Text("Indisponible"),
      else: Text("Ajouter")
    )
  handler:
    onClick -> wasm ProductCard_on_click_n42
    effects: storage
    host_bindings: click.event
  security:
    event_handler_checked
    no_render_side_effect
  accessibility:
    interactive_name: present
```

## 8. Output Contracts

`HtmlPlan`:

- émet uniquement du HTML échappé ou explicitement trusted;
- marque les zones statiques avec `hydration: none` dans le rapport;
- refuse `href/src` dangereux;
- refuse les contrôles interactifs sans nom accessible.

`CssPlan`:

- émet du CSS scoped direct;
- valide propriétés, valeurs, pseudo-sélecteurs, media queries et `token(...)`;
- refuse les valeurs inline non sûres;
- signale les classes manquantes sauf classes validées par Tailwind.

`WasmPlan`:

- génère une crate/runtime Rust dédiée au composant;
- compile via `cargo build --target wasm32-unknown-unknown`;
- contient uniquement l'interactivité nécessaire;
- liste les Web API bindings requis.

`ReportPlan`:

- prouve sécurité, accessibilité, performance et compatibilité;
- liste `wasm`, `rust_runtime`, `native_css`, `web_api_binding`, `optional_targets`, `community_extensions_js`;
- consomme `capabilities` pour publier les tables versionnées et refuser les stratégies/bindings non approuvés;
- doit produire `js_dependency: []` pour le chemin core MVP.

## 9. Report.json Contract

`report.json` est un artefact machine-readable versionné. Il sert à trois publics: développeur humain, CI, et agents IA. Il doit permettre de répondre sans ambiguïté à ces questions:

- qu'est-ce qui a été généré;
- quelles features utilisent HTML, CSS, Wasm, Rust runtime ou Web API binding;
- est-ce que le core dépend de JavaScript;
- quelles règles sécurité/a11y/performance sont passées ou bloquées;
- quel `RenderIR NodeId` explique chaque décision.

Forme MVP:

```json
{
  "schema_version": "wex.report.v1",
  "compiler": {
    "name": "wexc",
    "version": "0.1.0"
  },
  "component": {
    "name": "ProductCard",
    "source": "ProductCard.wex"
  },
  "outputs": {
    "html": "ProductCard.html",
    "css": "ProductCard.css",
    "wasm": "ProductCard.wasm",
    "bindings": "ProductCard.bindings.json"
  },
  "core": {
    "js_dependency": [],
    "js_dependency_bytes": 0,
    "uses_application_js": false,
    "uses_js_framework_runtime": false
  },
  "targets": {
    "native_html": ["n1", "n2", "n7"],
    "native_css": ["productCard", "buyButton"],
    "wasm": ["handler:ProductCard_on_click_n42"],
    "rust_runtime": ["component_instance", "listener_registry"],
    "web_api_binding": ["click.event"],
    "optional_targets": ["javascript"],
    "community_extensions_js": []
  },
  "security": {
    "status": "passed",
    "gates": {
      "unsafe_html": "passed",
      "unsafe_css": "passed",
      "url_checks": "passed",
      "event_handlers": "passed",
      "client_effects": "passed",
      "dom_lifetime": "passed"
    }
  },
  "accessibility": {
    "status": "passed",
    "gates": {
      "image_alt": "passed",
      "interactive_names": "passed",
      "aria_names": "passed"
    }
  },
  "performance": {
    "hydration": {
      "static_nodes": ["n1", "n2", "n7"],
      "interactive_nodes": ["n42"],
      "strategy": "none_for_static_nodes"
    },
    "initial_transfer": {
      "html_bytes": 0,
      "css_bytes": 0,
      "wasm_bytes": 0,
      "js_bytes": 0
    }
  },
  "browser_baseline": {
    "chrome": ">=120",
    "edge": ">=120",
    "firefox": ">=120",
    "safari": ">=17",
    "ios_safari": ">=17",
    "chrome_android": ">=120"
  },
  "diagnostics": []
}
```

Règles:

- `schema_version` est obligatoire et stable.
- `core.js_dependency` doit être `[]` pour réussir le MVP.
- `core.js_dependency_bytes` doit être `0` pour réussir le MVP.
- Les cibles JavaScript optionnelles sont permises uniquement dans `targets.optional_targets`.
- Les extensions communautaires JS sont permises uniquement dans `targets.community_extensions_js`, jamais dans `core`.
- Chaque entrée liée à un node doit référencer un `RenderIR NodeId`.
- Les Web API bindings doivent être listés explicitement; leur croissance inattendue doit pouvoir faire échouer la CI.
- Un rapport avec `security.status != "passed"` ne peut pas accompagner une émission HTML/CSS/Wasm valide.
- Un rapport avec `accessibility.status != "passed"` échoue le MVP.

Gates CI minimum:

```text
fail if core.js_dependency_bytes > 0
fail if core.js_dependency != []
fail if security.status != "passed"
fail if accessibility.status != "passed"
fail if outputs.wasm is missing for interactive component
fail if targets.web_api_binding contains an unapproved binding
```

## 10. Web API Binding Strategy

Le navigateur reste l'hôte du DOM et de certaines APIs web. Wex doit donc générer une frontière hôte minimale, traçable et remplaçable, au lieu de prétendre que le `.wasm` peut tout piloter seul dans les navigateurs actuels.

Règle architecturale:

```text
Wex core logic -> Rust/Wasm runtime
Browser-owned capability -> WebApiBindingNeed
Application behavior -> never JavaScript in core path
```

Bindings MVP autorisés:

```text
click.event
listener.attach
listener.detach
dom.handle
component.unmount
```

Chaque binding généré doit indiquer:

```text
WebApiBindingNeed
  name
  browser_surface
  render_node_id?
  wasm_entrypoint?
  ownership
  cleanup_required
  approved_by_architecture: bool
```

Exemple pour `onClick`:

```text
button#n42
  HandlerBinding:
    event: click
    wasm_entrypoint: ProductCard_on_click_n42
    host_bindings:
      click.event
      listener.attach
      listener.detach
    cleanup_owner: ComponentInstance
```

Règles:

- les bindings Web API sont listés dans `report.json`;
- les bindings ne comptent pas comme `core.js_dependency` s'ils restent générés, minimaux, non applicatifs et approuvés;
- aucun comportement métier ne peut vivre dans le binding;
- toute expansion de l'allowlist échoue en CI tant qu'une décision d'architecture ne l'approuve pas;
- si un navigateur expose demain une voie Wasm plus directe, seul ce module de frontière doit changer.

Sources de référence:

- WebAssembly fait partie de la plateforme web ouverte et interagit avec les Web APIs de l'hôte.
- Les APIs DOM/CSSOM/events sont des surfaces navigateur séparées de l'exécution Wasm.
- L'intégration browser standard de Wasm passe par les APIs WebAssembly du navigateur.

## 11. Compatibility And Feature Fallback

Chaque feature déclare sa stratégie de compatibilité. Le compilateur ne peut pas cacher qu'une fonctionnalité nécessite un binding, un adapter ou une cible optionnelle.

Stratégies acceptées:

```text
native_html
native_css
wasm
rust_runtime
wasm+web_api_binding
adapter
optional_javascript
rejected
```

Règle core:

```text
core MVP feature cannot require optional_javascript
```

Matrice MVP:

```text
HTML element emission        -> native_html
HTML escaping                -> native_html + compiler
typed HTML attributes        -> native_html + compiler
data-* attributes            -> native_html + compiler
ARIA attributes              -> native_html + html_semantics
scoped CSS                   -> native_css
inline style: { ... }        -> native_css + css_semantics
Tailwind tw(...)             -> adapter
conditional static render    -> native_html when decidable
conditional dynamic render   -> wasm+web_api_binding
onClick handler              -> wasm+web_api_binding
component instance state     -> rust_runtime
listener cleanup             -> rust_runtime + web_api_binding
unsafe raw HTML              -> rejected unless TrustedHtml
unsafe dynamic CSS           -> rejected unless CssChecked
optional JS compilation      -> optional_javascript outside core
```

Capability tables:

```text
html_capabilities.v1
css_capabilities.v1
web_api_bindings.v1
tailwind_adapter.v1
browser_baseline.v1
```

Règles:

- les tables sont versionnées;
- les tables existent en JSON généré pour inspection/outillage et en maps Rust statiques pour les checks compiler;
- le baseline MVP reste Chrome/Edge/Firefox >=120, Safari/iOS Safari >=17, Chrome Android >=120;
- une feature unsupported doit être abaissée vers une alternative native, passer par un binding approuvé, ou être rejetée;
- le rapport liste la stratégie retenue pour chaque feature;
- les choix `adapter` et `optional_javascript` sont visibles dans le rapport;
- `optional_javascript` ne peut jamais être requis pour le chemin core.

## 12. DOM And Memory

Le DOM est une ressource externe contrôlée, pas une mémoire libre manipulée directement.

Modèle runtime:

- chaque composant instancié possède ses signaux, effets, listeners et refs;
- les DOM handles sont typés et opaques;
- les handles ne sont pas exposés comme pointeurs ou valeurs persistantes libres;
- les refs DOM ne peuvent pas sortir de la durée de vie du composant;
- `unmount` libère listeners, timers, effets et refs;
- les valeurs Web API sont empruntées ou explicitement retenues.

Point important navigateur: aujourd'hui, les navigateurs exposent le DOM comme API hôte. Wex ne doit pas cacher cette réalité. L'architecture modélise donc les interactions DOM/events/focus comme une frontière `web_api_binding`, générée, minimale et reportée. Ce n'est pas un runtime applicatif JS ni une dépendance du langage; c'est une frontière hôte remplaçable si les navigateurs exposent demain des bindings Wasm plus directs.

## 13. Security Gates

Les erreurs suivantes bloquent l'émission:

- HTML brut non trusted;
- URL pouvant produire `javascript:` ou schéma dangereux;
- `img` sans `alt`;
- élément interactif sans nom accessible;
- event handler qui exécute une action pendant le render;
- `Option<T>` utilisé sans unwrap explicite;
- effet interdit dans `client component`;
- CSS inline interpolé depuis contenu utilisateur non validé;
- DOM ref qui échappe la durée de vie du composant;
- extension JS communautaire non déclarée ou non sandboxée.

## 14. Tailwind Compatibility

Tailwind est supporté comme dialecte de classes utilitaires:

```wex
class: tw([
  "grid gap-3 rounded-md border"
  "opacity-50 cursor-not-allowed" when product.stock == 0
])
```

Règles:

- les classes statiques sont extraites et reportées;
- les classes conditionnelles gardent leur condition dans `RenderIR`;
- les classes inconnues ou dynamiques sont signalées;
- Tailwind ne remplace pas `CssPlan`;
- le chemin core reste capable d'émettre CSS direct sans Tailwind.

## 15. Testing Spine

Tests MVP obligatoires:

- lexer/token snapshots;
- parser snapshots sur `ProductCard`;
- diagnostics négatifs pour erreurs de syntaxe;
- typed AST snapshots;
- security rejection fixtures;
- RenderIR snapshots;
- HTML snapshot avec escaping;
- CSS snapshot scoped;
- Wasm smoke test: la crate générée compile en `wasm32-unknown-unknown`;
- report snapshot vérifiant `js_dependency: []`.
- Web API binding allowlist snapshot;
- feature fallback matrix snapshot.

## 16. Architecture Decisions

### AD-1 Typed Compiler Pass Pipeline

- Binds: source -> tokens -> AST -> typed AST -> checked IR -> RenderIR -> plans -> outputs.
- Prevents: emitters qui consomment l'AST brut et divergent sur les checks.
- Rule: chaque phase aval accepte uniquement la représentation vérifiée de la phase précédente.

### AD-2 Canonical RenderIR

- Binds: `RenderIR` est la représentation canonique avant HTML/CSS/Wasm/report.
- Prevents: quatre emitters qui interprètent différemment le même composant.
- Rule: `HtmlPlan`, `CssPlan`, `WasmPlan` et `ReportPlan` dérivent tous du même `RenderIR`.

### AD-3 Wasm Emission Via Generated Rust Runtime Crate

- Binds: `WasmPlan -> Rust source/runtime crate -> cargo wasm32-unknown-unknown -> .wasm`.
- Prevents: backend Wasm bas niveau prématuré et `.wasm` repoussé après le MVP.
- Rule: le MVP émet un `.wasm` réel via Rust; WAT/direct Wasm reste réservé aux tests et optimisations futures.

### AD-4 Compiler-Grade Parser And Browser-Aligned HTML/CSS

- Binds: parser Wex écrit à la main en Rust; HTML/CSS validés par tokenizers/validators dédiés.
- Prevents: parsing fragile par strings, regex ou règles HTML/CSS inventées.
- Rule: Wex suit une approche frontend de compilateur et aligne HTML/CSS sur WHATWG HTML et W3C CSS Syntax.

### AD-5 Frontend Phase Separation

- Binds: lexer, parser, semantic analysis et lowering sont des phases séparées.
- Prevents: mélange syntaxe/sémantique qui rend les diagnostics et checks sécurité imprévisibles.
- Rule: le parser peut récupérer des erreurs syntaxiques; les erreurs sémantiques ou sécurité bloquent l'émission.

### AD-6 Browser-Aligned HTML/CSS Semantics

- Binds: `html_semantics` et `css_semantics` possèdent les règles navigateur.
- Prevents: compatibilité universelle déclarée mais non testable.
- Rule: éléments, attributs, nesting, escaping, CSS declarations, selectors et at-rules passent par tables de compatibilité.

### AD-7 Tailwind Adapter

- Binds: Tailwind est supporté via `tailwind_adapter`.
- Prevents: Tailwind qui remplace ou court-circuite le pipeline CSS.
- Rule: classes inconnues ou dynamiques sont reportées; CSS direct reste le chemin core.

### AD-8 Small Rust Workspace

- Binds: `wexc`, `wex_compiler`, `wex_runtime_wasm`, `wex_test_support`.
- Prevents: sur-découpage en crates avant preuve du vertical slice.
- Rule: les frontières strictes sont d'abord des modules internes, extractibles plus tard.

### AD-9 Compiler Module Boundaries

- Binds: `syntax`, `ast`, `types`, `check`, `html_semantics`, `css_semantics`, `tailwind_adapter`, `ir`, `lower`, `emit_*`, `report`.
- Prevents: modules qui relisent la source ou sautent les représentations vérifiées.
- Rule: aucun module d'émission ne manipule de raw source string.

### AD-10 Checked Output Plans

- Binds: `HtmlPlan`, `CssPlan`, `WasmPlan`, `ReportPlan`.
- Prevents: sortie générée sans preuve de sécurité, performance ou compatibilité.
- Rule: aucune sortie finale n'est produite sans plan vérifié.

### AD-11 DOM As Host Boundary

- Binds: DOM/events/focus sont modélisés comme `web_api_binding`.
- Prevents: confusion entre frontière navigateur nécessaire et dépendance JS applicative.
- Rule: chaque besoin hôte apparaît dans `ReportPlan`; aucun runtime framework JS n'est autorisé dans le core.

### AD-12 Component-Owned Runtime Memory

- Binds: ownership par instance de composant pour signals, effects, listeners et refs.
- Prevents: refs DOM échappées, listeners oubliés, timers non nettoyés.
- Rule: `unmount` libère toutes les ressources détenues par l'instance.

### AD-13 Compiler-Grade Tests

- Binds: snapshots parser/IR/output, diagnostics négatifs, Wasm smoke tests, fixtures sécurité.
- Prevents: langage qui semble marcher seulement sur le happy path.
- Rule: chaque règle bloquante a au moins un test négatif.

### AD-14 RenderIR Node Evidence

- Binds: `NodeId`, spans, staticness, attributs typés, preuves sécurité/a11y.
- Prevents: `RenderIR` réduit à du HTML annoté.
- Rule: chaque node vérifié porte les faits nécessaires aux plans aval.

### AD-15 HandlerBinding

- Binds: handlers comme records typés avec payload, effets, entrypoint Wasm, bindings hôte et cleanup.
- Prevents: handlers stockés comme strings exécutables ou appels render-time.
- Rule: un event handler valide est une lambda vérifiée abaissée vers Wasm.

### AD-16 Checked Conditional Rendering

- Binds: conditions comme `CheckedExpr`, branches abaissées séparément.
- Prevents: perte de typage ou de sécurité dans `if/else` et `match`.
- Rule: branches statiques peuvent aller vers HTML; toggles dynamiques appartiennent au runtime Wasm.

### AD-17 Normalized Class And Style Data

- Binds: `ScopedClassRef`, `TailwindClassSet`, `InlineStyleBlock`, `CssRuleRef`.
- Prevents: CSS scoped, Tailwind et inline style validés par règles différentes.
- Rule: toutes les classes/styles partagent les mêmes preuves CSS avant émission.

### AD-18 Versioned Report Artifact

- Binds: `report.json` versionné depuis `ReportPlan`.
- Prevents: rapport narratif impossible à exploiter en CI ou par agents.
- Rule: le rapport inclut identité, sorties, target mapping, sécurité, a11y, performance, compatibilité et diagnostics.

### AD-19 Zero Core JS Gate

- Binds: `core.js_dependency: []` et `core.js_dependency_bytes: 0`.
- Prevents: dépendance JS core masquée par une couche optionnelle.
- Rule: le MVP échoue si le chemin core requiert JavaScript.

### AD-20 Traceable Report Entries

- Binds: rapport traçable vers `RenderIR NodeId` et spans source.
- Prevents: diagnostics ou preuves impossibles à relier au code.
- Rule: chaque entrée node-level référence un `NodeId`.

### AD-21 CI Policy Gates

- Binds: CI peut échouer sur rapport.
- Prevents: régression invisible de JS, sécurité, a11y ou bindings.
- Rule: nonzero core JS, sécurité/a11y failed, Wasm manquant ou binding non approuvé font échouer le build.

### AD-22 ProductCard-First Grammar

- Binds: grammaire MVP limitée au vertical slice `ProductCard`.
- Prevents: expansion prématurée vers tout le langage applicatif.
- Rule: seuls types, `client component`, `view`, `style scoped`, comments et imports de stubs sont acceptés.

### AD-23 View Grammar

- Binds: éléments comme appels HTML typés avec attributs nommés et children en blocs.
- Prevents: JSX implicite ou HTML brut non vérifié.
- Rule: children valides = éléments, texte, `text(...)`, `fragment`, `if/else`, `match`.

### AD-24 Expression Grammar

- Binds: identifiants, field access, strings interpolées, ints, bools, comparaisons, appels, lambdas handlers, Option patterns.
- Prevents: expressions JavaScript arbitraires dans le langage.
- Rule: toute expression est typée et checked avant lowering.

### AD-25 Style Grammar

- Binds: `style scoped`, `style: { ... }`, `token(...)`, pseudo selectors, media queries, `tw(...)`.
- Prevents: injection CSS ou style dynamique opaque.
- Rule: CSS dynamique unsafe est rejeté avant `RenderIR`.

### AD-26 Generated Web API Bindings

- Binds: bindings hôte générés pour events, DOM handles, focus et lifecycle.
- Prevents: application JS introduit sous couvert d'interop navigateur.
- Rule: bindings sont minimaux, générés, reportés et séparés de `core.js_dependency`.

### AD-27 Web API Binding Allowlist

- Binds: `click.event`, `listener.attach`, `listener.detach`, `dom.handle`, `component.unmount`.
- Prevents: croissance silencieuse de l'interop hôte.
- Rule: tout binding hors allowlist échoue en CI jusqu'à décision d'architecture.

### AD-28 Event-Driven DOM Mutation

- Binds: mutations DOM MVP détenues par Rust/Wasm runtime.
- Prevents: hydratation générale ou runtime JS pour statique.
- Rule: HTML statique est émis directement et n'est pas réhydraté par défaut.

### AD-29 Versioned Browser Capability Tables

- Binds: `html_capabilities.v1`, `css_capabilities.v1`, `web_api_bindings.v1`, `browser_baseline.v1`.
- Prevents: compatibilité navigateur non reproductible.
- Rule: unsupported = alternative native, binding approuvé ou diagnostic bloquant.

### AD-30 Declarative Feature Fallback

- Binds: stratégie par feature: `native_html`, `native_css`, `wasm`, `rust_runtime`, `wasm+web_api_binding`, `adapter`, `optional_javascript`, `rejected`.
- Prevents: fallback JS implicite.
- Rule: une feature core MVP ne peut pas exiger `optional_javascript`.

### AD-31 Strict Type Field Syntax

- Binds: déclarations de champs sous la forme `field_name: TypeExpr`.
- Prevents: ambiguïté parser et diagnostics fragiles autour des déclarations de type.
- Rule: l'absence de `:` dans un champ de type est rejetée dès le MVP.

### AD-32 For Rendering Deferred After ProductCard

- Binds: `for` hors `ProductCard` MVP mais première extension de rendu post-ProductCard; implémenté après le MVP via HIR.
- Prevents: élargissement prématuré du vertical slice tout en oubliant les listes.
- Rule: `for item in items { ... }` passe par `HIR`, exige `Array<T>`, bind `item: T`, puis s'abaisse en `RenderNodeKind::Repeated`.

### AD-33 Capability Tables In JSON And Rust

- Binds: tables de compatibilité maintenues en JSON généré et maps Rust statiques.
- Prevents: choix entre outillage inspectable et checks compiler rapides.
- Rule: JSON sert à inspection/outillage/reporting; Rust static maps servent aux validations du compilateur.

### AD-34 HIR Before Syntax Expansion

- Binds: `HIR` entre `AST` et typage/lowering pour normaliser la syntaxe utilisateur.
- Prevents: duplication des règles de désucrage dans parser, checker, lowerer et emitters.
- Rule: toute nouvelle syntaxe ergonomique (`for`, variantes de style, helpers HTML) doit être ramenée en HIR canonique avant checks avancés; `check_program` et `lower_program_to_render_ir` passent par HIR.

### AD-35 WexMIR For Interactivity

- Binds: `WexMIR` entre `RenderIR` et génération Rust/Wasm pour events, effects, state, ownership et cleanup.
- Prevents: codegen Rust direct qui accumule la sémantique runtime sans IR vérifiable.
- Rule: tout handler interactif doit avoir une entrée WexMIR traçable avant `WasmPlan`; `plan_wasm` passe par `plan_wex_mir`.

### AD-36 CLI Build Artifact Contract

- Binds: `wexc build --out <dir> <file.wex>` produit HTML, CSS, Wasm, bindings JSON et report JSON.
- Prevents: MVP seulement testable en interne sans artefacts développeur.
- Rule: la commande build doit exécuter les policy gates avant d'écrire un build considéré valide.

### AD-37 Manual JSON Until Dependency Is Justified

- Binds: JSON déterministe sans dépendance externe pour `report.json` et `.bindings.json` au MVP.
- Prevents: ajout prématuré de dépendances dans le core compiler.
- Rule: `serde` devient acceptable seulement quand les rapports deviennent assez riches pour justifier le coût et la surface API.

## 17. Deferred

Hors MVP:

- routing complet;
- forms comme primitive complète;
- data loading server/client;
- server components;
- package manager;
- DevTools;
- intégration Tailwind compiler complète;
- cible JavaScript optionnelle détaillée;
- backend WAT/Wasm direct;
- runtime keyed list diff pour `RenderNodeKind::Repeated`;
- bindings Wasm futurs plus directs vers DOM si la plateforme navigateur les standardise.

## 18. Remaining Questions

Aucune question bloquante restante. Les décisions post-benchmark sont consignées dans:

- `_bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md`
