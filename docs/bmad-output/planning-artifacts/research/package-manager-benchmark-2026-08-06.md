# Package Manager Benchmark - Wex

Date: 2026-08-06

## Sources Consulted

- pnpm motivation: `https://pnpm.io/motivation`
- pnpm symlinked node_modules structure: `https://pnpm.io/symlinked-node-modules-structure`
- pnpm run scripts: `https://pnpm.io/cli/run`
- pnpm CLI script alias behavior: `https://pnpm.io/pnpm-cli`
- npm scripts docs: `https://docs.npmjs.com/cli/v8/using-npm/scripts/`
- npm package.json docs: `https://docs.npmjs.com/cli/v11/configuring-npm/package-json/`
- Cargo command docs: `https://doc.rust-lang.org/cargo/commands/cargo.html`

## Benchmark Findings

| Tool | Strength to reuse | Risk to avoid |
| --- | --- | --- |
| pnpm | Strict non-flat dependency projection; shared/content-addressed store; only declared direct deps are visible. | Node-specific `node_modules` mechanics and lifecycle script attack surface should not be copied directly. |
| Cargo | Manifest + lockfile model; `--locked`/offline style deterministic CI behavior. | Cargo is source/build centric, not enough for Wex project scripts and web app workflows by itself. |
| npm | Simple `scripts` map and `npm run <name>` mental model. | Flat dependency access and implicit script execution can hide supply-chain problems. |
| pnpm scripts | `pnpm run <script>` plus direct command aliases for non-conflicting script names. | Unknown command fallback to arbitrary shell execution is too permissive for Wex core. |

## Wex Recommendation

Build `wexc` package management as a Rust-owned core feature:

1. Use `wex.json` as the package manifest.
2. Use `wex.lock.json` as the deterministic lockfile.
3. Store packages in `.wex/store/<name>@<version>/`.
4. Project only direct dependencies into `.wex/deps/`.
5. Provide `wexc install --frozen-lockfile` for CI determinism.
6. Provide `scripts` and `wexc run <script>`.
7. Provide `wexc <script>` alias only when the name does not conflict with built-in commands.
8. Do not add lifecycle scripts yet; explicit scripts are safer.
9. Do not depend on JavaScript for package manager core.

## Current MVP Contract

```json
{
  "schema_version": "wex.package.v1",
  "name": "demo-app",
  "version": "0.1.0",
  "dependencies": {
    "ui-kit": "1.2.3"
  },
  "devDependencies": {},
  "scripts": {
    "build": "wexc build-project --config wex-project.json --out dist"
  }
}
```

Commands:

- `wexc init --name demo-app`
- `wexc add ui-kit@1.2.3`
- `wexc add --dev test-kit@0.1.0`
- `wexc install`
- `wexc install --frozen-lockfile`
- `wexc run build`
- `wexc build` remains the compiler command because built-ins keep priority.
- `wexc custom-script` works when `custom-script` is declared in `scripts`.

## Follow-Up Candidates

- Registry protocol and authenticated publishing.
- Workspace support.
- Semver ranges and resolver.
- Cryptographic package integrity.
- Offline cache import/export.
- Explicit script permission policy.
