---
title: '20-4 Social Preview Image Policy and SEO Benchmark Evidence'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-20-astro-like-static-seo.md'
---

# Story 20-4: Social Preview Image Policy and SEO Benchmark Evidence

## Intent

Wex should prove that SEO and social preview metadata are static and available without JavaScript, and benchmark runs should carry this evidence alongside loading/runtime metrics.

<frozen-after-approval>
Expose social preview metadata in `report.json`, gate Open Graph tags in strict verification, and include SEO evidence in benchmark-run metrics.
</frozen-after-approval>

## Acceptance Criteria

1. Given `seo image` is declared, when report JSON is emitted, then `seo.image` contains the image URL.
2. Given Open Graph is enabled, when strict verify runs, then `og:title`, `og:type`, and optional `og:image` must exist in the static head.
3. Given `seo image` is declared, when build runs, then the image URL must be absolute HTTP(S) and fragment-free.
4. Given benchmark-run executes, when JSON is emitted, then metrics include `seo_static_head`, `seo_social_preview_static`, and `seo_social_preview_image`.
5. Given full tests, when run, then compiler and CLI suites remain green.

## Tasks

- [x] Add `seo.image` and `seo.social_preview_static` to report JSON.
- [x] Validate social preview image URLs through the same SEO URL policy gate.
- [x] Verify Open Graph title/type/image in static HTML head.
- [x] Add SEO benchmark-run metrics.
- [x] Add report, benchmark and CLI regressions.

## Verification

- `cargo fmt` -- passed.
- `cargo test -p wex_compiler --test benchmark` -- passed.
- `cargo test -p wex_compiler --test report report_declares_astro_like_static_seo_metadata` -- passed.
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report` -- passed.
- `cargo run -p wexc -- benchmark-run --out _bmad-output/benchmark-runs/seo-canonical-social-evidence-2026-08-06/product-card-benchmark-run.json _bmad-output/benchmark-runs/seo-canonical-social-evidence-2026-08-06/product-card-dist` -- passed.
- `cargo test` -- passed.
