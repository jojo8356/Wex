---
title: '20-1 Astro-like Static SEO Head'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-20-astro-like-static-seo.md'
---

# Story 20-1: Astro-like Static SEO Head

## Intent

Wex must produce SEO-useful HTML like Astro's static-first model: crawlers receive a real document and static metadata before any Wasm interactivity is needed.

<frozen-after-approval>
Add a `seo` declaration, compile it into static HTML document metadata, expose it in report JSON, and make strict verification fail if the report and HTML disagree.
</frozen-after-approval>

## Acceptance Criteria

1. Given a Wex source with `seo ProductCard`, when parsed, then AST/HIR preserve the SEO declaration.
2. Given SEO metadata reaches RenderIR, when HTML is emitted, then output is a full document with `doctype`, `html lang`, `head`, viewport, title, sitemap link, description, canonical and Open Graph tags when declared.
3. Given a CLI build, when `ProductCard.html` is written, then it contains static head metadata and prerendered body HTML without application JS.
4. Given `report.json`, when inspected, then `seo.prerendered_html`, `seo.head_static`, `seo.title`, `seo.lang`, `seo.sitemap` and optional metadata are machine-readable.
5. Given strict verify, when SEO report evidence or HTML head is missing/inconsistent, then verification fails.
6. Given benchmark harness generation, when the HTML artifact is a full document, then the harness embeds only its body fragment.

## Tasks

- [x] Add `seo` keyword/token/parser support.
- [x] Add AST/HIR/RenderIR SEO metadata propagation.
- [x] Emit full static HTML document for build output.
- [x] Add SEO report evidence and allowed `static_head_html` strategy.
- [x] Add strict verify checks for static SEO head consistency.
- [x] Update ProductCard fixture with real SEO metadata.
- [x] Add parser, HTML, report, capability and CLI regression tests.
- [x] Keep benchmark harness fragment-safe after document output.

## Verification

- `cargo fmt` -- passed.
- `cargo test -p wex_compiler` -- passed.
- `cargo test -p wexc` -- passed.
- `cargo test` -- passed.
- `cargo run -p wexc -- build --out _bmad-output/benchmark-runs/astro-like-static-seo-head-2026-08-06/dist fixtures/ProductCard.wex` -- passed.
- `cargo run -p wexc -- verify --strict _bmad-output/benchmark-runs/astro-like-static-seo-head-2026-08-06/dist` -- passed.
