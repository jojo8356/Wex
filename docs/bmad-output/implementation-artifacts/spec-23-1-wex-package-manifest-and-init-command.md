---
title: '23-1 Wex Package Manifest and Init Command'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-23-wex-package-manager.md'
---

# Story 23-1: Wex Package Manifest and Init Command

## Intent

Wex projects need a canonical manifest for dependencies and custom commands.

## Acceptance Criteria

1. Given an empty project, when `wexc init --name demo-app` runs, then `wex.json` is created.
2. Given an existing `wex.json`, when `wexc init` runs, then it fails rather than overwriting.
3. Given the generated manifest, when inspected, then it contains schema version, package name, package version, dependencies, devDependencies and scripts.

## Implementation

- Added `wex.json` manifest support.
- Added `wexc init [--name <name>]`.
- Added package name/version validation.

## Verification

- `cargo test -p wexc --test cli package_init_writes_wex_manifest_with_default_build_script` -- passed.
