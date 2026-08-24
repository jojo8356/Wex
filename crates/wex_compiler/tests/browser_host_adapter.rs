use std::{
    env, fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use wex_compiler::{
    build_wasm_plan, check_program, emit_browser_host_adapter_js,
    emit_runtime_adapter_compact_json, lower_program_to_render_ir, parse_source, plan_bindings,
    plan_browser_host_adapter, plan_browser_host_adapter_with_patch, plan_patch_from_wex_mir,
    plan_runtime_adapter, plan_wasm, plan_wasm_from_wex_mir, plan_wasm_loading_manifest,
    plan_wex_mir, BindingPlan, NodeId, SourceFile, WasmLoadingManifest, WebApiBindingNeed,
    WexMirBasicBlock, WexMirComponent, WexMirHandler, WexMirKeyedList, WexMirKeyedListSnapshotRow,
    WexMirStatement, WexMirTerminator,
};

// Test scenario: product_card_browser_host_adapter_declares_minimal_host_imports.
#[test]
// Test helper: product_card_browser_host_adapter_declares_minimal_host_imports.
fn product_card_browser_host_adapter_declares_minimal_host_imports() {
    let adapter = product_card_browser_host_adapter_js();

    assert!(adapter.contains("@wex-browser-host-adapter"));
    assert!(adapter.contains("schema_version: wex.browser-host-adapter.v1"));
    assert!(adapter.contains("core_js_required: false"));
    assert!(adapter.contains(r#"host_module: "wex_browser_host""#));
    assert!(adapter.contains("listener_attach"));
    assert!(adapter.contains("wasm_ensure_ready"));
    assert!(adapter.contains("handler_dispatch"));
    assert!(adapter.contains("dom_apply_patch_batch"));
    assert!(!adapter.contains("dom_apply_keyed_list_patch"));
    assert!(adapter.contains("listener_detach"));
    assert!(adapter.contains("component_unmount"));
    assert!(adapter.contains("globalThis.__WEX_BROWSER_HOST_ADAPTER__"));
    assert!(adapter.contains("async init"));
    assert!(adapter.contains("async bootstrap"));
    assert!(adapter.contains("instantiateWasm"));
    assert!(adapter.contains("addEventListener"));
    assert!(adapter.contains("ProductCard.runtimec.json"));
    assert!(adapter.contains("state.runtime.l"));
    assert!(adapter.contains("buffers"));
    assert!(adapter.contains("set_attribute"));
    assert!(!adapter.contains("TextEncoder"));

    let keyed_adapter = shared_keyed_browser_host_adapter_js();
    assert!(keyed_adapter.contains("dom_apply_keyed_list_patch"));
    assert!(keyed_adapter.contains("TextEncoder"));
    assert!(keyed_adapter.contains("_drag_drop_keyed_list_descriptor"));
    assert!(!keyed_adapter.contains("appendChild(card)"));
}

// Test scenario: product_card_browser_host_adapter_uses_numeric_boundary_ids.
#[test]
// Test helper: product_card_browser_host_adapter_uses_numeric_boundary_ids.
fn product_card_browser_host_adapter_uses_numeric_boundary_ids() {
    let adapter = product_card_browser_host_adapter_js();

    assert!(adapter.contains("render_node_id:u32"));
    assert!(adapter.contains("event_id:u32"));
    assert!(adapter.contains("entrypoint_id:u32"));
    assert!(adapter.contains("patch_binding_id:u32"));
    assert!(!adapter.contains("payload_ptr:u32"));
    assert!(!adapter.contains("payload_len:u32"));
}

// Test scenario: product_card_browser_host_adapter_stays_compact.
#[test]
// Test helper: product_card_browser_host_adapter_stays_compact.
fn product_card_browser_host_adapter_stays_compact() {
    let adapter = product_card_browser_host_adapter_js();

    assert!(
        adapter.len() <= 14000,
        "formatted complete host adapter should stay bounded, found {} bytes",
        adapter.len()
    );
}

// Test scenario: product_card_browser_host_adapter_does_not_reload_page_for_data_changes.
#[test]
// Test helper: product_card_browser_host_adapter_does_not_reload_page_for_data_changes.
fn product_card_browser_host_adapter_does_not_reload_page_for_data_changes() {
    let adapter = product_card_browser_host_adapter_js();

    for forbidden in [
        "location.reload",
        "window.location",
        "document.location",
        "history.go",
        "document.write",
        "replaceChildren",
    ] {
        assert!(
            !adapter.contains(forbidden),
            "host adapter must patch DOM instead of using page reload API `{forbidden}`"
        );
    }
}

// Test scenario: browser_host_adapter_applies_state_text_patch_from_handler_result.
#[test]
// Test helper: browser_host_adapter_applies_state_text_patch_from_handler_result.
fn browser_host_adapter_applies_state_text_patch_from_handler_result() {
    let adapter = product_card_browser_host_adapter_js();
    let script = format!(
        r#"
class E {{
  constructor() {{
    this.children = [];
    this.attrs = {{}};
    this.dataset = {{}};
    this.textContent = "";
  }}
  setAttribute(name, value) {{ this.attrs[name] = String(value); }}
  addEventListener() {{}}
  querySelector(selector) {{
    const match = selector.match(/data-wex-node-id="(\d+)"/);
    if (!match) return null;
    const target = match[1];
    const walk = (node) => {{
      if (node.attrs["data-wex-node-id"] === target) return node;
      for (const child of node.children) {{
        const found = walk(child);
        if (found) return found;
      }}
      return null;
    }};
    return walk(this);
  }}
}}
const root = new E();
const button = new E();
button.setAttribute("data-wex-node-id", "2");
const text = new E();
text.setAttribute("data-wex-node-id", "4");
root.children.push(button, text);
globalThis.document = {{ getElementById: () => root }};
{adapter}
(async () => {{
  const adapter = await globalThis.__WEX_BROWSER_HOST_ADAPTER__.init({{
    root,
    runtime: {{ l: [], d: [[2, "click", "ClickCounter_onClick_n1", "dom.apply_patch_batch"]] }},
    patch: {{ b: [["ClickCounter_onClick_n2", "onClick", 2, [["t", 4, "textContent", "$handler_result"]]]] }},
    wasmExports: {{ ClickCounter_onClick_n1: () => 7 }}
  }});
  if (adapter.handler_dispatch(0) !== true || adapter.dom_apply_patch_batch(2) !== true || text.textContent !== "7") {{
    console.error(JSON.stringify({{ text: text.textContent }}));
    process.exit(1);
  }}
}})().catch((err) => {{ console.error(err); process.exit(1); }});
"#,
        adapter = adapter
    );
    run_node_script(&script);
}

// Test scenario: direct_browser_host_adapter_skips_manifests_and_patches_text.
#[test]
// Test helper: direct_browser_host_adapter_skips_manifests_and_patches_text.
fn direct_browser_host_adapter_skips_manifests_and_patches_text() {
    let adapter = click_counter_direct_browser_host_adapter_js();

    assert!(adapter.contains("@wex-browser-host-adapter"));
    assert!(!adapter.contains("loadJson"));
    assert!(!adapter.contains("runtimec.json"));
    assert!(!adapter.contains("patchc.json"));
    assert!(adapter.contains("ClickCounter_onClick_n1"));
    assert!(
        adapter.len() <= 4800,
        "direct host adapter should stay specialized, found {} bytes",
        adapter.len()
    );

    let script = format!(
        r#"
class E {{
  constructor() {{
    this.children = [];
    this.attrs = {{}};
    this.dataset = {{}};
    this.parentNode = null;
    this.textContent = "";
    this.listener = null;
  }}
  setAttribute(name, value) {{
    this.attrs[name] = String(value);
    if (name === "data-wex-node-id") this.dataset.wexNodeId = String(value);
  }}
  addEventListener(name, handler) {{ this.listener = {{ name, handler }}; }}
  removeEventListener() {{}}
  querySelector(selector) {{
    const match = selector.match(/data-wex-node-id="(\d+)"/);
    if (!match) return null;
    const target = match[1];
    const walk = (node) => {{
      if (node.attrs["data-wex-node-id"] === target) return node;
      for (const child of node.children) {{
        const found = walk(child);
        if (found) return found;
      }}
      return null;
    }};
    return walk(this);
  }}
}}
const root = new E();
const text = new E();
text.setAttribute("data-wex-node-id", "3");
const button = new E();
button.setAttribute("data-wex-node-id", "2");
button.parentNode = root;
text.parentNode = root;
root.children.push(text, button);
globalThis.document = {{ getElementById: () => root }};
{adapter}
(async () => {{
  const adapter = await globalThis.__WEX_BROWSER_HOST_ADAPTER__.init({{
    root,
    wasmExports: {{ ClickCounter_onClick_n1: () => 7 }}
  }});
  const patched = await adapter.dispatch_dom_event({{ type: "pointerdown", target: button }});
  if (!patched || text.textContent !== "7") {{
    console.error(JSON.stringify({{ patched, text: text.textContent }}));
    process.exit(1);
  }}
}})().catch((err) => {{ console.error(err); process.exit(1); }});
"#,
        adapter = adapter
    );
    run_node_script(&script);
}

// Test scenario: product_card_browser_host_adapter_executes_keyed_list_dom_ops.
#[test]
// Test helper: product_card_browser_host_adapter_executes_keyed_list_dom_ops.
fn product_card_browser_host_adapter_executes_keyed_list_dom_ops() {
    let adapter = shared_keyed_browser_host_adapter_js();
    let script = format!(
        r#"
class E {{
  constructor(tag, text = "") {{
    this.tag = tag;
    this.text = text;
    this.children = [];
    this.parentNode = null;
    this.dataset = {{}};
    this.attrs = {{}};
    this.nodeType = 1;
  }}
  setAttribute(name, value) {{
    this.attrs[name] = String(value);
    if (name === "data-wex-key") this.dataset.wexKey = String(value);
  }}
  insertBefore(node, ref) {{
    if (node.parentNode) node.remove();
    let index = -1;
    if (ref) {{
      index = this.children.indexOf(ref);
    }}
    if (index >= 0) this.children.splice(index, 0, node);
    else this.children.push(node);
    node.parentNode = this;
  }}
  remove() {{
    if (!this.parentNode) return;
    const index = this.parentNode.children.indexOf(this);
    if (index >= 0) this.parentNode.children.splice(index, 1);
    this.parentNode = null;
  }}
  replaceWith(node) {{
    const parent = this.parentNode;
    const index = parent.children.indexOf(this);
    parent.children[index] = node;
    node.parentNode = parent;
    this.parentNode = null;
  }}
  querySelector(selector) {{
    const match = selector.match(/data-wex-node-id="(\d+)"/);
    if (!match) return null;
    const target = match[1];
    const walk = (node) => {{
      if (node.attrs["data-wex-node-id"] === target) return node;
      for (const child of node.children) {{
        const found = walk(child);
        if (found) return found;
      }}
      return null;
    }};
    return walk(this);
  }}
  get outerHTML() {{
    return `<${{this.tag}} data-wex-key="${{this.dataset.wexKey || ""}}">${{this.text}}</${{this.tag}}>`;
  }}
}}
class T {{
  constructor() {{ this.content = {{ childNodes: [] }}; }}
  set innerHTML(html) {{
    const match = html.match(/^<([a-z]+)[^>]*>(.*)<\/\1>$/);
    const node = new E(match[1], match[2]);
    this.content.childNodes = [node];
  }}
}}
const root = new E("main");
const template = new E("template");
template.setAttribute("data-wex-node-id", "4");
root.insertBefore(template, null);
globalThis.document = {{
  getElementById: () => root,
  createElement: (tag) => {{
    if (tag === "template") return new T();
    return new E(tag);
  }}
}};
{adapter}
(async () => {{
  let handlerCalls = 0;
  const adapter = await globalThis.__WEX_BROWSER_HOST_ADAPTER__.init({{
    root,
    runtime: {{ l: [], d: [[8, "click", "ProductCard_onClick_n1", "dom.apply_patch_batch"]] }},
    patch: {{ k: [["ProductList_keyed_list_n4", 4, "ProductId", "kl", []]] }},
    wasmExports: {{ ProductCard_onClick_n1: () => {{ handlerCalls += 1; }} }}
  }});
  const dispatchOk = adapter.handler_dispatch(0) === true && handlerCalls === 1;
  const missingDispatchOk = adapter.handler_dispatch(1) === false && handlerCalls === 1;
  await adapter.init({{
    root,
    runtime: {{
      l: [],
      dispatch_bindings: [{{ render_node_id: 8, event: "click", wasm_entrypoint: "ProductCard_onClick_n1" }}]
    }},
    patch: {{ k: [["ProductList_keyed_list_n4", 4, "ProductId", "kl", []]] }},
    wasmExports: {{ ProductCard_onClick_n1: () => {{ handlerCalls += 1; }} }}
  }});
  const auditDispatchOk = adapter.handler_dispatch(0) === true && handlerCalls === 2;
  const memory = new WebAssembly.Memory({{ initial: 1 }});
  const payload = new TextEncoder().encode(JSON.stringify(["i", "a", 0, "<article>A</article>"]));
  const ptr = 32;
  new Uint8Array(memory.buffer, ptr, payload.length).set(payload);
  const missingMemoryResult = adapter.dom_apply_keyed_list_patch(4, 0, ptr, payload.length);
  await adapter.init({{
    root,
    runtime: {{ l: [] }},
    patch: {{ k: [["ProductList_keyed_list_n4", 4, "ProductId", "kl", []]] }},
    wasmMemory: memory
  }});
  const descriptorPayload = new TextEncoder().encode(JSON.stringify(["i", "c", 1, "<article>C</article>"]));
  const descriptorPtr = 160;
  new Uint8Array(memory.buffer, descriptorPtr, descriptorPayload.length).set(descriptorPayload);
  let descriptorCalls = 0;
  await adapter.init({{
    root,
    runtime: {{ l: [], d: [[8, "click", "ProductCard_onClick_n1", "dom.apply_patch_batch"]] }},
    patch: {{ k: [["ProductList_keyed_list_n4", 4, "ProductId", "kl", []]] }},
    wasmMemory: memory,
    wasmExports: {{ ProductCard_onClick_n1: () => {{ descriptorCalls += 1; return [4, 0, descriptorPtr, descriptorPayload.length]; }} }}
  }});
  const descriptorDispatchOk = adapter.handler_dispatch(0) === true && descriptorCalls === 1;
  const pointerPayload = new TextEncoder().encode(JSON.stringify(["i", "d", 2, "<article>D</article>"]));
  const pointerPayloadPtr = 256;
  const descriptorStructPtr = 512;
  new Uint8Array(memory.buffer, pointerPayloadPtr, pointerPayload.length).set(pointerPayload);
  new Uint32Array(memory.buffer, descriptorStructPtr, 4).set([4, 0, pointerPayloadPtr, pointerPayload.length]);
  let pointerDescriptorCalls = 0;
  await adapter.init({{
    root,
    runtime: {{ l: [], d: [[8, "click", "ProductCard_onClick_n1", "dom.apply_patch_batch"]] }},
    patch: {{ k: [["ProductList_keyed_list_n4", 4, "ProductId", "kl", []]] }},
    wasmMemory: memory,
    wasmExports: {{ ProductCard_onClick_n1: () => {{ pointerDescriptorCalls += 1; return descriptorStructPtr; }} }}
  }});
  const pointerDescriptorDispatchOk = adapter.handler_dispatch(0) === true && pointerDescriptorCalls === 1;
  const steps = [
    dispatchOk,
    missingDispatchOk,
    auditDispatchOk,
    missingMemoryResult === false,
    adapter.dom_apply_keyed_list_patch(4, 0, ptr, payload.length),
    descriptorDispatchOk,
    pointerDescriptorDispatchOk,
    adapter.dom_apply_keyed_list_patch(4, 0, ["i", "b", 1, "<article>B</article>"]),
    adapter.dom_apply_keyed_list_patch(4, 0, ["m", "a", 1]),
    adapter.dom_apply_keyed_list_patch(4, 0, ["u", "b", 0, "<article>B2</article>"]),
    adapter.dom_apply_keyed_list_patch(4, 0, ["d", "a"]),
    adapter.dom_apply_keyed_list_patch(4, 0, ["d", "c"]),
    adapter.dom_apply_keyed_list_patch(4, 0, ["d", "d"])
  ];
  const ok = steps.every(Boolean);
  const rows = root.children.filter((node) => node !== template).map((node) => node.outerHTML);
  if (!ok || rows.length !== 1 || rows[0] !== '<article data-wex-key="b">B2</article>') {{
    console.error(JSON.stringify({{ ok, steps, rows, childCount: root.children.length, templateParent: !!template.parentNode, templateDataset: template.dataset }}));
    process.exit(1);
  }}
}})().catch((err) => {{ console.error(err); process.exit(1); }});
"#,
        adapter = adapter
    );
    let script_path = temp_js_path("wex-keyed-host-adapter");
    fs::write(&script_path, script).expect("write node script");
    let output = Command::new("node")
        .arg(&script_path)
        .output()
        .expect("run node");
    fs::remove_file(&script_path).ok();

    assert!(
        output.status.success(),
        "node failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Test scenario: browser_host_adapter_dispatches_real_generated_wasm_no_arg_descriptor_export.
#[test]
// Test helper: browser_host_adapter_dispatches_real_generated_wasm_no_arg_descriptor_export.
fn browser_host_adapter_dispatches_real_generated_wasm_no_arg_descriptor_export() {
    let adapter = shared_keyed_browser_host_adapter_js();
    let plan = plan_wasm_from_wex_mir(&interactive_keyed_list_mir()).expect("wasm plan");
    let out_dir = workspace_target_temp_dir("wex-browser-real-generated-descriptor");
    let output = build_wasm_plan(&plan, &out_dir).expect("keyed wasm build");
    let wasm_path = escape_js_string(&output.wasm_path);
    let script = format!(
        r#"
import fs from "node:fs/promises";

class E {{
  constructor(tag, text = "") {{
    this.tag = tag;
    this.text = text;
    this.children = [];
    this.parentNode = null;
    this.dataset = {{}};
    this.attrs = {{}};
    this.nodeType = 1;
  }}
  setAttribute(name, value) {{
    this.attrs[name] = String(value);
    if (name === "data-wex-key") this.dataset.wexKey = String(value);
  }}
  insertBefore(node, ref) {{
    if (node.parentNode) node.remove();
    let index = -1;
    if (ref) {{
      index = this.children.indexOf(ref);
    }}
    if (index >= 0) this.children.splice(index, 0, node);
    else this.children.push(node);
    node.parentNode = this;
  }}
  querySelector(selector) {{
    const match = selector.match(/data-wex-node-id="(\d+)"/);
    if (!match) return null;
    const target = match[1];
    const walk = (node) => {{
      if (node.attrs["data-wex-node-id"] === target) return node;
      for (const child of node.children) {{
        const found = walk(child);
        if (found) return found;
      }}
      return null;
    }};
    return walk(this);
  }}
  get outerHTML() {{
    return `<${{this.tag}} data-wex-key="${{this.dataset.wexKey || ""}}">${{this.text}}</${{this.tag}}>`;
  }}
}}
class T {{
  constructor() {{ this.content = {{ childNodes: [] }}; }}
  set innerHTML(html) {{
    const match = html.match(/^<([a-z]+)[^>]*>(.*)<\/\1>$/);
    const node = new E(match[1], match[2]);
    this.content.childNodes = [node];
  }}
}}

const root = new E("main");
const template = new E("template");
template.setAttribute("data-wex-node-id", "4");
root.insertBefore(template, null);
globalThis.document = {{
  getElementById: () => root,
  createElement: (tag) => {{
    if (tag === "template") return new T();
    return new E(tag);
  }}
}};

const wasmBytes = await fs.readFile("{wasm_path}");
const {{ instance }} = await WebAssembly.instantiate(wasmBytes, {{}});
const wasmExports = instance.exports;
if (!wasmExports.memory) throw new Error("generated Wasm memory export missing");
if (!wasmExports.Inventory_onClick_n1_keyed_list_n4_descriptor) {{
  throw new Error("generated no-arg descriptor export missing");
}}

{adapter}
const adapter = await globalThis.__WEX_BROWSER_HOST_ADAPTER__.init({{
  root,
  runtime: {{
    l: [],
    d: [[
      8,
      "click",
      "Inventory_onClick_n1_keyed_list_n4_descriptor",
      "dom.apply_keyed_list_patch"
    ]]
  }},
  patch: {{ k: [["Inventory_keyed_list_n4", 4, "ProductId", "kl", []]] }},
  wasmExports
}});

const dispatchOk = adapter.handler_dispatch(0) === true;
const rows = root.children.filter((node) => node !== template).map((node) => node.outerHTML);
if (!dispatchOk || rows.length !== 2 || rows[0] !== '<article data-wex-key="product-42">Real Product</article>' || rows[1] !== '<article data-wex-key="product-43">Second Product</article>') {{
  console.error(JSON.stringify({{ dispatchOk, rows, childCount: root.children.length }}));
  process.exit(1);
}}
"#,
        adapter = adapter,
        wasm_path = wasm_path
    );
    let script_path = temp_js_path("wex-real-generated-descriptor-host-adapter");
    fs::write(&script_path, script).expect("write node script");
    let output = Command::new("node")
        .arg(&script_path)
        .output()
        .expect("run node");
    fs::remove_file(&script_path).ok();

    assert!(
        output.status.success(),
        "node failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Test scenario: browser_host_adapter_writes_row_input_bytes_and_dispatches_generated_wasm.
#[test]
// Test helper: browser_host_adapter_writes_row_input_bytes_and_dispatches_generated_wasm.
fn browser_host_adapter_writes_row_input_bytes_and_dispatches_generated_wasm() {
    let adapter = shared_keyed_browser_host_adapter_js();
    let plan = plan_wasm_from_wex_mir(&interactive_keyed_list_mir()).expect("wasm plan");
    let runtime = interactive_keyed_runtime_adapter_compact_json();
    let out_dir = workspace_target_temp_dir("wex-browser-host-row-input-descriptor");
    let output = build_wasm_plan(&plan, &out_dir).expect("keyed wasm build");
    let wasm_path = escape_js_string(&output.wasm_path);
    let script = format!(
        r#"
import fs from "node:fs/promises";

class E {{
  constructor(tag, text = "") {{
    this.tag = tag;
    this.text = text;
    this.children = [];
    this.parentNode = null;
    this.dataset = {{}};
    this.attrs = {{}};
    this.nodeType = 1;
  }}
  setAttribute(name, value) {{
    this.attrs[name] = String(value);
    if (name === "data-wex-key") this.dataset.wexKey = String(value);
  }}
  insertBefore(node, ref) {{
    if (node.parentNode) node.remove();
    let index = -1;
    if (ref) {{
      index = this.children.indexOf(ref);
    }}
    if (index >= 0) this.children.splice(index, 0, node);
    else this.children.push(node);
    node.parentNode = this;
  }}
  querySelector(selector) {{
    const match = selector.match(/data-wex-node-id="(\d+)"/);
    if (!match) return null;
    const target = match[1];
    const walk = (node) => {{
      if (node.attrs["data-wex-node-id"] === target) return node;
      for (const child of node.children) {{
        const found = walk(child);
        if (found) return found;
      }}
      return null;
    }};
    return walk(this);
  }}
  get outerHTML() {{
    return `<${{this.tag}} data-wex-key="${{this.dataset.wexKey || ""}}">${{this.text}}</${{this.tag}}>`;
  }}
}}
class T {{
  constructor() {{ this.content = {{ childNodes: [] }}; }}
  set innerHTML(html) {{
    const match = html.match(/^<([a-z]+)[^>]*>(.*)<\/\1>$/);
    const node = new E(match[1], match[2]);
    this.content.childNodes = [node];
  }}
}}

const root = new E("main");
const template = new E("template");
template.setAttribute("data-wex-node-id", "4");
root.insertBefore(template, null);
globalThis.document = {{
  getElementById: () => root,
  createElement: (tag) => {{
    if (tag === "template") return new T();
    return new E(tag);
  }}
}};

const wasmBytes = await fs.readFile("{wasm_path}");
const {{ instance }} = await WebAssembly.instantiate(wasmBytes, {{}});
const wasmExports = instance.exports;
if (!wasmExports.memory) throw new Error("generated Wasm memory export missing");
if (!wasmExports.Inventory_keyed_list_n4_replace_runtime_rows) {{
  throw new Error("generated runtime state replace export missing");
}}
if (!wasmExports.Inventory_keyed_list_n4_runtime_descriptor) {{
  throw new Error("generated runtime descriptor export missing");
}}

{adapter}
const adapter = await globalThis.__WEX_BROWSER_HOST_ADAPTER__.init({{
  root,
  runtime: {runtime},
  patch: {{ k: [["Inventory_keyed_list_n4", 4, "ProductId", "kl", []]] }},
  wasmExports
}});

const dispatchOk = adapter.handler_dispatch(1) === true;
const rows = root.children.filter((node) => node !== template).map((node) => node.outerHTML);
if (!dispatchOk || rows.length !== 2 || rows[0] !== '<article data-wex-key="product-42">Real Product</article>' || rows[1] !== '<article data-wex-key="product-43">Second Product</article>') {{
  console.error(JSON.stringify({{ dispatchOk, rows, childCount: root.children.length }}));
  process.exit(1);
}}
"#,
        adapter = adapter,
        runtime = runtime,
        wasm_path = wasm_path
    );
    let script_path = temp_js_path("wex-browser-host-row-input-descriptor");
    fs::write(&script_path, script).expect("write node script");
    let output = Command::new("node")
        .arg(&script_path)
        .output()
        .expect("run node");
    fs::remove_file(&script_path).ok();

    assert!(
        output.status.success(),
        "node failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Test scenario: generated_wasm_descriptor_from_rows_parses_wasm_memory_bytes.
#[test]
// Test helper: generated_wasm_descriptor_from_rows_parses_wasm_memory_bytes.
fn generated_wasm_descriptor_from_rows_parses_wasm_memory_bytes() {
    let plan = plan_wasm_from_wex_mir(&interactive_keyed_list_mir()).expect("wasm plan");
    let out_dir = workspace_target_temp_dir("wex-browser-generated-rows-descriptor");
    let output = build_wasm_plan(&plan, &out_dir).expect("keyed wasm build");
    let wasm_path = escape_js_string(&output.wasm_path);
    let script = format!(
        r#"
import fs from "node:fs/promises";

const wasmBytes = await fs.readFile("{wasm_path}");
const {{ instance }} = await WebAssembly.instantiate(wasmBytes, {{}});
const wasmExports = instance.exports;
const memory = wasmExports.memory;
if (!memory) throw new Error("generated Wasm memory export missing");
if (!wasmExports.Inventory_onClick_n1_keyed_list_n4_descriptor_from_rows) {{
  throw new Error("generated rows descriptor export missing");
}}

const rows = new TextEncoder().encode("product-44\t<article>Runtime Product</article>\nproduct-45\t<article>Next Runtime Product</article>");
const rowsPtr = 1024;
new Uint8Array(memory.buffer, rowsPtr, rows.length).set(rows);
const descriptorPtr = wasmExports.Inventory_onClick_n1_keyed_list_n4_descriptor_from_rows(rowsPtr, rows.length);
if (!descriptorPtr) {{
  console.error("descriptor_from_rows returned 0");
  process.exit(1);
}}
const descriptor = new Uint32Array(memory.buffer, descriptorPtr, 4);
const payloadPtr = descriptor[2];
const payloadLen = descriptor[3];
const payload = new TextDecoder().decode(new Uint8Array(memory.buffer, payloadPtr, payloadLen));
const expected = '[[\"i\",\"product-44\",0,\"<article>Runtime Product</article>\"],[\"i\",\"product-45\",1,\"<article>Next Runtime Product</article>\"]]';
if (descriptor[0] !== 4 || descriptor[1] !== 0 || payload !== expected) {{
  console.error(JSON.stringify({{ descriptor: Array.from(descriptor), payload }}));
  process.exit(1);
}}
"#,
        wasm_path = wasm_path
    );
    let script_path = temp_js_path("wex-real-generated-rows-descriptor");
    fs::write(&script_path, script).expect("write node script");
    let output = Command::new("node")
        .arg(&script_path)
        .output()
        .expect("run node");
    fs::remove_file(&script_path).ok();

    assert!(
        output.status.success(),
        "node failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Test scenario: generated_wasm_runtime_state_abi_replaces_rows_and_describes_current_state.
#[test]
// Test helper: generated_wasm_runtime_state_abi_replaces_rows_and_describes_current_state.
fn generated_wasm_runtime_state_abi_replaces_rows_and_describes_current_state() {
    let plan = plan_wasm_from_wex_mir(&interactive_keyed_list_mir()).expect("wasm plan");
    let out_dir = workspace_target_temp_dir("wex-browser-runtime-state-abi");
    let output = build_wasm_plan(&plan, &out_dir).expect("keyed wasm build");
    let wasm_path = escape_js_string(&output.wasm_path);
    let script = format!(
        r#"
import fs from "node:fs/promises";

const wasmBytes = await fs.readFile("{wasm_path}");
const {{ instance }} = await WebAssembly.instantiate(wasmBytes, {{}});
const wasmExports = instance.exports;
const memory = wasmExports.memory;
if (!memory) throw new Error("generated Wasm memory export missing");
for (const name of [
  "wex_component_runtime_state_init",
  "Inventory_keyed_list_n4_replace_runtime_rows",
  "Inventory_keyed_list_n4_runtime_descriptor"
]) {{
  if (!wasmExports[name]) throw new Error(`missing export ${{name}}`);
}}

wasmExports.wex_component_runtime_state_init();
const rows = new TextEncoder().encode("product-60\t<article>ABI Runtime</article>\nproduct-61\t<article>ABI Second</article>");
const rowsPtr = 1536;
new Uint8Array(memory.buffer, rowsPtr, rows.length).set(rows);
const replaced = wasmExports.Inventory_keyed_list_n4_replace_runtime_rows(rowsPtr, rows.length);
if (replaced !== 1) {{
  console.error(`replace returned ${{replaced}}`);
  process.exit(1);
}}

const malformed = new TextEncoder().encode("missing-tab");
const badPtr = rowsPtr + rows.length + 32;
new Uint8Array(memory.buffer, badPtr, malformed.length).set(malformed);
const bad = wasmExports.Inventory_keyed_list_n4_replace_runtime_rows(badPtr, malformed.length);
if (bad !== 0) {{
  console.error(`malformed replace returned ${{bad}}`);
  process.exit(1);
}}

const descriptorPtr = wasmExports.Inventory_keyed_list_n4_runtime_descriptor();
if (!descriptorPtr) {{
  console.error("runtime_descriptor returned 0");
  process.exit(1);
}}
const descriptor = new Uint32Array(memory.buffer, descriptorPtr, 4);
const payloadPtr = descriptor[2];
const payloadLen = descriptor[3];
const payload = new TextDecoder().decode(new Uint8Array(memory.buffer, payloadPtr, payloadLen));
const expected = '[[\"i\",\"product-60\",0,\"<article>ABI Runtime</article>\"],[\"i\",\"product-61\",1,\"<article>ABI Second</article>\"]]';
if (descriptor[0] !== 4 || descriptor[1] !== 0 || payload !== expected) {{
  console.error(JSON.stringify({{ descriptor: Array.from(descriptor), payload }}));
  process.exit(1);
}}
"#,
        wasm_path = wasm_path
    );
    let script_path = temp_js_path("wex-real-runtime-state-abi");
    fs::write(&script_path, script).expect("write node script");
    let output = Command::new("node")
        .arg(&script_path)
        .output()
        .expect("run node");
    fs::remove_file(&script_path).ok();

    assert!(
        output.status.success(),
        "node failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Test helper: product_card_browser_host_adapter_js.
fn product_card_browser_host_adapter_js() -> String {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let component = &render.components[0];
    let mir = plan_wex_mir(component).expect("wex mir");
    let patch = plan_patch_from_wex_mir(&mir);
    let wasm = plan_wasm(component).expect("wasm");
    let wasm_loading = plan_wasm_loading_manifest(&wasm);
    let bindings = plan_bindings(component, &wasm).expect("bindings");
    let runtime = wex_compiler::plan_runtime_adapter(&bindings, &patch, &wasm_loading);
    let adapter = plan_browser_host_adapter(&runtime);

    emit_browser_host_adapter_js(&adapter)
}

// Test helper: click_counter_direct_browser_host_adapter_js.
fn click_counter_direct_browser_host_adapter_js() -> String {
    let source = SourceFile::new(
        "ClickCounter.wex",
        "page ClickCounter { state count: Int = 0 view { button(onClick: event => count += 1) { text(\"Increment\") } text(count) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let component = &render.components[0];
    let mir = plan_wex_mir(component).expect("wex mir");
    let patch = plan_patch_from_wex_mir(&mir);
    let wasm = plan_wasm(component).expect("wasm");
    let wasm_loading = plan_wasm_loading_manifest(&wasm);
    let bindings = plan_bindings(component, &wasm).expect("bindings");
    let runtime = plan_runtime_adapter(&bindings, &patch, &wasm_loading);
    let adapter = plan_browser_host_adapter_with_patch(&runtime, &patch);

    emit_browser_host_adapter_js(&adapter)
}

// Test helper: shared_keyed_browser_host_adapter_js.
fn shared_keyed_browser_host_adapter_js() -> String {
    let runtime = shared_keyed_runtime_adapter();
    let mut adapter = plan_browser_host_adapter(&runtime);
    adapter.component_name = "wex".to_string();
    emit_browser_host_adapter_js(&adapter)
}

// Test helper: interactive_keyed_runtime_adapter_compact_json.
fn interactive_keyed_runtime_adapter_compact_json() -> String {
    emit_runtime_adapter_compact_json(&shared_keyed_runtime_adapter())
}

// Test helper: shared_keyed_runtime_adapter.
fn shared_keyed_runtime_adapter() -> wex_compiler::RuntimeAdapterPlan {
    let mir = interactive_keyed_list_mir();
    let patch = plan_patch_from_wex_mir(&mir);
    let bindings = BindingPlan {
        component_name: "Inventory".to_string(),
        bindings: vec![
            WebApiBindingNeed {
                name: "click.event".to_string(),
                browser_surface: "Event".to_string(),
                render_node_id: NodeId(8),
                wasm_entrypoint: "Inventory_onClick_n1".to_string(),
                ownership: "ComponentInstance".to_string(),
                cleanup_required: false,
                approved_by_architecture: true,
            },
            WebApiBindingNeed {
                name: "listener.attach".to_string(),
                browser_surface: "EventTarget".to_string(),
                render_node_id: NodeId(8),
                wasm_entrypoint: "Inventory_onClick_n1".to_string(),
                ownership: "ComponentInstance".to_string(),
                cleanup_required: false,
                approved_by_architecture: true,
            },
        ],
        dom_handles: Vec::new(),
    };
    let wasm_loading = WasmLoadingManifest {
        component_name: "Inventory".to_string(),
        wasm: "Inventory.wasm".to_string(),
        loading: "defer_until_interactive".to_string(),
        instantiate: "instantiateStreaming".to_string(),
        mime: "application/wasm".to_string(),
        preload: false,
        fallback: "array_buffer_instantiate".to_string(),
        blocks_first_render: false,
        trigger_events: vec![
            "pointerdown".to_string(),
            "focusin".to_string(),
            "click".to_string(),
        ],
        readiness_contract: "wasm_ready_before_handler_dispatch".to_string(),
    };
    plan_runtime_adapter(&bindings, &patch, &wasm_loading)
}

// Test helper: temp_js_path.
fn temp_js_path(prefix: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    env::temp_dir().join(format!("{prefix}-{nanos}.mjs"))
}

// Test helper: run_node_script.
fn run_node_script(script: &str) {
    let script_path = temp_js_path("wex-browser-host-adapter-state-text");
    fs::write(&script_path, script).expect("write node script");
    let output = Command::new("node")
        .arg(&script_path)
        .output()
        .expect("run node");
    fs::remove_file(&script_path).ok();

    assert!(
        output.status.success(),
        "node failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Test helper: workspace_target_temp_dir.
fn workspace_target_temp_dir(prefix: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("target")
        .join(format!("{prefix}-{nanos}"))
}

// Test helper: interactive_keyed_list_mir.
fn interactive_keyed_list_mir() -> WexMirComponent {
    WexMirComponent {
        component_name: "Inventory".to_string(),
        handlers: vec![WexMirHandler {
            event_name: "onClick".to_string(),
            payload_type: "MouseEvent".to_string(),
            effect: "storage".to_string(),
            render_node_id: NodeId(8),
            state_mutation: None,
            ownership: "ComponentInstance".to_string(),
            cleanup_binding: "listener.detach".to_string(),
        }],
        keyed_lists: vec![WexMirKeyedList {
            render_node_id: NodeId(4),
            key_type: "ProductId".to_string(),
            ownership: "ComponentInstance".to_string(),
            patch_binding: "dom.apply_keyed_list_patch".to_string(),
            iterable: "products".to_string(),
            iterable_type: "Array<Product>".to_string(),
            row_input_source: "state Inventory products: Array<Product>".to_string(),
            row_input_type: "Array<Product>".to_string(),
            item_binding: "product".to_string(),
            item_type: "Product".to_string(),
            key_expr: "product.id".to_string(),
            template_html: "<article>{{product.name}}</article>".to_string(),
            snapshot_key: "product-42".to_string(),
            snapshot_html: "<article>Real Product</article>".to_string(),
            snapshot_rows: vec![
                WexMirKeyedListSnapshotRow {
                    key: "product-42".to_string(),
                    html: "<article>Real Product</article>".to_string(),
                },
                WexMirKeyedListSnapshotRow {
                    key: "product-43".to_string(),
                    html: "<article>Second Product</article>".to_string(),
                },
            ],
        }],
        blocks: vec![WexMirBasicBlock {
            id: 0,
            owner_handler: "onClick".to_string(),
            statements: vec![
                WexMirStatement::ReadEvent {
                    payload_type: "MouseEvent".to_string(),
                },
                WexMirStatement::DispatchEffect {
                    effect: "storage".to_string(),
                },
                WexMirStatement::QueuePatchBatch {
                    render_node_id: NodeId(8),
                },
            ],
            terminator: WexMirTerminator::ReturnToHost,
        }],
    }
}

// Test helper: escape_js_string.
fn escape_js_string(path: &std::path::Path) -> String {
    path.display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}
