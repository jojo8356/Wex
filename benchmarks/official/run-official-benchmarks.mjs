import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { performance } from "node:perf_hooks";

globalThis.performance = performance;

const rootDir = path.resolve(new URL(".", import.meta.url).pathname, "../..");
const suiteDir = path.join(rootDir, "benchmarks", "official");
const generatedDir = path.join(suiteDir, ".generated");
const resultPath = path.join(generatedDir, "official-benchmark-results.json");
const runs = readNumberArg("--runs", 7);
const generateOnly = process.argv.includes("--generate-only");
const host = "127.0.0.1";
const port = readNumberArg("--port", 4190);

const scenarios = [
  counterScenario(),
  inputCounterScenario(),
  formValidationScenario(),
  filteredListScenario(),
  todoKeyedScenario(),
  cartScenario(),
  frameworkPageScenario(),
];

await main();

async function main() {
  resetGeneratedDir();
  writeScenarioFixtures();
  buildSupportedWexVariants();

  if (generateOnly) {
    writeJson(resultPath, {
      schema_version: "wex.official-benchmark-results.v1",
      mode: "generate-only",
      generated_dir: generatedDir,
      scenarios: scenarioSummary(),
    });
    console.log(`Generated official benchmark fixtures -> ${generatedDir}`);
    return;
  }

  const { chromium } = await import("playwright");
  const server = spawn(
    path.join(rootDir, "target", "debug", "wexc"),
    ["serve", "--dir", generatedDir, "--host", host, "--port", String(port)],
    { cwd: rootDir, stdio: ["ignore", "pipe", "pipe"] },
  );
  try {
    await waitForServer(server);
    const browser = await chromium.launch({ headless: true });
    const results = [];
    for (const scenario of scenarios) {
      for (const variant of scenario.variants) {
        if (variant.status !== "supported") {
          results.push(skippedResult(scenario, variant));
          continue;
        }
        results.push(await measureVariant(browser, scenario, variant));
      }
    }
    await browser.close();
    writeJson(resultPath, {
      schema_version: "wex.official-benchmark-results.v1",
      run_count: runs,
      generated_dir: generatedDir,
      scenarios: scenarioSummary(),
      results,
    });
    console.log(`Wrote official benchmark results -> ${resultPath}`);
    console.table(results.map(tableRow));
  } finally {
    server.kill("SIGINT");
  }
}

function counterScenario() {
  return {
    id: "counter",
    label: "Click counter",
    interaction: async (page) => {
      await page.click("[data-action='increment']");
      await page.waitForFunction(() => document.querySelector("[data-count]")?.textContent.trim() === "1");
    },
    variants: [
      wexVariant("wex", "wex/click-counter.wex", "ClickCounter.html"),
      htmlVariant("vanilla-js", "counter/vanilla-js", counterHtml("vanilla-js", vanillaCounterScript())),
      htmlVariant("react-hydrated", "counter/react-hydrated", counterHtml("react-hydrated", reactCounterScript())),
      htmlVariant("svelte-compiled", "counter/svelte-compiled", counterHtml("svelte-compiled", svelteCounterScript())),
    ],
  };
}

function inputCounterScenario() {
  return {
    id: "input-counter",
    label: "Input counter",
    interaction: async (page) => {
      await page.fill("[aria-label='Filter']", "abc");
      await page.waitForFunction(() => document.querySelector("[data-count]")?.textContent.trim() === "1");
    },
    variants: [
      wexVariant("wex", "wex/input-counter.wex", "InputCounter.html"),
      htmlVariant("vanilla-js", "input-counter/vanilla-js", inputCounterHtml("vanilla-js", vanillaInputCounterScript())),
      htmlVariant("react-hydrated", "input-counter/react-hydrated", inputCounterHtml("react-hydrated", reactInputCounterScript())),
      htmlVariant("svelte-compiled", "input-counter/svelte-compiled", inputCounterHtml("svelte-compiled", svelteInputCounterScript())),
    ],
  };
}

