# Story 20-2: First-class Sitemap Output and Route Manifest

Status: done
Date: 2026-08-06

## Implementation

- `report.outputs` now includes `sitemap`.
- `ProductCard` builds now write `sitemap-index.xml`.
- The generated sitemap is XML with the standard sitemap namespace.
- If `seo canonical` exists, sitemap `<loc>` uses it.
- If no canonical exists, Wex does not invent a fallback domain or sitemap `<loc>`.
- `wexc verify --strict` now requires the sitemap file and checks its expected `<loc>`.
- Benchmark harness generation copies the sitemap artifact along with HTML/CSS/Wasm/report files.

## Files

- `crates/wex_compiler/src/emit_html/mod.rs`
- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/report.rs`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/spec-20-2-first-class-sitemap-output-and-route-manifest.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Verification

- `cargo fmt`
- `cargo test -p wex_compiler --test report`
- `cargo test -p wexc --test cli build_command_writes_product_card_artifacts`
- `cargo test -p wexc --test cli`
- `cargo run -p wexc -- build --out _bmad-output/benchmark-runs/astro-like-sitemap-output-2026-08-06/dist fixtures/ProductCard.wex`
- `cargo run -p wexc -- verify --strict _bmad-output/benchmark-runs/astro-like-sitemap-output-2026-08-06/dist`
- `cargo test`

All verification commands passed.

## Remaining SEO Roadmap

- Story 20-3 should add project-level canonical domain policy with a real `site` config.
- Story 20-4 should add Open Graph image policy and SEO/browser evidence gates.
