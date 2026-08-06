---
title: '22-1 Project Routing Options Schema'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-22-file-system-routing.md'
---

# Story 22-1: Project Routing Options Schema

## Intent

Wex project config should support route discovery options instead of requiring every route to be listed manually.

## Acceptance Criteria

1. Given `routing.mode = "manual"`, when `routes` are provided, then existing explicit routing continues to work.
2. Given `routing.mode = "file-system"`, when `routesDir` is provided, then Wex discovers routes from that directory.
3. Given invalid routing mode or convention, when config is parsed, then the project build fails.
4. Given custom `routeExtensions`, `indexNames`, or `leafNames`, when discovery runs, then those values control file inclusion, index mapping and page-file leaves.

## Implementation

- Added `ProjectRoutingConfig` and `ProjectRoutingMode`.
- Added JSON fields: `routing.mode`, `routing.convention`, `routing.routesDir`, `routing.routeExtensions`, `routing.indexNames`.
- Added `routing.leafNames`; `convention: "next"` defaults this to `["page"]`.
- Supported conventions: `manual`, `wex`, `next`, `solidstart`, `react-router`.

## Verification

- `cargo test -p wexc --test cli build_project_file_system_routing` -- passed.