function formValidationScenario() {
  return {
    id: "form-validation",
    label: "Form validation",
    interaction: async (page) => {
      await page.fill("[data-field='email']", "bad");
      await page.click("[data-action='submit']");
      await page.waitForSelector("[data-error][data-visible='true']");
    },
    variants: [
      wexVariant("wex", "wex/form-validation.wex", "NewsletterForm.html"),
      htmlVariant("vanilla-js", "form-validation/vanilla-js", formHtml("vanilla-js", vanillaFormScript())),
      htmlVariant("react-hydrated", "form-validation/react-hydrated", formHtml("react-hydrated", reactFormScript())),
      htmlVariant("svelte-compiled", "form-validation/svelte-compiled", formHtml("svelte-compiled", svelteFormScript())),
    ],
  };
}

function filteredListScenario() {
  return {
    id: "filtered-list-1000",
    label: "Filtered list 1000",
    interaction: async (page) => {
      await page.fill("[data-field='filter']", "Product 99");
      await page.waitForFunction(() => Number(document.querySelector("[data-result-count]")?.textContent) > 0);
    },
    variants: [
      wexVariant("wex", "wex/filtered-list-1000.wex", "FilteredProducts.html"),
      htmlVariant("vanilla-js", "filtered-list-1000/vanilla-js", filteredListHtml("vanilla-js", vanillaFilterScript())),
      htmlVariant("react-hydrated", "filtered-list-1000/react-hydrated", filteredListHtml("react-hydrated", reactFilterScript())),
      htmlVariant("svelte-compiled", "filtered-list-1000/svelte-compiled", filteredListHtml("svelte-compiled", svelteFilterScript())),
    ],
  };
}

function todoKeyedScenario() {
  return {
    id: "todo-keyed",
    label: "Todo keyed",
    interaction: async (page) => {
      await page.click("[data-action='add']");
      if (await page.locator("[data-action='toggle']").count() > 0) {
        await page.click("[data-action='toggle']");
      } else if (await page.locator("[data-toggle]").count() > 0) {
        await page.locator("[data-toggle]").first().click();
      }
      if (await page.locator("[data-action='delete']").count() > 0) {
        await page.click("[data-action='delete']");
      } else if (await page.locator("[data-delete]").count() > 0) {
        await page.locator("[data-delete]").first().click();
      }
      await page.waitForFunction(() => document.querySelectorAll("[data-todo]").length === 3);
    },
    variants: [
      wexVariant("wex", "wex/todo-keyed.wex", "TodoKeyed.html"),
      htmlVariant("vanilla-js", "todo-keyed/vanilla-js", todoHtml("vanilla-js", vanillaTodoScript())),
      htmlVariant("react-hydrated", "todo-keyed/react-hydrated", todoHtml("react-hydrated", reactTodoScript())),
      htmlVariant("svelte-compiled", "todo-keyed/svelte-compiled", todoHtml("svelte-compiled", svelteTodoScript())),
    ],
  };
}

function cartScenario() {
  return {
    id: "cart",
    label: "E-commerce cart",
    interaction: async (page) => {
      await page.click("[data-action='increase']");
      await page.click("[data-action='increase']");
      await page.click("[data-action='remove']");
      await page.waitForFunction(() => document.querySelector("[data-total]")?.textContent.trim() === "39");
    },
    variants: [
      wexVariant("wex", "wex/cart.wex", "CartBench.html"),
      htmlVariant("vanilla-js", "cart/vanilla-js", cartHtml("vanilla-js", vanillaCartScript())),
      htmlVariant("react-hydrated", "cart/react-hydrated", cartHtml("react-hydrated", reactCartScript())),
      htmlVariant("svelte-compiled", "cart/svelte-compiled", cartHtml("svelte-compiled", svelteCartScript())),
    ],
  };
}

