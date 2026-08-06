// Quality-lint function: emit_playwright_runner_script.
pub(super) fn emit_playwright_runner_script() -> &'static str {
    r#"#!/usr/bin/env node
import { createServer } from "node:http";
import { mkdir, readFile, stat, writeFile } from "node:fs/promises";
import { extname, join, normalize, resolve } from "node:path";

let chromium;
try {
  ({ chromium } = await import("playwright"));
} catch (_err) {
  console.error("Playwright is required for browser metrics. Install tooling with: npm i -D playwright && npx playwright install chromium");
  process.exit(2);
}

// Quality-lint const: root.
const root = resolve(new URL(".", import.meta.url).pathname);
// Quality-lint const: manifest.
const manifest = JSON.parse(await readFile(join(root, "benchmark-harness.json"), "utf8"));
// Quality-lint const: pages.
const pages = [
  { name: "wex", entrypoint: manifest.entrypoint, application_js: false },
  ...(manifest.baselines || []).map((baseline) => ({
    name: baseline.name,
    entrypoint: baseline.entrypoint,
    application_js: baseline.application_js
  }))
];
// Quality-lint const: runsFlagIndex.
const runsFlagIndex = process.argv.indexOf("--runs");
// Quality-lint const: runCount.
let runCount = 1;
if (runsFlagIndex >= 0) {
  runCount = Number.parseInt(process.argv[runsFlagIndex + 1] || "", 10);
}
if (!Number.isInteger(runCount) || runCount < 1) {
  console.error("Invalid --runs value. Expected an integer greater than 0.");
  process.exit(2);
}
// Quality-lint const: traceDirFlagIndex.
const traceDirFlagIndex = process.argv.indexOf("--trace-dir");
// Quality-lint const: traceDir.
let traceDir = null;
if (traceDirFlagIndex >= 0) {
  traceDir = resolve(root, process.argv[traceDirFlagIndex + 1] || "");
}
if (traceDirFlagIndex >= 0 && !process.argv[traceDirFlagIndex + 1]) {
  console.error("Invalid --trace-dir value. Expected an output directory.");
  process.exit(2);
}
if (traceDir) {
  await mkdir(traceDir, { recursive: true });
}

// Quality-lint const: mime.
const mime = new Map([
  [".html", "text/html; charset=utf-8"],
  [".css", "text/css; charset=utf-8"],
  [".js", "text/javascript; charset=utf-8"],
  [".mjs", "text/javascript; charset=utf-8"],
  [".json", "application/json; charset=utf-8"],
  [".wasm", "application/wasm"]
]);

// Quality-lint const: server.
const server = createServer(async (req, res) => {
  // Quality-lint const: rawPath.
    const rawPath = decodeURIComponent(new URL(req.url || "/", "http://127.0.0.1").pathname);
  // Quality-lint const: relative.
    let relative = rawPath.slice(1);
    if (rawPath === "/") {
      relative = "index.html";
    }
  // Quality-lint const: file.
    const file = normalize(join(root, relative));
  if (!file.startsWith(root)) {
    res.writeHead(403);
    res.end("forbidden");
    return;
  }
  try {
    // Quality-lint const: info.
        const info = await stat(file);
    if (!info.isFile()) throw new Error("not a file");
    res.writeHead(200, { "content-type": mime.get(extname(file)) || "application/octet-stream" });
    res.end(await readFile(file));
  } catch (_err) {
    res.writeHead(404);
    res.end("not found");
  }
});

await new Promise((resolveServer) => server.listen(0, "127.0.0.1", resolveServer));
const { port } = server.address();
// Quality-lint const: browser.
const browser = await chromium.launch({ headless: true });
// Quality-lint const: results.
const results = [];

