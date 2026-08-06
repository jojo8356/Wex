---
title: "Brief produit Wex"
status: draft
created: 2026-08-05
updated: 2026-08-05
---

# Brief produit: Wex

## Résumé

Wex est un langage frontend Wasm-first pour créer des pages web plus rapides, plus légères et plus sûres que les implémentations frontend lourdes en JavaScript. Wex n’est pas un framework JavaScript-first: son langage core, son runtime standard, son comportement de compilation et son modèle UI primitif ne doivent pas dépendre de JavaScript.

Wex démarre par le rendu de composants, parce que c’est là que se croisent correction frontend, sécurité, accessibilité, styles, interactivité et poids envoyé au navigateur. La première preuve est un composant de type `ProductCard` qui émet du HTML direct pour la structure statique, du CSS direct pour le style, et du runtime Wasm/Rust uniquement pour l’interactivité nécessaire.

Le pari produit: le web a besoin d’un langage frontend pensé pour les humains et les agents IA. Ce langage doit avoir une syntaxe peu ambiguë, des types stricts, des effets explicites, des diagnostics structurés et une sécurité imposée par le compilateur. Wex garde les forces du travail en composants JS/TS, mais retire les erreurs de rendu qui passent aujourd’hui dans le runtime, l’hydratation ou les conventions de framework.

## Problème

Le frontend moderne rend les composants faciles à écrire, mais difficiles à rendre fiables, sûrs et légers. JavaScript et JSX acceptent les données absentes, les attributs HTML mal typés, le rendu conditionnel ambigu, les keys instables, les handlers exécutés pendant le render, l’injection HTML unsafe, les typos de classes et les oublis d’accessibilité.

TypeScript améliore une partie du problème, mais ne change pas le modèle runtime. Il compile toujours vers JavaScript, dépend du niveau de strictness configuré, et ne peut pas toujours imposer les sémantiques DOM, l’accessibilité, le coût d’hydratation, les frontières client/server ou les comportements propres aux frameworks.

Ce problème devient plus important avec la génération de code par IA. Une IA peut produire rapidement des composants plausibles, mais du JavaScript plausible n’est pas forcément sécurisé, accessible, léger ou correctement rendu. Wex doit réduire l’espace où humains et IA peuvent écrire accidentellement des composants dangereux ou lourds.

## Solution

Wex fournit un langage frontend où le rendu de composants est vérifié statiquement avant d’arriver dans le navigateur. Les développeurs écrivent des composants typés avec des blocs `view` et `style` natifs. Le compilateur valide les props, `Option`/`Result`, les attributs HTML, les URLs, ARIA/accessibilité, le rendu conditionnel, les events, les effets, les frontières client/server, le CSS scoped, la compatibilité Tailwind et les budgets de performance.

Le premier MVP compile un composant officiel `ProductCard` en:

- HTML direct pour la structure statique;
- CSS direct pour les styles scoped;
- sortie Wasm/Rust uniquement pour l’interactivité;
- rapport compiler couvrant sécurité, accessibilité, performance, compatibilité et `js_dependency: []` pour le chemin core.

JavaScript reste possible comme cible de compilation optionnelle pour les équipes qui le veulent explicitement. Les extensions communautaires peuvent utiliser JavaScript seulement hors core, avec déclaration, sandboxing et visibilité dans les rapports.

## Différenciation

Wex est conçu autour de garanties de langage, pas de conventions de framework. Le core ne dépend pas de JavaScript. Wasm est la cible par défaut, et les capacités runtime manquantes doivent être construites en Rust/Wasm quand c’est possible plutôt que déléguées à du JavaScript applicatif.

Wex traite la sécurité comme la première priorité du compilateur pour le rendu de composants. Il rejette le HTML brut unsafe, les URLs dangereuses, les attributs booléens mal typés, les images sans `alt`, les contrôles interactifs sans nom accessible, les effets non déclarés, les effets server-only dans les composants client, les refs DOM qui sortent de leur lifetime, le CSS inline unsafe et les extensions JavaScript non déclarées.

Wex conserve aussi les forces pratiques du frontend actuel: composition de composants, interpolation directe dans le markup, colocation `view`/`style`, rendu conditionnel, rendu de listes, handlers proches des éléments, compatibilité Tailwind et sortie JavaScript optionnelle.

## Utilisateurs

Les utilisateurs principaux sont les développeurs frontend et les builders de langages/outils qui veulent des pages plus rapides sans perdre l’ergonomie des composants. Ils ont besoin d’un langage où le rendu correct est plus facile que le rendu simplement plausible.

Les utilisateurs secondaires sont les développeurs qui travaillent avec des agents IA. Pour eux, Wex devient une cible contrainte: l’IA peut générer des composants, et le compilateur peut refuser ce qui est unsafe, inaccessible, lourd ou sémantiquement invalide.

## Scope v1

Inclus:

- rendu de composants comme premier vertical slice;
- `ProductCard` comme composant démo officiel;
- parser pour `type`, `client component`, `view`, `style scoped`, expressions de base, `Option`, `match`, `if/else`, classes conditionnelles, handlers et compatibilité Tailwind;
- checks compiler pour types, effets, sécurité, accessibilité et séparation statique/interactif;
- sortie HTML directe;
- sortie CSS directe;
- plan ou sortie Wasm/Rust pour l’interactivité;
- rapport compiler prouvant `js_dependency: []` pour le core.

Hors scope v1:

- routing complet;
- langage complet de formulaires;
- protocole de chargement de données serveur;
- package manager;
- DevTools navigateur;
- intégration complète du compiler Tailwind;
- state management cross-component;
- pipeline SSR/SSG complet.

## Critères de succès

Wex réussit cette étape quand la démo `ProductCard` compile et démontre:

- HTML statique émis sans hydratation pour la structure non interactive;
- CSS émis directement depuis `style scoped`;
- interactivité isolée dans une sortie Wasm/Rust;
- erreurs de sécurité détectées à la compilation;
- erreurs d’accessibilité détectées à la compilation;
- patterns de rendu JSX/JS dangereux rejetés;
- `js_dependency: []` pour le chemin core;
- rapport séparant les nœuds statiques des nœuds interactifs.

## Questions ouvertes

- [ASSUMPTION] La baseline navigateur de Wex v1 n’est pas encore définie.
- [ASSUMPTION] La syntaxe courte du style inline n’est pas finalisée: arguments `style(...)` ou arguments de style directement au niveau de l’élément.

## Vision

Si Wex fonctionne, le chemin frontend par défaut devient HTML/CSS léger avec interactivité Wasm, plutôt qu’une hydratation JavaScript lourde. À long terme, Wex devient un langage web plus sûr que les agents IA peuvent générer de manière fiable et que les humains peuvent lire, déboguer et faire évoluer avec confiance.