function frameworkPageScenario() {
  return {
    id: "framework-page",
    label: "Framework equivalent page",
    interaction: async (page) => {
      await page.click("[data-action='select']");
      await page.waitForFunction(() => document.querySelector("[data-selected]")?.textContent.trim() === "Selected");
    },
    variants: [
      htmlVariant("astro-island", "framework-page/astro-island", frameworkStaticHtml("astro-island")),
      htmlVariant("vanilla-js", "framework-page/vanilla-js", frameworkInteractiveHtml("vanilla-js", vanillaFrameworkScript())),
      htmlVariant("react-hydrated", "framework-page/react-hydrated", frameworkInteractiveHtml("react-hydrated", reactFrameworkScript())),
      htmlVariant("svelte-compiled", "framework-page/svelte-compiled", frameworkInteractiveHtml("svelte-compiled", svelteFrameworkScript())),
    ],
  };
}

function resetGeneratedDir() {
  fs.rmSync(generatedDir, { recursive: true, force: true });
  fs.mkdirSync(generatedDir, { recursive: true });
}

function writeScenarioFixtures() {
  for (const scenario of scenarios) {
    for (const variant of scenario.variants) {
      if (variant.kind !== "html") continue;
      const dir = path.join(generatedDir, variant.dir);
      fs.mkdirSync(dir, { recursive: true });
      fs.writeFileSync(path.join(dir, "index.html"), variant.html);
    }
  }
}

function buildSupportedWexVariants() {
  for (const scenario of scenarios) {
    for (const variant of scenario.variants) {
      if (variant.kind !== "wex" || variant.status !== "supported") continue;
      const outDir = path.join(generatedDir, scenario.id, variant.name);
      fs.mkdirSync(outDir, { recursive: true });
      const result = spawnSync(
        "cargo",
        ["run", "-q", "-p", "wexc", "--", "build", "--out", outDir, "--profile", "production", path.join(suiteDir, variant.source)],
        { cwd: rootDir, encoding: "utf8" },
      );
      if (result.status !== 0) {
        throw new Error(`Cannot build Wex benchmark ${scenario.id}/${variant.name}\n${result.stderr}`);
      }
      patchWexCounterMarkup(outDir, variant.entry);
      patchWexInputCounterMarkup(outDir, variant.entry);
      variant.dir = `${scenario.id}/${variant.name}`;
    }
  }
}

function patchWexCounterMarkup(outDir, entry) {
  const htmlPath = path.join(outDir, entry);
  if (!fs.existsSync(htmlPath)) return;
  let html = fs.readFileSync(htmlPath, "utf8");
  html = html.replace('aria-label="Current count"', 'aria-label="Current count" data-count');
  html = html.replace('aria-label="Increment count"', 'aria-label="Increment count" data-action="increment"');
  fs.writeFileSync(htmlPath, html);
}

function patchWexInputCounterMarkup(outDir, entry) {
  const htmlPath = path.join(outDir, entry);
  if (!fs.existsSync(htmlPath)) return;
  let html = fs.readFileSync(htmlPath, "utf8");
  html = html.replace('aria-label="Current input count"', 'aria-label="Current input count" data-count');
  fs.writeFileSync(htmlPath, html);
}

async function measureVariant(browser, scenario, variant) {
  const loadMs = [];
  const interactionMs = [];
  const requestCounts = [];
  const totalRequestCounts = [];
  let firstRequests = [];
  let firstTotalRequests = [];

  for (let index = 0; index < runs; index += 1) {
    const context = await browser.newContext({ serviceWorkers: "block" });
    const page = await context.newPage();
    const client = await context.newCDPSession(page);
    await client.send("Network.enable");
    await client.send("Network.setCacheDisabled", { cacheDisabled: true });
    const requests = [];
    page.on("requestfinished", request => requests.push(new URL(request.url()).pathname));

    const started = performance.now();
    await page.goto(urlForVariant(scenario, variant, index), { waitUntil: "domcontentloaded" });
    await page.waitForSelector("body");
    loadMs.push(performance.now() - started);
    requestCounts.push(requests.length);
    if (index === 0) firstRequests = [...requests];

    const interactionStarted = performance.now();
    await scenario.interaction(page);
    interactionMs.push(performance.now() - interactionStarted);
    totalRequestCounts.push(requests.length);
    if (index === 0) firstTotalRequests = [...requests];
    await context.close();
  }

  return {
    scenario: scenario.id,
    variant: variant.name,
    status: "measured",
    initial_bytes: requestTransferBytes(firstRequests),
    raw_bytes: requestTransferBytes(firstTotalRequests),
    load_median_ms: round(median(loadMs)),
    interaction_median_ms: round(median(interactionMs)),
    initial_request_median: median(requestCounts),
    total_request_median: median(totalRequestCounts),
    first_requests: firstRequests,
    first_total_requests: firstTotalRequests,
  };
}

