use crate::runtime_adapter::RuntimeAdapterPlan;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Browser host adapter artifact plan for one component runtime boundary.
pub struct BrowserHostAdapterPlan {
    pub component_name: String,
    pub schema_version: String,
    pub host_module: String,
    pub core_js_required: bool,
    pub imports: Vec<BrowserHostImportPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Host import signature exposed to generated Wasm/runtime code.
pub struct BrowserHostImportPlan {
    pub name: String,
    pub params: Vec<String>,
}

/// Plans the minimal browser host API needed by the runtime adapter.
pub fn plan_browser_host_adapter(runtime: &RuntimeAdapterPlan) -> BrowserHostAdapterPlan {
    BrowserHostAdapterPlan {
        component_name: runtime.component_name.clone(),
        schema_version: "wex.browser-host-adapter.v1".to_string(),
        host_module: "wex_browser_host".to_string(),
        core_js_required: false,
        imports: vec![
            import("listener_attach", &["render_node_id:u32", "event_id:u32"]),
            import("wasm_ensure_ready", &["entrypoint_id:u32"]),
            import("handler_dispatch", &["entrypoint_id:u32"]),
            import("dom_apply_patch_batch", &["patch_binding_id:u32"]),
            import(
                "dom_apply_keyed_list_patch",
                &[
                    "render_node_id:u32",
                    "key_type_id:u32",
                    "payload_ptr:u32",
                    "payload_len:u32",
                ],
            ),
            import("listener_detach", &["render_node_id:u32", "event_id:u32"]),
            import("component_unmount", &["render_node_id:u32"]),
        ],
    }
}

/// Emits the compact browser host adapter JavaScript artifact.
pub fn emit_browser_host_adapter_js(plan: &BrowserHostAdapterPlan) -> String {
    let imports = plan
        .imports
        .iter()
        .map(|import| import.name.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let params = plan
        .imports
        .iter()
        .flat_map(|import| import.params.iter().map(String::as_str))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join(" ");
    let component_name = escape_js_string(&plan.component_name);
    let runtime_file = escape_js_string(&format!("{}.runtimec.json", plan.component_name));
    let patch_file = escape_js_string(&format!("{}.patchc.json", plan.component_name));

    format!(
        r#"// @wex-browser-host-adapter schema_version: {schema_version} core_js_required: false component_name: "{component_name}" host_module: "{host_module}" imports: {imports} params: {params}
(()=>{{const S={{root:null,runtime:null,patch:null,listeners:new Map(),wasmReady:null,inputPtr:0,r:null}},T=(c,x,y)=>{{if(c)return x;return y}},I=Array.isArray,K=(i,e)=>i+":"+e,Q=i=>S.root&&(S.root.querySelector(`[data-wex-node-id="${{i}}"]`)||i===17&&S.root||null),F=u=>fetch(u).then(r=>{{if(!r.ok)throw Error("Wex host artifact load failed: "+u);return r.json()}}),L=b=>I(b)&&b||[b.render_node_id,b.event,b.wasm_entrypoint],H=r=>{{if(typeof r=="number")r=new Uint32Array(S.wasmMemory.buffer,r,4);return A.dom_apply_keyed_list_patch(r[0],r[1],r[2],r[3])}},U=()=>{{const h=S.wasmExports&&S.wasmExports.__heap_base;return S.inputPtr||(S.inputPtr=Number(h&&(T("value"in h,h.value,h)))||8192)}},W=s=>{{if(typeof s!="string")return null;const m=S.wasmMemory;if(!m)return null;const e=new TextEncoder().encode(s),p=U(),n=p+e.length+8;if(n>m.buffer.byteLength)m.grow(Math.ceil((n-m.buffer.byteLength)/65536));new Uint8Array(m.buffer,p,e.length).set(e);S.inputPtr=n;return[p,e.length]}},D=i=>{{try{{const d=(S.runtime.d||S.runtime.dispatch_bindings)[i],a=I(d),f=S.wasmExports[a&&d[2]||d.wasm_entrypoint],x=a&&d[4]||d.payload,z=a&&typeof d[5]=="string"&&d[5]||d.runtime_state_replace_entrypoint,g=W(x),rid=T(a,d[0],d.render_node_id);if(typeof x=="string"&&!g)return false;if(z){{const q=S.wasmExports[z];if(!q||!g||q(g[0],g[1])!==1)return false;const r=f();S.r=r;return M(rid)||r==null||H(r)}}let p0=T(a,d[4]||0,d.payload_ptr||0),p1=T(a,d[5]||0,d.payload_len||0);if(g){{p0=g[0];p1=g[1]}}const r=f(p0,p1);S.r=r;return M(rid)||r==null||H(r)}}catch{{return false}}}},B=i=>S.patch&&S.patch.b&&(S.patch.b||[]).find(b=>b[2]===i)||(S.patch&&S.patch.buffers||[]).find(b=>b.target_node_id===i),O=b=>I(b)&&b[3]||(b.ops||[]),M=i=>{{const b=B(i);return !!(b&&O(b).some(o=>{{const k=I(o)&&o[0]||o.op;return k==="t"||k==="set_text"}}))}},P=o=>{{const a=I(o),n=Q(T(a,o[1],o.target_node_id)),k=a&&o[0]||o.op,v=T(a,o[3],o.value);if(!n)return false;if(k==="a"||k==="set_attribute"){{n.setAttribute(a&&o[2]||o.name,v);return true}}if(k==="t"||k==="set_text"){{n.textContent=String(T(v==="$handler_result",S.r,v));return true}}return false}},N=h=>{{const t=document.createElement("template");t.innerHTML=String(h||"").trim();return [...t.content.childNodes]}},R=(p,k)=>[...p.children].find(n=>n.dataset&&n.dataset.wexKey===String(k)),E=(p,t)=>[...p.children].filter(n=>n!==t),J=(t,o)=>{{const a=I(o),op=a&&o[0]||o.op,k=a&&o[1]||o.key,to=T(a,o[2],o.to_index),h=a&&o[3]||o.html_template,p=t.parentNode;if(!p)return false;if(op==="i"||op==="insert"){{const r=E(p,t)[to]||null,ns=N(h);for(const n of ns){{if(n.dataset)n.dataset.wexKey=String(k);p.insertBefore(n,r)}}return ns.length>0}}const n=R(p,k);if(!n)return false;if(op==="d"||op==="delete"){{n.remove();return true}}if(op==="m"||op==="move"){{const r=E(p,t).filter(x=>x!==n)[to]||null;p.insertBefore(n,r);return true}}if(op==="u"||op==="update"){{const ns=N(h),r=ns[0];if(!r)return false;if(r.dataset)r.dataset.wexKey=String(k);n.replaceWith(r);return true}}return false}},G=p=>{{if(p==null)return[];if(I(p)){{if(typeof p[0]=="string")return[p];return p}}return[p]}},Y=(p,l)=>{{if(typeof p!="number")return p;try{{const m=S.wasmMemory;if(!m)return null;return JSON.parse(new TextDecoder().decode(new Uint8Array(m.buffer,p,l)))}}catch{{return null}}}},A={{schema_version:"{schema_version}",component_name:"{component_name}",host_module:"{host_module}",core_js_required:false,init:async(o={{}})=>{{S.root=o.root||document.getElementById("wex-root")||document;S.wasmReady=o.wasmReady||globalThis.__WEX_WASM_READY;S.wasmExports=o.wasmExports||globalThis.__WEX_WASM_EXPORTS;S.wasmMemory=o.wasmMemory||S.wasmExports&&S.wasmExports.memory||globalThis.__WEX_WASM_MEMORY;S.runtime=o.runtime||await F("{runtime_file}");S.patch=o.patch||await F("{patch_file}");for(const b of S.runtime.l||S.runtime.listener_bindings||[]){{const l=L(b);A.listener_attach(l[0],l[1])}}return A}},listener_attach:(i,e)=>{{const n=Q(i),k=K(i,e);if(!n)return false;if(S.listeners.has(k))return true;const h=async ev=>{{await A.wasm_ensure_ready(0);A.handler_dispatch(0,ev);A.dom_apply_patch_batch(i)}};n.addEventListener(e,h);S.listeners.set(k,{{n,e,h}});return true}},wasm_ensure_ready:()=>{{if(S.wasmReady)return S.wasmReady();return Promise.resolve(null)}},handler_dispatch:D,dom_apply_patch_batch:i=>{{const b=B(i);return !!(b&&O(b).map(P).some(Boolean))}},dom_apply_keyed_list_patch:(i,t=0,p=[],l=0)=>{{const n=Q(i),k=(S.patch&&S.patch.k||[]).find(x=>x[1]===i);if(!n||!k)return false;n.dataset.wexKeyedListPatched="true";n.dataset.wexKeyType=k[2]||String(t);return G(Y(p,l)).map(o=>J(n,o)).some(Boolean)}},listener_detach:(i,e)=>{{const k=K(i,e),l=S.listeners.get(k);if(!l)return false;l.n.removeEventListener(l.e,l.h);S.listeners.delete(k);return true}},component_unmount:i=>{{for(const l of [...S.listeners.values()])l.n.removeEventListener(l.e,l.h);S.listeners.clear();const n=Q(i);if(n&&n.dataset)n.dataset.wexUnmounted="true";return true}}}};globalThis.__WEX_BROWSER_HOST_ADAPTER__=A}})();
"#,
        schema_version = escape_js_string(&plan.schema_version),
        component_name = component_name,
        host_module = escape_js_string(&plan.host_module),
        imports = imports,
        params = params,
        runtime_file = runtime_file,
        patch_file = patch_file
    )
}

// Creates a host import record with stable parameter text.
fn import(name: &str, params: &[&str]) -> BrowserHostImportPlan {
    BrowserHostImportPlan {
        name: name.to_string(),
        params: params.iter().map(|param| param.to_string()).collect(),
    }
}

// Escapes Rust strings before embedding them in generated JavaScript.
fn escape_js_string(value: &str) -> String {
    let mut escaped = String::new();
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            _ => escaped.push(ch),
        }
    }
    escaped
}
