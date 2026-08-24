# Wex Manual

Wex is a Wasm-first frontend language and compiler. Its first goal is to generate pages that are faster and lighter than JavaScript-heavy application shells: static HTML for content and SEO, native CSS for presentation, and Wasm for interactivity when behavior is needed.

JavaScript is not part of the Wex core runtime contract. It can exist as an optional compilation target or as a community extension layer, but core language features must declare how they work without depending on JavaScript. When a browser Web API requires JavaScript glue today, Wex keeps that code in a small host adapter and exposes the dependency in the generated report.

## Install and Build

From the repository root:

```sh
cargo build -p wexc --release
```

Run the compiler from Cargo:

```sh
cargo run -q -p wexc -- build --out dist fixtures/ProductCard.wex
```

Or run the release binary:

```sh
target/release/wexc build --out dist fixtures/ProductCard.wex
```

## Linux Man Page

The Linux manual page lives at:

```text
man/man1/wexc.1
```

Preview it locally:

```sh
man ./man/man1/wexc.1
```

Install it for the current user:

```sh
mkdir -p ~/.local/share/man/man1
cp man/man1/wexc.1 ~/.local/share/man/man1/wexc.1
mandb ~/.local/share/man
man wexc
```

## Command Overview

```sh
wexc build --out <dir> [--profile <dev|production>] [--component <Name>] [--site <absolute-url>] [--max-initial-bytes <N>] [--max-critical-css-bytes <N>] [--max-wasm-bytes <N>] [--max-host-boundary-calls <N>] <file.wex>
wexc build-project --config <wex-project.json> --out <dir> [--profile <dev|production>]
wexc verify [--strict] <dist-dir>
wexc serve [--dir <dist-dir>] [--host <host>] [--port <port>]
wexc inspect --emit <kind> [--component <Name>] <file.wex>
wexc tree [--component <Name>] <file.wex>
wexc init [--name <name>]
wexc add [--dev] <package>@<version>
wexc install [--frozen-lockfile]
wexc run [script] [-- args...]
wexc quality-lint --root <dir> [--rust-comments <ratchet|strict|off>]
```

## Build Profiles

`dev` is the default profile. It keeps readable HTML and CSS and writes audit-oriented artifacts that help inspect the compiler pipeline.

```sh
wexc build --out dist --profile dev fixtures/ProductCard.wex
```

`production` writes only public runtime artifacts, minifies HTML/CSS/generated host JS, uses one shared `wex.host.js`, and writes static Brotli/Gzip sidecars for deploy targets that can serve precompressed files.

```sh
wexc build --out dist --profile production --site https://example.com fixtures/ProductCard.wex
```

Production minification uses Rust crates, not a hand-written whitespace pass:

- HTML is minified with `minify-html`.
- CSS is minified with `lightningcss` when the CSS is standard parsable CSS.
- Generated host JS is compacted after emission.
- If a Wex-only CSS expression is not yet parsable by `lightningcss`, Wex keeps a conservative whitespace fallback so the build still works.
- Production outputs also include `.br` and `.gz` files for HTML, CSS, JS, JSON, XML, and Wasm artifacts.

## Serving Builds

Use `wexc serve` for local browser testing:

```sh
wexc serve --dir dist --host 127.0.0.1 --port 4173
```

The server serves static files with correct MIME types, including `application/wasm` for `.wasm`. It also maps `/` to `index.html` when present, or to the HTML artifact declared in `report.json`.

## Verification

`wexc verify` checks that a build output matches the report.

```sh
wexc verify --strict dist
```

Strict verification checks:

- output paths are safe and do not escape the build directory;
- required artifacts exist;
- static SEO metadata is present in HTML;
- canonical URLs and social preview URLs are absolute HTTP(S) URLs;
- Wasm loading manifests match runtime expectations;
- runtime adapters and binding reports agree;
- DOM handle policies, cleanup contracts, and lazy runtime boundaries are consistent.

The verifier accepts semantically equivalent minified HTML. For example, a minifier may reorder attributes or remove optional quotes where HTML allows it.

## Inspecting Compiler Stages

`wexc inspect` prints machine-readable compiler artifacts.

```sh
wexc inspect --emit tokens fixtures/ProductCard.wex
wexc inspect --emit ast fixtures/ProductCard.wex
wexc inspect --emit hir fixtures/ProductCard.wex
wexc inspect --emit typed-ir fixtures/ProductCard.wex
wexc inspect --emit render-ir fixtures/ProductCard.wex
wexc inspect --emit wex-mir --component ProductCard fixtures/ProductCard.wex
wexc inspect --emit report --component ProductCard fixtures/ProductCard.wex
```