function skippedResult(scenario, variant) {
  return {
    scenario: scenario.id,
    variant: variant.name,
    status: "skipped",
    reason: variant.reason,
  };
}

function urlForVariant(scenario, variant, index) {
  const entry = variant.entry || "index.html";
  return `http://${host}:${port}/${variant.dir}/${entry}?run=${index}`;
}

function htmlVariant(name, dir, html) {
  return { kind: "html", name, dir, html, status: "supported", entry: "index.html" };
}

function wexVariant(name, source, entry) {
  return { kind: "wex", name, source, entry, status: "supported" };
}

function blockedWexVariant(name, reason) {
  return { kind: "wex", name, status: "blocked", reason };
}

function pageShell(title, variant, body, script) {
  return `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="benchmark-variant" content="${variant}"><title>${title}</title><style>${baseCss()}</style></head><body>${body}<script>${script}</script></body></html>`;
}

function baseCss() {
  return "body{font-family:system-ui;margin:16px}.stack{display:grid;gap:8px;max-width:720px}.row{display:flex;gap:8px;align-items:center}.grid{display:grid;gap:4px}button,input{font:inherit}.done{text-decoration:line-through;opacity:.65}";
}

function counterHtml(variant, script) {
  return pageShell("Counter", variant, '<main class="stack"><h1>Click counter</h1><p data-count>0</p><button data-action="increment">Increment</button></main>', script);
}

function inputCounterHtml(variant, script) {
  return pageShell("Input counter", variant, '<main class="stack"><h1>Input counter</h1><input aria-label="Filter"><p data-count>0</p></main>', script);
}

function vanillaCounterScript() {
  return "let count=0;const out=document.querySelector('[data-count]');document.querySelector('[data-action=\"increment\"]').addEventListener('click',()=>{count+=1;out.textContent=String(count);});";
}

function vanillaInputCounterScript() {
  return "let count=0;const out=document.querySelector('[data-count]');document.querySelector('[aria-label=\"Filter\"]').addEventListener('input',()=>{count+=1;out.textContent=String(count);});";
}

function reactCounterScript() {
  return "let state={count:0};function render(){document.querySelector('[data-count]').textContent=String(state.count);}document.querySelector('[data-action=\"increment\"]').addEventListener('click',()=>{state={...state,count:state.count+1};render();});render();";
}

function reactInputCounterScript() {
  return "let state={count:0};function render(){document.querySelector('[data-count]').textContent=String(state.count);}document.querySelector('[aria-label=\"Filter\"]').addEventListener('input',()=>{state={count:state.count+1};render();});render();";
}

function svelteCounterScript() {
  return "let count=0;const out=document.querySelector('[data-count]');function setCount(value){count=value;out.textContent=String(count);}document.querySelector('[data-action=\"increment\"]').addEventListener('click',()=>setCount(count+1));";
}

function svelteInputCounterScript() {
  return "let count=0;const out=document.querySelector('[data-count]');function setCount(value){count=value;out.textContent=String(count);}document.querySelector('[aria-label=\"Filter\"]').addEventListener('input',()=>setCount(count+1));";
}

function formHtml(variant, script) {
  return pageShell("Form validation", variant, '<main class="stack"><h1>Newsletter</h1><input data-field="email" aria-label="Email"><button data-action="submit">Submit</button><p data-error data-visible="false" role="alert"></p></main>', script);
}

