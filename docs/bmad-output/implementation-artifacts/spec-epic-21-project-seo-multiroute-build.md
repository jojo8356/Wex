---
title: 'Epic 21: Project SEO Multi-route Build'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/implementation-artifacts/spec-epic-20-astro-like-static-seo.md
  - _bmad-output/planning-artifacts/research/technical-canonical-domain-policy-seo-research-2026-08-06.md
---

# Epic 21: Project SEO Multi-route Build

## Intent

Wex needs to move beyond one page at a time. SEO configuration must live at project level, multiple route pages must be generated as complete HTML documents, and duplicate canonicals must be rejected across routes.

## Boundaries

- Keep JavaScript out of the Wex core.
- Keep route HTML prerendered and SEO metadata static.
- Do not invent canonical domains.
- Prefer explicit project configuration over command-only flags.

## Stories

- [x] 21-1 Project SEO config file.
- [x] 21-2 Multi-route complete page build.
- [x] 21-3 Duplicate canonical detection across routes.

## Acceptance Summary

- `wexc build-project --config fixtures/wex-project.json --out <dir>` builds a complete project.
- Project config declares `site` and `routes`.
- Routes write `index.html` or nested `<route>/index.html`.
- Project sitemap aggregates canonical URLs.
- Project report lists route path, component, HTML output, route report and canonical.
- Duplicate canonical URLs fail the project build before `project-report.json` is written.

## Verification

- `cargo check -p wexc` -- passed.
- `cargo test -p wexc --test cli build_project_config_writes_multiple_complete_route_pages` -- passed.
- `cargo test -p wexc --test cli build_project_rejects_duplicate_canonical_routes` -- passed.
- `cargo run -p wexc -- build-project --config fixtures/wex-project.json --out _bmad-output/benchmark-runs/project-seo-multiroute-2026-08-06/dist` -- passed.