`wexc tree` prints a human-readable component tree without CSS, scoped styles, inline style values, or class styling tokens.

```sh
wexc tree fixtures/WexBoard.wex
wexc tree --component WexBoard fixtures/WexBoard.wex
```

`wexc three` is accepted as an alias for the same command.

Supported `--emit` values:

```text
tokens
ast
hir
name-graph
schemas
schema-boundary
typed-ir
render-ir
wex-mir
patch-plan
runtime-adapter
browser-host-adapter
html-plan
css-plan
wasm-plan
bindings
report
```

Use inspect output for debugging, tests, golden snapshots, CI policy checks, and external tooling.

## Project and Package Commands

Create a Wex package manifest:

```sh
wexc init --name my-wex-app
```

This writes `wex.json` with default scripts:

```json
{
  "schema_version": "wex.package.v1",
  "name": "my-wex-app",
  "version": "0.1.0",
  "dependencies": {},
  "devDependencies": {},
  "scripts": {
    "build": "wexc build-project --config wex-project.json --out dist",
    "serve": "wexc serve --dir dist"
  }
}
```

Add a dependency:

```sh
wexc add design-system@1.2.0
wexc add --dev test-kit@0.4.0
```

Install dependencies:

```sh
wexc install
wexc install --frozen-lockfile
```

Run scripts:

```sh
wexc run build
wexc run serve
wexc build
wexc serve
```

When a command name matches a script in `wex.json`, `wexc <script>` runs that script directly.

## Language Basics

A Wex file can declare types, SEO metadata, fixtures, one route-level `page`, and reusable `client component` blocks.

Rule for pages:

- use `page Name { ... }` for the main thing displayed by a route;
- a file can contain at most one `page`;
- keep one primary page file, then split supporting declarations into explicit companion files named after the page;
- `state`, future `actions`, and future `Event[] events` blocks belong inside `page` or component bodies;
- new code should not declare state or actions at top level;
- `client component` is for reusable interactive pieces inside pages, not for the page entry itself.

Recommended page layout:

```text
ClickCounter.wex
ClickCounter.types.wex
ClickCounter.fixtures.wex
ClickCounter.events.wex
ClickCounter.components.wex
ClickCounter.styles.wex
ClickCounter.tokens.wex
```

The main page imports only the files it needs:

```wex
import "./ClickCounter.types.wex"
import "./ClickCounter.fixtures.wex"
import "./ClickCounter.events.wex"
import "./ClickCounter.tokens.wex"

page ClickCounter {
  state count: Int = 0

  view {
    h1 -> text("Click counter")
    button(onClick: event => count += 1) {
      text("Increment")
    }
    p -> text(count)
  }
}
```

Companion files keep large pages readable:

- `<Page>.types.wex` for type aliases and data models;
- `<Page>.fixtures.wex` for seed/test/demo data;
- `<Page>.tokens.wex` for design tokens used by CSS;
- `<Page>.events.wex` for reusable event blocks once event imports are stabilized;
- `<Page>.components.wex` for page-local reusable components;
- `<Page>.styles.wex` for extracted `style scoped` modules imported by the page.

```wex
type Product = {
  id: ProductId
  name: String
  imageUrl: Url
  description: Option<String>
  stock: Int
}
```

Common built-in types used by the MVP include:

```text
String
Int
Bool
Url
Option<T>
Array<T>
```

## SEO

SEO declarations generate static head metadata.

```wex
seo ProductCard {
  title: "ProductCard - Wex"
  description: "Page produit prerendered avec SEO statique Wex."
  canonical: "https://wex.dev/products/product-card"
  lang: "fr"
  image: "https://wex.dev/og/product-card.png"
  sitemap: "/sitemap-index.xml"
}
```

Rules:

- `title` is required for useful SEO output.
- `canonical`, when present, must be an absolute `http://` or `https://` URL.
- canonical URLs must not include URL fragments.
- `image`, when present for social previews, must be an absolute HTTP(S) URL.
- project builds can derive canonical URLs from `--site` or project route configuration.

## Design Tokens

Design tokens centralize repeated CSS values such as spacing, colors, radii, and shadows. Put page-local tokens in `<Page>.tokens.wex` and import the file from the page entry.

