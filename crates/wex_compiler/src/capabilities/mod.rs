#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Browser capability baseline required by generated Wex output.
pub struct BrowserBaseline {
    pub version: &'static str,
    pub name: &'static str,
    pub requires_wasm: bool,
    pub requires_event_target: bool,
}

/// Constructors for supported browser baselines.
impl BrowserBaseline {
    /// Returns the first modern evergreen browser baseline.
    pub fn v1() -> Self {
        Self {
            version: "browser_baseline.v1",
            name: "modern_evergreen",
            requires_wasm: true,
            requires_event_target: true,
        }
    }
}

/// Returns the versioned HTML capability table as stable JSON.
pub fn html_capabilities_v1_json() -> &'static str {
    r#"{"version":"html_capabilities.v1","features":["a","article","button","div","img"]}"#
}

/// Returns the versioned CSS capability table as stable JSON.
pub fn css_capabilities_v1_json() -> &'static str {
    r#"{"version":"css_capabilities.v1","features":["display","gap","opacity"]}"#
}

/// Returns the versioned Web API binding allowlist as stable JSON.
pub fn web_api_bindings_v1_json() -> &'static str {
    r#"{"version":"web_api_bindings.v1","features":["change.event","click.event","component.unmount","dom.apply_keyed_list_patch","dom.apply_patch_batch","dom.handle","input.event","listener.attach","listener.detach","submit.event"]}"#
}

/// Returns the browser baseline contract as stable JSON.
pub fn browser_baseline_v1_json() -> &'static str {
    r#"{"version":"browser_baseline.v1","name":"modern_evergreen","requires_wasm":true,"requires_event_target":true}"#
}

/// Checks whether an HTML feature is supported by the current Wex capability table.
pub fn is_html_capability_supported(name: &str) -> bool {
    matches!(name, "a" | "article" | "button" | "div" | "img")
}

/// Checks whether a CSS feature is supported by the current Wex capability table.
pub fn is_css_capability_supported(name: &str) -> bool {
    matches!(name, "display" | "gap" | "opacity")
}

/// Checks whether a browser binding is approved for generated runtime use.
pub fn is_web_api_binding_supported(name: &str) -> bool {
    matches!(
        name,
        "click.event"
            | "input.event"
            | "change.event"
            | "submit.event"
            | "component.unmount"
            | "dom.apply_keyed_list_patch"
            | "dom.apply_patch_batch"
            | "dom.handle"
            | "listener.attach"
            | "listener.detach"
    )
}

/// Checks whether a reported feature strategy is allowed by the compatibility policy.
pub fn is_report_strategy_allowed(strategy: &str) -> bool {
    matches!(
        strategy,
        "native_html"
            | "native_css"
            | "wasm"
            | "rust_runtime"
            | "wasm+web_api_binding"
            | "static_head_html"
            | "adapter"
            | "rejected"
    )
}