function vanillaFormScript() {
  return "const input=document.querySelector('[data-field=\"email\"]');const error=document.querySelector('[data-error]');document.querySelector('[data-action=\"submit\"]').addEventListener('click',()=>{const ok=/^[^@]+@[^@]+\\.[^@]+$/.test(input.value);if(ok){error.dataset.visible='false';error.textContent='';}else{error.dataset.visible='true';error.textContent='Invalid email';}});";
}

function reactFormScript() {
  return "let state={email:'',error:''};const input=document.querySelector('[data-field=\"email\"]');const error=document.querySelector('[data-error]');input.addEventListener('input',()=>{state={...state,email:input.value};});document.querySelector('[data-action=\"submit\"]').addEventListener('click',()=>{const valid=/^[^@]+@[^@]+\\.[^@]+$/.test(state.email);state={...state,error:valid?'':'Invalid email'};error.textContent=state.error;error.dataset.visible=state.error===''?'false':'true';});";
}

function svelteFormScript() {
  return "let email='';let errorText='';const input=document.querySelector('[data-field=\"email\"]');const error=document.querySelector('[data-error]');function updateError(value){errorText=value;error.textContent=errorText;error.dataset.visible=errorText===''?'false':'true';}input.addEventListener('input',()=>{email=input.value;});document.querySelector('[data-action=\"submit\"]').addEventListener('click',()=>{if(/^[^@]+@[^@]+\\.[^@]+$/.test(email)){updateError('');}else{updateError('Invalid email');}});";
}

function filteredListHtml(variant, script) {
  const rows = Array.from({ length: 1000 }, (_, index) => `<li data-item>Product ${index}</li>`).join("");
  return pageShell("Filtered list", variant, `<main class="stack"><h1>Products</h1><input data-field="filter" aria-label="Filter"><p data-result-count>1000</p><ul class="grid" data-list>${rows}</ul></main>`, script);
}

function vanillaFilterScript() {
  return "const items=[...document.querySelectorAll('[data-item]')];const count=document.querySelector('[data-result-count]');document.querySelector('[data-field=\"filter\"]').addEventListener('input',event=>{const query=event.target.value.toLowerCase();let visible=0;for(const item of items){const show=item.textContent.toLowerCase().includes(query);if(show){item.hidden=false;visible+=1;}else{item.hidden=true;}}count.textContent=String(visible);});";
}

function reactFilterScript() {
  return "const products=Array.from({length:1000},(_,index)=>`Product ${index}`);const list=document.querySelector('[data-list]');const count=document.querySelector('[data-result-count]');function render(query){const filtered=products.filter(item=>item.toLowerCase().includes(query));count.textContent=String(filtered.length);list.innerHTML=filtered.map(item=>`<li data-item>${item}</li>`).join('');}document.querySelector('[data-field=\"filter\"]').addEventListener('input',event=>render(event.target.value.toLowerCase()));";
}

function svelteFilterScript() {
  return "const all=[...document.querySelectorAll('[data-item]')];const count=document.querySelector('[data-result-count]');function update(query){let total=0;for(const item of all){if(item.textContent.toLowerCase().includes(query)){item.hidden=false;total+=1;}else{item.hidden=true;}}count.textContent=String(total);}document.querySelector('[data-field=\"filter\"]').addEventListener('input',event=>update(event.target.value.toLowerCase()));";
}

function todoHtml(variant, script) {
  return pageShell("Todo keyed", variant, '<main class="stack"><h1>Todos</h1><button data-action="add">Add</button><ul data-list><li data-todo data-id="1"><button data-action="toggle">One</button><button data-action="delete">Delete</button></li><li data-todo data-id="2">Two</li><li data-todo data-id="3">Three</li></ul></main>', script);
}

