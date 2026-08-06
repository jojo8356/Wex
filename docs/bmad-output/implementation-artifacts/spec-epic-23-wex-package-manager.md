---
title: 'Epic 23: Wex Package Manager and Custom Commands'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/planning-artifacts/research/package-manager-benchmark-2026-08-06.md
---

# Epic 23: Wex Package Manager and Custom Commands

## Intent

Wex needs a first-class package manager, comparable in intent to pnpm, but owned by Wex and implemented in Rust. It must support package manifests, deterministic installs, a strict dependency projection and custom commands for project workflows.

## Boundaries

- Keep package manager core independent from JavaScript.
- Prefer explicit commands over implicit lifecycle hooks.
- Keep dependency projection strict instead of flat.
- Keep deterministic lockfile behavior available for CI.
- Registry networking and full semver solving are future epics.

## Stories

- [x] 23-1 Wex package manifest and init command.
- [x] 23-2 Add dependency and lockfile install.
- [x] 23-3 Strict local store and dependency projection.
- [x] 23-4 Custom project scripts and direct aliases.
- [x] 23-5 Frozen lockfile CI gate.

## Acceptance Summary

- `wexc init --name <name>` creates `wex.json`.
- `wexc add <package>@<version>` updates dependencies and installs.
- `wexc install` writes `wex.lock.json`.
- Packages are represented under `.wex/store` and direct projections under `.wex/deps`.
- `wexc install --frozen-lockfile` fails if manifest resolution would change the lockfile.
- `wexc run <script>` executes manifest scripts with arguments.
- `wexc <script>` works for custom scripts that do not conflict with built-in commands.

## Verification

- `cargo test -p wexc --test cli package_` -- passed.
- `cargo test` -- passed.
- `cargo run -p wexc -- init --name demo-app` -- passed in package manager benchmark run.
- `cargo run -p wexc -- add ui-kit@1.2.3` -- passed in package manager benchmark run.
- `cargo run -p wexc -- install --frozen-lockfile` -- passed in package manager benchmark run.
- `cargo run -p wexc -- hello` -- passed in package manager benchmark run.
