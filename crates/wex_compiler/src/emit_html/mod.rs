use crate::ir::{
    CheckedAttributeValue, ClassBinding, Escaping, RenderComponent, RenderNode, RenderNodeKind,
    RepeatSnapshotRow, SeoMetadata, Staticness,
};

// Quality-lint const: RUNTIME_BOOTSTRAP_TEMPLATE.
const RUNTIME_BOOTSTRAP_TEMPLATE: &str = include_str!("../runtime_bootstrap_template.js");

#[derive(Debug, Clone, PartialEq, Eq)]
/// HTML output plan extracted from a checked render component.
pub struct HtmlPlan {
    /// Component name used for defaults such as the document title.
    pub component_name: String,
    /// Optional SEO metadata emitted into the document head.
    pub seo: Option<SeoMetadata>,
    /// Planned root node for body HTML emission.
    pub root: HtmlNodePlan,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// External assets referenced by a full HTML document.
pub struct HtmlDocumentAssets {
    /// CSS file loaded by the document head.
    pub stylesheet_href: Option<String>,
    /// Browser host adapter module loaded for runtime boundaries.
    pub host_adapter_src: Option<String>,
    /// Runtime bootstrap module loaded by the document.
    pub runtime_bootstrap_src: Option<String>,
    /// Compact runtime adapter manifest fetched after the first interaction.
    pub runtime_adapter_src: Option<String>,
    /// Compact patch buffer manifest fetched after the first interaction.
    pub patch_buffer_src: Option<String>,
    /// Wasm module loaded by the runtime bootstrap.
    pub wasm_src: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Planned HTML node with attributes, hydration metadata, and children.
pub struct HtmlNodePlan {
    /// Stable render node identifier used by runtime updates.
    pub node_id: crate::ir::NodeId,
    /// Lowered HTML node kind.
    pub kind: HtmlNodeKind,
    /// Attributes emitted on element nodes.
    pub attrs: Vec<HtmlAttributePlan>,
    /// Hydration strategy required for this node.
    pub hydration: HydrationStrategy,
    /// Planned child nodes.
    pub children: Vec<HtmlNodePlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HTML node shape emitted after IR lowering.
pub enum HtmlNodeKind {
    /// Standard HTML element.
    Element { tag: String },
    /// Text node, optionally wrapped for runtime addressability.
    Text { value: String, addressable: bool },
    /// Template marker used for keyed repeated content.
    RepeatedTemplate {
        key_type: String,
        snapshot_rows: Vec<RepeatSnapshotRow>,
    },
    /// Transparent container used for conditional and grouped content.
    Fragment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Planned HTML attribute with escaping evidence.
pub struct HtmlAttributePlan {
    /// Attribute name.
    pub name: String,
    /// Attribute value after static lowering.
    pub value: String,
    /// Escaping mode proven by earlier compiler passes.
    pub escaping: Escaping,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Runtime hydration requirement for an emitted node.
pub enum HydrationStrategy {
    /// Static or dynamic content that needs no client runtime boundary.
    None,
    /// Interactive content that needs the Wasm/browser host runtime.
    RuntimeBoundary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Error raised while planning or emitting HTML output.
pub struct HtmlEmitError {
    /// Human-readable HTML emission error.
    pub message: String,
}

// Constructors for HTML emission errors.
impl HtmlEmitError {
    // Creates an HTML emission error from an owned or borrowed message.
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Builds an HTML plan from a checked render component.
pub fn plan_html(component: &RenderComponent) -> Result<HtmlPlan, HtmlEmitError> {
    Ok(HtmlPlan {
        component_name: component.name.clone(),
        seo: component.seo.clone(),
        root: plan_node(&component.root)?,
    })
}

/// Emits the body HTML for a planned component.
pub fn emit_html(plan: &HtmlPlan) -> String {
    emit_node(&plan.root)
}

/// Emits a complete HTML document without external assets.
pub fn emit_html_document(plan: &HtmlPlan) -> String {
    emit_html_document_with_assets(plan, &HtmlDocumentAssets::default())
}

/// Emits a complete HTML document with optional CSS and runtime assets.
pub fn emit_html_document_with_assets(plan: &HtmlPlan, assets: &HtmlDocumentAssets) -> String {
    let seo = plan.seo.as_ref();
    let title = seo
        .map(|seo| seo.title.as_str())
        .unwrap_or(plan.component_name.as_str());
    let lang = seo.map(|seo| seo.lang.as_str()).unwrap_or("en");
    let sitemap = seo
        .map(|seo| seo.sitemap.as_str())
        .unwrap_or("/sitemap-index.xml");
    let mut html = String::new();
    html.push_str("<!doctype html><html lang=\"");
    html.push_str(&escape_html_attr(lang));
    html.push_str("\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><link rel=\"sitemap\" href=\"");
    html.push_str(&escape_html_attr(sitemap));
    html.push_str("\">");
    if let Some(stylesheet_href) = &assets.stylesheet_href {
        html.push_str("<link rel=\"stylesheet\" href=\"");
        html.push_str(&escape_html_attr(stylesheet_href));
        html.push_str("\">");
    }
    html.push_str("<title>");
    html.push_str(&escape_html_text(title));
    html.push_str("</title>");
    if let Some(seo) = seo {
        if let Some(description) = &seo.description {
            html.push_str("<meta name=\"description\" content=\"");
            html.push_str(&escape_html_attr(description));
            html.push_str("\">");
        }
        if let Some(canonical) = &seo.canonical {
            html.push_str("<link rel=\"canonical\" href=\"");
            html.push_str(&escape_html_attr(canonical));
            html.push_str("\">");
        }
        html.push_str("<meta property=\"og:title\" content=\"");
        html.push_str(&escape_html_attr(&seo.title));
        html.push_str("\"><meta property=\"og:type\" content=\"");
        html.push_str(&escape_html_attr(&seo.og_type));
        html.push_str("\">");
        if let Some(canonical) = &seo.canonical {
            html.push_str("<meta property=\"og:url\" content=\"");
            html.push_str(&escape_html_attr(canonical));
            html.push_str("\">");
        }
        if let Some(description) = &seo.description {
            html.push_str("<meta property=\"og:description\" content=\"");
            html.push_str(&escape_html_attr(description));
            html.push_str("\">");
        }
        if let Some(image) = &seo.image {
            html.push_str("<meta property=\"og:image\" content=\"");
            html.push_str(&escape_html_attr(image));
            html.push_str("\">");
        }
    }
    html.push_str("</head><body>");
    html.push_str(&emit_html(plan));
    if let Some(script) = emit_runtime_bootstrap_tag(plan, assets) {
        html.push_str(&script);
    }
    html.push_str("</body></html>");
    html
}

/// Emits the external runtime bootstrap JavaScript artifact.
pub fn emit_runtime_bootstrap_js() -> String {
    RUNTIME_BOOTSTRAP_TEMPLATE.to_string()
}

// Emits the runtime bootstrap tag only when the HTML contains an interactive boundary.
fn emit_runtime_bootstrap_tag(plan: &HtmlPlan, assets: &HtmlDocumentAssets) -> Option<String> {
    if !has_runtime_boundary(&plan.root) {
        return None;
    }
    let host_adapter_src = assets.host_adapter_src.as_ref()?;
    let runtime_bootstrap_src = assets.runtime_bootstrap_src.as_ref()?;
    let wasm_src = assets.wasm_src.as_ref()?;
    let mut script = format!(
        r#"<script type="module" src="{runtime_bootstrap_src}" data-wex-runtime-bootstrap="true" data-wex-host="{host_adapter_src}" data-wex-wasm="{wasm_src}""#,
        runtime_bootstrap_src = escape_html_attr(runtime_bootstrap_src),
        host_adapter_src = escape_html_attr(host_adapter_src),
        wasm_src = escape_html_attr(wasm_src)
    );
    if let Some(runtime_adapter_src) = &assets.runtime_adapter_src {
        script.push_str(r#" data-wex-runtime=""#);
        script.push_str(&escape_html_attr(runtime_adapter_src));
        script.push('"');
    }
    if let Some(patch_buffer_src) = &assets.patch_buffer_src {
        script.push_str(r#" data-wex-patch=""#);
        script.push_str(&escape_html_attr(patch_buffer_src));
        script.push('"');
    }
    script.push_str("></script>");
    Some(script)
}

// Detects whether any planned node requires runtime hydration.
fn has_runtime_boundary(node: &HtmlNodePlan) -> bool {
    node.hydration == HydrationStrategy::RuntimeBoundary
        || node.children.iter().any(has_runtime_boundary)
}

/// Emits a minimal sitemap XML document from canonical SEO metadata.
pub fn emit_sitemap_xml(plan: &HtmlPlan, _html_output: &str) -> String {
    let mut xml = String::new();
    xml.push_str(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    xml.push_str(r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#);
    if let Some(canonical) = plan.seo.as_ref().and_then(|seo| seo.canonical.as_deref()) {
        xml.push_str("<url><loc>");
        xml.push_str(&escape_html_text(canonical));
        xml.push_str("</loc></url>");
    }
    xml.push_str("</urlset>");
    xml
}

/// Serializes the HTML plan as compact JSON for compiler artifacts.
pub fn emit_html_plan_json(plan: &HtmlPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "component_name", &plan.component_name);
    comma(&mut json);
    match &plan.seo {
        Some(seo) => {
            json.push_str(r#""seo":{"#);
            field_str(&mut json, "title", &seo.title);
            comma(&mut json);
            match &seo.description {
                Some(description) => field_str(&mut json, "description", description),
                None => json.push_str(r#""description":null"#),
            }
            comma(&mut json);
            match &seo.canonical {
                Some(canonical) => field_str(&mut json, "canonical", canonical),
                None => json.push_str(r#""canonical":null"#),
            }
            comma(&mut json);
            field_str(&mut json, "lang", &seo.lang);
            comma(&mut json);
            field_str(&mut json, "sitemap", &seo.sitemap);
            json.push('}');
        }
        None => json.push_str(r#""seo":null"#),
    }
    comma(&mut json);
    json.push_str(r#""root":"#);
    emit_node_plan_json(&mut json, &plan.root);
    json.push('}');
    json
}

// Lowers one render IR node into an HTML plan node.
fn plan_node(node: &RenderNode) -> Result<HtmlNodePlan, HtmlEmitError> {
    if !node.security.html_safe || !node.security.url_checked {
        return Err(HtmlEmitError::new(
            "RenderNode security evidence is incomplete.",
        ));
    }

    let kind = match &node.kind {
        RenderNodeKind::Element { tag } => HtmlNodeKind::Element { tag: tag.clone() },
        RenderNodeKind::Text => HtmlNodeKind::Text {
            value: node
                .text
                .as_ref()
                .map(attr_value_to_html)
                .unwrap_or_default(),
            addressable: node.staticness != Staticness::Static,
        },
        RenderNodeKind::Repeated => HtmlNodeKind::RepeatedTemplate {
            key_type: node
                .repeat_key
                .as_ref()
                .map(|key| key.type_name.clone())
                .unwrap_or_else(|| "unknown".to_string()),
            snapshot_rows: node
                .repeat_source
                .as_ref()
                .map(|source| source.snapshot_rows.clone())
                .unwrap_or_default(),
        },
        RenderNodeKind::Fragment | RenderNodeKind::Conditional | RenderNodeKind::Match => {
            HtmlNodeKind::Fragment
        }
    };

    let mut attrs = Vec::new();
    for attr in &node.attrs {
        if matches!(attr.value, CheckedAttributeValue::EventHandler) {
            continue;
        }
        if attr.name == "style" {
            continue;
        }
        attrs.push(HtmlAttributePlan {
            name: attr.name.clone(),
            value: attr_value_to_html(&attr.value),
            escaping: attr.escaping,
        });
    }

    for class in &node.classes {
        if let Some(value) = class_value_to_html(class) {
            attrs.push(HtmlAttributePlan {
                name: "class".to_string(),
                value,
                escaping: Escaping::Escaped,
            });
        }
    }

    let children = node
        .children
        .iter()
        .map(plan_node)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(HtmlNodePlan {
        node_id: node.node_id,
        kind,
        attrs,
        hydration: hydration_for_staticness(node.staticness),
        children,
    })
}

// Converts a checked attribute value into the initial static HTML string.
fn attr_value_to_html(value: &CheckedAttributeValue) -> String {
    match value {
        CheckedAttributeValue::ConstString(value) => value.clone(),
        CheckedAttributeValue::ConstInt(value) => value.to_string(),
        CheckedAttributeValue::ConstBool(value) => value.to_string(),
        CheckedAttributeValue::Expr {
            display,
            initial_value,
            ..
        } => initial_value
            .clone()
            .unwrap_or_else(|| format!("{{{{{display}}}}}")),
        CheckedAttributeValue::EventHandler => String::new(),
    }
}

// Converts static Tailwind class bindings into literal HTML class values.
fn class_value_to_html(class: &ClassBinding) -> Option<String> {
    match class {
        ClassBinding::Tailwind { classes, condition } => {
            if condition.is_some() {
                None
            } else {
                Some(classes.clone())
            }
        }
    }
}

// Maps IR staticness to the HTML hydration marker strategy.
fn hydration_for_staticness(staticness: Staticness) -> HydrationStrategy {
    match staticness {
        Staticness::Static | Staticness::Dynamic => HydrationStrategy::None,
        Staticness::Interactive => HydrationStrategy::RuntimeBoundary,
    }
}

// Emits a planned node and its descendants as HTML.
fn emit_node(node: &HtmlNodePlan) -> String {
    match &node.kind {
        HtmlNodeKind::Fragment => node.children.iter().map(emit_node).collect::<String>(),
        HtmlNodeKind::Text { value, addressable } => {
            if !addressable {
                return escape_html_text(value);
            }
            let mut html = String::new();
            html.push_str("<span data-wex-node-id=\"");
            html.push_str(&node.node_id.0.to_string());
            html.push_str("\">");
            html.push_str(&escape_html_text(value));
            html.push_str("</span>");
            html
        }
        HtmlNodeKind::RepeatedTemplate {
            key_type,
            snapshot_rows,
        } => {
            let mut html = String::new();
            html.push_str("<template data-wex-node-id=\"");
            html.push_str(&node.node_id.0.to_string());
            html.push_str("\" data-wex-repeat=\"keyed\" data-wex-key-type=\"");
            html.push_str(&escape_html_attr(key_type));
            html.push_str("\">");
            html.push_str(&node.children.iter().map(emit_node).collect::<String>());
            html.push_str("</template>");
            for row in snapshot_rows {
                html.push_str(&snapshot_row_html(row));
            }
            html
        }
        HtmlNodeKind::Element { tag } => {
            if tag == "icon" {
                return emit_icon_node(node);
            }

            let mut html = String::new();
            html.push('<');
            html.push_str(tag);
            html.push_str(" data-wex-node-id=\"");
            html.push_str(&node.node_id.0.to_string());
            html.push('"');
            if node.hydration == HydrationStrategy::RuntimeBoundary {
                html.push_str(" data-wex-hydration=\"runtime-boundary\"");
            }
            for attr in &node.attrs {
                html.push(' ');
                html.push_str(&attr.name);
                html.push_str("=\"");
                html.push_str(&escape_html_attr(&attr.value));
                html.push('"');
            }

            if is_void_tag(tag) {
                html.push('>');
                return html;
            }

            html.push('>');
            html.push_str(&node.children.iter().map(emit_node).collect::<String>());
            html.push_str("</");
            html.push_str(tag);
            html.push('>');
            html
        }
    }
}

// Emits built-in Lucide-compatible icons as inline SVG with the node identity preserved.
fn emit_icon_node(node: &HtmlNodePlan) -> String {
    let icon_name = node
        .attrs
        .iter()
        .find(|attr| attr.name == "name")
        .map(|attr| attr.value.as_str())
        .unwrap_or("");

    let mut html = String::new();
    match icon_name {
        "plus" => {
            html.push_str("<svg data-wex-node-id=\"");
            html.push_str(&node.node_id.0.to_string());
            html.push_str("\" aria-hidden=\"true\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">");
            html.push_str("<path d=\"M5 12h14\"></path><path d=\"M12 5v14\"></path>");
            html.push_str("</svg>");
        }
        _ => {
            html.push_str("<span data-wex-node-id=\"");
            html.push_str(&node.node_id.0.to_string());
            html.push_str("\" aria-hidden=\"true\"></span>");
        }
    }
    html
}

// Recognizes HTML void elements that must not receive closing tags.
fn is_void_tag(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

// Emits one initial keyed row with the DOM key used by runtime patching.
fn snapshot_row_html(row: &RepeatSnapshotRow) -> String {
    let Some(insert_at) = row.html.find('>') else {
        return row.html.clone();
    };
    if row.html[..insert_at].contains(" data-wex-key=") {
        return row.html.clone();
    }
    let mut html = String::new();
    html.push_str(&row.html[..insert_at]);
    html.push_str(" data-wex-key=\"");
    html.push_str(&escape_html_attr(&row.key));
    html.push('"');
    html.push_str(&row.html[insert_at..]);
    html
}

// Escapes text-node content for HTML output.
fn escape_html_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

// Escapes an attribute value for HTML output.
fn escape_html_attr(value: &str) -> String {
    escape_html_text(value).replace('"', "&quot;")
}

// Appends one planned HTML node as JSON.
fn emit_node_plan_json(json: &mut String, node: &HtmlNodePlan) {
    json.push('{');
    field_u32(json, "node_id", node.node_id.0);
    comma(json);
    match &node.kind {
        HtmlNodeKind::Element { tag } => {
            field_str(json, "kind", "element");
            comma(json);
            field_str(json, "tag", tag);
        }
        HtmlNodeKind::Text { value, addressable } => {
            field_str(json, "kind", "text");
            comma(json);
            field_str(json, "value", value);
            comma(json);
            field_bool(json, "addressable", *addressable);
        }
        HtmlNodeKind::RepeatedTemplate {
            key_type,
            snapshot_rows,
        } => {
            field_str(json, "kind", "repeated_template");
            comma(json);
            field_str(json, "key_type", key_type);
            comma(json);
            json.push_str(r#""snapshot_rows":["#);
            for (index, row) in snapshot_rows.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "key", &row.key);
                comma(json);
                field_str(json, "html", &row.html);
                json.push('}');
            }
            json.push(']');
        }
        HtmlNodeKind::Fragment => {
            field_str(json, "kind", "fragment");
        }
    }
    comma(json);
    field_str(json, "hydration", hydration_name(node.hydration));
    comma(json);
    json.push_str(r#""attrs":["#);
    for (index, attr) in node.attrs.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "name", &attr.name);
        comma(json);
        field_str(json, "value", &attr.value);
        comma(json);
        field_str(json, "escaping", escaping_name(attr.escaping));
        json.push('}');
    }
    json.push(']');
    comma(json);
    json.push_str(r#""children":["#);
    for (index, child) in node.children.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        emit_node_plan_json(json, child);
    }
    json.push_str("]}");
}

// Converts hydration strategy values to their artifact string form.
fn hydration_name(hydration: HydrationStrategy) -> &'static str {
    match hydration {
        HydrationStrategy::None => "none",
        HydrationStrategy::RuntimeBoundary => "runtime_boundary",
    }
}

// Converts escaping evidence values to their artifact string form.
fn escaping_name(escaping: Escaping) -> &'static str {
    match escaping {
        Escaping::Escaped => "escaped",
        Escaping::Trusted => "trusted",
        Escaping::UrlChecked => "url_checked",
        Escaping::CssChecked => "css_checked",
    }
}

// Appends a JSON string field name and escaped string value.
fn field_str(json: &mut String, name: &str, value: &str) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    string_value(json, value);
}

// Appends a JSON numeric field name and value.
fn field_u32(json: &mut String, name: &str, value: u32) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(&value.to_string());
}

// Appends a JSON boolean field name and value.
fn field_bool(json: &mut String, name: &str, value: bool) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(if value { "true" } else { "false" });
}

// Appends a JSON string value with minimal escaping.
fn string_value(json: &mut String, value: &str) {
    json.push('"');
    for ch in value.chars() {
        match ch {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            '\n' => json.push_str("\\n"),
            '\r' => json.push_str("\\r"),
            '\t' => json.push_str("\\t"),
            _ => json.push(ch),
        }
    }
    json.push('"');
}

// Appends the separator used between JSON fields and array entries.
fn comma(json: &mut String) {
    json.push(',');
}
