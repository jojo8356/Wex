use crate::{
    ast::{InlineStyleBlock, StyleSheet, TokenDecl},
    check::{CheckedExpr, HandlerBinding},
    syntax::SourceSpan,
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Render intermediate representation for all checked components.
pub struct RenderProgram {
    /// Components ready for emission passes.
    pub components: Vec<RenderComponent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Checked component representation consumed by HTML, CSS, Wasm, and report passes.
pub struct RenderComponent {
    /// Component name.
    pub name: String,
    /// Component props with checked types.
    pub props: Vec<RenderProp>,
    /// Root render node.
    pub root: RenderNode,
    /// Optional scoped stylesheet.
    pub styles: Option<StyleSheet>,
    /// Design tokens available to CSS emission.
    pub tokens: Vec<TokenDecl>,
    /// Optional SEO metadata.
    pub seo: Option<SeoMetadata>,
    /// Checked event handler bindings.
    pub handlers: Vec<HandlerBinding>,
    /// Evidence that required checks ran before emission.
    pub evidence: ComponentEvidence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Render IR component property.
pub struct RenderProp {
    /// Prop name.
    pub name: String,
    /// Prop type display name.
    pub type_name: String,
    /// Source span for diagnostics and artifacts.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// SEO metadata normalized for document and sitemap emission.
pub struct SeoMetadata {
    /// Page title.
    pub title: String,
    /// Optional meta description.
    pub description: Option<String>,
    /// Optional canonical URL.
    pub canonical: Option<String>,
    /// Document language.
    pub lang: String,
    /// Optional Open Graph image.
    pub image: Option<String>,
    /// Open Graph type.
    pub og_type: String,
    /// Sitemap URL emitted in the document head.
    pub sitemap: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Stable identifier assigned to a render node.
pub struct NodeId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
/// Checked render node with security, accessibility, and runtime metadata.
pub struct RenderNode {
    /// Stable node id.
    pub node_id: NodeId,
    /// Source span for diagnostics and artifacts.
    pub span: SourceSpan,
    /// Node kind.
    pub kind: RenderNodeKind,
    /// Staticness classification used for hydration decisions.
    pub staticness: Staticness,
    /// Checked HTML attributes.
    pub attrs: Vec<CheckedAttribute>,
    /// Class bindings such as Tailwind classes.
    pub classes: Vec<ClassBinding>,
    /// Inline style block when present.
    pub inline_style: Option<InlineStyleBlock>,
    /// Text value for text nodes.
    pub text: Option<CheckedAttributeValue>,
    /// Child render nodes.
    pub children: Vec<RenderNode>,
    /// Conditions guarding this node.
    pub conditions: Vec<CheckedExpr>,
    /// Stable repeat key expression.
    pub repeat_key: Option<CheckedExpr>,
    /// Repeat source metadata for keyed runtime lists.
    pub repeat_source: Option<RepeatSource>,
    /// Accessibility evidence.
    pub accessibility: A11yFacts,
    /// Security evidence.
    pub security: SecurityEvidence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Render node kind after checked lowering.
pub enum RenderNodeKind {
    /// HTML element node.
    Element { tag: String },
    /// Text node.
    Text,
    /// Fragment node.
    Fragment,
    /// Conditional node.
    Conditional,
    /// Repeated node.
    Repeated,
    /// Match node.
    Match,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Metadata describing a keyed repeat source for runtime patching.
pub struct RepeatSource {
    /// Iterable expression display.
    pub iterable: String,
    /// Iterable type display.
    pub iterable_type: String,
    /// State or data source display.
    pub state_source: String,
    /// Source type display.
    pub state_type: String,
    /// Row binding name.
    pub item_binding: String,
    /// Row item type display.
    pub item_type: String,
    /// Stable key expression display.
    pub key_expr: String,
    /// Stable key type display.
    pub key_type: String,
    /// HTML template used for row rendering.
    pub template_html: String,
    /// Initial snapshot key.
    pub snapshot_key: String,
    /// Initial snapshot HTML.
    pub snapshot_html: String,
    /// Initial snapshot rows.
    pub snapshot_rows: Vec<RepeatSnapshotRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Initial row snapshot for a keyed repeat source.
pub struct RepeatSnapshotRow {
    /// Stable row key.
    pub key: String,
    /// Row HTML.
    pub html: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Runtime requirement classification for render nodes.
pub enum Staticness {
    /// No runtime data or event behavior.
    Static,
    /// Runtime data may alter content, but no interaction boundary is required.
    Dynamic,
    /// Event handling or state mutation requires runtime support.
    Interactive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Checked HTML attribute value plus escaping evidence.
pub struct CheckedAttribute {
    /// Attribute name.
    pub name: String,
    /// Checked attribute value.
    pub value: CheckedAttributeValue,
    /// Wex type of the value.
    pub value_type: String,
    /// Escaping evidence attached to the value.
    pub escaping: Escaping,
    /// Whether accessibility rules required this attribute.
    pub required_by_a11y: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Checked attribute value representation used by emitters.
pub enum CheckedAttributeValue {
    /// Static string value.
    ConstString(String),
    /// Static integer value.
    ConstInt(i64),
    /// Static boolean value.
    ConstBool(bool),
    /// Event handler marker.
    EventHandler,
    /// Runtime expression with optional initial static value.
    Expr {
        /// Checked expression metadata.
        expr: CheckedExpr,
        /// Source display text.
        display: String,
        /// Initial value used for first static render.
        initial_value: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Escaping or trust evidence for emitted values.
pub enum Escaping {
    /// Standard escaped HTML.
    Escaped,
    /// Trusted HTML content.
    Trusted,
    /// URL value checked against unsafe schemes.
    UrlChecked,
    /// CSS value checked against unsafe content.
    CssChecked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Class binding produced by class-oriented syntax.
pub enum ClassBinding {
    /// Tailwind class list with optional condition.
    Tailwind {
        /// Tailwind classes.
        classes: String,
        /// Optional condition controlling class presence.
        condition: Option<CheckedExpr>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Accessibility facts proven for a render node.
pub struct A11yFacts {
    /// Image alt requirement is satisfied.
    pub image_alt_present: bool,
    /// Interactive accessible-name requirement is satisfied.
    pub interactive_name_present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Security evidence proven for a render node.
pub struct SecurityEvidence {
    /// HTML emission is safe.
    pub html_safe: bool,
    /// URL attributes were checked.
    pub url_checked: bool,
    /// CSS values were checked.
    pub css_checked: bool,
    /// Event handlers were checked.
    pub event_handler_checked: bool,
    /// Render path has no side effects.
    pub no_render_side_effect: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Component-level evidence that required validation passes completed.
pub struct ComponentEvidence {
    /// General semantic checks completed.
    pub checked: bool,
    /// Security checks completed.
    pub security_checked: bool,
    /// Accessibility checks completed.
    pub accessibility_checked: bool,
}

// Operations on render staticness classifications.
impl Staticness {
    /// Merges two staticness values, preserving the strongest runtime requirement.
    pub fn merge(self, other: Self) -> Self {
        match (self, other) {
            (Self::Interactive, _) | (_, Self::Interactive) => Self::Interactive,
            (Self::Dynamic, _) | (_, Self::Dynamic) => Self::Dynamic,
            (Self::Static, Self::Static) => Self::Static,
        }
    }
}

/// Serializes render IR as compact JSON for compiler artifacts.
pub fn emit_render_ir_json(program: &RenderProgram) -> String {
    let mut json = String::new();
    json.push('{');
    json.push_str(r#""components":["#);
    for (index, component) in program.components.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        emit_component_json(&mut json, component);
    }
    json.push_str("]}");
    json
}

// Appends one render component as JSON.
fn emit_component_json(json: &mut String, component: &RenderComponent) {
    json.push('{');
    field_str(json, "name", &component.name);
    comma(json);
    json.push_str(r#""props":["#);
    for (index, prop) in component.props.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "name", &prop.name);
        comma(json);
        field_str(json, "type_name", &prop.type_name);
        json.push('}');
    }
    json.push(']');
    comma(json);
    json.push_str(r#""handlers":["#);
    for (index, handler) in component.handlers.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "event_name", &handler.event_name);
        comma(json);
        field_str(json, "payload_type", &handler.payload_type);
        comma(json);
        field_str(json, "effect", &handler.effect);
        json.push('}');
    }
    json.push(']');
    comma(json);
    json.push_str(r#""evidence":{"#);
    field_bool(json, "checked", component.evidence.checked);
    comma(json);
    field_bool(
        json,
        "security_checked",
        component.evidence.security_checked,
    );
    comma(json);
    field_bool(
        json,
        "accessibility_checked",
        component.evidence.accessibility_checked,
    );
    json.push('}');
    comma(json);
    match &component.seo {
        Some(seo) => {
            json.push_str(r#""seo":{"#);
            field_str(json, "title", &seo.title);
            comma(json);
            match &seo.description {
                Some(description) => field_str(json, "description", description),
                None => json.push_str(r#""description":null"#),
            }
            comma(json);
            match &seo.canonical {
                Some(canonical) => field_str(json, "canonical", canonical),
                None => json.push_str(r#""canonical":null"#),
            }
            comma(json);
            field_str(json, "lang", &seo.lang);
            comma(json);
            match &seo.image {
                Some(image) => field_str(json, "image", image),
                None => json.push_str(r#""image":null"#),
            }
            comma(json);
            field_str(json, "og_type", &seo.og_type);
            comma(json);
            field_str(json, "sitemap", &seo.sitemap);
            json.push('}');
        }
        None => json.push_str(r#""seo":null"#),
    }
    comma(json);
    json.push_str(r#""root":"#);
    emit_node_json(json, &component.root);
    json.push('}');
}

// Appends one render node as JSON.
fn emit_node_json(json: &mut String, node: &RenderNode) {
    json.push('{');
    field_u32(json, "node_id", node.node_id.0);
    comma(json);
    field_str(json, "kind", node_kind_name(&node.kind));
    if let RenderNodeKind::Element { tag } = &node.kind {
        comma(json);
        field_str(json, "tag", tag);
    }
    comma(json);
    field_str(json, "staticness", staticness_name(node.staticness));
    comma(json);
    json.push_str(r#""attrs":["#);
    for (index, attr) in node.attrs.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        emit_attr_json(json, attr);
    }
    json.push(']');
    comma(json);
    json.push_str(r#""classes":["#);
    for (index, class) in node.classes.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        emit_class_json(json, class);
    }
    json.push(']');
    comma(json);
    json.push_str(r#""conditions":["#);
    for (index, condition) in node.conditions.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        emit_checked_expr_json(json, condition);
    }
    json.push(']');
    comma(json);
    match &node.repeat_key {
        Some(key) => {
            json.push_str(r#""repeat_key":"#);
            emit_checked_expr_json(json, key);
        }
        None => json.push_str(r#""repeat_key":null"#),
    }
    comma(json);
    match &node.repeat_source {
        Some(source) => {
            json.push_str(r#""repeat_source":{"#);
            field_str(json, "iterable", &source.iterable);
            comma(json);
            field_str(json, "iterable_type", &source.iterable_type);
            comma(json);
            field_str(json, "state_source", &source.state_source);
            comma(json);
            field_str(json, "state_type", &source.state_type);
            comma(json);
            field_str(json, "item_binding", &source.item_binding);
            comma(json);
            field_str(json, "item_type", &source.item_type);
            comma(json);
            field_str(json, "key_expr", &source.key_expr);
            comma(json);
            field_str(json, "key_type", &source.key_type);
            comma(json);
            field_str(json, "template_html", &source.template_html);
            comma(json);
            field_str(json, "snapshot_key", &source.snapshot_key);
            comma(json);
            field_str(json, "snapshot_html", &source.snapshot_html);
            comma(json);
            json.push_str(r#""snapshot_rows":["#);
            for (index, row) in source.snapshot_rows.iter().enumerate() {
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
            json.push('}');
        }
        None => json.push_str(r#""repeat_source":null"#),
    }
    comma(json);
    json.push_str(r#""accessibility":{"#);
    field_bool(
        json,
        "image_alt_present",
        node.accessibility.image_alt_present,
    );
    comma(json);
    field_bool(
        json,
        "interactive_name_present",
        node.accessibility.interactive_name_present,
    );
    json.push('}');
    comma(json);
    json.push_str(r#""security":{"#);
    field_bool(json, "html_safe", node.security.html_safe);
    comma(json);
    field_bool(json, "url_checked", node.security.url_checked);
    comma(json);
    field_bool(json, "css_checked", node.security.css_checked);
    comma(json);
    field_bool(
        json,
        "event_handler_checked",
        node.security.event_handler_checked,
    );
    comma(json);
    field_bool(
        json,
        "no_render_side_effect",
        node.security.no_render_side_effect,
    );
    json.push('}');
    comma(json);
    json.push_str(r#""children":["#);
    for (index, child) in node.children.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        emit_node_json(json, child);
    }
    json.push_str("]}");
}

// Appends one checked attribute as JSON.
fn emit_attr_json(json: &mut String, attr: &CheckedAttribute) {
    json.push('{');
    field_str(json, "name", &attr.name);
    comma(json);
    field_str(json, "value_type", &attr.value_type);
    comma(json);
    field_str(json, "value_kind", attr_value_kind(&attr.value));
    comma(json);
    field_str(json, "escaping", escaping_name(attr.escaping));
    comma(json);
    field_bool(json, "required_by_a11y", attr.required_by_a11y);
    json.push('}');
}

// Appends one class binding as JSON.
fn emit_class_json(json: &mut String, class: &ClassBinding) {
    json.push('{');
    match class {
        ClassBinding::Tailwind { classes, condition } => {
            field_str(json, "kind", "tailwind");
            comma(json);
            field_str(json, "classes", classes);
            if let Some(condition) = condition {
                comma(json);
                json.push_str(r#""condition":"#);
                emit_checked_expr_json(json, condition);
            }
        }
    }
    json.push('}');
}

// Appends checked expression metadata as JSON.
fn emit_checked_expr_json(json: &mut String, expr: &CheckedExpr) {
    json.push('{');
    field_str(json, "type_name", &expr.type_name);
    comma(json);
    field_u32(json, "span_start", expr.span.start as u32);
    comma(json);
    field_u32(json, "span_end", expr.span.end as u32);
    json.push('}');
}

// Converts render node kinds to artifact string values.
fn node_kind_name(kind: &RenderNodeKind) -> &'static str {
    match kind {
        RenderNodeKind::Element { .. } => "element",
        RenderNodeKind::Text => "text",
        RenderNodeKind::Fragment => "fragment",
        RenderNodeKind::Conditional => "conditional",
        RenderNodeKind::Repeated => "repeated",
        RenderNodeKind::Match => "match",
    }
}

// Converts staticness to artifact string values.
fn staticness_name(staticness: Staticness) -> &'static str {
    match staticness {
        Staticness::Static => "static",
        Staticness::Dynamic => "dynamic",
        Staticness::Interactive => "interactive",
    }
}

// Converts checked attribute values to artifact kind strings.
fn attr_value_kind(value: &CheckedAttributeValue) -> &'static str {
    match value {
        CheckedAttributeValue::ConstString(_) => "const_string",
        CheckedAttributeValue::ConstInt(_) => "const_int",
        CheckedAttributeValue::ConstBool(_) => "const_bool",
        CheckedAttributeValue::EventHandler => "event_handler",
        CheckedAttributeValue::Expr { .. } => "expr",
    }
}

// Converts escaping evidence to artifact string values.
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

// Appends a JSON boolean field name and value.
fn field_bool(json: &mut String, name: &str, value: bool) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(if value { "true" } else { "false" });
}

// Appends a JSON numeric field name and value.
fn field_u32(json: &mut String, name: &str, value: u32) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(&value.to_string());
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
