# Technical Research: Canonical Domain Policy for Wex SEO

Date: 2026-08-06
Status: applied to Story 20-2 follow-up

## Question

Should Wex use `https://wex.dev` as a built-in canonical default, use project configuration, or emit no canonical URL until the user declares one?

## Sources Checked

- Google Search Central, canonical URL consolidation: https://developers.google.com/search/docs/crawling-indexing/consolidate-duplicate-urls
- Google Search Central, canonicalization: https://developers.google.com/search/docs/crawling-indexing/canonicalization
- Google Search Central, sitemap guidelines: https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap
- Sitemaps protocol: https://www.sitemaps.org/

## Findings

- Canonical URLs are preference signals for duplicate or similar URLs.
- Sitemap URLs must be fully qualified absolute URLs.
- Sitemap URLs should represent URLs that should be crawled and indexed.
- Inventing a placeholder domain creates a false crawl target and sends a bad canonical signal.
- A framework should not hardcode its own product domain as the canonical domain for user projects.

## Decision

Wex must not use `https://wex.dev` or `https://wex.local` as a generated canonical default.

The policy is:

1. If `seo canonical` is declared, use it for `<link rel="canonical">`, Open Graph URL and sitemap `<loc>`.
2. If no canonical exists, do not invent a sitemap `<loc>`.
3. Future Story 20-3 should add a project-level `site` config and derive canonical URLs from `site + route`.
4. Strict verification must reject fake generated fallback domains.

## Applied Change

`emit_sitemap_xml` no longer falls back to `https://wex.local/<html-output>`. For pages without canonical metadata, it emits a valid sitemap document without a URL entry until a real canonical source exists.
