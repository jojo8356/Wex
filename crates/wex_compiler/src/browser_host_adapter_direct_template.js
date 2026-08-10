// @wex-browser-host-adapter schema_version: __WEX_SCHEMA_VERSION__ core_js_required: false component_name: "__WEX_COMPONENT_NAME__" host_module: "__WEX_HOST_MODULE__" imports: __WEX_IMPORTS__ params: __WEX_PARAMS__
(() => {
  const state = {
    root: null,
    wasmExports: null,
    handlerResult: null,
    eventValue: "",
    listener: null,
  };

  const schemaVersion = "__WEX_SCHEMA_VERSION__";
  const componentName = "__WEX_COMPONENT_NAME__";
  const hostModule = "__WEX_HOST_MODULE__";
  const listenerNodeId = __WEX_DIRECT_LISTENER_NODE_ID__;
  const eventName = "__WEX_DIRECT_EVENT_NAME__";
  const wasmEntrypoint = "__WEX_DIRECT_WASM_ENTRYPOINT__";
  const patchTargetNodeId = __WEX_DIRECT_PATCH_TARGET_NODE_ID__;
  const patchKind = "__WEX_DIRECT_PATCH_KIND__";
  const patchName = "__WEX_DIRECT_PATCH_NAME__";
  const patchValue = "__WEX_DIRECT_PATCH_VALUE__";

  function nodeById(renderNodeId) {
    if (!state.root) return null;
    const node = state.root.querySelector(`[data-wex-node-id="${renderNodeId}"]`);
    if (node) return node;
    return null;
  }

  async function instantiateWasm(url) {
    const response = await fetch(url);
    try {
      return await WebAssembly.instantiateStreaming(
        Promise.resolve(response.clone()),
        {},
      );
    } catch (_) {
      return WebAssembly.instantiate(await response.arrayBuffer(), {});
    }
  }

  function targetMatches(event) {
    if (!event) return false;
    for (let node = event.target; node && node !== document; node = node.parentNode) {
      if (!node.dataset) continue;
      if (Number(node.dataset.wexNodeId) === listenerNodeId) return true;
    }
    return false;
  }

  function eventMatches(event) {
    if (!event) return false;
    if (event.type === eventName) return true;
    if (event.type === "pointerdown" && eventName === "click") return true;
    return false;
  }

  function eventTargetValue(event) {
    if (event && event.target && "value" in event.target) {
      return String(event.target.value);
    }
    return "";
  }

  function directPatchValue() {
    if (patchValue === "$handler_result") return String(state.handlerResult);
    if (patchValue === "$event_value") return state.eventValue;
    return patchValue;
  }

  function applyDirectPatch() {
    const node = nodeById(patchTargetNodeId);
    if (!node) return false;
    if (patchKind === "t" || patchKind === "set_text") {
      node.textContent = directPatchValue();
      return true;
    }
    if (patchKind === "a" || patchKind === "set_attribute") {
      node.setAttribute(patchName, directPatchValue());
      return true;
    }
    return false;
  }

  const adapter = {
    schema_version: schemaVersion,
    component_name: componentName,
    host_module: hostModule,
    core_js_required: false,

    async bootstrap(options = {}, event = null) {
      const wasm = await instantiateWasm(options.wasmUrl);
      state.root = options.root || document;
      state.wasmExports = wasm.instance.exports;
      globalThis.__WEX_WASM_EXPORTS = state.wasmExports;
      adapter.listener_attach(listenerNodeId, eventName);
      if (event) return adapter.dispatch_dom_event(event);
      return adapter;
    },

    async init(options = {}) {
      state.root = options.root || document.getElementById("wex-root") || document;
      state.wasmExports = options.wasmExports || globalThis.__WEX_WASM_EXPORTS;
      adapter.listener_attach(listenerNodeId, eventName);
      return adapter;
    },

    async dispatch_dom_event(event) {
      if (!eventMatches(event) || !targetMatches(event)) return false;
      state.eventValue = eventTargetValue(event);
      return adapter.handler_dispatch(0, event) && adapter.dom_apply_patch_batch(listenerNodeId);
    },

    async dispatch_render_node_event(dispatchedEventName, renderNodeId, eventValue = "") {
      const matchesEvent =
        dispatchedEventName === eventName ||
        (dispatchedEventName === "pointerdown" && eventName === "click");
      if (!matchesEvent || Number(renderNodeId) !== listenerNodeId) return false;
      state.eventValue = String(eventValue || "");
      return adapter.handler_dispatch(0, null) && adapter.dom_apply_patch_batch(listenerNodeId);
    },

    listener_attach(renderNodeId, attachedEventName) {
      const node = nodeById(renderNodeId);
      if (!node) return false;
      if (state.listener) return true;
      const handler = (event) => {
        state.eventValue = eventTargetValue(event);
        adapter.handler_dispatch(0, event);
        adapter.dom_apply_patch_batch(renderNodeId);
      };
      node.addEventListener(attachedEventName, handler);
      state.listener = { node, eventName: attachedEventName, handler };
      return true;
    },

    wasm_ensure_ready() {
      return Promise.resolve(null);
    },

    handler_dispatch() {
      const handler = state.wasmExports && state.wasmExports[wasmEntrypoint];
      if (!handler) return false;
      state.handlerResult = handler(0, 0);
      return true;
    },

    dom_apply_patch_batch() {
      return applyDirectPatch();
    },

    listener_detach() {
      if (!state.listener) return false;
      state.listener.node.removeEventListener(state.listener.eventName, state.listener.handler);
      state.listener = null;
      return true;
    },

    component_unmount(renderNodeId) {
      adapter.listener_detach(renderNodeId, eventName);
      const node = nodeById(renderNodeId);
      if (node && node.dataset) node.dataset.wexUnmounted = "true";
      return true;
    },
  };

  globalThis.__WEX_BROWSER_HOST_ADAPTER__ = adapter;
})();
