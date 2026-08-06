---
title: '21-3 Duplicate Canonical Detection Across Routes'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-21-project-seo-multiroute-build.md'
---

# Story 21-3: Duplicate Canonical Detection Across Routes

## Intent

Project builds must reject duplicate canonicals across routes so the sitemap and reports do not send conflicting SEO signals.

## Acceptance Criteria

1. Given two routes resolve to the same canonical, when project build runs, then it fails.
2. Given duplicate canonical failure, when build exits, then `project-report.json` is not written.
3. Given unique canonicals, when project build runs, then sitemap contains each URL once.

## Implementation

- `build-project` tracks canonical ownership in a map keyed by canonical URL.
- Duplicate canonical detection reports the canonical and the conflicting route paths.
- Test coverage uses two `ProductCard` routes with the same explicit canonical.

## Verification

- `cargo test -p wexc --test cli build_project_rejects_duplicate_canonical_routes` -- passed.
