# Wex Playwright Module

This module tests Wex-authored apps in a browser without adding Rust test code per app.

Each app provides a JSON spec that points at a `.wex` source and lists browser assertions/actions. The runner:

1. builds the Wex source with `wexc`;
2. runs `wexc verify --strict`;
3. starts `wexc serve`;
4. executes the Playwright steps;
5. fails on console or page errors when requested.

Run WexBoard:

```sh
npm run test:playwright:wexboard
```

Run the current WexBoard acceptance contract:

```sh
npm run test:playwright:wexboard:acceptance
```

The acceptance spec is allowed to be red while WexBoard is still being built. It captures the browser behavior that must pass before implementation stories are considered done.

Add another Wex app by creating another `*.playwright.json` file and passing it to:

```sh
node tests/playwright/wex-app-test-runner.mjs --spec tests/playwright/your-app.playwright.json
```