// Quality-lint const: metricGetters.
const metricGetters = {
  fcp_ms: (metrics) => metrics.fcp_ms,
  lcp_ms: (metrics) => metrics.browser_result?.metrics?.lcp_ms,
  cls: (metrics) => metrics.browser_result?.metrics?.cls,
  wasm_download_compile_instantiate_ms: (metrics) => metrics.browser_result?.metrics?.wasm_download_compile_instantiate_ms,
  navigation_duration_ms: (metrics) => metrics.navigation_duration_ms,
  synthetic_interaction_latency_ms: (metrics) => metrics.synthetic_interaction_latency_ms,
  total_blocking_time_ms: (metrics) => metrics.total_blocking_time_ms,
  long_task_count: (metrics) => metrics.long_task_count,
  transfer_size_bytes: (metrics) => metrics.transfer_size_bytes,
  application_transfer_estimate_bytes: (metrics) => metrics.application_transfer_estimate_bytes,
  benchmark_tooling_total_bytes: (metrics) => metrics.benchmark_tooling_total_bytes,
  critical_transfer_size_bytes: (metrics) => metrics.critical_transfer_size_bytes,
  application_critical_transfer_estimate_bytes: (metrics) => metrics.application_critical_transfer_estimate_bytes,
  benchmark_tooling_inline_script_bytes: (metrics) => metrics.benchmark_tooling_inline_script_bytes,
  post_fcp_transfer_size_bytes: (metrics) => metrics.post_fcp_transfer_size_bytes,
  encoded_body_size_bytes: (metrics) => metrics.encoded_body_size_bytes,
  request_count: (metrics) => metrics.request_count,
  critical_request_count: (metrics) => metrics.critical_request_count,
  dom_node_count: (metrics) => metrics.dom_node_count
};

function percentile(sortedValues, rank) {
  if (sortedValues.length === 0) return null;
  // Quality-lint const: index.
    const index = Math.min(sortedValues.length - 1, Math.ceil((rank / 100) * sortedValues.length) - 1);
  return sortedValues[index];
}

function summarizeMetricSamples(samples) {
  // Quality-lint const: summary.
    const summary = {};
  for (const [name, getter] of Object.entries(metricGetters)) {
    // Quality-lint const: values.
        const values = samples
      .map(getter)
      .filter((value) => typeof value === "number" && Number.isFinite(value))
      .sort((left, right) => left - right);
    summary[name] = values.length === 0 ? {
      samples: 0,
      min: null,
      median: null,
      p95: null,
      max: null
    } : {
      samples: values.length,
      min: values[0],
      median: percentile(values, 50),
      p95: percentile(values, 95),
      max: values[values.length - 1]
    };
  }
  return summary;
}

function metricsFromSummary(samples, summary) {
  // Quality-lint const: first.
    const first = samples[0] || {};
  // Quality-lint const: metrics.
    const metrics = {
    browser_result: first.browser_result,
    dom_node_count: summary.dom_node_count.median,
    transfer_size_bytes: summary.transfer_size_bytes.median,
    application_transfer_estimate_bytes: summary.application_transfer_estimate_bytes.median,
    benchmark_tooling_total_bytes: summary.benchmark_tooling_total_bytes.median,
    critical_transfer_size_bytes: summary.critical_transfer_size_bytes.median,
    application_critical_transfer_estimate_bytes: summary.application_critical_transfer_estimate_bytes.median,
    benchmark_tooling_inline_script_bytes: summary.benchmark_tooling_inline_script_bytes.median,
    post_fcp_transfer_size_bytes: summary.post_fcp_transfer_size_bytes.median,
    encoded_body_size_bytes: summary.encoded_body_size_bytes.median,
    request_count: summary.request_count.median,
    critical_request_count: summary.critical_request_count.median,
    long_task_count: summary.long_task_count.median,
    total_blocking_time_ms: summary.total_blocking_time_ms.median,
    fcp_ms: summary.fcp_ms.median,
    navigation_duration_ms: summary.navigation_duration_ms.median,
    synthetic_interaction_latency_ms: summary.synthetic_interaction_latency_ms.median
  };
  if (metrics.browser_result?.metrics) {
    metrics.browser_result = {
      ...metrics.browser_result,
      metrics: {
        ...metrics.browser_result.metrics,
        fcp_ms: summary.fcp_ms.median,
        lcp_ms: summary.lcp_ms.median,
        cls: summary.cls.median,
        long_task_count: summary.long_task_count.median,
        wasm_download_compile_instantiate_ms: summary.wasm_download_compile_instantiate_ms.median
      }
    };
  }
  return metrics;
}

function safeTraceName(name) {
  return name.replace(/[^a-zA-Z0-9._-]+/g, "-").replace(/^-+|-+$/g, "") || "page";
}

async function readProtocolStream(session, handle) {
  let eof = false;
  let data = "";
  while (!eof) {
    // Quality-lint const: chunk.
        const chunk = await session.send("IO.read", { handle });
    data += chunk.data || "";
    eof = Boolean(chunk.eof);
  }
  await session.send("IO.close", { handle });
  return data;
}

