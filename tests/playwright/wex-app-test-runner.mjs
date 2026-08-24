import { chromium } from "playwright";
import { mkdir, readFile, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { spawn } from "node:child_process";
import { resolve } from "node:path";

function parseArgs(argv) {
  const args = {
    outDir: "/tmp/wex-playwright-dist",
    host: "127.0.0.1",
    port: "4174",
    screenshotDir: "_bmad-output/screenshots/playwright",
  };
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (!arg.startsWith("--")) {
      throw new Error(`Unexpected argument: ${arg}`);
    }
    const key = arg.slice(2);
    const value = argv[index + 1];
    if (!value || value.startsWith("--")) {
      throw new Error(`Missing value for --${key}`);
    }
    args[key] = value;
    index += 1;
  }
  if (!args.spec) {
    throw new Error("Missing --spec <path>");
  }
  return args;
}

async function readJson(path) {
  return JSON.parse(await readFile(path, "utf8"));
}

async function verifyProjectBuild(outDir) {
  const report = await readJson(`${outDir}/project-report.json`);
  if (report.schema_version !== "wex.project-report.v1") {
    throw new Error("Project report has an unexpected schema_version");
  }
  for (const route of report.routes ?? []) {
    if (!route.html || !route.report) {
      throw new Error(`Project route is missing html/report outputs: ${JSON.stringify(route)}`);
    }
    await readFile(`${outDir}/${route.html}`, "utf8");
    await readFile(`${outDir}/${route.report}`, "utf8");
  }
}

function run(command, args, options = {}) {
  return new Promise((resolvePromise, reject) => {
    const child = spawn(command, args, {
      stdio: options.stdio ?? "inherit",
      cwd: options.cwd ?? process.cwd(),
      env: process.env,
    });
    child.on("error", reject);
    child.on("exit", (code) => {
      if (code === 0) {
        resolvePromise();
        return;
      }
      reject(new Error(`${command} ${args.join(" ")} exited with ${code}`));
    });
  });
}

function startServer(command, args, readyUrl) {
  const child = spawn(command, args, {
    cwd: process.cwd(),
    env: process.env,
    stdio: ["ignore", "pipe", "pipe"],
  });
  let output = "";
  child.stdout.on("data", (chunk) => {
    output += chunk.toString();
  });
  child.stderr.on("data", (chunk) => {
    output += chunk.toString();
  });

  return waitForUrl(readyUrl, 30_000).then(
    () => child,
    (error) => {
      child.kill("SIGTERM");
      throw new Error(`${error.message}\nServer output:\n${output}`);
    },
  );
}

async function waitForUrl(url, timeoutMs) {
  const started = Date.now();
  while (Date.now() - started < timeoutMs) {
    try {
      const response = await fetch(url, { method: "HEAD" });
      if (response.ok) {
        return;
      }
    } catch {
      // Retry until the server opens the port.
    }
    await new Promise((resolvePromise) => setTimeout(resolvePromise, 150));
  }
  throw new Error(`Timed out waiting for ${url}`);
}

function stopServer(child) {
  if (!child || child.killed) {
    return Promise.resolve();
  }
  return new Promise((resolvePromise) => {
    child.once("exit", () => resolvePromise());
    child.kill("SIGTERM");
    setTimeout(() => {
      if (!child.killed) {
        child.kill("SIGKILL");
      }
      resolvePromise();
    }, 2_000).unref();
  });
}

async function withPage(baseUrl, route, runActions) {
  const browser = await chromium.launch({ headless: true });
  const page = await browser.newPage();
  const browserErrors = [];
  page.on("console", (message) => {
    if (message.type() === "error") {
      browserErrors.push(`console error: ${message.text()}`);
    }
  });
  page.on("pageerror", (error) => {
    browserErrors.push(`page error: ${error.message}`);
  });
  try {
    await page.goto(new URL(route, baseUrl).toString(), { waitUntil: "networkidle" });
    await runActions(page, browserErrors);
  } finally {
    await browser.close();
  }
}

function locator(page, target) {
  if (target.css) {
    return page.locator(target.css);
  }
  if (target.text) {
    return page.getByText(target.text, { exact: target.exact ?? true });
  }
  if (target.role) {
    return page.getByRole(target.role, { name: target.name });
  }
  throw new Error(`Unsupported target: ${JSON.stringify(target)}`);
}

