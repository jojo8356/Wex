use std::collections::HashSet;

use crate::{
    ast::{StyleDeclaration, StyleItem, StyleRule},
    ir::{CheckedAttributeValue, RenderComponent, RenderNode},
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// CSS output plan extracted from a checked render component.
pub struct CssPlan {
    /// Component that owns the scoped CSS plan.
    pub component_name: String,
    /// Scoped and media-wrapped rules emitted as critical CSS.
    pub rules: Vec<CssRulePlan>,
    /// Inline styles attached to concrete render nodes.
    pub inline_styles: Vec<InlineStylePlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Planned CSS rule form after Wex style syntax has been lowered.
pub enum CssRulePlan {
    /// Standard selector block with declarations.
    Rule {
        /// CSS selector emitted for the rule.
        selector: String,
        /// Declarations emitted inside the selector block.
        declarations: Vec<CssDeclarationPlan>,
    },
    /// Media query containing nested planned CSS rules.
    Media {
        /// Raw media query condition.
        query: String,
        /// Rules nested under the media query.
        rules: Vec<CssRulePlan>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Planned CSS property/value declaration.
pub struct CssDeclarationPlan {
    /// CSS property name.
    pub property: String,
    /// CSS property value.
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Inline style plan tied to a rendered node id.
pub struct InlineStylePlan {
    /// Render node that receives the inline declarations.
    pub node_id: crate::ir::NodeId,
    /// Inline declarations emitted for the node.
    pub declarations: Vec<CssDeclarationPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Error raised while planning or validating CSS output.
pub struct CssEmitError {
    /// Human-readable CSS emission error.
    pub message: String,
}

// Constructors for CSS emission errors.
impl CssEmitError {
    // Creates a CSS emission error from an owned or borrowed message.
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Builds a CSS plan and validates scoped class references against the render tree.
pub fn plan_css(component: &RenderComponent) -> Result<CssPlan, CssEmitError> {
    let rules = component
        .styles
        .as_ref()
        .map(|sheet| {
            sheet
                .items
                .iter()
                .map(plan_style_item)
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();

    let scoped_selectors = collect_scoped_selectors(&rules);
    validate_scoped_class_refs(&component.root, &scoped_selectors)?;

    Ok(CssPlan {
        component_name: component.name.clone(),
        rules,
        inline_styles: collect_inline_styles(&component.root),
    })
}

/// Emits the full MVP CSS payload for a planned component.
pub fn emit_css(plan: &CssPlan) -> String {
    emit_critical_css(plan)
}

/// Serializes the CSS plan as compact JSON for compiler artifacts.
pub fn emit_css_plan_json(plan: &CssPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "component_name", &plan.component_name);
    comma(&mut json);
    json.push_str(r#""rules":["#);
    for (index, rule) in plan.rules.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        emit_rule_plan_json(&mut json, rule);
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""inline_styles":["#);
    for (index, inline) in plan.inline_styles.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_u32(&mut json, "node_id", inline.node_id.0);
        comma(&mut json);
        emit_declarations_json(&mut json, &inline.declarations);
        json.push('}');
    }
    json.push_str("]}");
    json
}

/// Emits CSS that must be loaded with the initial HTML.
pub fn emit_critical_css(plan: &CssPlan) -> String {
    let mut css = String::new();
    for rule in &plan.rules {
        emit_rule(rule, 0, &mut css);
    }
    css
}

/// Emits CSS that can be deferred after initial render.
pub fn emit_deferred_css(_plan: &CssPlan) -> String {
    String::new()
}

// Lowers a parsed style item into the emission plan.
fn plan_style_item(item: &StyleItem) -> Result<CssRulePlan, CssEmitError> {
    match item {
        StyleItem::Rule(rule) => Ok(plan_style_rule(rule)),
        StyleItem::Media(media) => Ok(CssRulePlan::Media {
            query: media.query.clone(),
            rules: media.rules.iter().map(plan_style_rule).collect(),
        }),
    }
}

// Lowers a scoped Wex style rule into a CSS selector block.
fn plan_style_rule(rule: &StyleRule) -> CssRulePlan {
    CssRulePlan::Rule {
        selector: format!(".{}", rule.selector),
        declarations: rule
            .declarations
            .iter()
            .map(plan_declaration)
            .collect::<Vec<_>>(),
    }
}

// Copies a parsed style declaration into its emission representation.
fn plan_declaration(declaration: &StyleDeclaration) -> CssDeclarationPlan {
    CssDeclarationPlan {
        property: declaration.property.name.clone(),
        value: declaration.value.clone(),
    }
}

// Collects class names that are defined by scoped component CSS.
fn collect_scoped_selectors(rules: &[CssRulePlan]) -> HashSet<String> {
    let mut selectors = HashSet::new();
    for rule in rules {
        match rule {
            CssRulePlan::Rule { selector, .. } => {
                selectors.insert(base_class_name(selector));
            }
            CssRulePlan::Media { rules, .. } => {
                selectors.extend(collect_scoped_selectors(rules));
            }
        }
    }
    selectors
}

// Extracts the base class from selectors that may include pseudo-classes.
fn base_class_name(selector: &str) -> String {
    selector
        .trim_start_matches('.')
        .split(':')
        .next()
        .unwrap_or(selector)
        .to_string()
}

// Ensures literal class attributes only reference scoped CSS classes.
fn validate_scoped_class_refs(
    node: &RenderNode,
    scoped_selectors: &HashSet<String>,
) -> Result<(), CssEmitError> {
    for attr in &node.attrs {
        if attr.name != "class" {
            continue;
        }
        let class_value = match &attr.value {
            CheckedAttributeValue::ConstString(value) => value,
            CheckedAttributeValue::Expr { .. }
            | CheckedAttributeValue::ConstInt(_)
            | CheckedAttributeValue::ConstBool(_)
            | CheckedAttributeValue::EventHandler => continue,
        };
        for class_name in class_value.split_whitespace() {
            if !scoped_selectors.contains(class_name) {
                return Err(CssEmitError::new(format!(
                    "Missing scoped CSS class `{class_name}`."
                )));
            }
        }
    }

    for child in &node.children {
        validate_scoped_class_refs(child, scoped_selectors)?;
    }

    Ok(())
}

// Walks the render tree and records every inline style payload.
fn collect_inline_styles(node: &RenderNode) -> Vec<InlineStylePlan> {
    let mut inline_styles = Vec::new();
    if let Some(inline_style) = &node.inline_style {
        inline_styles.push(InlineStylePlan {
            node_id: node.node_id,
            declarations: inline_style
                .declarations
                .iter()
                .map(plan_declaration)
                .collect(),
        });
    }

    for child in &node.children {
        inline_styles.extend(collect_inline_styles(child));
    }

    inline_styles
}

// Writes a planned CSS rule with deterministic indentation.
fn emit_rule(rule: &CssRulePlan, indent: usize, css: &mut String) {
    let pad = "  ".repeat(indent);
    match rule {
        CssRulePlan::Rule {
            selector,
            declarations,
        } => {
            css.push_str(&pad);
            css.push_str(selector);
            css.push_str(" {\n");
            for declaration in declarations {
                css.push_str(&pad);
                css.push_str("  ");
                css.push_str(&declaration.property);
                css.push_str(": ");
                css.push_str(&declaration.value);
                css.push_str(";\n");
            }
            css.push_str(&pad);
            css.push_str("}\n");
        }
        CssRulePlan::Media { query, rules } => {
            css.push_str(&pad);
            css.push_str("@media ");
            css.push_str(query);
            css.push_str(" {\n");
            for rule in rules {
                emit_rule(rule, indent + 1, css);
            }
            css.push_str(&pad);
            css.push_str("}\n");
        }
    }
}

// Appends one planned CSS rule as JSON.
fn emit_rule_plan_json(json: &mut String, rule: &CssRulePlan) {
    json.push('{');
    match rule {
        CssRulePlan::Rule {
            selector,
            declarations,
        } => {
            field_str(json, "kind", "rule");
            comma(json);
            field_str(json, "selector", selector);
            comma(json);
            emit_declarations_json(json, declarations);
        }
        CssRulePlan::Media { query, rules } => {
            field_str(json, "kind", "media");
            comma(json);
            field_str(json, "query", query);
            comma(json);
            json.push_str(r#""rules":["#);
            for (index, rule) in rules.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                emit_rule_plan_json(json, rule);
            }
            json.push(']');
        }
    }
    json.push('}');
}

// Appends a declarations array to a JSON object.
fn emit_declarations_json(json: &mut String, declarations: &[CssDeclarationPlan]) {
    json.push_str(r#""declarations":["#);
    for (index, declaration) in declarations.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "property", &declaration.property);
        comma(json);
        field_str(json, "value", &declaration.value);
        json.push('}');
    }
    json.push(']');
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