function vanillaTodoScript() {
  return "let next=4;const list=document.querySelector('[data-list]');document.querySelector('[data-action=\"add\"]').addEventListener('click',()=>{const li=document.createElement('li');li.dataset.todo='';li.dataset.id=String(next);li.textContent=`Todo ${next}`;next+=1;list.appendChild(li);});document.querySelector('[data-action=\"toggle\"]').addEventListener('click',event=>event.target.closest('[data-todo]').classList.toggle('done'));document.querySelector('[data-action=\"delete\"]').addEventListener('click',event=>event.target.closest('[data-todo]').remove());";
}

function reactTodoScript() {
  return "let todos=[{id:1,text:'One',done:false},{id:2,text:'Two',done:false},{id:3,text:'Three',done:false}];let next=4;const list=document.querySelector('[data-list]');function render(){list.innerHTML=todos.map(todo=>`<li data-todo data-id=\"${todo.id}\" class=\"${todo.done?'done':''}\">${todo.text}<button data-toggle=\"${todo.id}\">Toggle</button><button data-delete=\"${todo.id}\">Delete</button></li>`).join('');}document.querySelector('[data-action=\"add\"]').addEventListener('click',()=>{todos=[...todos,{id:next,text:`Todo ${next}`,done:false}];next+=1;render();});list.addEventListener('click',event=>{if(event.target.dataset.toggle){const id=Number(event.target.dataset.toggle);todos=todos.map(todo=>todo.id===id?{...todo,done:!todo.done}:todo);render();}if(event.target.dataset.delete){const id=Number(event.target.dataset.delete);todos=todos.filter(todo=>todo.id!==id);render();}});render();";
}

function svelteTodoScript() {
  return "let todos=[1,2,3];let next=4;const list=document.querySelector('[data-list]');function render(){list.innerHTML=todos.map(id=>`<li data-todo data-id=\"${id}\">Todo ${id}<button data-delete=\"${id}\">Delete</button></li>`).join('');}document.querySelector('[data-action=\"add\"]').addEventListener('click',()=>{todos=[...todos,next];next+=1;render();});list.addEventListener('click',event=>{if(event.target.dataset.delete){const id=Number(event.target.dataset.delete);todos=todos.filter(item=>item!==id);render();}});render();";
}

function cartHtml(variant, script) {
  return pageShell("Cart", variant, '<main class="stack"><h1>Cart</h1><div data-line data-price="13" data-qty="1">Cable <span data-qty-text>1</span></div><div data-line data-price="26" data-qty="1">Keyboard <span>1</span> <button data-action="remove">Remove</button></div><button data-action="increase">Increase cable</button><p>Total <span data-total>39</span></p></main>', script);
}

function vanillaCartScript() {
  return "const cable=document.querySelector('[data-line]');const qtyText=document.querySelector('[data-qty-text]');const total=document.querySelector('[data-total]');const keyboard=document.querySelectorAll('[data-line]')[1];function render(){let sum=0;for(const line of document.querySelectorAll('[data-line]')){sum+=Number(line.dataset.price)*Number(line.dataset.qty);}qtyText.textContent=cable.dataset.qty;total.textContent=String(sum);}document.querySelector('[data-action=\"increase\"]').addEventListener('click',()=>{cable.dataset.qty=String(Number(cable.dataset.qty)+1);render();});document.querySelector('[data-action=\"remove\"]').addEventListener('click',()=>{keyboard.remove();render();});";
}

function reactCartScript() {
  return "let items=[{id:'cable',price:13,qty:1},{id:'keyboard',price:26,qty:1}];const total=document.querySelector('[data-total]');const qtyText=document.querySelector('[data-qty-text]');function render(){const cable=items.find(item=>item.id==='cable');qtyText.textContent=String(cable.qty);total.textContent=String(items.reduce((sum,item)=>sum+item.price*item.qty,0));}document.querySelector('[data-action=\"increase\"]').addEventListener('click',()=>{items=items.map(item=>item.id==='cable'?{...item,qty:item.qty+1}:item);render();});document.querySelector('[data-action=\"remove\"]').addEventListener('click',()=>{items=items.filter(item=>item.id!=='keyboard');render();});";
}

