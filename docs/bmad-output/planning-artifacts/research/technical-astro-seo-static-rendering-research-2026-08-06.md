# Technical Research: Astro-like SEO Static Rendering for Wex

Date: 2026-08-06
Status: applied to Epic 20 / Story 20-1

## Research Question

How should Wex copy the useful SEO behavior of Astro.js while staying faithful to the Wex constraint: no JavaScript in the language core, Wasm/Rust-first interactivity, and static HTML as the fastest default?

## Sources Checked

- Astro Islands architecture: https://docs.astro.build/en/concepts/islands/
- Astro routing static SSG mode: https://docs.astro.build/en/guides/routing/#static-ssg-mode
- Astro config `output`, default static: https://docs.astro.build/en/reference/configuration-reference/#output
- Astro sitemap integration: https://docs.astro.build/en/guides/integrations-guide/sitemap/

## Astro Behavior to Reuse

Astro's SEO advantage does not come from a magic SEO runtime. It comes from the rendering model:

- The page is real HTML at build/server render time.
- Static components are emitted as HTML and CSS, without client runtime by default.
- Interactivity is isolated into declared islands instead of hydrating the whole page.
- The build can produce a static site by default.
- Sitemap generation is a build-time SEO artifact tied to known routes and configured site URLs.

## Wex Recommendation

Wex should not clone Astro's JavaScript framework integration model. Wex should reuse the SEO shape:

1. Generate a complete HTML document by default, not only a fragment.
2. Put SEO-critical tags in the initial `<head>`, not behind runtime code.
3. Keep the body content prerendered so crawlers and browsers see content before Wasm.
4. Treat interactivity as progressive: HTML first, CSS next, Wasm only for declared behavior.
5. Report SEO evidence in `report.json` so CI can prove that a page is crawlable without JS.
6. Make strict verification reject broken SEO artifacts before benchmark or deploy.

## MVP Decision

Implement static SEO head metadata first:

- Wex syntax: `seo ComponentName { ... }`
- Compiler propagation: AST -> HIR -> RenderIR -> HtmlPlan -> report.
- Output: full `<!doctype html><html><head>...</head><body>...</body></html>`.
- Metadata: `title`, `description`, `canonical`, `lang`, `image`, `og_type`, `sitemap`.
- Strict gate: `wexc verify --strict` rejects missing/mismatched static SEO head evidence.

## Deferred Work

The next SEO layer should be route-level:

- `sitemap-index.xml` and sitemap pages generated as first-class build outputs.
- Route manifest with canonical URL policy and duplicate canonical detection.
- Per-route robots/indexing directives.
- Social preview policy gates for Open Graph and image dimensions.

These should be separate stories because they need route ownership, site URL config, and multi-page build semantics. Story 20-1 intentionally stays component-level.
