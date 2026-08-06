# Addendum PRD: Wex Component Rendering

## Sources

- `/home/jojokes/Documents/programmation/projets/web/Wex/_bmad-output/planning-artifacts/briefs/brief-Wex-2026-08-05/brief.md`
- `/home/jojokes/Documents/programmation/projets/web/Wex/_bmad-output/planning-artifacts/briefs/brief-Wex-2026-08-05/addendum.md`
- `/home/jojokes/Documents/programmation/projets/web/Wex/_bmad-output/specs/spec-wex/SPEC.md`
- `/home/jojokes/Documents/programmation/projets/web/Wex/_bmad-output/specs/spec-wex/component-rendering-mvp.md`
- `/home/jojokes/Documents/programmation/projets/web/Wex/_bmad-output/specs/spec-wex/component-rendering-cases.md`

## Implémentation-Shaping Detail

Le PRD garde les exigences comportementales. Les choix d’implémentation détaillés restent ici pour l’architecture.

## Parser MVP Summary

Top-level:

- `type`;
- `client component`;
- `view`;
- `style scoped`;
- commentaires;
- imports optionnels pour stubs.

Expressions:

- identifiants;
- accès champ;
- interpolation string;
- littéraux integer/bool;
- comparaisons;
- `!`;
- appels;
- lambdas events;
- `Option` match arms.

View:

- element calls;
- attributs;
- children;
- `text()`;
- `fragment`;
- `if/else`;
- `match`;
- classes avec `when`;
- `tw()`.

Style:

- identifiants scoped;
- déclarations CSS;
- `token()`;
- pseudo-sélecteurs;
- media queries;
- unités basiques.

## AST MVP Summary

Nœuds minimum:

- `Program`;
- `TypeDecl`;
- `ComponentDecl`;
- `PropDecl`;
- `ViewBlock`;
- `ElementNode`;
- `TextNode`;
- `FragmentNode`;
- `IfNode`;
- `MatchNode`;
- `Attribute`;
- `ClassExpr`;
- `StyleBlock`;
- `StyleRule`;
- `StyleDeclaration`;
- `EventHandlerExpr`;
- `EffectSet`;
- `Diagnostic`.

## Compiler Pipeline Summary

1. Lex/parse.
2. Name resolution.
3. Type checking.
4. Effect checking.
5. Security checking.
6. Accessibility checking.
7. Static/interactivity split.
8. HTML emission.
9. CSS emission.
10. Sortie `.wasm` réelle pour l’interactivité.
11. Report emission.

## Security Priority

La sécurité est supérieure à l’ergonomie dans ce MVP. Si une règle de sécurité bloque un cas pratique, le PRD préfère une erreur explicite à une permissivité silencieuse.

## Deferred Architecture Questions

- Parser generator ou parser handwritten?
- AST typé en Rust dès le départ ou IR intermédiaire simplifié?
- Format exact de l’interface entre le `.wasm` émis et la liaison Web API minimale?
- Format exact du diagnostic machine-readable?
- Format exact du rapport compiler?

## Inline Style Decision

Syntaxe canonique MVP:

```wex
button(
  type: "button",
  class: buyButton,
  style: {
    background: token(color.accent),
    color: white,
    padding: 0 14px,
    border-radius: 6px
  }
) {
  text("Ajouter")
}
```

Raison:

- séparation claire entre attributs HTML et propriétés CSS;
- parsing plus simple;
- validation sécurité plus fiable;
- meilleur support des diagnostics.

Différé post-MVP:

```wex
style(
  background: token(color.accent),
  color: white
)
```

## Browser Baseline

MVP:

- Chrome >=120;
- Edge >=120;
- Firefox >=120;
- Safari >=17;
- iOS Safari >=17;
- Chrome Android >=120.

Post-MVP Option D:

- Chrome >=100;
- Edge >=100;
- Firefox >=100;
- Safari >=15;
- iOS Safari >=15.
