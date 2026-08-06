# File-system Routing Benchmark - Wex

Date: 2026-08-06

## Sources Consulted

- React Router official docs: `https://reactrouter.com/how-to/file-route-conventions`
- Next.js official docs: `https://nextjs.org/docs/app`
- Next.js layouts/pages docs: `https://nextjs.org/docs/app/getting-started/layouts-and-pages`
- SolidStart official docs: `https://docs.solidjs.com/solid-start/building-your-application/routing`
- TanStack Router official docs: `https://tanstack.com/router/v1/docs/routing/file-based-routing`
- Remix official docs: `https://v2.remix.run/docs/file-conventions/routes/`

## Benchmark Findings

| Framework | Useful convention | Risk for Wex |
| --- | --- | --- |
| React Router | Optional `@react-router/fs-routes`, `_index`, dot-delimited nesting, `$param` dynamic segments. | Its flat filename convention can become hard to read if copied wholesale. |
| Next.js | Folder hierarchy maps cleanly to app structure and SEO pages. | App Router's `page.tsx`/layout model is React-specific and should not leak into Wex core. |
| SolidStart | Simple `routes` traversal, `index`, nested folders, groups `(group)`, dynamic `[id]`, catch-all `[...id]`. | Dynamic/catch-all routes require runtime params or prerender config before static SEO output. |
| TanStack Start/Router | File-based routing is recommended for type-safety, while code/manual routing remains available. | Wex should not require a JS router/plugin to compute routes. |
| Remix | File routes are a productive default, but manual routes remain first-class because conventions are subjective. | Wex should avoid one rigid convention and keep an escape hatch. |

## Wex Decision

Adopt a hybrid project router:

1. Keep explicit `routes` for exact control.
2. Add `routing.mode = "file-system"` for automatic discovery.
3. Use hierarchical folders as the default because it is easier to inspect than large flat route lists.
4. Support `index` and `_index` to cover SolidStart/Next-style and React Router/Remix-style habits.
5. Support parenthesized route groups for organization without URL impact.
6. Recognize dynamic markers now but fail until prerender params are available.
7. Implement discovery in Rust as part of `wexc build-project`, preserving the no-JS-core invariant.

## Current MVP Contract

```json
{
  "site": "https://example.com",
  "routing": {
    "mode": "file-system",
    "convention": "solidstart",
    "routesDir": "routes",
    "routeExtensions": ["wex"],
    "indexNames": ["index", "_index"],
    "leafNames": []
  }
}
```

Examples:

- `routes/index.wex` -> `/`
- `routes/products/card.wex` -> `/products/card`
- `routes/(marketing)/about.wex` -> `/about`
- with `convention: "next"`, `routes/page.wex` -> `/`
- with `convention: "next"`, `routes/shop/page.wex` -> `/shop`
- `routes/blog/[slug].wex` -> rejected until prerender params exist

## Next Recommended Epic

Dynamic route prerendering:

- Add `prerender` entries to project config.
- Map `/blog/[slug].wex` plus params to concrete URLs.
- Generate one static HTML page per param set.
- Detect duplicate expanded paths and duplicate expanded canonicals.
