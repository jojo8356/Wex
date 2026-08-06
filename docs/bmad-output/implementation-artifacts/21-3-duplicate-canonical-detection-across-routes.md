# Story 21-3: Duplicate Canonical Detection Across Routes

Status: done
Date: 2026-08-06

Implemented duplicate canonical detection across project routes.

Behavior:

- Unique route canonicals pass.
- Duplicate canonicals fail with both route paths named.
- `project-report.json` is not written on duplicate canonical failure.

Verification passed:

- `cargo test -p wexc --test cli build_project_rejects_duplicate_canonical_routes`