async function collectPageMetrics(pageSpec, runIndex) {
  // Quality-lint const: page.
    const page = await browser.newPage();
  let session = null;
  let traceComplete = null;
  let traceFile = null;
  try {
    if (traceDir) {
      session = await page.context().newCDPSession(page);
      traceComplete = new Promise((resolveTrace) => session.on("Tracing.tracingComplete", resolveTrace));
      await session.send("Tracing.start", {
        categories: [
          "devtools.timeline",
          "blink.user_timing",
          "loading",
          "v8",
          "disabled-by-default-devtools.timeline"
        ].join(","),
        transferMode: "ReturnAsStream"
      });
    }
    await page.goto(`http://127.0.0.1:${port}/${pageSpec.entrypoint}`, { waitUntil: "networkidle" });
    await page.waitForTimeout(250);
    await page.evaluate(() => {
      window.__WEX_PRE_INTERACTION_RESOURCE_NAMES = performance.getEntriesByType("resource")
        .map((entry) => entry.name);
    });
    // Quality-lint const: syntheticInteractionLatencyMs.
        const syntheticInteractionLatencyMs = await page.evaluate(async () => {
      // Quality-lint const: button.
            const button = document.querySelector("button:not([disabled])");
      if (!button) return null;
      if (typeof window.__WEX_WASM_READY === "function") {
        if (typeof PointerEvent === "function") {
          button.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
        } else {
          button.dispatchEvent(new Event("pointerdown", { bubbles: true }));
        }
        await window.__WEX_WASM_READY();
      }
      await new Promise((resolve) => requestAnimationFrame(resolve));
      // Quality-lint const: start.
            const start = performance.now();
      button.click();
      await new Promise((resolve) => requestAnimationFrame(resolve));
      // Quality-lint const: patched.
            const patched = document.querySelector("[data-wex-patched=\"true\"]") !== null;
      // Quality-lint const: wex.
            const wex = window.__WEX_BENCHMARK_RESULT || null;
      if (wex && wex.metrics) wex.metrics.host_adapter_dom_patch_applied = patched;
      return performance.now() - start;
    });
    // Quality-lint const: metrics.
        const metrics = await page.evaluate((syntheticInteractionLatencyMs) => {
      // Quality-lint const: nav.
            const nav = performance.getEntriesByType("navigation")[0];
      // Quality-lint const: paints.
            const paints = performance.getEntriesByType("paint");
      // Quality-lint const: resources.
            const resources = performance.getEntriesByType("resource");
      // Quality-lint const: longTasks.
            const longTasks = performance.getEntriesByType("longtask");
      // Quality-lint const: wex.
            const wex = window.__WEX_BENCHMARK_RESULT || null;
      // Quality-lint const: preInteractionResourceNames.
            const preInteractionResourceNames = new Set(window.__WEX_PRE_INTERACTION_RESOURCE_NAMES || []);
      // Quality-lint const: paint.
            const paint = Object.fromEntries(paints.map((entry) => [entry.name, entry.startTime]));
      // Quality-lint const: fcpMs.
            const fcpMs = paint["first-contentful-paint"] ?? null;
      // Quality-lint const: criticalResources.
            const criticalResources = resources.filter((entry) => preInteractionResourceNames.has(entry.name));
      // Quality-lint const: postFcpResources.
            const postFcpResources = resources.filter((entry) => !preInteractionResourceNames.has(entry.name));
      // Quality-lint const: navTransfer.
            let navTransfer = 0;
            if (nav) {
              navTransfer = nav.transferSize || 0;
            }
      // Quality-lint const: navEncodedBody.
            let navEncodedBody = 0;
            if (nav) {
              navEncodedBody = nav.encodedBodySize || 0;
            }
      // Quality-lint const: toolingInlineScriptBytes.
            const toolingInlineScriptBytes = Array.from(document.querySelectorAll("script[data-wex-benchmark-tooling=\"true\"]"))
        .reduce((sum, script) => sum + new TextEncoder().encode(script.textContent || "").length, 0);
      // Quality-lint const: transferSizeBytes.
            const transferSizeBytes = resources.reduce((sum, entry) => sum + (entry.transferSize || 0), navTransfer);
      // Quality-lint const: criticalTransferSizeBytes.
            const criticalTransferSizeBytes = criticalResources.reduce((sum, entry) => sum + (entry.transferSize || 0), navTransfer);
      return {
        browser_result: wex,
        dom_node_count: document.querySelectorAll("*").length,
        transfer_size_bytes: transferSizeBytes,
        application_transfer_estimate_bytes: Math.max(0, transferSizeBytes - toolingInlineScriptBytes),
        benchmark_tooling_total_bytes: toolingInlineScriptBytes,
        critical_transfer_size_bytes: criticalTransferSizeBytes,
        application_critical_transfer_estimate_bytes: Math.max(0, criticalTransferSizeBytes - toolingInlineScriptBytes),
        benchmark_tooling_inline_script_bytes: toolingInlineScriptBytes,
        post_fcp_transfer_size_bytes: postFcpResources.reduce((sum, entry) => sum + (entry.transferSize || 0), 0),
        encoded_body_size_bytes: resources.reduce((sum, entry) => sum + (entry.encodedBodySize || 0), navEncodedBody),
        request_count: resources.length + Number(Boolean(nav)),
        critical_request_count: criticalResources.length + Number(Boolean(nav)),
        long_task_count: longTasks.length,
        total_blocking_time_ms: longTasks.reduce((sum, entry) => sum + Math.max(0, entry.duration - 50), 0),
        fcp_ms: fcpMs,
        navigation_duration_ms: nav && nav.duration,
        synthetic_interaction_latency_ms: syntheticInteractionLatencyMs
      };
    }, syntheticInteractionLatencyMs);
    if (session && traceComplete) {
      await session.send("Tracing.end");
      // Quality-lint const: event.
            const event = await traceComplete;
      // Quality-lint const: traceJson.
            const traceJson = await readProtocolStream(session, event.stream);
      traceFile = join(traceDir, `${safeTraceName(pageSpec.name)}-run-${runIndex + 1}.trace.json`);
      await writeFile(traceFile, traceJson);
      metrics.trace_file = traceFile;
    }
    return metrics;
  } finally {
    await page.close();
  }
}

