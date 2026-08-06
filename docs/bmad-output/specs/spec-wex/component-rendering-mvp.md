# Component Rendering MVP

This companion defines the first Wex implementation slice before forms, routing, data fetching, or full app architecture. The goal is to prove component rendering with security-first compiler rules, direct HTML/CSS output, and Wasm only for required interactivity.

## MVP Goal

Compile one useful Wex component into:

1. direct HTML for static structure;
2. direct CSS for styles;
3. Wasm/Rust runtime output only for interactive behavior;
4. a compiler report proving security, accessibility, performance, and core `js_dependency: []`.

## Official Demo Component

The demo component is a ProductCard because it exercises props, typed HTML attributes, image rendering, text rendering, conditional button state, event handling, CSS, Tailwind compatibility, accessibility, and static-vs-interactive splitting.

```wex
type Product = {
  id: ProductId
  slug: Slug
  name: String
  category: String
  description: Option<String>
  imageUrl: Url
  price: Money
  stock: Int
}

type CartActions = {
  add: function(ProductId): Unit uses storage
}

client component ProductCard(product: Product, cart: CartActions) {
  view {
    article(
      class: productCard,
      data-product-id: product.id
    ) {
      a(
        class: productLink,
        href: "/products/{product.slug}",
        aria-label: "Voir {product.name}"
      ) {
        img(
          class: productImage,
          src: product.imageUrl,
          alt: "Photo de {product.name}",
          width: 480,
          height: 320
        )

        div(class: productContent) {
          p(class: productCategory) { product.category }
          h2(class: productTitle) { product.name }

          match product.description {
            Some(description) => p(class: productDescription) {
              description
            }
            None => fragment {}
          }

          div(class: productFooter) {
            span(class: productPrice) {
              product.price.format("EUR")
            }

            button(
              type: "button",
              class: [
                buyButton,
                disabled when product.stock == 0
              ],
              disabled: product.stock == 0,
              aria-label: "Ajouter {product.name} au panier",
              onClick: event => cart.add(product.id)
            ) {
              if product.stock == 0 {
                text("Indisponible")
              } else {
                text("Ajouter")
              }
            }
          }
        }
      }
    }
  }

  style scoped {
    productCard {
      overflow: hidden;
      border: 1px solid token(color.border);
      border-radius: 8px;
      background: token(color.surface);
    }

    productLink {
      display: block;
      color: inherit;
      text-decoration: none;
    }

    productImage {
      display: block;
      width: 100%;
      height: auto;
      aspect-ratio: 3 / 2;
      object-fit: cover;
    }

    productContent {
      display: grid;
      gap: 8px;
      padding: 16px;
    }

    productFooter {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
    }

    buyButton:disabled,
    buyButton.disabled {
      opacity: .5;
      cursor: not-allowed;
    }

    @media (width < 640px) {
      productContent {
        padding: 12px;
      }

      productFooter {
        align-items: stretch;
        flex-direction: column;
      }
    }
  }
}
```

## Security-First Compiler Rules

Security has priority over ergonomics for this slice.

The compiler must reject:

- raw HTML unless declared as `unsafe html` with a trusted/sanitized type;
- event handler attributes that receive non-handler expressions;
- string values passed to boolean attributes such as `disabled`;
- `href` values that can become `javascript:` URLs;
- image `src` values that are not typed as `Url` or validated string URLs;
- missing `alt` on `img`;
- icon-only or empty interactive elements without accessible names;
- use of `secret` or `database` effects in a `client component`;
- undeclared dependencies or effects used by render, event handlers, or computed values;
- DOM refs escaping component lifetime;
- inline style values that can inject unsafe CSS tokens;
- community JS extension use unless declared and sandboxed outside core.

## Strengths Kept From JS/TS

Wex should keep:

- component composition;
- direct value interpolation in markup;
- colocated view and style;
- conditional rendering;
- list rendering;
- event handlers near the element;
- Tailwind-compatible utility classes;
- optional JS compilation for projects that explicitly choose it.

## Parser MVP

The first parser only needs enough grammar for components.

Required top-level constructs:

- `type` declarations with strict `field: Type` object fields;
- `client component` declarations;
- `view` blocks;
- `style scoped` blocks;
- imports only if needed for demo stubbing;
- comments.

Required expression constructs:

