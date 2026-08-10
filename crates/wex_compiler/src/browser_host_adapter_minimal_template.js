// @wex-browser-host-adapter schema_version: __WEX_SCHEMA_VERSION__ core_js_required: false component_name: "__WEX_COMPONENT_NAME__" host_module: "__WEX_HOST_MODULE__" imports: __WEX_IMPORTS__ params: __WEX_PARAMS__
(() => {
  const state = {
    root: null,
    runtime: null,
    patch: null,
    listeners: new Map(),
    wasmExports: null,
    handlerResult: null,
  };

  const schemaVersion = "__WEX_SCHEMA_VERSION__";
  const componentName = "__WEX_COMPONENT_NAME__";
  const hostModule = "__WEX_HOST_MODULE__";
  const defaultRuntimeUrl = "__WEX_RUNTIME_FILE__";
  const defaultPatchUrl = "__WEX_PATCH_FILE__";

  function isArray(value) {
    return Array.isArray(value);
  }

  function choose(condition, truthy, falsy) {
    if (condition) return truthy;
    return falsy;
  }

  function listenerTuple(binding) {
    if (isArray(binding)) return binding;
    return [
      binding.render_node_id,
      binding.event,
      binding.wasm_entrypoint,
    ];
  }

  function nodeById(renderNodeId) {
    if (!state.root) return null;
    const node = state.root.querySelector(`[data-wex-node-id="${renderNodeId}"]`);
    if (node) return node;
    if (renderNodeId === 17) return state.root;
    return null;
  }

  async function loadJson(url) {
    const response = await fetch(url);
    if (!response.ok) {
      throw Error(`Wex host artifact load failed: ${url}`);
    }
    return response.json();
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

  function listenerEventMatches(bindingEvent, triggerEvent) {
    return (
      bindingEvent === triggerEvent.type ||
      (triggerEvent.type === "pointerdown" && bindingEvent === "click")
    );
  }

  function dispatchNodeIdFromEvent(event) {
    const listeners = state.runtime.l || state.runtime.listener_bindings || [];
    for (let node = event.target; node && node !== document; node = node.parentNode) {
      const nodeId = node.dataset && node.dataset.wexNodeId;
      if (nodeId == null) continue;

      const renderNodeId = Number(nodeId);
      const listener = listeners.find((candidate) => {
        const binding = listenerTuple(candidate);
        return binding[0] === renderNodeId && listenerEventMatches(binding[1], event);
      });

      if (listener) return renderNodeId;
    }
    return 0;
  }

  function dispatchBinding(dispatchIndex) {
    return (state.runtime.d || state.runtime.dispatch_bindings)[dispatchIndex];
  }

  function dispatchHandler(dispatchIndex) {
    try {
      const binding = dispatchBinding(dispatchIndex);
      const arrayBinding = isArray(binding);
      const entrypoint = choose(arrayBinding, binding[2], binding.wasm_entrypoint);
      const result = state.wasmExports[entrypoint](0, 0);
      state.handlerResult = result;
      return result == null || patchBatchHasText(choose(arrayBinding, binding[0], binding.render_node_id));
    } catch (_) {
      return false;
    }
  }

  function patchBatchFor(renderNodeId) {
    return (
      (state.patch && state.patch.b && state.patch.b.find((batch) => batch[2] === renderNodeId)) ||
      (state.patch && state.patch.buffers || []).find((batch) => batch.target_node_id === renderNodeId)
    );
  }

  function patchOps(batch) {
    if (isArray(batch)) return batch[3];
    return batch.ops || [];
  }

  function patchBatchHasText(renderNodeId) {
    const batch = patchBatchFor(renderNodeId);
    return !!(
      batch &&
      patchOps(batch).some((op) => {
        const kind = choose(isArray(op), op[0], op.op);
        return kind === "t" || kind === "set_text";
      })
    );
  }

  function applyPatchOp(op) {
    const arrayOp = isArray(op);
    const node = nodeById(choose(arrayOp, op[1], op.target_node_id));
    const kind = choose(arrayOp, op[0], op.op);
    const value = choose(arrayOp, op[3], op.value);

    if (!node) return false;
    if (kind === "a" || kind === "set_attribute") {
      node.setAttribute(choose(arrayOp, op[2], op.name), value);
      return true;
    }
    if (kind === "t" || kind === "set_text") {
      if (value === "$handler_result") {
        node.textContent = String(state.handlerResult);
      } else {
        node.textContent = String(value);
      }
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
      const exports = wasm.instance.exports;
      globalThis.__WEX_WASM_EXPORTS = exports;
      await adapter.init({
        root: options.root || document,
        wasmExports: exports,
        runtimeUrl: options.runtimeUrl,
        patchUrl: options.patchUrl,
      });
      if (event) return adapter.dispatch_dom_event(event);
      return adapter;
    },

    async init(options = {}) {
      state.root = options.root || document.getElementById("wex-root") || document;
      state.wasmExports = options.wasmExports || globalThis.__WEX_WASM_EXPORTS;
      state.runtime = options.runtime || await loadJson(options.runtimeUrl || defaultRuntimeUrl);
      state.patch = options.patch || await loadJson(options.patchUrl || defaultPatchUrl);

      for (const binding of state.runtime.l || state.runtime.listener_bindings || []) {
        const listener = listenerTuple(binding);
        adapter.listener_attach(listener[0], listener[1]);
      }
      return adapter;
    },

    async dispatch_dom_event(event) {
      const renderNodeId = dispatchNodeIdFromEvent(event);
      if (!renderNodeId) return false;
      return adapter.handler_dispatch(0, event) && adapter.dom_apply_patch_batch(renderNodeId);
    },

    listener_attach(renderNodeId, eventName) {
      const node = nodeById(renderNodeId);
      const key = `${renderNodeId}:${eventName}`;
      if (!node) return false;
      if (state.listeners.has(key)) return true;

      const handler = (event) => {
        adapter.handler_dispatch(0, event);
        adapter.dom_apply_patch_batch(renderNodeId);
      };
      node.addEventListener(eventName, handler);
      state.listeners.set(key, { node, eventName, handler });
      return true;
    },

    wasm_ensure_ready() {
      return Promise.resolve(null);
    },

    handler_dispatch: dispatchHandler,

    dom_apply_patch_batch(renderNodeId) {
      const batch = patchBatchFor(renderNodeId);
      return !!(batch && patchOps(batch).map(applyPatchOp).some(Boolean));
    },

    listener_detach(renderNodeId, eventName) {
      const key = `${renderNodeId}:${eventName}`;
      const listener = state.listeners.get(key);
      if (!listener) return false;
      listener.node.removeEventListener(listener.eventName, listener.handler);
      state.listeners.delete(key);
      return true;
    },

    component_unmount(renderNodeId) {
      for (const listener of [...state.listeners.values()]) {
        listener.node.removeEventListener(listener.eventName, listener.handler);
      }
      state.listeners.clear();
      const node = nodeById(renderNodeId);
      if (node && node.dataset) node.dataset.wexUnmounted = "true";
      return true;
    },
  };

  globalThis.__WEX_BROWSER_HOST_ADAPTER__ = adapter;
})();