try {
  for (const pageSpec of pages) {
    // Quality-lint const: samples.
        const samples = [];
    for (let runIndex = 0; runIndex < runCount; runIndex += 1) {
      samples.push(await collectPageMetrics(pageSpec, runIndex));
    }
    // Quality-lint const: summary.
        const summary = summarizeMetricSamples(samples);
    results.push({
      name: pageSpec.name,
      entrypoint: pageSpec.entrypoint,
      application_js: pageSpec.application_js,
      metrics: metricsFromSummary(samples, summary),
      summary,
      runs: samples.map((metrics, index) => ({ run_index: index + 1, metrics }))
    });
  }
} finally {
  await browser.close();
  server.close();
}

console.log(JSON.stringify({
  schema_version: "wex.browser-benchmark-run.v1",
  harness: manifest.entrypoint,
  generated_at: new Date().toISOString(),
  run_count: runCount,
  results
}, null, 2));
"#
}

// Quality-lint function: emit_cdp_runner_script.
pub(super) fn emit_cdp_runner_script() -> &'static str {
    r#"#!/usr/bin/env node
import { createServer } from "node:http";
import { mkdir, mkdtemp, readFile, rm, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { extname, join, normalize, resolve } from "node:path";
import { spawn } from "node:child_process";

if (typeof WebSocket !== "function") {
  console.error("Node.js WebSocket global is required for CDP fallback. Use Node 22+ or the Playwright runner.");
  process.exit(2);
}

// Quality-lint const: root.
const root = resolve(new URL(".", import.meta.url).pathname);
// Quality-lint const: manifest.
const manifest = JSON.parse(await readFile(join(root, "benchmark-harness.json"), "utf8"));
// Quality-lint const: runsFlagIndex.
const runsFlagIndex = process.argv.indexOf("--runs");
// Quality-lint const: runCount.
let runCount = 1;
if (runsFlagIndex >= 0) {
  runCount = Number.parseInt(process.argv[runsFlagIndex + 1] || "", 10);
}
if (!Number.isInteger(runCount) || runCount < 1) {
  console.error("Invalid --runs value. Expected an integer greater than 0.");
  process.exit(2);
}

// Quality-lint const: browserCandidates.
const browserCandidates = [
  process.env.WEX_CHROMIUM,
  "chromium",
  "chromium-browser",
  "google-chrome",
  "google-chrome-stable"
].filter(Boolean);

async function findBrowser() {
  for (const candidate of browserCandidates) {
    // Quality-lint const: child.
        const child = spawn(candidate, ["--version"], { stdio: "ignore" });
    // Quality-lint const: code.
        const code = await new Promise((resolve) => {
      child.on("error", () => resolve(127));
      child.on("exit", resolve);
    });
    if (code === 0) return candidate;
  }
  return null;
}

// Quality-lint const: browserBin.
const browserBin = await findBrowser();
if (!browserBin) {
  console.error("Chromium/Chrome is required for CDP fallback. Set WEX_CHROMIUM or install chromium/google-chrome.");
  process.exit(2);
}

// Quality-lint const: mime.
const mime = new Map([
  [".html", "text/html; charset=utf-8"],
  [".css", "text/css; charset=utf-8"],
  [".js", "text/javascript; charset=utf-8"],
  [".mjs", "text/javascript; charset=utf-8"],
  [".json", "application/json; charset=utf-8"],
  [".wasm", "application/wasm"]
]);

// Quality-lint const: server.
const server = createServer(async (req, res) => {
  // Quality-lint const: rawPath.
    const rawPath = decodeURIComponent(new URL(req.url || "/", "http://127.0.0.1").pathname);
  // Quality-lint const: relative.
    let relative = rawPath.slice(1);
    if (rawPath === "/") {
      relative = "index.html";
    }
  // Quality-lint const: file.
    const file = normalize(join(root, relative));
  if (!file.startsWith(root)) {
    res.writeHead(403);
    res.end("forbidden");
    return;
  }
  try {
    // Quality-lint const: info.
        const info = await stat(file);
    if (!info.isFile()) throw new Error("not a file");
    res.writeHead(200, { "content-type": mime.get(extname(file)) || "application/octet-stream" });
    res.end(await readFile(file));
  } catch (_err) {
    res.writeHead(404);
    res.end("not found");
  }
});

await new Promise((resolveServer) => server.listen(0, "127.0.0.1", resolveServer));
const { port: serverPort } = server.address();
// Quality-lint const: profileDir.
const profileDir = await mkdtemp(join(tmpdir(), "wex-cdp-"));
// Quality-lint const: browser.
const browser = spawn(browserBin, [
  "--headless=new",
  "--disable-gpu",
  "--no-first-run",
  "--no-default-browser-check",
  `--user-data-dir=${profileDir}`,
  "--remote-debugging-port=0",
  `http://127.0.0.1:${serverPort}/${manifest.entrypoint}`
], { stdio: ["ignore", "ignore", "pipe"] });

let stderr = "";
browser.stderr.on("data", (chunk) => {
  stderr += chunk.toString();
});

function delay(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

async function discoverWebSocketUrl() {
  // Quality-lint const: deadline.
    const deadline = Date.now() + 10000;
  while (Date.now() < deadline) {
    // Quality-lint const: match.
        const match = stderr.match(/DevTools listening on (ws:\/\/[^\s]+)/);
    if (match) return match[1];
    await delay(50);
  }
  throw new Error("Timed out waiting for Chromium DevTools endpoint.");
}

function connectCdp(wsUrl) {
  // Quality-lint const: ws.
    const ws = new WebSocket(wsUrl);
  let id = 0;
  // Quality-lint const: pending.
    const pending = new Map();
  ws.addEventListener("message", (event) => {
    // Quality-lint const: message.
        const message = JSON.parse(event.data);
    if (message.id && pending.has(message.id)) {
      const { resolve, reject } = pending.get(message.id);
      pending.delete(message.id);
      if (message.error) reject(new Error(message.error.message || "CDP error"));
      else resolve(message.result || {});
    }
  });
  return new Promise((resolve, reject) => {
    ws.addEventListener("open", () => {
      resolve({
        send(method, params = {}) {
          id += 1;
          ws.send(JSON.stringify({ id, method, params }));
          return new Promise((resolveCommand, rejectCommand) => {
            pending.set(id, { resolve: resolveCommand, reject: rejectCommand });
          });
        },
        close() {
          ws.close();
        }
      });
    }, { once: true });
    ws.addEventListener("error", reject, { once: true });
  });
}

async function evaluate(client, expression, awaitPromise = true) {
  // Quality-lint const: result.
    const result = await client.send("Runtime.evaluate", {
    expression,
    awaitPromise,
    returnByValue: true
  });
  if (result.exceptionDetails) {
    throw new Error(result.exceptionDetails.text || "Runtime evaluation failed");
  }
  return result.result?.value ?? null;
}

try {
  // Quality-lint const: wsUrl.
    const wsUrl = await discoverWebSocketUrl();
  // Quality-lint const: client.
    const client = await connectCdp(wsUrl);
  await client.send("Page.enable");
  await client.send("Runtime.enable");
  await delay(500);
  // Quality-lint const: samples.
    const samples = [];
  for (let runIndex = 0; runIndex < runCount; runIndex += 1) {
    await client.send("Page.navigate", { url: `http://127.0.0.1:${serverPort}/${manifest.entrypoint}` });
    await delay(700);
    await evaluate(client, `window.__WEX_PRE_INTERACTION_RESOURCE_NAMES = performance.getEntriesByType("resource").map((entry) => entry.name);`);
    // Quality-lint const: syntheticInteractionLatencyMs.
        const syntheticInteractionLatencyMs = await evaluate(client, `(async () => {
      // Quality-lint const: button.
            const button = document.querySelector("button:not([disabled])");
      if (!button) return null;
      if (typeof window.__WEX_WASM_READY === "function") {
        if (typeof PointerEvent === "function") button.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
        else button.dispatchEvent(new Event("pointerdown", { bubbles: true }));
        await window.__WEX_WASM_READY();
      }
      await new Promise((resolve) => requestAnimationFrame(resolve));
      // Quality-lint const: start.
            const start = performance.now();
      button.click();
      await new Promise((resolve) => requestAnimationFrame(resolve));
      // Quality-lint const: patched.
            const patched = document.querySelector("[data-wex-patched=\"true\"]") !== null;
      // Quality-lint const: wex.
            const wex = window.__WEX_BENCHMARK_RESULT || null;
      if (wex && wex.metrics) wex.metrics.host_adapter_dom_patch_applied = patched;
      return performance.now() - start;
    })()`);
    // Quality-lint const: metrics.
        const metrics = await evaluate(client, `(() => {
      // Quality-lint const: nav.
            const nav = performance.getEntriesByType("navigation")[0];
      // Quality-lint const: resources.
            const resources = performance.getEntriesByType("resource");
      // Quality-lint const: pre.
            const pre = new Set(window.__WEX_PRE_INTERACTION_RESOURCE_NAMES || []);
      // Quality-lint const: critical.
            const critical = resources.filter((entry) => pre.has(entry.name));
      // Quality-lint const: postFcp.
            const postFcp = resources.filter((entry) => !pre.has(entry.name));
      // Quality-lint const: wex.
            const wex = window.__WEX_BENCHMARK_RESULT || null;
      // Quality-lint const: transfer.
            let navTransfer = 0;
            if (nav) {
              navTransfer = nav.transferSize || 0;
            }
            const transfer = resources.reduce((sum, entry) => sum + (entry.transferSize || 0), navTransfer);
      // Quality-lint const: criticalTransfer.
            const criticalTransfer = critical.reduce((sum, entry) => sum + (entry.transferSize || 0), navTransfer);
      return {
        browser_result: wex,
        dom_node_count: document.querySelectorAll("*").length,
        transfer_size_bytes: transfer,
        application_transfer_estimate_bytes: transfer,
        critical_transfer_size_bytes: criticalTransfer,
        application_critical_transfer_estimate_bytes: criticalTransfer,
        post_fcp_transfer_size_bytes: postFcp.reduce((sum, entry) => sum + (entry.transferSize || 0), 0),
        request_count: resources.length + Number(Boolean(nav)),
        critical_request_count: critical.length + Number(Boolean(nav)),
        long_task_count: performance.getEntriesByType("longtask").length,
        total_blocking_time_ms: performance.getEntriesByType("longtask").reduce((sum, entry) => sum + Math.max(0, entry.duration - 50), 0),
        synthetic_interaction_latency_ms: ${JSON.stringify(0)}
      };
    })()`);
    metrics.synthetic_interaction_latency_ms = syntheticInteractionLatencyMs;
    if (!metrics.browser_result?.metrics?.host_adapter_lazy_trigger) {
      throw new Error("Missing host_adapter_lazy_trigger in Wex browser result");
    }
    samples.push(metrics);
  }
  client.close();
  // Quality-lint const: first.
    const first = samples[0] || {};
  console.log(JSON.stringify({
    schema_version: "wex.browser-benchmark-run.v1",
    harness: manifest.entrypoint,
    runner: "chromium-cdp",
    generated_at: new Date().toISOString(),
    run_count: runCount,
    results: [{
      name: "wex",
      entrypoint: manifest.entrypoint,
      application_js: false,
      metrics: first,
      summary: {},
      runs: samples.map((metrics, index) => ({ run_index: index + 1, metrics }))
    }]
  }, null, 2));
} finally {
  browser.kill();
  server.close();
  await rm(profileDir, { recursive: true, force: true });
}
"#
}
