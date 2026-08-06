# Story 20-4: Social Preview Image Policy and SEO Benchmark Evidence

Status: done
Date: 2026-08-06

## Implementation

- `report.json` now includes `seo.image` and `seo.social_preview_static`.
- Strict verify checks static Open Graph title/type and optional image tags.
- The build rejects invalid social preview image URLs through the SEO URL policy.
- `benchmark-run.json` now includes:
  - `seo_static_head`
  - `seo_social_preview_static`
  - `seo_social_preview_image`

## Files

- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/benchmark/mod.rs`
- `crates/wex_compiler/tests/report.rs`
- `crates/wex_compiler/tests/benchmark.rs`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/spec-20-4-social-preview-image-policy-and-seo-benchmark-evidence.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Verification

- `cargo fmt`
- `cargo test -p wex_compiler --test benchmark`
- `cargo test -p wex_compiler --test report report_declares_astro_like_static_seo_metadata`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo run -p wexc -- benchmark-run --out _bmad-output/benchmark-runs/seo-canonical-social-evidence-2026-08-06/product-card-benchmark-run.json _bmad-output/benchmark-runs/seo-canonical-social-evidence-2026-08-06/product-card-dist`
- `cargo test`

All verification commands passed.
