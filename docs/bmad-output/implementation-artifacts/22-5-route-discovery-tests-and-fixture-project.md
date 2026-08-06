# Story 22-5: Route Discovery Tests and Fixture Project

Added fixture project and CLI tests for file-system routing.

## Files

- `fixtures/wex-file-routes-project.json`
- `fixtures/routes/index.wex`
- `fixtures/routes/products/card.wex`
- `fixtures/routes/(marketing)/about.wex`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli build_project_file_system_routing`
