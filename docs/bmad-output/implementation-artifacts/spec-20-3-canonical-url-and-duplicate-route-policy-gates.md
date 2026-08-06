---
title: '20-3 Canonical URL and Duplicate Route Policy Gates'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-20-astro-like-static-seo.md'
---

# Story 20-3: Canonical URL and Duplicate Route Policy Gates

## Intent

Wex must provide a safe way to derive canonical URLs from a real project site, without inventing framework-owned domains or allowing weak canonical signals.

<frozen-after-approval>
Add an explicit build-time `--site` canonical base, derive canonical URLs only when no component canonical exists, and gate canonical URLs as absolute HTTP(S) URLs without fragments.
</frozen-after-approval>

## Acceptance Criteria

1. Given `wexc build --site https://example.com`, when a component has no explicit canonical, then HTML, report and sitemap use `https://example.com/<ComponentName>`.
2. Given a component declares `seo canonical`, when `--site` is also passed, then the explicit canonical remains authoritative.
3. Given a relative canonical, when build runs, then the build fails before writing a success report.
4. Given a canonical URL with a fragment, when build runs, then the build fails before writing a success report.
5. Given no canonical and no `--site`, when build runs, then Wex does not invent a sitemap `<loc>`.

## Tasks

- [x] Add `--site <absolute-url>` to `wexc build`.
- [x] Normalize trailing slashes from `--site`.
- [x] Derive canonical URL from site and component name when canonical is absent.
- [x] Preserve explicit component canonical over site-derived canonical.
- [x] Reject relative canonical URLs.
- [x] Reject canonical URL fragments.
- [x] Add CLI regressions and strict verify coverage.

## Verification

- `cargo fmt` -- passed.
- `cargo test -p wexc --test cli build_command_site_derives_canonical_for_page_without_explicit_canonical` -- passed.
- `cargo test -p wexc --test cli build_command_rejects_relative_canonical` -- passed.
- `cargo test -p wexc --test cli build_command_rejects_fragment_canonical` -- passed.
- `cargo run -p wexc -- build --out _bmad-output/benchmark-runs/seo-canonical-social-evidence-2026-08-06/dist --site https://example.com fixtures/ProductList.wex` -- passed.
- `cargo run -p wexc -- verify --strict _bmad-output/benchmark-runs/seo-canonical-social-evidence-2026-08-06/dist` -- passed.
- `cargo test` -- passed.
