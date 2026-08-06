# Story 20-1: Astro-like Static SEO Head

Status: done
Date: 2026-08-06

## Implementation

- Wex now accepts a top-level declaration:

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

- The declaration is preserved through AST, HIR and RenderIR.
- HTML build output now emits a complete static document, not just a component fragment.
- The generated head includes title, viewport, sitemap link, description, canonical and Open Graph metadata.
- `report.json` now exposes a `seo` section so CI can prove the page is crawlable without JS.
- `verify --strict` now checks that report SEO metadata exists in the emitted static HTML.
- Benchmark harness generation extracts `<body>` from full document output before embedding the component in benchmark pages.

## Files

- `crates/wex_compiler/src/syntax/token.rs`
- `crates/wex_compiler/src/syntax/lexer.rs`
- `crates/wex_compiler/src/syntax/parser.rs`
- `crates/wex_compiler/src/ast/mod.rs`
- `crates/wex_compiler/src/hir/mod.rs`
- `crates/wex_compiler/src/ir/mod.rs`
- `crates/wex_compiler/src/lower/mod.rs`
- `crates/wex_compiler/src/emit_html/mod.rs`
- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/capabilities/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `fixtures/ProductCard.wex`
- `crates/wex_compiler/tests/parser.rs`
- `crates/wex_compiler/tests/emit_html.rs`
- `crates/wex_compiler/tests/report.rs`
- `crates/wex_compiler/tests/capabilities.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo fmt`
- `cargo test -p wex_compiler`
- `cargo test -p wexc`
- `cargo test`
- `cargo run -p wexc -- build --out _bmad-output/benchmark-runs/astro-like-static-seo-head-2026-08-06/dist fixtures/ProductCard.wex`
- `cargo run -p wexc -- verify --strict _bmad-output/benchmark-runs/astro-like-static-seo-head-2026-08-06/dist`

All verification commands passed.

## Remaining SEO Roadmap

- Story 20-2 should turn sitemap into a first-class generated output once route manifests exist.
- Story 20-3 should add canonical URL policy gates.
- Story 20-4 should add social preview/image policy gates and browser SEO evidence.
