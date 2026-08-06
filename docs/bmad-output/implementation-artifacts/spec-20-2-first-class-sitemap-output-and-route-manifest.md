---
title: '20-2 First-class Sitemap Output and Route Manifest'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-20-astro-like-static-seo.md'
---

# Story 20-2: First-class Sitemap Output and Route Manifest

## Intent

Wex should not only link to a sitemap from the HTML head. It should emit the sitemap as a first-class build artifact so SEO output is complete and verifiable without JavaScript.

<frozen-after-approval>
Generate `sitemap-index.xml` from the build plan, list it in `report.outputs`, and make strict verification reject missing or inconsistent sitemap XML.
</frozen-after-approval>

## Acceptance Criteria

1. Given a Wex build, when `report.json` is emitted, then `outputs.sitemap` points to the sitemap artifact.
2. Given `seo canonical` is declared, when sitemap XML is emitted, then `<loc>` uses that canonical URL.
3. Given no canonical URL exists, when sitemap XML is emitted, then Wex does not invent a fallback domain.
4. Given strict verify runs, when sitemap XML is missing, invalid, or has the wrong `<loc>`, then verification fails.
5. Given benchmark harness generation runs, when report outputs include sitemap, then the sitemap artifact is copied with the harness.

## Tasks

- [x] Add sitemap output to `OutputReport` and report JSON.
- [x] Add `emit_sitemap_xml`.
- [x] Write sitemap during CLI build.
- [x] Require sitemap artifact in strict verification.
- [x] Validate sitemap XML namespace and expected `<loc>` only when a real canonical URL exists.
- [x] Reject fake generated fallback domains in strict verification.
- [x] Copy sitemap into benchmark harness output.
- [x] Add report and CLI regressions.

## Verification

- `cargo fmt` -- passed.
- `cargo test -p wex_compiler --test report` -- passed.
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts` -- passed.
- `cargo test -p wexc --test cli` -- passed.
- `cargo run -p wexc -- build --out _bmad-output/benchmark-runs/astro-like-sitemap-output-2026-08-06/dist fixtures/ProductCard.wex` -- passed.
- `cargo run -p wexc -- verify --strict _bmad-output/benchmark-runs/astro-like-sitemap-output-2026-08-06/dist` -- passed.
- `cargo test` -- passed.
