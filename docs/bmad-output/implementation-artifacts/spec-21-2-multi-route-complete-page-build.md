---
title: '21-2 Multi-route Complete Page Build'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-21-project-seo-multiroute-build.md'
---

# Story 21-2: Multi-route Complete Page Build

## Intent

Wex project builds should emit multiple complete route pages, not just one component HTML file.

## Acceptance Criteria

1. Given route `/`, when project build runs, then `index.html` is written as a complete HTML document.
2. Given route `/products/product-card`, when project build runs, then `products/product-card/index.html` is written as a complete HTML document.
3. Given multiple routes, when project build completes, then `project-report.json` lists every route and its route report.
4. Given route canonicals, when project build completes, then `sitemap-index.xml` includes all canonical URLs.

## Implementation

- `build-project` compiles each route through the existing Wex parser/checker/HIR/RenderIR/output/report pipeline.
- Route reports are written under `reports/<route-slug>.report.json`.
- Route HTML output is remapped from component file names to route paths.
- Shared CSS/Wasm/runtime artifacts remain emitted in the project output root.

## Verification

- `cargo run -p wexc -- build-project --config fixtures/wex-project.json --out _bmad-output/benchmark-runs/project-seo-multiroute-2026-08-06/dist` -- passed.
