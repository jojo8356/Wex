const script = document.querySelector('script[data-wex-runtime-bootstrap="true"]');
const triggers = ["pointerdown", "focusin", "click", "input", "change", "submit"];
const warmups = ["pointerover"];
let booting = null;

function hasTarget(event) {
  return targetNodeId(event) != null;
}

function targetNodeId(event) {
  if (!event) return null;
  for (let node = event.target; node && node !== document; node = node.parentNode) {
    if (node.dataset && node.dataset.wexNodeId != null) {
      return Number(node.dataset.wexNodeId);
    }
  }
  return null;
}

function detach() {
  for (const eventName of triggers) {
    document.removeEventListener(eventName, dispatch, true);
  }
  for (const eventName of warmups) {
    document.removeEventListener(eventName, warm, true);
  }
}

function documentUrl(value) {
  if (!value) return value;
  return new URL(value, document.baseURI).toString();
}

function boot() {
  if (booting) return booting;
  booting = import(documentUrl(script.dataset.wexHost)).then(() => (
    globalThis.__WEX_BROWSER_HOST_ADAPTER__.bootstrap({
      root: document,
      wasmUrl: documentUrl(script.dataset.wexWasm),
      runtimeUrl: documentUrl(script.dataset.wexRuntime),
      patchUrl: documentUrl(script.dataset.wexPatch),
    })
  ));
  return booting;
}

function warm(event) {
  if (!hasTarget(event)) return;
  boot();
}

function eventTargetValue(event) {
  if (event && event.target && "value" in event.target) {
    return String(event.target.value);
  }
  return "";
}

async function dispatch(event) {
  const renderNodeId = targetNodeId(event);
  if (renderNodeId == null) return;
  const eventType = event.type;
  if (eventType === "focusin") {
    boot();
    return;
  }
  const eventValue = eventTargetValue(event);
  if (event.type === "pointerdown" && event.preventDefault) {
    event.preventDefault();
  }
  detach();
  const adapter = await boot();
  if (adapter.dispatch_render_node_event) {
    await adapter.dispatch_render_node_event(eventType, renderNodeId, eventValue);
    return;
  }
  await adapter.dispatch_dom_event(event);
}

for (const eventName of triggers) {
  document.addEventListener(eventName, dispatch, true);
}

for (const eventName of warmups) {
  document.addEventListener(eventName, warm, true);
}