```wex
tokens WexBoard {
  space.1: 4px;
  space.2: 8px;
  space.3: 16px;
}
```

Use tokens from scoped or inline styles:

```wex
style scoped {
  taskCard {
    gap: token(space.1);
  }

  boardShell {
    padding: token(space.3);
  }
}
```

The CSS planner validates every `token(...)` reference. Unknown tokens fail the build. Emitted CSS uses custom properties:

```css
:root {
  --wex-space-1: 4px;
  --wex-space-2: 8px;
  --wex-space-3: 16px;
}

.taskCard {
  gap: var(--wex-space-1);
}
```

## Components and Views

Client components use a `view` block with direct HTML element calls.

```wex
client component ProductCard(product: Product, cart: CartActions) {
  view {
    article(
      class: "product-card",
      data-product-id: product.id
    ) {
      img(src: product.imageUrl, alt: "Photo")
      div(aria-label: "Infos") {
        text(product.name)
      }
      button(onClick: event => cart.add(product.id)) {
        text("Ajouter")
      }
    }
  }
}
```

Wex keeps the HTML structure visible to the compiler. This lets the compiler check accessibility, security, output size, SEO, hydration boundaries, and DOM patch plans.

For elements with exactly one child, use `->` as compact syntax. It is equivalent to writing a block with one child.

```wex
h3 -> text(product.name)

// Equivalent:
h3 {
  text(product.name)
}

article(class: "taskCard") {
  h3 -> text(card.title)
  p -> text(card.description)
}
```

## Conditions

Use `if` and `else` directly in `view`.

```wex
if product.stock == 0 {
  button(disabled: true) {
    text("Indisponible")
  }
} else {
  button(onClick: event => cart.add(product.id)) {
    text("Ajouter")
  }
}
```

This replaces JSX-style conditional expressions with compiler-visible control flow.

## Options and Match

Use `match` for `Option<T>`.

```wex
match product.description {
  Some(description) {
    text(description)
  }
  None {
    fragment {
    }
  }
}
```

The checker verifies that `Some` bindings are only available inside the matching branch.

## Keyed Lists

Use `for item in items key item.id` for dynamic list output.

```wex
type Product = { id: ProductId name: String }

page ProductList {
  state products: Array<Product> = []

  view {
    for product in products key product.id {
      article() {
        text(product.name)
      }
    }
  }
}
```

Compiler rule: keyed repeated rows preserve their conditions and row payload expressions. A row like `h3 -> text(card.title)` produces the same keyed template and patch payload as `h3 { text(card.title) }`.

Near-term compiler work for richer app surfaces:

- real `Array<Card>` mutations from handlers;
- localStorage-backed export/import primitives;
- keyboard interaction contracts;
- drag-and-drop events and payloads.

The `key` expression gives Wex a stable identity for each row. The runtime can then move, insert, update, or delete DOM nodes without reloading the page or replacing the whole list.

## State and Actions

State is declared inside the page or component that owns it:

```wex
page ClickCounter {
  state count: Int = 0
}
```

Handlers can assign state directly:

```wex
page ClickCounter {
  state count: Int = 0

  view {
    button(onClick: event => count = count + 1) {
      text("Increment")
    }
    text(count)
  }
}
```

Use `+=` for common increments:

```wex
button(onClick: event => count += 1) {
  text("Increment")
}
```

The target event-block syntax is:

```wex
page ClickCounter {
  state count: Int = 0

  Event[] events {
    btn.clicker: count += 1
  }

  view {
    h1 { text("Click counter") }

    button(id: "clicker", onClick: events.btn.clicker) {
      text("Increment")
    }

    text(count)
  }
}
```

Event blocks are intended to make handlers reusable, inspectable, and importable without turning handlers into JavaScript strings. Future files can expose events beside the page:

```text
ClickCounter.wex
ClickCounter.events.wex
```

Example import target:

```wex
import "./ClickCounter.events.wex"
```

The target action syntax follows the same ownership rule: actions belong inside the owning page or component. Top-level actions are not allowed in the language model.

```wex
page ClickCounter {
  state count: Int = 0

  actions CounterActions {
    increment(value: Int): Int uses state {
      count += value
      return count
    }
  }
}
```

This action block is a documented target. The currently implemented direct handler path is `onClick: event => count += 1`.

State updates compile toward Wasm-owned behavior and DOM patch plans. Data changes should patch the DOM, not reload the page.

## Attributes

Wex supports:

