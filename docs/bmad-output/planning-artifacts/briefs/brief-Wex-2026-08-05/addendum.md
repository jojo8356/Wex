# Addendum: détail du rendu de composants Wex

Cet addendum conserve les détails qui orientent l’implémentation mais qui rendraient le brief trop lourd. Il sert d’entrée au PRD et à l’architecture.

## Contrat source

Source principale:

- `/home/jojokes/Documents/programmation/projets/web/Wex/_bmad-output/specs/spec-wex/SPEC.md`

Companions pertinents:

- `language-contract.md`
- `syntax-model.md`
- `runtime-compatibility.md`
- `component-rendering-cases.md`
- `component-rendering-mvp.md`

## Démo component rendering

Le composant officiel est `ProductCard`. Il doit exercer:

- props `Product` typées;
- `CartActions` typé;
- rendu d’image;
- description optionnelle via `Option`;
- état conditionnel du bouton;
- labels accessibles;
- CSS scoped;
- compatibilité Tailwind;
- handler d’événement typé;
- séparation statique/interactif.

## Rejets sécurité prioritaires

Le compilateur doit rejeter:

- HTML brut sans `unsafe html` et type trusted/sanitized;
- event handler recevant une expression qui n’est pas un handler;
- string passée à un attribut booléen;
- `href` pouvant devenir une URL `javascript:`;
- `src` image non typé ou non validé;
- `img` sans `alt`;
- contrôle interactif vide ou icon-only sans nom accessible;
- effets `secret` ou `database` dans un `client component`;
- dépendances ou effets non déclarés;
- ref DOM qui sort du lifetime du composant;
- valeurs de style inline pouvant injecter du CSS unsafe;
- extension JS non déclarée.

## Parser MVP

Constructs top-level requis:

- `type`;
- `client component`;
- `view`;
- `style scoped`;
- commentaires;
- imports seulement si nécessaires pour stubber la démo.

Expressions requises:

- identifiants;
- accès champ;
- interpolation string;
- littéraux integer et boolean;
- égalité/comparaison;
- `!`;
- appels de fonction;
- lambdas d’événement;
- arms `Option`.

View requis:

- appels d’éléments;
- enfants texte;
- `text()`;
- `fragment`;
- `if/else`;
- `match`;
- `for` optionnel;
- classes avec `when`;
- compatibilité Tailwind via `tw()`.

Style requis:

- identifiants de classes scoped;
- déclarations CSS;
- `token()`;
- pseudo-sélecteurs;
- media queries;
- valeurs numériques/unités.

## Pipeline compiler

Étapes requises:

1. Lexer/parser le source Wex en AST.
2. Résoudre les noms: types, props, classes, tokens, composants, fonctions.
3. Vérifier les types: props, expressions, attributs, events, `Option`, `Result`.
4. Vérifier les effets dans render, computed values et handlers.
5. Vérifier sécurité: URLs, HTML brut, CSS unsafe, handlers, effets server-only, extensions.
6. Vérifier accessibilité: `img alt`, noms interactifs, sémantique disabled, ARIA, éléments clavier.
7. Séparer structure statique et comportement interactif.
8. Émettre HTML.
9. Émettre CSS.
10. Planifier ou émettre le runtime Wasm/Rust.
11. Émettre les rapports sécurité, accessibilité, compatibilité, performance et dépendance JS.

## Critères d’acceptation

- Le parser accepte `ProductCard`.
- Le parser rejette les arbres d’éléments mal formés.
- Le type checker rejette props manquantes, attributs faux, mauvais usage de `Option`, handlers invalides.
- Le security checker rejette HTML brut, URLs unsafe, effets server-only côté client, extension JS non déclarée.
- L’accessibility checker rejette `img` sans `alt` et contrôles interactifs sans nom.
- Le compiler émet HTML et CSS directs.
- Le compiler isole l’interactivité dans une sortie Wasm/Rust.
- Le rapport prouve `js_dependency: []` pour le core.
- Le rapport sépare nœuds statiques et nœuds interactifs.
