---
title: 'Epic 22: File-system Routing and Route Index Discovery'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/implementation-artifacts/spec-epic-21-project-seo-multiroute-build.md
  - _bmad-output/planning-artifacts/research/file-system-routing-benchmark-2026-08-06.md
---

# Epic 22: File-system Routing and Route Index Discovery

## Research Benchmark

- React Router's `@react-router/fs-routes` turns modules in a routes directory into routes; `_index` represents the index route, dots can become URL separators, `$` marks dynamic segments, and leading/trailing underscores affect layout nesting.
- Next.js App Router uses folders and files as route conventions, with `page` files as route leaves and nested folders as URL hierarchy.
- SolidStart traverses a `routes` directory, uses files/subdirectories for UI routes, supports `index`, dynamic `[id]`, catch-all `[...id]`, optional `[[id]]`, and route groups `(group)` that do not affect the URL.
- TanStack Start recommends file-based routing for code splitting and type-safety, while TanStack Router keeps both file-based and code-based routing available.
- Remix explicitly keeps file routes as the default but preserves config/manual routing because routing conventions are subjective and teams need escape hatches.

## Wex Recommendation

Use a hybrid model:

- Manual `routes` stay supported for exact control.
- `routing.mode = "file-system"` discovers `.wex` route files automatically.
- The Wex convention should borrow SolidStart/Next hierarchy and groups, while keeping React Router-style `_index` compatibility.
- Dynamic routes must be recognized now but rejected until Wex has prerender parameter generation, because SEO/static HTML output needs concrete URLs.
- Discovery belongs in Rust CLI/project build, not JavaScript.

## Stories

- [x] 22-1 Project routing options schema.
- [x] 22-2 File-system static route discovery.
- [x] 22-3 Index, nested and route group semantics.
- [x] 22-4 Dynamic route guard pending prerender params.
- [x] 22-5 Route discovery tests and fixture project.

## Acceptance Summary

- Project config can declare `routing.mode`, `convention`, `routesDir`, `routeExtensions`, `indexNames`, and `leafNames`.
- `build-project` can build routes discovered from a routes directory without listing each route manually.
- `index.wex` and `_index.wex` map to their parent route.
- Nested folders map to nested URLs.
- Parenthesized route groups organize files without changing the URL.
- Next-like `page.wex` leaves map to the parent folder route when `convention` is `next`.
- Dynamic route markers fail with a clear prerender-params error instead of emitting invalid static SEO pages.

## Verification

- `cargo test -p wexc --test cli build_project_file_system_routing` -- passed.
- `cargo run -p wexc -- build-project --config fixtures/wex-file-routes-project.json --out _bmad-output/benchmark-runs/file-system-routing-2026-08-06/dist` -- passed.
- `cargo test` -- passed.
