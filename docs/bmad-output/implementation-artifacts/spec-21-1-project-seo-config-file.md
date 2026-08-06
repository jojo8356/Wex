---
title: '21-1 Project SEO Config File'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-21-project-seo-multiroute-build.md'
---

# Story 21-1: Project SEO Config File

## Intent

Wex should accept a real project configuration file instead of relying only on `wexc build --site`.

## Acceptance Criteria

1. Given a JSON config with `site`, when `build-project` runs, then Wex normalizes and uses that site as project canonical base.
2. Given `routes`, when config is parsed, then every route has a route path and source file.
3. Given invalid route paths, when config is parsed, then query, fragment and parent traversal are rejected.
4. Given no routes, when config is parsed, then build fails.

## Implementation

- Added `wexc build-project --config <wex-project.json> --out <dir>`.
- Added `fixtures/wex-project.json`.
- Config shape:

```json
{
  "site": "https://example.com",
  "routes": [
    { "path": "/", "source": "ProductList.wex" },
    { "path": "/products/product-card", "source": "ProductCard.wex" }
  ]
}
```

## Verification

- `cargo test -p wexc --test cli build_project_config_writes_multiple_complete_route_pages` -- passed.
