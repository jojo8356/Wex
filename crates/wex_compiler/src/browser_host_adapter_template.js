// @wex-browser-host-adapter schema_version: __WEX_SCHEMA_VERSION__ core_js_required: false component_name: "__WEX_COMPONENT_NAME__" host_module: "__WEX_HOST_MODULE__" imports: __WEX_IMPORTS__ params: __WEX_PARAMS__
(() => {
  const state = {
    root: null,
    runtime: null,
    patch: null,
    listeners: new Map(),
    wasmReady: null,
    wasmExports: null,
    wasmMemory: null,
    inputPtr: 0,
    handlerResult: null,
    eventValue: "",
    eventTarget: null,
  };

  const schemaVersion = "__WEX_SCHEMA_VERSION__";
  const componentName = "__WEX_COMPONENT_NAME__";
  const hostModule = "__WEX_HOST_MODULE__";
  const defaultRuntimeUrl = "__WEX_RUNTIME_FILE__";
  const defaultPatchUrl = "__WEX_PATCH_FILE__";

  function choose(condition, truthy, falsy) {
    if (condition) return truthy;
    return falsy;
  }

  function isArray(value) {
    return Array.isArray(value);
  }

  function listenerKey(renderNodeId, eventName) {
    return `${renderNodeId}:${eventName}`;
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

  function listenerTuple(binding) {
    if (isArray(binding)) return binding;
    return [
      binding.render_node_id,
      binding.event,
      binding.wasm_entrypoint,
    ];
  }

  function listenerEventMatches(bindingEvent, triggerEvent) {
    return (
      bindingEvent === triggerEvent.type ||
      (triggerEvent.type === "pointerdown" && bindingEvent === "click")
    );
  }

  function dispatchNodeIdFromEvent(event) {
    for (let node = event.target; node && node !== document; node = node.parentNode) {
      const nodeId = node.dataset && node.dataset.wexNodeId;
      if (nodeId == null) continue;

      const renderNodeId = Number(nodeId);
      const listener = (state.runtime.l || state.runtime.listener_bindings || []).find(
        (candidate) => {
          const binding = listenerTuple(candidate);
          return binding[0] === renderNodeId && listenerEventMatches(binding[1], event);
        },
      );

      if (listener) return renderNodeId;
    }
    return 0;
  }

  function nextInputPtr() {
    const heapBase = state.wasmExports && state.wasmExports.__heap_base;
    return (
      state.inputPtr ||
      (state.inputPtr = Number(heapBase && choose("value" in heapBase, heapBase.value, heapBase)) || 8192)
    );
  }

  function writeStringPayload(payload) {
    if (typeof payload !== "string") return null;

    const memory = state.wasmMemory;
    if (!memory) return null;

    const encoded = new TextEncoder().encode(payload);
    const pointer = nextInputPtr();
    const nextPointer = pointer + encoded.length + 8;
    if (nextPointer > memory.buffer.byteLength) {
      memory.grow(Math.ceil((nextPointer - memory.buffer.byteLength) / 65536));
    }
    new Uint8Array(memory.buffer, pointer, encoded.length).set(encoded);
    state.inputPtr = nextPointer;
    return [pointer, encoded.length];
  }

  function readDescriptorPayload(pointer, length) {
    if (typeof pointer !== "number") return pointer;
    try {
      const memory = state.wasmMemory;
      if (!memory) return null;
      return JSON.parse(
        new TextDecoder().decode(new Uint8Array(memory.buffer, pointer, length)),
      );
    } catch (_) {
      return null;
    }
  }

  function applyKeyedDescriptor(result) {
    if (typeof result === "number") {
      result = new Uint32Array(state.wasmMemory.buffer, result, 4);
    }
    return adapter.dom_apply_keyed_list_patch(result[0], result[1], result[2], result[3]);
  }

  function dispatchHandler(dispatchIndex) {
    try {
      const binding = (state.runtime.d || state.runtime.dispatch_bindings)[dispatchIndex];
      const arrayBinding = isArray(binding);
      const entrypoint = choose(arrayBinding, binding[2], binding.wasm_entrypoint);
      const handler = state.wasmExports[entrypoint];
      const payload = choose(arrayBinding, binding[4], binding.payload);
      let replaceEntrypoint = binding.runtime_state_replace_entrypoint;
      if (arrayBinding && typeof binding[5] === "string") {
        replaceEntrypoint = binding[5];
      }
      const encodedPayload = writeStringPayload(payload);
      const renderNodeId = choose(arrayBinding, binding[0], binding.render_node_id);

      if (typeof payload === "string" && !encodedPayload) return false;

      if (replaceEntrypoint) {
        const replaceState = state.wasmExports[replaceEntrypoint];
        if (!replaceState || !encodedPayload || replaceState(encodedPayload[0], encodedPayload[1]) !== 1) {
          return false;
        }
        const result = handler();
        state.handlerResult = result;
        return patchBatchHasText(renderNodeId) || result == null || applyKeyedDescriptor(result);
      }

      let payloadPtr = choose(arrayBinding, binding[4] || 0, binding.payload_ptr || 0);
      let payloadLen = choose(arrayBinding, binding[5] || 0, binding.payload_len || 0);
      if (encodedPayload) {
        payloadPtr = encodedPayload[0];
        payloadLen = encodedPayload[1];
      }

      const result = handler(payloadPtr, payloadLen);
      state.handlerResult = result;
      return patchBatchHasText(renderNodeId) || result == null || applyKeyedDescriptor(result);
    } catch (_) {
      return false;
    }
  }

  function dispatchIndexFor(renderNodeId, eventName) {
    return (state.runtime.d || state.runtime.dispatch_bindings || []).findIndex((candidate) => {
      let binding = candidate;
      if (!isArray(candidate)) {
        binding = [candidate.render_node_id, candidate.event, candidate.wasm_entrypoint];
      }
      return binding[0] === Number(renderNodeId) &&
        (binding[1] === eventName || (eventName === "pointerdown" && binding[1] === "click"));
    });
  }

  function eventTargetValue(event) {
    if (event && event.target && "value" in event.target) {
      return String(event.target.value);
    }
    return "";
  }

  function eventRowText() {
    const row = state.eventTarget && state.eventTarget.closest && state.eventTarget.closest("[data-wex-key]");
    if (!row) return "";
    const heading = row.querySelector("h1,h2,h3,h4,h5,h6");
    return String((heading || row).textContent || "").trim();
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
      } else if (value === "$event_value") {
        node.textContent = state.eventValue;
      } else if (value === "$event_row_text") {
        node.textContent = eventRowText();
      } else {
        node.textContent = String(value);
      }
      return true;
    }
    return false;
  }

  function nodesFromTemplate(html) {
    const template = document.createElement("template");
    template.innerHTML = String(html || "").trim();
    return [...template.content.childNodes];
  }

  function keyedNode(parent, key) {
    return [...parent.children].find(
      (node) => node.dataset && node.dataset.wexKey === String(key),
    );
  }

  function siblingsExcept(parent, excludedNode) {
    return [...parent.children].filter(
      (node) => node !== excludedNode && node.dataset && node.dataset.wexKey != null,
    );
  }

  function applyKeyedOp(templateNode, op) {
    const arrayOp = isArray(op);
    const kind = choose(arrayOp, op[0], op.op);
    const key = choose(arrayOp, op[1], op.key);
    const toIndex = choose(arrayOp, op[2], op.to_index);
    const html = choose(arrayOp, op[3], op.html_template);
    const parent = templateNode.parentNode;

    if (!parent) return false;

    if (kind === "i" || kind === "insert") {
      const referenceNode = siblingsExcept(parent, templateNode)[toIndex] || null;
      const nodes = nodesFromTemplate(html);
      for (const node of nodes) {
        if (node.dataset) node.dataset.wexKey = String(key);
        parent.insertBefore(node, referenceNode);
      }
      return nodes.length > 0;
    }

    const node = keyedNode(parent, key);
    if (!node) return false;

    if (kind === "d" || kind === "delete") {
      node.remove();
      return true;
    }
    if (kind === "m" || kind === "move") {
      const referenceNode = siblingsExcept(parent, templateNode).filter(
        (candidate) => candidate !== node,
      )[toIndex] || null;
      parent.insertBefore(node, referenceNode);
      return true;
    }
    if (kind === "u" || kind === "update") {
      const nodes = nodesFromTemplate(html);
      const replacement = nodes[0];
      if (!replacement) return false;
      if (replacement.dataset) replacement.dataset.wexKey = String(key);
      node.replaceWith(replacement);
      return true;
    }
    return false;
  }

  function keyedPayloadOps(payload) {
    if (payload == null) return [];
    if (isArray(payload)) {
      if (typeof payload[0] === "string") return [payload];
      return payload;
    }
    return [payload];
  }

  function dndBoard() {
    return state.root && state.root.querySelector(".dndBoard");
  }

  function cardFromEvent(event) {
    return event && event.target && event.target.closest && event.target.closest("[data-card-id]");
  }

  function columnFromEvent(event) {
    return event && event.target && event.target.closest && event.target.closest(".listColumn");
  }

  function updateDndCounts(board) {
    for (const column of board.querySelectorAll(".listColumn")) {
      const count = column.querySelectorAll("[data-card-id]").length;
      const badge = column.querySelector(".countBadge");
      if (badge) badge.textContent = String(count);
    }
  }

  function keyedTemplateForColumn(column) {
    return column && column.querySelector('template[data-wex-repeat="keyed"]');
  }

  function cleanCardHtml(card) {
    const clone = card.cloneNode(true);
    clone.removeAttribute("aria-grabbed");
    clone.classList.remove("draggingCard");
    return clone.outerHTML;
  }

  function dragDropEntrypoint() {
    return state.wasmExports && state.wasmExports[`${componentName}_drag_drop_keyed_list_descriptor`];
  }

  function dragDropPayload(sourceRenderNodeId, targetRenderNodeId, cardId, html = "") {
    return `${sourceRenderNodeId}\n${targetRenderNodeId}\n${cardId}\n${html}`;
  }

  function readMemoryText(pointer, length) {
    if (typeof pointer !== "number") return "";
    try {
      const memory = state.wasmMemory;
      if (!memory) return "";
      return new TextDecoder().decode(new Uint8Array(memory.buffer, pointer, length));
    } catch (_) {
      return "";
    }
  }

  function applyDragDropDescriptor(sourceTemplate, targetTemplate, cardId, html = "") {
    const entrypoint = dragDropEntrypoint();
    if (!entrypoint || !sourceTemplate || !targetTemplate) return false;
    const encodedPayload = writeStringPayload(
      dragDropPayload(sourceTemplate.dataset.wexNodeId, targetTemplate.dataset.wexNodeId, cardId, html),
    );
    if (!encodedPayload) return false;
    const descriptor = entrypoint(encodedPayload[0], encodedPayload[1]);
    if (!descriptor) return false;
    const tuple = new Uint32Array(state.wasmMemory.buffer, descriptor, 4);
    const payload = readMemoryText(tuple[2], tuple[3]);
    return payload
      .split("\n")
      .filter(Boolean)
      .map((line) => {
        const separator = line.indexOf("\t");
        if (separator < 1) return false;
        const renderNodeId = Number(line.slice(0, separator));
        const compactPayload = line.slice(separator + 1);
        try {
          return adapter.dom_apply_keyed_list_patch(renderNodeId, 0, JSON.parse(compactPayload), 0);
        } catch (_) {
          return false;
        }
      })
      .some(Boolean);
  }

  function attachDndBoard() {
    const board = dndBoard();
    if (!board || board.dataset.wexDndReady === "true") return false;
    board.dataset.wexDndReady = "true";

    board.addEventListener("dragstart", (event) => {
      const card = cardFromEvent(event);
      if (!card) return;
      board.dataset.wexDraggingCard = card.dataset.cardId || "";
      card.setAttribute("aria-grabbed", "true");
      card.classList.add("draggingCard");
      if (event.dataTransfer) {
        event.dataTransfer.effectAllowed = "move";
        event.dataTransfer.setData("text/plain", card.dataset.cardId || "");
      }
    });

    board.addEventListener("dragend", () => {
      const card = board.querySelector('[aria-grabbed="true"]');
      if (card) {
        card.removeAttribute("aria-grabbed");
        card.classList.remove("draggingCard");
      }
      for (const column of board.querySelectorAll("[data-wex-drag-over]")) {
        column.removeAttribute("data-wex-drag-over");
        column.classList.remove("dropTarget");
      }
      delete board.dataset.wexDraggingCard;
    });

    board.addEventListener("dragover", (event) => {
      const column = columnFromEvent(event);
      if (!column) return;
      event.preventDefault();
      if (event.dataTransfer) event.dataTransfer.dropEffect = "move";
      for (const candidate of board.querySelectorAll("[data-wex-drag-over]")) {
        if (candidate !== column) {
          candidate.removeAttribute("data-wex-drag-over");
          candidate.classList.remove("dropTarget");
        }
      }
      column.setAttribute("data-wex-drag-over", "true");
      column.classList.add("dropTarget");
    });

    board.addEventListener("dragleave", (event) => {
      const column = columnFromEvent(event);
      if (column && !column.contains(event.relatedTarget)) {
        column.removeAttribute("data-wex-drag-over");
        column.classList.remove("dropTarget");
      }
    });

    board.addEventListener("drop", (event) => {
      const column = columnFromEvent(event);
      if (!column) return;
      event.preventDefault();
      column.removeAttribute("data-wex-drag-over");
      column.classList.remove("dropTarget");

      const dataTransferId = event.dataTransfer && event.dataTransfer.getData("text/plain");
      const cardId = dataTransferId || board.dataset.wexDraggingCard;
      if (!cardId) return;

      const card = board.querySelector(`[data-card-id="${CSS.escape(cardId)}"]`);
      const sourceColumn = card && card.closest(".listColumn");
      if (!card || !sourceColumn || sourceColumn === column) return;

      const cardHtml = cleanCardHtml(card);
      const sourceTemplate = keyedTemplateForColumn(sourceColumn);
      const targetTemplate = keyedTemplateForColumn(column);
      if (!applyDragDropDescriptor(sourceTemplate, targetTemplate, cardId, cardHtml)) return;
      updateDndCounts(board);
    });

    updateDndCounts(board);
    return true;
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
      globalThis.__WEX_WASM_MEMORY = exports && exports.memory;
      await adapter.init({
        root: options.root || document,
        wasmExports: exports,
        wasmMemory: exports && exports.memory,
        runtimeUrl: options.runtimeUrl,
        patchUrl: options.patchUrl,
      });
      if (event) return adapter.dispatch_dom_event(event);
      return adapter;
    },

    async init(options = {}) {
      state.root = options.root || document.getElementById("wex-root") || document;
      state.wasmReady = options.wasmReady || globalThis.__WEX_WASM_READY;
      state.wasmExports = options.wasmExports || globalThis.__WEX_WASM_EXPORTS;
      state.wasmMemory =
        options.wasmMemory ||
        (state.wasmExports && state.wasmExports.memory) ||
        globalThis.__WEX_WASM_MEMORY;
      if (state.wasmExports && typeof state.wasmExports.wex_component_runtime_state_init === "function") {
        state.wasmExports.wex_component_runtime_state_init();
      }
      if (options.runtime) {
        state.runtime = options.runtime;
      } else {
        state.runtime = await loadJson(options.runtimeUrl || defaultRuntimeUrl);
      }
      if (options.patch) {
        state.patch = options.patch;
      } else if ((options.patchUrl || defaultPatchUrl) === (options.runtimeUrl || defaultRuntimeUrl)) {
        state.patch = state.runtime;
      } else {
        state.patch = await loadJson(options.patchUrl || defaultPatchUrl);
      }

      for (const binding of state.runtime.l || state.runtime.listener_bindings || []) {
        const listener = listenerTuple(binding);
        adapter.listener_attach(listener[0], listener[1]);
      }
      attachDndBoard();
      return adapter;
    },

    async dispatch_dom_event(event) {
      const renderNodeId = dispatchNodeIdFromEvent(event);
      if (!renderNodeId) return false;
      state.eventValue = eventTargetValue(event);
      const dispatchIndex = dispatchIndexFor(renderNodeId, event.type);
      if (dispatchIndex < 0) return false;
      await adapter.wasm_ensure_ready(0);
      return adapter.handler_dispatch(dispatchIndex, event) && adapter.dom_apply_patch_batch(renderNodeId);
    },

    async dispatch_render_node_event(dispatchedEventName, renderNodeId, eventValue = "") {
      const listener = (state.runtime.l || state.runtime.listener_bindings || []).find(
        (candidate) => {
          const binding = listenerTuple(candidate);
          return binding[0] === Number(renderNodeId) &&
            (binding[1] === dispatchedEventName ||
              (dispatchedEventName === "pointerdown" && binding[1] === "click"));
        },
      );
      if (!listener) return false;
      const dispatchIndex = dispatchIndexFor(renderNodeId, dispatchedEventName);
      if (dispatchIndex < 0) return false;
      state.eventValue = String(eventValue || "");
      await adapter.wasm_ensure_ready(0);
      return adapter.handler_dispatch(dispatchIndex, null) && adapter.dom_apply_patch_batch(Number(renderNodeId));
    },

    listener_attach(renderNodeId, eventName) {
      const node = nodeById(renderNodeId);
      const key = listenerKey(renderNodeId, eventName);
      if (!node) return false;
      if (state.listeners.has(key)) return true;

      const handler = async (event) => {
        state.eventValue = eventTargetValue(event);
        state.eventTarget = event.target;
        const dispatchIndex = dispatchIndexFor(renderNodeId, event.type);
        if (dispatchIndex < 0) return;
        await adapter.wasm_ensure_ready(0);
        adapter.handler_dispatch(dispatchIndex, event);
        adapter.dom_apply_patch_batch(renderNodeId);
      };
      node.addEventListener(eventName, handler);
      state.listeners.set(key, { node, eventName, handler });
      return true;
    },

    wasm_ensure_ready() {
      if (state.wasmReady) return state.wasmReady();
      return Promise.resolve(null);
    },

    handler_dispatch: dispatchHandler,

    dom_apply_patch_batch(renderNodeId) {
      const batch = patchBatchFor(renderNodeId);
      return !!(batch && patchOps(batch).map(applyPatchOp).some(Boolean));
    },

    dom_apply_keyed_list_patch(renderNodeId, keyTypeId = 0, payload = [], payloadLength = 0) {
      const node = nodeById(renderNodeId);
      const keyedList = (state.patch && (state.patch.pk || state.patch.k) || []).find(
        (candidate) => candidate[1] === renderNodeId,
      );
      if (!node || !keyedList) return false;
      node.dataset.wexKeyedListPatched = "true";
      node.dataset.wexKeyType = keyedList[2] || String(keyTypeId);
      return keyedPayloadOps(readDescriptorPayload(payload, payloadLength))
        .map((op) => applyKeyedOp(node, op))
        .some(Boolean);
    },

    listener_detach(renderNodeId, eventName) {
      const key = listenerKey(renderNodeId, eventName);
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
