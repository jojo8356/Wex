---
title: '23-5 Frozen Lockfile CI Gate'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-23-wex-package-manager.md'
---

# Story 23-5: Frozen Lockfile CI Gate

## Intent

CI should be able to prove that package resolution is deterministic and the lockfile is current.

## Acceptance Criteria

1. Given a matching lockfile, when `wexc install --frozen-lockfile` runs, then it succeeds without rewriting the lockfile.
2. Given manifest drift, when `wexc install --frozen-lockfile` runs, then it fails.
3. Given a missing lockfile, when frozen install runs, then it fails.

## Implementation

- Added lockfile comparison before writes when `--frozen-lockfile` is set.
- Added explicit failure when the lockfile would change.

## Verification

- `cargo test -p wexc --test cli package_install_frozen_lockfile_rejects_manifest_drift` -- passed.