async function runStep(page, step, context) {
  if (step.action === "expectVisible") {
    const count = await locator(page, step.target).count();
    if (count < 1) {
      throw new Error(`Expected visible target: ${JSON.stringify(step.target)}`);
    }
    await locator(page, step.target).first().waitFor({ state: "visible" });
    return;
  }
  if (step.action === "expectText") {
    const text = await locator(page, step.target).first().textContent();
    if ((text ?? "").trim() !== step.text) {
      throw new Error(`Expected text "${step.text}", got "${(text ?? "").trim()}"`);
    }
    return;
  }
  if (step.action === "expectCount") {
    const count = await locator(page, step.target).count();
    if (count !== step.count) {
      throw new Error(`Expected count ${step.count}, got ${count}`);
    }
    return;
  }
  if (step.action === "fill") {
    await locator(page, step.target).fill(step.value);
    return;
  }
  if (step.action === "click") {
    await locator(page, step.target).click();
    return;
  }
  if (step.action === "dragTo") {
    await locator(page, step.source).dragTo(locator(page, step.target));
    return;
  }
  if (step.action === "expectContainsText") {
    const text = await locator(page, step.target).first().textContent();
    if (!(text ?? "").includes(step.text)) {
      throw new Error(`Expected target to contain "${step.text}", got "${text ?? ""}"`);
    }
    return;
  }
  if (step.action === "screenshot") {
    await page.screenshot({ path: `${context.screenshotDir}/${step.name}.png`, fullPage: true });
    return;
  }
  if (step.action === "wait") {
    await page.waitForTimeout(step.ms ?? 250);
    return;
  }
  if (step.action === "expectNoBrowserErrors") {
    if (context.browserErrors.length > 0) {
      throw new Error(context.browserErrors.join("\n"));
    }
    return;
  }
  throw new Error(`Unsupported step action: ${step.action}`);
}

async function runSpec(spec, args) {
  const baseUrl = `http://${args.host}:${args.port}`;
  await mkdir(args.screenshotDir, { recursive: true });
  await withPage(baseUrl, spec.route ?? "/", async (page, browserErrors) => {
    const context = { screenshotDir: args.screenshotDir, browserErrors };
    for (const [index, step] of (spec.steps ?? []).entries()) {
      try {
        await runStep(page, step, context);
      } catch (error) {
        await page.screenshot({
          path: `${args.screenshotDir}/${spec.name ?? "wex-spec"}-failure-${index + 1}.png`,
          fullPage: true,
        });
        const browserDetails = browserErrors.length
          ? `\nBrowser errors:\n${browserErrors.join("\n")}`
          : "";
        throw new Error(`Step ${index + 1} failed: ${JSON.stringify(step)}\n${error.message}${browserDetails}`);
      }
    }
  });
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const specPath = resolve(args.spec);
  const spec = await readJson(specPath);
  const outDir = resolve(args.outDir);
  const source = spec.source;
  const projectConfig = spec.projectConfig;
  if (!source && !projectConfig) {
    throw new Error(`${specPath} must declare "source" or "projectConfig"`);
  }

  await rm(outDir, { recursive: true, force: true });
  await mkdir(outDir, { recursive: true });
  if (projectConfig) {
    await run("cargo", [
      "run",
      "-q",
      "-p",
      "wexc",
      "--",
      "build-project",
      "--config",
      projectConfig,
      "--out",
      outDir,
    ]);
    await verifyProjectBuild(outDir);
  } else {
    await run("cargo", ["run", "-q", "-p", "wexc", "--", "build", "--out", outDir, source]);
    await run("cargo", ["run", "-q", "-p", "wexc", "--", "verify", "--strict", outDir]);
  }

  const baseUrl = `http://${args.host}:${args.port}`;
  const server = await startServer(
    "cargo",
    [
      "run",
      "-q",
      "-p",
      "wexc",
      "--",
      "serve",
      "--dir",
      outDir,
      "--host",
      args.host,
      "--port",
      args.port,
    ],
    baseUrl,
  );
  try {
    await runSpec(spec, args);
  } finally {
    await stopServer(server);
  }
  console.log(`Wex Playwright spec passed: ${spec.name ?? specPath}`);
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