- standard HTML attributes;
- boolean attributes such as `disabled`;
- `data-*` attributes;
- ARIA attributes;
- event handlers such as `onClick`;
- class attributes;
- inline style blocks.

Examples:

```wex
button(disabled: true) {
  text("Indisponible")
}

article(data-product-id: product.id, aria-label: "Produit") {
  text(product.name)
}
```

## Icons (Lucide Icons)

Wex includes native, zero-runtime SVG icon support powered by the **Lucide Icons** catalog.

Declare the icon provider at the top of your Wex file:

```wex
import icons from "lucide"
```

Use `icon(...)` inside any `view` node:

```wex
button(aria-label: "Shopping cart", onClick: event => cart.add(product.id)) {
  icon(name: "cart", size: 20)
  text("Add to cart")
}

button(aria-label: "Delete", class: "btn-danger") {
  icon(name: "trash-2", size: 18)
}

div(class: "status") {
  icon(name: "check-circle", class: "text-green-500", size: 16)
  text("In stock")
}
```

Supported icon attributes:
- `name`: Lucide icon name (`"plus"`, `"cart"`, `"trash-2"`, `"search"`, `"heart"`, `"settings"`, `"check-circle"`, etc.);
- `size`: optional dimension in pixels (default `24`);
- `class`: optional CSS class names applied to the emitted `<svg>`;
- `stroke-width`: optional stroke width (default `2`);
- `aria-label`: optional accessible label (sets `role="img"` and `aria-label="..."`, otherwise defaults to `aria-hidden="true"`).

Accessibility checks reject common invalid output, such as an image without `alt` or a button without an accessible name.

## CSS

Use `style scoped` inside a component:

```wex
client component ProductCard(product: Product) {
  view {
    article(class: productCard) {
      text(product.name)
    }
  }

  style scoped {
    productCard {
      display: grid;
      gap: token(space.2);
    }

    buyButton:disabled {
      opacity: .5;
    }

    @media screen {
      productCard {
        display: flex;
      }
    }
  }
}
```

Use inline style blocks for element-local styles:

```wex
article(style: { display: grid; gap: token(space.2); }) {
  text(product.name)
}
```

Production CSS is minified. Development CSS stays readable.

## Tailwind Compatibility

Use `tw(...)` to declare Tailwind-compatible utility classes while keeping the adapter visible to the compiler.

```wex
article(class: tw("rounded-lg border bg-white p-4 shadow-sm")) {
  text(product.name)
}
```

Conditional Tailwind classes:

```wex
article(
  class: tw([
    "product-card grid gap-3"
    "opacity-50" when product.stock == 0
  ])
) {
  text(product.name)
}
```

Unknown classes can be rejected by the Tailwind adapter when they are outside the accepted capability table.

## Fixtures

Fixtures provide typed data for compiler tests and examples.

```wex
fixture ProductList products { id: "product-42" name: "Real Product" }
fixture ProductList products { id: "product-43" name: "Second Product" }
```

For list-like targets, prefer one fixture array declaration.

```wex
fixture ProductList products = [
  { id: "product-42" name: "Real Product" },
  { id: "product-43" name: "Second Product" }
]
```

For flat seed data, use `table` to keep rows compact. The first row declares fields and each following row must provide one value per field. Put one tab between columns for readable alignment.

```wex
fixture ProductList products table {
  id	name	stock	active;
  "product-1"	"Keyboard"	12	true;
  "product-2"	"Mouse"	7	false;
}
```

Use `repeat N` to generate deterministic sample rows. Strings can interpolate `{index}` as zero-based and `{index_1}` as one-based.

```wex
fixture ProductList products repeat 3 {
  id: "product-{index_1}"
  name: "Product {index}"
}
```

Fixture values support nested objects, arrays, and explicit options.

```wex
fixture Board cards = [
  { id: "card-1" title: "One" dueDate: Some("2026-08-18") },
  { id: "card-2" title: "Two" dueDate: None }
]
```

The checker validates fixture shape against declared types, including required fields, optional fields, unknown fields, scalar checks, nested objects, and arrays.

## Output Files

A build can produce:

```text
ProductCard.html
ProductCard.css
ProductCard.wasm
ProductCard.host.js
report.json
sitemap.xml
```

In production, interactive builds use `wex.host.js` instead of a component-named host file. Each page still keeps only its compact runtime and patch manifests, for example `ProductCard.runtimec.json` and `ProductCard.patchc.json`.

