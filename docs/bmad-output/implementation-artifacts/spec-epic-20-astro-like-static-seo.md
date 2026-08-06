---
title: 'Epic 20: Astro-like static SEO'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/planning-artifacts/research/technical-astro-seo-static-rendering-research-2026-08-06.md
  - _bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md
---

<frozen-after-approval reason="human-owned intent - do not modify unless human renegotiates">

## Intent

**Problem:** Wex already targets fast, light pages, but the HTML output was still fragment-oriented. SEO needs a real document with static head metadata available before Wasm, matching the useful part of Astro's model: real HTML first, interactivity later.

**Approach:** Add a Wex-native `seo` declaration that compiles into static document head metadata, report evidence, and strict verification gates. The core remains Rust/Wasm-first and does not introduce application JavaScript.

## Boundaries & Constraints

**Always:** Emit crawlable HTML without JavaScript. Keep SEO metadata static and visible in `report.json`. Preserve body prerendering before Wasm interactivity. Keep benchmark harnesses fragment-safe by extracting `<body>`.

**Ask First:** Before adding route-wide sitemap generation, robots policies, runtime SEO mutation, or JavaScript-driven metadata.

**Never:** Do not require JavaScript to produce title, description, canonical, Open Graph, or sitemap link tags. Do not hide SEO evidence outside strict verification.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|---------------|----------------------------|----------------|
| STATIC_HEAD | `seo ProductCard { title: "..." }` | full HTML document has title in initial head | strict verify fails if missing |
| DESCRIPTION | description declared | `<meta name="description">` and OG description emitted | escaped as attr |
| CANONICAL | canonical declared | canonical link and `og:url` emitted | escaped as attr |
| DEFAULTS | no optional SEO fields | component title/lang/sitemap defaults remain deterministic | no JS fallback |
| HARNESS | benchmark reads full HTML output | harness injects only body fragment | no nested HTML document |

</frozen-after-approval>

## Stories

- [x] 20-1 Astro-like static SEO head and strict evidence gate.
- [x] 20-2 First-class sitemap output and route manifest.
- [x] 20-3 Canonical URL and duplicate route policy gates.
- [x] 20-4 Social preview image policy and SEO benchmark evidence.

## Future Notes

Project-file SEO config and true multi-route duplicate canonical detection remain a future expansion, not an open Epic 20 story. The current MVP scope is complete through static SEO head, sitemap output, explicit `--site` canonical derivation, strict canonical gates, Open Graph gates and benchmark evidence.

## Verification

**Commands:**

- `cargo fmt` -- passed.
- `cargo test -p wex_compiler` -- passed.
- `cargo test -p wexc` -- passed.
- `cargo test` -- passed.

## Dev Agent Record

### Completion Notes List

- Added Wex syntax for `seo Component { ... }`.
- Propagated SEO metadata through AST, HIR, RenderIR, HtmlPlan and report.
- Build output now writes a full static HTML document with SEO head tags.
- Strict verification now checks SEO report evidence against the generated HTML.
- Benchmark harness generation now extracts the document body to avoid nesting HTML documents.

### File List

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

## Change Log

- 2026-08-06: Epic 20 created and Story 20-1 implemented.
- 2026-08-06: Stories 20-2 through 20-4 implemented and Epic 20 MVP closed.
