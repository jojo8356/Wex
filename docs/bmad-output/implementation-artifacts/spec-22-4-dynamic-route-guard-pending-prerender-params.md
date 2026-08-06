---
title: '22-4 Dynamic Route Guard Pending Prerender Params'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-22-file-system-routing.md'
---

# Story 22-4: Dynamic Route Guard Pending Prerender Params

## Intent

Dynamic routes should not silently emit incomplete static SEO pages.

## Acceptance Criteria

1. Given `[slug].wex`, when file-system discovery runs, then Wex identifies it as dynamic.
2. Given `$slug.wex`, when file-system discovery runs, then Wex identifies it as dynamic.
3. Given a dynamic route without prerender params, when project build runs, then it fails with a clear error.

## Implementation

- Added dynamic segment detection for bracket and dollar-prefixed route markers.
- Added explicit error message requiring prerender params before static SEO page emission.

## Verification

- `cargo test -p wexc --test cli build_project_file_system_routing_rejects_dynamic_routes_without_prerender_params` -- passed.