Depending on the profile and component type, development builds can also include audit artifacts such as:

```text
ProductCard.bindings.json
ProductCard.patch.json
ProductCard.runtime.json
ProductCard.runtimec.json
ProductCard.wasm-loading.json
ProductCard.deferred.css
```

Static components without interactivity can omit Wasm and host adapter outputs.

## Performance Budgets

Build commands can enforce budgets:

```sh
wexc build \
  --out dist \
  --profile production \
  --max-initial-bytes 20000 \
  --max-critical-css-bytes 4000 \
  --max-wasm-bytes 12000 \
  --max-host-boundary-calls 8 \
  fixtures/ProductCard.wex
```

Budget failures stop the build. This keeps loading cost, CSS cost, Wasm size, and JS host-boundary usage visible.

## Benchmark Commands

Create a benchmark plan:

```sh
wexc benchmark-plan --out benchmark-plan.json
```

Run transfer and runtime artifact metrics against a built `dist` directory:

```sh
wexc benchmark-run --out benchmark-result.json dist
```

Create a browser benchmark harness:

```sh
wexc benchmark-harness --out benchmark-harness --with-baselines --with-framework-baselines --with-runner-script dist
```

Verify browser benchmark results:

```sh
wexc benchmark-browser-verify browser-run.json
```

Benchmark artifacts are intended to compare Wex output against manual HTML/CSS and framework baselines while preserving loading and runtime metrics.

## Quality Lint

Run the project quality linter:

```sh
wexc quality-lint --root . --rust-comments strict
```

The linter tracks:

- JavaScript ternary usage;
- generated JavaScript ternary debt;
- magic number debt;
- missing public documentation;
- missing Rust item comments;
- malformed work comments.

This is separate from Rust compiler lints and from `cargo fmt`.

## Security Rules

The checker rejects unsafe or ambiguous frontend patterns early:

- raw HTML requires an explicit trusted type;
- `javascript:` URLs are rejected;
- event handler strings are not serialized as HTML attributes;
- direct DOM references are controlled by typed ownership rules;
- image `alt` text is required;
- icon-only buttons need accessible names;
- boolean HTML attributes must use boolean values.

The runtime model treats DOM as an external resource. Component-owned refs, listeners, effects, and timers must be cleaned up on unmount.

## Wasm and JavaScript Policy

Wex declares implementation strategies in reports:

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

Core features cannot require `optional_javascript`. If a feature still needs browser glue, the report must expose it through adapter outputs and host-boundary counts.

## Minimal Complete Example

```wex
type Product = {
  id: ProductId
  name: String
  imageUrl: Url
  description: Option<String>
  stock: Int
}

seo ProductCard {
  title: "ProductCard - Wex"
  description: "Page produit prerendered avec SEO statique Wex."
  canonical: "https://wex.dev/products/product-card"
  lang: "fr"
  image: "https://wex.dev/og/product-card.png"
  sitemap: "/sitemap-index.xml"
}

page ProductCard {
  state product: Product
  state cart: CartActions

  view {
    article(
      class: tw([ "product-card grid gap-3" "opacity-50" when product.stock == 0 ]),
      data-product-id: product.id,
      style: { display: grid; gap: token(space.2); }
    ) {
      img(src: product.imageUrl, alt: "Photo")
      div(aria-label: "Infos") {
        text(product.name)
      }
      if product.stock == 0 {
        button(disabled: true) {
          text("Indisponible")
        }
      } else {
        button(onClick: event => cart.add(product.id)) {
          text("Ajouter")
        }
      }
      match product.description {
        Some(description) {
          text(description)
        }
        None {
          fragment {
          }
        }
      }
    }
  }

  style scoped {
    productCard {
      display: grid;
      gap: token(space.2);
    }

    buyButton:disabled {
      opacity: .5;
    }

    @media screen {
      productCard {
        display: flex;
      }
    }
  }
}
```

Build and serve it:

```sh
wexc build --out dist --profile production fixtures/ProductCard.wex
wexc verify --strict dist
wexc serve --dir dist
```

## Related Internal Specs

The manual documents the implemented user-facing behavior. Deeper design notes live in:

- `docs/bmad-output/specs/spec-wex/SPEC.md`
- `docs/bmad-output/specs/spec-wex/language-contract.md`
- `docs/bmad-output/specs/spec-wex/runtime-compatibility.md`
- `docs/bmad-output/specs/spec-wex/component-rendering-mvp.md`
