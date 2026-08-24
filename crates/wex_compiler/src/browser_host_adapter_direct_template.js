// @wex-browser-host-adapter schema_version: __WEX_SCHEMA_VERSION__ core_js_required: false component_name: "__WEX_COMPONENT_NAME__" host_module: "__WEX_HOST_MODULE__" imports: __WEX_IMPORTS__ params: __WEX_PARAMS__
(() => {
  const rootNode = () => adapter.root || document;
  const listenerNodeId = __WEX_DIRECT_LISTENER_NODE_ID__;
  const eventName = "__WEX_DIRECT_EVENT_NAME__";
  const wasmEntrypoint = "__WEX_DIRECT_WASM_ENTRYPOINT__";
  const patchTargetNodeId = __WEX_DIRECT_PATCH_TARGET_NODE_ID__;
  const patchKind = "__WEX_DIRECT_PATCH_KIND__";
  const patchName = "__WEX_DIRECT_PATCH_NAME__";
  const patchValue = "__WEX_DIRECT_PATCH_VALUE__";

  function node(renderNodeId) {
    return rootNode().querySelector(`[data-wex-node-id="${renderNodeId}"]`);
  }

  async function instantiateWasm(url) {
    const response = await fetch(url);
    try {
      return WebAssembly.instantiateStreaming(response.clone(), {});
    } catch (_) {
      return WebAssembly.instantiate(await response.arrayBuffer(), {});
    }
  }

  function target(event) {
    for (let n = event && event.target; n && n !== document; n = n.parentNode) {
      if (n.dataset && Number(n.dataset.wexNodeId) === listenerNodeId) return true;
    }
    return false;
  }

  function value(event) {
    if (event && event.target && "value" in event.target) {
      return String(event.target.value);
    }
    return "";
  }

  function patchValueFor() {
    if (patchValue === "$handler_result") return String(adapter.result);
    if (patchValue === "$event_value") return adapter.eventValue;
    return patchValue;
  }

  function set_attribute(targetNode, name, value) {
    targetNode.setAttribute(name, value);
  }

  function patch() {
    const targetNode = node(patchTargetNodeId);
    if (!targetNode) return false;
    if (patchKind === "t") targetNode.textContent = patchValueFor();
    else if (patchKind === "a") set_attribute(targetNode, patchName, patchValueFor());
    else return false;
    return true;
  }

  function run(eventValue = "") {
    const handler = adapter.exports && adapter.exports[wasmEntrypoint];
    if (!handler) return false;
    adapter.eventValue = eventValue;
    adapter.result = handler(0, 0);
    return patch();
  }

  const adapter = {
    schema_version: "__WEX_SCHEMA_VERSION__",
    component_name: "__WEX_COMPONENT_NAME__",
    host_module: "__WEX_HOST_MODULE__",
    core_js_required: false,
    root: null,
    exports: null,
    result: null,
    eventValue: "",

    async bootstrap(options = {}, event = null) {
      adapter.root = options.root || document;
      adapter.exports = (await instantiateWasm(options.wasmUrl)).instance.exports;
      globalThis.__WEX_WASM_EXPORTS = adapter.exports;
      adapter.listener_attach(listenerNodeId, eventName);
      if (event) return adapter.dispatch_dom_event(event);
      return adapter;
    },

    async init(options = {}) {
      adapter.root = options.root || document.getElementById("wex-root") || document;
      adapter.exports = options.wasmExports || globalThis.__WEX_WASM_EXPORTS;
      adapter.listener_attach(listenerNodeId, eventName);
      return adapter;
    },

    async dispatch_dom_event(event) {
      if (!target(event)) return false;
      if (event.type !== eventName && !(event.type === "pointerdown" && eventName === "click")) {
        return false;
      }
      return run(value(event));
    },

    async dispatch_render_node_event(dispatchedEventName, renderNodeId, eventValue = "") {
      if (Number(renderNodeId) !== listenerNodeId) return false;
      if (dispatchedEventName !== eventName && !(dispatchedEventName === "pointerdown" && eventName === "click")) {
        return false;
      }
      return run(String(eventValue || ""));
    },

    listener_attach(renderNodeId, attachedEventName) {
      const targetNode = node(renderNodeId);
      if (!targetNode || adapter.listener) return !!adapter.listener;
      adapter.listener = (event) => run(value(event));
      targetNode.addEventListener(attachedEventName, adapter.listener);
      return true;
    },

    listener_detach() {
      const targetNode = node(listenerNodeId);
      if (targetNode && adapter.listener) targetNode.removeEventListener(eventName, adapter.listener);
      adapter.listener = null;
      return true;
    },

    handler_dispatch() {
      return run(adapter.eventValue);
    },

    dom_apply_patch_batch() {
      return patch();
    },

    wasm_ensure_ready() {
      return Promise.resolve(null);
    },

    component_unmount() {
      return adapter.listener_detach();
    },
  };

  globalThis.__WEX_BROWSER_HOST_ADAPTER__ = adapter;
})();