- identifiers;
- field access: `product.name`;
- string literals with interpolation;
- integer literals;
- boolean literals;
- equality and comparison: `==`, `>`, `<`;
- unary `!`;
- function calls: `cart.add(product.id)`;
- lambdas for handlers: `event => ...`;
- `Option` match arms: `Some(x)`, `None`;
- ternary only if explicitly kept; otherwise prefer `if` in `view`.

Required view constructs:

- element calls: `article(...) { ... }`;
- text children: `{ product.name }`;
- explicit `text("...")`;
- `fragment {}`;
- `if` / `else`;
- `match`;
- class arrays with `when`;
- Tailwind `tw(...)` and `tw([ ... when condition ])`.

Post-ProductCard first extension:

- `for` list rendering with stable keys declared on the loop: `for item in items key item.id { ... }`.

Required style constructs:

- scoped class identifiers;
- declarations with CSS property names;
- token calls: `token(color.border)`;
- pseudo selectors: `buyButton:disabled`;
- media queries;
- basic numeric/unit values;
- color keywords and token values.

## AST MVP

The AST must preserve enough information for security, accessibility, and output generation.

Minimum node groups:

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
- `ForNode`;
- `Attribute`;
- `ClassExpr`;
- `StyleBlock`;
- `StyleRule`;
- `StyleDeclaration`;
- `EventHandlerExpr`;
- `EffectSet`;
- `Diagnostic`.

## Compiler Pipeline

Required stages:

1. **Lex/parse** Wex source into AST.
2. **Name resolution** for types, props, classes, tokens, components, and functions.
3. **Type checking** for props, expressions, attributes, events, `Option`, and `Result`.
4. **Effect checking** for render code, computed values, and handlers.
5. **Security checking** for URLs, raw HTML, unsafe CSS, event handlers, server-only effects, and extension use.
6. **Accessibility checking** for `img alt`, interactive names, disabled state semantics, ARIA names, and keyboard-relevant elements.
7. **Static/interactivity split** to identify HTML-only output, CSS-only output, and Wasm-required event behavior.
8. **HTML emission** for static component structure.
9. **CSS emission** for scoped CSS and optional Tailwind class pass-through.
10. **Wasm/Rust runtime plan** for event handlers and interactive state.
11. **Report emission** for performance, compatibility, security, accessibility, and JavaScript dependency.

## Output Contract

For the ProductCard demo, the compiler must produce:

- an HTML fragment for the non-interactive structure;
- a CSS file or CSS block for scoped styles;
- a real `.wasm` module for `onClick`, produced through the generated Rust runtime crate path;
- no required application JavaScript;
- a generated Web API binding only if necessary;
- a report showing `hydration: none` for static parts;
- a report showing `js_dependency: []` for the core path.

Example report shape:

```wex
compile report ProductCard {
  output {
    html: "ProductCard.html"
    css: "ProductCard.css"
    wasm: "ProductCard.wasm"
  }

  security {
    unsafe_html: none
    unsafe_css: none
    server_effects_in_client: none
    url_checks: passed
  }

  accessibility {
    image_alt: passed
    interactive_names: passed
    aria: passed
  }

  performance {
    hydration: none_for_static_nodes
    js_dependency: []
    initial_transfer_estimate: "<budget-required>"
  }

  compatibility {
    wasm: ["event.handler", "component.state"]
    rust_runtime: ["scheduler"]
    web_api_binding: ["click.event"]
    optional_targets: ["javascript"]
  }
}
```

## Acceptance Criteria

- The parser accepts the official ProductCard source.
- The parser rejects malformed element trees with useful diagnostics.
- The type checker rejects missing props, wrong attribute types, `Option` misuse, and invalid event handlers.
- The security checker rejects raw HTML, unsafe URLs, client access to server-only effects, and undeclared JS extension use.
- The accessibility checker rejects missing `img alt` and nameless interactive controls.
- The compiler emits direct HTML for static structure.
- The compiler emits direct CSS for scoped styles.
- The compiler isolates interactivity into Wasm/Rust runtime output.
- The report proves core `js_dependency: []`.
- The report separates static nodes from interactive nodes.

## Deferred Beyond Component MVP

- Full routing.
- Forms as a complete language primitive.
- Server data loading protocol.
- Full package manager.
- Full browser DevTools.
- Full Tailwind compiler integration beyond pass-through/checking.
- Cross-component state management.
- SSR/SSG app pipeline.
