---
title: '22-2 File-system Static Route Discovery'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-22-file-system-routing.md'
---

# Story 22-2: File-system Static Route Discovery

## Intent

Wex should discover static pages from the project route hierarchy without JavaScript route manifests.

## Acceptance Criteria

1. Given `routes/index.wex`, when `build-project` runs in file-system mode, then `/` is built.
2. Given `routes/products/card.wex`, when discovery runs, then `/products/card` is built.
3. Given discovered routes, when project build completes, then `project-report.json` and `sitemap-index.xml` include them.

## Implementation

- Added deterministic recursive route file discovery.
- Route files are sorted before compilation for stable output.
- Discovered routes flow through the existing parser, checker, RenderIR, HTML, CSS, Wasm and report pipeline.

## Verification

- `cargo test -p wexc --test cli build_project_file_system_routing_discovers_nested_index_and_groups` -- passed.