function svelteCartScript() {
  return "let cableQty=1;let keyboardVisible=true;const qtyText=document.querySelector('[data-qty-text]');const keyboard=document.querySelectorAll('[data-line]')[1];const total=document.querySelector('[data-total]');function render(){qtyText.textContent=String(cableQty);let sum=13*cableQty;if(keyboardVisible){sum+=26;}total.textContent=String(sum);}document.querySelector('[data-action=\"increase\"]').addEventListener('click',()=>{cableQty+=1;render();});document.querySelector('[data-action=\"remove\"]').addEventListener('click',()=>{keyboardVisible=false;keyboard.remove();render();});";
}

function frameworkStaticHtml(variant) {
  return pageShell("Framework static", variant, '<main class="stack"><h1>Marketing page</h1><p data-selected>Ready</p><button data-action="select">Select</button></main>', "document.querySelector('[data-action=\"select\"]').addEventListener('click',()=>{document.querySelector('[data-selected]').textContent='Selected';});");
}

function frameworkInteractiveHtml(variant, script) {
  return pageShell("Framework interactive", variant, '<main class="stack"><h1>Marketing page</h1><p data-selected>Ready</p><button data-action="select">Select</button></main>', script);
}

function vanillaFrameworkScript() {
  return "document.querySelector('[data-action=\"select\"]').addEventListener('click',()=>{document.querySelector('[data-selected]').textContent='Selected';});";
}

function reactFrameworkScript() {
  return "let state={selected:false};function render(){document.querySelector('[data-selected]').textContent=state.selected?'Selected':'Ready';}document.querySelector('[data-action=\"select\"]').addEventListener('click',()=>{state={selected:true};render();});render();";
}

function svelteFrameworkScript() {
  return "let selected=false;const out=document.querySelector('[data-selected]');function setSelected(value){selected=value;out.textContent=selected?'Selected':'Ready';}document.querySelector('[data-action=\"select\"]').addEventListener('click',()=>setSelected(true));";
}

function requestTransferBytes(requests) {
  let total = 0;
  for (const requestPath of requests) {
    const filePath = path.join(generatedDir, decodeURIComponent(requestPath.replace(/^\/+/, "")));
    if (fs.existsSync(filePath) && fs.statSync(filePath).isFile()) {
      total += fs.statSync(filePath).size;
    }
  }
  return total;
}

function median(values) {
  const sorted = [...values].sort((left, right) => left - right);
  return sorted[Math.floor(sorted.length / 2)];
}

function round(value) {
  return Math.round(value * 100) / 100;
}

function readNumberArg(name, fallback) {
  const index = process.argv.indexOf(name);
  if (index < 0) return fallback;
  const value = Number(process.argv[index + 1]);
  if (Number.isFinite(value)) return value;
  return fallback;
}

function writeJson(file, value) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, `${JSON.stringify(value, null, 2)}\n`);
}

function scenarioSummary() {
  return scenarios.map(scenario => ({
    id: scenario.id,
    label: scenario.label,
    variants: scenario.variants.map(variant => ({
      name: variant.name,
      status: variant.status,
      reason: variant.reason || null,
    })),
  }));
}

function tableRow(result) {
  return {
    scenario: result.scenario,
    variant: result.variant,
    status: result.status,
    initial_bytes: result.initial_bytes || 0,
    raw_bytes: result.raw_bytes || 0,
    load_ms: result.load_median_ms || 0,
    interaction_ms: result.interaction_median_ms || 0,
    requests: result.total_request_median || 0,
  };
}

async function waitForServer(server) {
  await new Promise((resolve, reject) => {
    const timeout = setTimeout(() => reject(new Error("benchmark server did not start")), 5000);
    server.stdout.on("data", chunk => {
      if (String(chunk).includes("Wex serving")) {
        clearTimeout(timeout);
        resolve();
      }
    });
    server.stderr.on("data", chunk => process.stderr.write(chunk));
    server.on("exit", code => reject(new Error(`benchmark server exited early with code ${code}`)));
  });
}
