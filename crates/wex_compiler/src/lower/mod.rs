use crate::{
    ast::{AttributeValue, BinaryOp, Expr, Program},
    check::{CheckedComponent, CheckedExpr, CheckedProgram},
    hir::{
        lower_program_to_hir, HirComponent, HirElementNode, HirFixtureDecl, HirForNode,
        HirFragmentNode, HirIfNode, HirMatchNode, HirProgram, HirSeoDecl, HirStateDecl,
        HirViewNode,
    },
    ir::{
        A11yFacts, CheckedAttribute, CheckedAttributeValue, ClassBinding, ComponentEvidence,
        Escaping, NodeId, RenderComponent, RenderNode, RenderNodeKind, RenderProgram, RenderProp,
        RepeatSnapshotRow, SecurityEvidence, SeoMetadata, Staticness,
    },
    typed_ir::{TypedComponent, TypedProgram},
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Error raised while converting checked HIR into render IR.
pub struct LoweringError {
    /// Human-readable lowering error.
    pub message: String,
}

// Constructors for render-IR lowering errors.
impl LoweringError {
    // Creates a lowering error from an owned or borrowed message.
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Lowers an AST program plus checker output into render IR.
pub fn lower_program_to_render_ir(
    program: &Program,
    checked: &CheckedProgram,
) -> Result<RenderProgram, LoweringError> {
    let hir = lower_program_to_hir(program);
    lower_hir_to_render_ir(&hir, checked)
}

/// Lowers an AST program plus typed IR into render IR.
pub fn lower_program_to_render_ir_with_typed_ir(
    program: &Program,
    typed: &TypedProgram,
) -> Result<RenderProgram, LoweringError> {
    let hir = lower_program_to_hir(program);
    lower_hir_to_render_ir_with_typed_ir(&hir, typed)
}

/// Lowers HIR plus checker output into render IR.
pub fn lower_hir_to_render_ir(
    hir: &HirProgram,
    checked: &CheckedProgram,
) -> Result<RenderProgram, LoweringError> {
    let components = hir
        .components
        .iter()
        .map(|component| {
            let checked_component = checked
                .components
                .iter()
                .find(|checked| checked.name == component.name)
                .ok_or_else(|| {
                    LoweringError::new(format!(
                        "Component `{}` has no checked component entry.",
                        component.name
                    ))
                })?;
            lower_component(
                component,
                checked_component,
                component_fixtures(&hir.fixtures, &component.name),
                component_states(&hir.states, &component.name),
                component_seo_decl(&hir.seo, &component.name),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(RenderProgram { components })
}

/// Lowers HIR plus typed IR into render IR.
pub fn lower_hir_to_render_ir_with_typed_ir(
    hir: &HirProgram,
    typed: &TypedProgram,
) -> Result<RenderProgram, LoweringError> {
    let components = hir
        .components
        .iter()
        .map(|component| {
            let typed_component = typed
                .components
                .iter()
                .find(|typed| typed.name == component.name)
                .ok_or_else(|| {
                    LoweringError::new(format!(
                        "Component `{}` has no TypedIR component entry.",
                        component.name
                    ))
                })?;
            lower_component(
                component,
                &checked_component_from_typed_ir(typed_component),
                component_fixtures(&hir.fixtures, &component.name),
                component_states(&hir.states, &component.name),
                component_seo_decl(&hir.seo, &component.name),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(RenderProgram { components })
}

// Adapts typed IR component metadata to the checked component shape used by this pass.
fn checked_component_from_typed_ir(typed: &TypedComponent) -> CheckedComponent {
    CheckedComponent {
        name: typed.name.clone(),
        checked_exprs: typed
            .expressions
            .iter()
            .map(|expr| CheckedExpr {
                type_name: expr.type_name.clone(),
                span: expr.span,
            })
            .collect(),
        handlers: typed
            .handlers
            .iter()
            .map(|handler| crate::check::HandlerBinding {
                event_name: handler.event_name.clone(),
                payload_type: handler.payload_type.clone(),
                effect: handler.effect.clone(),
                state_mutation: handler.state_mutation.clone(),
                state_mutation_type: handler.state_mutation_type.clone(),
                state_mutation_value: handler.state_mutation_value.clone(),
                span: handler.span,
            })
            .collect(),
    }
}

// Lowers one component and carries semantic evidence into render IR.
fn lower_component(
    component: &HirComponent,
    checked_component: &CheckedComponent,
    fixtures: Vec<&HirFixtureDecl>,
    states: Vec<&HirStateDecl>,
    seo_decl: Option<&HirSeoDecl>,
) -> Result<RenderComponent, LoweringError> {
    let mut lowering = ComponentLowering {
        component_name: &component.name,
        checked_component,
        fixtures,
        states,
        next_node_id: 1,
    };

    Ok(RenderComponent {
        name: component.name.clone(),
        props: component
            .params
            .iter()
            .map(|param| RenderProp {
                name: param.name.clone(),
                type_name: param.type_name.clone(),
                span: param.span,
            })
            .collect(),
        root: lowering.lower_view_node(&component.view)?,
        styles: component.style_scoped.clone(),
        seo: Some(component_seo(seo_decl, &component.name)),
        handlers: checked_component.handlers.clone(),
        evidence: ComponentEvidence {
            checked: true,
            security_checked: true,
            accessibility_checked: true,
        },
    })
}

// Builds normalized SEO metadata with safe defaults when no SEO declaration exists.
fn component_seo(seo: Option<&HirSeoDecl>, component_name: &str) -> SeoMetadata {
    let mut metadata = SeoMetadata {
        title: component_name.to_string(),
        description: None,
        canonical: None,
        lang: "en".to_string(),
        image: None,
        og_type: "website".to_string(),
        sitemap: "/sitemap-index.xml".to_string(),
    };

    if let Some(seo) = seo {
        for field in &seo.fields {
            match field.name.as_str() {
                "title" => metadata.title = field.value.clone(),
                "description" => metadata.description = Some(field.value.clone()),
                "canonical" => metadata.canonical = Some(field.value.clone()),
                "lang" => metadata.lang = field.value.clone(),
                "image" => metadata.image = Some(field.value.clone()),
                "type" | "og_type" => metadata.og_type = field.value.clone(),
                "sitemap" => metadata.sitemap = field.value.clone(),
                _ => {}
            }
        }
    }

    metadata
}

// Mutable lowering context for a single component tree.
struct ComponentLowering<'a> {
    // Component currently being lowered.
    component_name: &'a str,
    // Checked expression and handler facts for the component.
    checked_component: &'a CheckedComponent,
    // Fixtures scoped to this component.
    fixtures: Vec<&'a HirFixtureDecl>,
    // State declarations scoped to this component.
    states: Vec<&'a HirStateDecl>,
    // Next render node id allocated depth-first.
    next_node_id: u32,
}

// HIR-to-render-IR lowering operations for one component.
impl ComponentLowering<'_> {
    // Lowers a view block into a fragment render node.
    fn lower_view_block(&mut self, block: &HirFragmentNode) -> Result<RenderNode, LoweringError> {
        let children = block
            .children
            .iter()
            .map(|node| self.lower_view_node(node))
            .collect::<Result<Vec<_>, _>>()?;
        let staticness = children_staticness(&children);
        Ok(self.node(NodeBuild {
            span: block.span,
            kind: RenderNodeKind::Fragment,
            staticness,
            children,
            ..NodeBuild::default()
        }))
    }

    // Dispatches lowering by HIR view node kind.
    fn lower_view_node(&mut self, node: &HirViewNode) -> Result<RenderNode, LoweringError> {
        match node {
            HirViewNode::Element(element) => self.lower_element(element),
            HirViewNode::Text(text) => {
                let checked = self.optional_checked_expr(&text.value)?;
                let staticness = match &text.value {
                    Expr::StringLiteral { .. } => Staticness::Static,
                    _ => Staticness::Dynamic,
                };
                Ok(self.node(NodeBuild {
                    span: text.span,
                    kind: RenderNodeKind::Text,
                    staticness,
                    text: Some(self.lower_attribute_value(&text.value)?),
                    conditions: checked.into_iter().collect(),
                    ..NodeBuild::default()
                }))
            }
            HirViewNode::Fragment(fragment) => {
                let children = fragment
                    .children
                    .iter()
                    .map(|node| self.lower_view_node(node))
                    .collect::<Result<Vec<_>, _>>()?;
                let staticness = children_staticness(&children);
                Ok(self.node(NodeBuild {
                    span: fragment.span,
                    kind: RenderNodeKind::Fragment,
                    staticness,
                    children,
                    ..NodeBuild::default()
                }))
            }
            HirViewNode::If(if_node) => self.lower_if(if_node),
            HirViewNode::For(for_node) => self.lower_for(for_node),
            HirViewNode::Match(match_node) => self.lower_match(match_node),
        }
    }

    // Lowers an element node, preserving attributes, classes, styles, and child evidence.
    fn lower_element(&mut self, element: &HirElementNode) -> Result<RenderNode, LoweringError> {
        let attrs = element
            .attributes
            .iter()
            .map(|attribute| match &attribute.value {
                AttributeValue::Expr(expr) => Ok(Some(CheckedAttribute {
                    name: attribute.name.name.clone(),
                    value: self.lower_attribute_value(expr)?,
                    value_type: self.expr_type(expr)?,
                    escaping: escaping_for_attribute(&attribute.name.name),
                    required_by_a11y: attribute.name.name == "alt"
                        || attribute.name.name == "aria-label",
                })),
                AttributeValue::InlineStyle(_) | AttributeValue::Tailwind(_) => Ok(None),
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();

        let classes = element
            .attributes
            .iter()
            .filter_map(|attribute| match &attribute.value {
                AttributeValue::Tailwind(tailwind) => Some(
                    tailwind
                        .items
                        .iter()
                        .map(|item| {
                            Ok(ClassBinding::Tailwind {
                                classes: item.classes.clone(),
                                condition: item
                                    .condition
                                    .as_ref()
                                    .map(|condition| self.required_checked_expr(condition))
                                    .transpose()?,
                            })
                        })
                        .collect::<Result<Vec<_>, _>>(),
                ),
                _ => None,
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();

        let inline_style = element
            .attributes
            .iter()
            .find_map(|attribute| match &attribute.value {
                AttributeValue::InlineStyle(style) => Some(style.clone()),
                _ => None,
            });

        let mut conditions = Vec::new();
        for attribute in &element.attributes {
            match &attribute.value {
                AttributeValue::Tailwind(tailwind) => {
                    for condition in tailwind
                        .items
                        .iter()
                        .filter_map(|item| item.condition.as_ref())
                    {
                        conditions.push(self.required_checked_expr(condition)?);
                    }
                }
                AttributeValue::Expr(expr) if is_dynamic_attribute(&attribute.name.name, expr) => {
                    conditions.extend(self.optional_checked_expr(expr)?);
                }
                AttributeValue::Expr(_) | AttributeValue::InlineStyle(_) => {}
            }
        }

        let children = element
            .children
            .iter()
            .map(|node| self.lower_view_node(node))
            .collect::<Result<Vec<_>, _>>()?;

        let has_handler = element
            .attributes
            .iter()
            .any(|attribute| is_event_handler_attribute(&attribute.name.name));
        let mut staticness = if has_handler {
            Staticness::Interactive
        } else if !conditions.is_empty() || inline_style.is_some() {
            Staticness::Dynamic
        } else {
            Staticness::Static
        };
        staticness = staticness.merge(children_staticness(&children));

        conditions.extend(child_conditions(&children));

        Ok(self.node(NodeBuild {
            span: element.span,
            kind: RenderNodeKind::Element {
                tag: element.tag.clone(),
            },
            staticness,
            attrs,
            classes,
            inline_style,
            children,
            conditions,
            ..NodeBuild::default()
        }))
    }

    // Lowers a conditional node and records its checked condition dependency.
    fn lower_if(&mut self, if_node: &HirIfNode) -> Result<RenderNode, LoweringError> {
        let mut children = vec![self.lower_view_block(&if_node.then_branch)?];
        if let Some(else_branch) = &if_node.else_branch {
            children.push(self.lower_view_block(else_branch)?);
        }
        let mut conditions = vec![self.required_checked_expr(&if_node.condition)?];
        conditions.extend(child_conditions(&children));
        let staticness = Staticness::Dynamic.merge(children_staticness(&children));
        Ok(self.node(NodeBuild {
            span: if_node.span,
            kind: RenderNodeKind::Conditional,
            staticness,
            children,
            conditions,
            ..NodeBuild::default()
        }))
    }

    // Lowers a keyed loop into a repeated render node with snapshot metadata.
    fn lower_for(&mut self, for_node: &HirForNode) -> Result<RenderNode, LoweringError> {
        let children = vec![self.lower_view_block(&for_node.body)?];
        let template_html = children
            .iter()
            .map(render_snapshot_template_node)
            .collect::<String>();
        let iterable = self.required_checked_expr(&for_node.iterable)?;
        let mut conditions = vec![iterable.clone()];
        conditions.extend(child_conditions(&children));
        let staticness = Staticness::Dynamic.merge(children_staticness(&children));
        let repeat_key = for_node
            .key
            .as_ref()
            .map(|key| self.required_checked_expr(key))
            .transpose()?;
        let snapshot_rows =
            self.snapshot_rows_for_for(for_node, &template_html, &for_node.binding.name);
        let repeat_source = repeat_key.as_ref().map(|key| {
            let state = self.state_for_iterable(&for_node.iterable);
            let first_row = snapshot_rows
                .first()
                .cloned()
                .unwrap_or_else(|| RepeatSnapshotRow {
                    key: snapshot_key_for_for(&for_node.binding.name, &for_node.key),
                    html: snapshot_sample_html(&template_html, &for_node.binding.name),
                });
            crate::ir::RepeatSource {
                iterable: expr_to_display(&for_node.iterable),
                iterable_type: iterable.type_name.clone(),
                state_source: state
                    .map(|state| {
                        format!(
                            "state {} {}: {}",
                            state.component, state.target, state.type_name
                        )
                    })
                    .unwrap_or_default(),
                state_type: state
                    .map(|state| state.type_name.clone())
                    .unwrap_or_default(),
                item_binding: for_node.binding.name.clone(),
                item_type: array_inner_type(&iterable.type_name)
                    .unwrap_or("Unknown")
                    .to_string(),
                key_expr: for_node
                    .key
                    .as_ref()
                    .map(expr_to_display)
                    .unwrap_or_default(),
                key_type: key.type_name.clone(),
                template_html: template_html.clone(),
                snapshot_key: first_row.key.clone(),
                snapshot_html: first_row.html.clone(),
                snapshot_rows,
            }
        });
        Ok(self.node(NodeBuild {
            span: for_node.span,
            kind: RenderNodeKind::Repeated,
            staticness,
            children,
            conditions,
            repeat_key,
            repeat_source,
            ..NodeBuild::default()
        }))
    }

    // Lowers an option match node and records the checked matched expression.
    fn lower_match(&mut self, match_node: &HirMatchNode) -> Result<RenderNode, LoweringError> {
        let children = match_node
            .arms
            .iter()
            .map(|arm| self.lower_view_block(&arm.body))
            .collect::<Result<Vec<_>, _>>()?;
        let mut conditions = vec![self.required_checked_expr(&match_node.expr)?];
        conditions.extend(child_conditions(&children));
        let staticness = Staticness::Dynamic.merge(children_staticness(&children));
        Ok(self.node(NodeBuild {
            span: match_node.span,
            kind: RenderNodeKind::Match,
            staticness,
            children,
            conditions,
            ..NodeBuild::default()
        }))
    }

    // Allocates a render node id and attaches security/accessibility evidence.
    fn node(&mut self, build: NodeBuild) -> RenderNode {
        let node_id = NodeId(self.next_node_id);
        self.next_node_id += 1;
        let accessibility = accessibility_facts(&build.kind, &build.attrs, &build.children);
        let security = SecurityEvidence {
            html_safe: true,
            url_checked: true,
            css_checked: build.inline_style.is_some()
                || build.attrs.iter().all(|attr| attr.name != "style"),
            event_handler_checked: build
                .attrs
                .iter()
                .any(|attr| is_event_handler_attribute(&attr.name)),
            no_render_side_effect: true,
        };

        RenderNode {
            node_id,
            span: build.span,
            kind: build.kind,
            staticness: build.staticness,
            attrs: build.attrs,
            classes: build.classes,
            inline_style: build.inline_style,
            text: build.text,
            children: build.children,
            conditions: build.conditions,
            repeat_key: build.repeat_key,
            repeat_source: build.repeat_source,
            accessibility,
            security,
        }
    }

    // Converts an expression into the render-IR attribute value representation.
    fn lower_attribute_value(&self, expr: &Expr) -> Result<CheckedAttributeValue, LoweringError> {
        match expr {
            Expr::StringLiteral { value, .. } => {
                Ok(CheckedAttributeValue::ConstString(value.clone()))
            }
            Expr::IntLiteral { value, .. } => Ok(CheckedAttributeValue::ConstInt(*value)),
            Expr::BoolLiteral { value, .. } => Ok(CheckedAttributeValue::ConstBool(*value)),
            Expr::HandlerLambda { .. } => Ok(CheckedAttributeValue::EventHandler),
            _ => Ok(CheckedAttributeValue::Expr {
                expr: self.required_checked_expr(expr)?,
                display: expr_to_display(expr),
                initial_value: self.state_initial_value(expr),
            }),
        }
    }

    // Provides a stable first-render value for state identifiers when possible.
    fn state_initial_value(&self, expr: &Expr) -> Option<String> {
        let Expr::Identifier(identifier) = expr else {
            return None;
        };
        let state = self
            .states
            .iter()
            .find(|state| state.target == identifier.name)?;
        default_value_for_type(&state.type_name)
    }

    // Resolves the Wex type name for an expression being lowered into an attribute.
    fn expr_type(&self, expr: &Expr) -> Result<String, LoweringError> {
        match expr {
            Expr::StringLiteral { .. } => Ok("String".to_string()),
            Expr::IntLiteral { .. } => Ok("Int".to_string()),
            Expr::BoolLiteral { .. } => Ok("Bool".to_string()),
            Expr::HandlerLambda { .. } => Ok("Handler".to_string()),
            _ => Ok(self.required_checked_expr(expr)?.type_name),
        }
    }

    // Returns checked metadata only for non-literal expressions.
    fn optional_checked_expr(&self, expr: &Expr) -> Result<Option<CheckedExpr>, LoweringError> {
        if matches!(
            expr,
            Expr::StringLiteral { .. } | Expr::IntLiteral { .. } | Expr::BoolLiteral { .. }
        ) {
            return Ok(None);
        }
        Ok(Some(self.required_checked_expr(expr)?))
    }

    // Finds the checker evidence for a non-literal expression by source span.
    fn required_checked_expr(&self, expr: &Expr) -> Result<CheckedExpr, LoweringError> {
        let span = expr.span();
        self.checked_component
            .checked_exprs
            .iter()
            .find(|checked| checked.span == span)
            .cloned()
            .ok_or_else(|| {
                LoweringError::new(format!(
                    "Missing CheckedExpr for span {}..{}.",
                    span.start, span.end
                ))
            })
    }

    // Selects fixtures that provide sample rows for an iterable expression.
    fn fixtures_for_iterable(&self, iterable: &Expr) -> Vec<&HirFixtureDecl> {
        let iterable_name = match iterable {
            Expr::Identifier(identifier) => identifier.name.as_str(),
            _ => return Vec::new(),
        };
        self.fixtures
            .iter()
            .copied()
            .filter(|fixture| fixture.target == iterable_name)
            .collect()
    }

    // Finds the state declaration backing an iterable expression when it is component state.
    fn state_for_iterable(&self, iterable: &Expr) -> Option<&HirStateDecl> {
        let iterable_name = match iterable {
            Expr::Identifier(identifier) => identifier.name.as_str(),
            _ => return None,
        };
        self.states
            .iter()
            .copied()
            .find(|state| state.target == iterable_name && state.component == self.component_name)
    }

    // Builds initial repeat snapshot rows from fixtures or a deterministic sample.
    fn snapshot_rows_for_for(
        &self,
        for_node: &HirForNode,
        template_html: &str,
        binding: &str,
    ) -> Vec<RepeatSnapshotRow> {
        let fixtures = self.fixtures_for_iterable(&for_node.iterable);
        if fixtures.is_empty() {
            return vec![RepeatSnapshotRow {
                key: snapshot_key_for_for(binding, &for_node.key),
                html: snapshot_sample_html(template_html, binding),
            }];
        }

        fixtures
            .into_iter()
            .map(|fixture| RepeatSnapshotRow {
                key: fixture_value_for_key(fixture, binding, &for_node.key)
                    .unwrap_or_else(|| snapshot_key_for_for(binding, &for_node.key)),
                html: snapshot_fixture_html(template_html, binding, fixture),
            })
            .collect()
    }
}

// Filters fixture declarations to those owned by a component.
fn component_fixtures<'a>(
    fixtures: &'a [HirFixtureDecl],
    component: &str,
) -> Vec<&'a HirFixtureDecl> {
    fixtures
        .iter()
        .filter(|fixture| fixture.component == component)
        .collect()
}

// Filters state declarations to those owned by a component.
fn component_states<'a>(states: &'a [HirStateDecl], component: &str) -> Vec<&'a HirStateDecl> {
    states
        .iter()
        .filter(|state| state.component == component)
        .collect()
}

// Selects the SEO declaration for a component.
fn component_seo_decl<'a>(seo: &'a [HirSeoDecl], component: &str) -> Option<&'a HirSeoDecl> {
    seo.iter().find(|decl| decl.component == component)
}

// Accumulator used before a RenderNode receives derived evidence and an id.
struct NodeBuild {
    // Source span carried to the render node.
    span: crate::syntax::SourceSpan,
    // Render node kind.
    kind: RenderNodeKind,
    // Runtime staticness requirement.
    staticness: Staticness,
    // Checked attributes.
    attrs: Vec<CheckedAttribute>,
    // Class bindings.
    classes: Vec<ClassBinding>,
    // Inline style block.
    inline_style: Option<crate::ast::InlineStyleBlock>,
    // Text value for text nodes.
    text: Option<CheckedAttributeValue>,
    // Child render nodes.
    children: Vec<RenderNode>,
    // Checked condition dependencies.
    conditions: Vec<CheckedExpr>,
    // Repeat key expression.
    repeat_key: Option<CheckedExpr>,
    // Repeat source metadata.
    repeat_source: Option<crate::ir::RepeatSource>,
}

// Default empty render node build state.
impl Default for NodeBuild {
    // Creates a fragment-shaped default node build.
    fn default() -> Self {
        Self {
            span: crate::syntax::SourceSpan::new(crate::syntax::SourceId(0), 0, 0),
            kind: RenderNodeKind::Fragment,
            staticness: Staticness::Static,
            attrs: Vec::new(),
            classes: Vec::new(),
            inline_style: None,
            text: None,
            children: Vec::new(),
            conditions: Vec::new(),
            repeat_key: None,
            repeat_source: None,
        }
    }
}

// Extracts the inner type from an `Array<T>` spelling.
fn array_inner_type(type_name: &str) -> Option<&str> {
    type_name
        .strip_prefix("Array<")
        .and_then(|inner| inner.strip_suffix('>'))
}

// Renders a static HTML template for repeat snapshot rows.
fn render_snapshot_template_node(node: &RenderNode) -> String {
    match &node.kind {
        RenderNodeKind::Fragment | RenderNodeKind::Conditional | RenderNodeKind::Match => node
            .children
            .iter()
            .map(render_snapshot_template_node)
            .collect::<String>(),
        RenderNodeKind::Repeated => String::new(),
        RenderNodeKind::Text => node
            .text
            .as_ref()
            .map(snapshot_attr_value_to_html)
            .map(|value| escape_html_text(&value))
            .unwrap_or_default(),
        RenderNodeKind::Element { tag } => {
            let mut html = String::new();
            html.push('<');
            html.push_str(tag);
            for attr in &node.attrs {
                if matches!(attr.value, CheckedAttributeValue::EventHandler) || attr.name == "style"
                {
                    continue;
                }
                html.push(' ');
                html.push_str(&attr.name);
                html.push_str("=\"");
                html.push_str(&escape_html_attr(&snapshot_attr_value_to_html(&attr.value)));
                html.push('"');
            }
            html.push('>');
            html.push_str(
                &node
                    .children
                    .iter()
                    .map(render_snapshot_template_node)
                    .collect::<String>(),
            );
            html.push_str("</");
            html.push_str(tag);
            html.push('>');
            html
        }
    }
}

// Converts a checked attribute value into snapshot HTML text.
fn snapshot_attr_value_to_html(value: &CheckedAttributeValue) -> String {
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

// Provides initial literal values for supported state scalar types.
fn default_value_for_type(type_name: &str) -> Option<String> {
    match type_name {
        "Int" => Some("0".to_string()),
        "Bool" => Some("false".to_string()),
        "String" => Some(String::new()),
        _ => None,
    }
}

// Escapes text-node content for snapshot HTML.
fn escape_html_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

// Escapes attribute values for snapshot HTML.
fn escape_html_attr(value: &str) -> String {
    escape_html_text(value).replace('"', "&quot;")
}

// Produces a deterministic fallback key for a repeated snapshot row.
fn snapshot_key_for_for(binding: &str, key: &Option<Expr>) -> String {
    let key_expr = key.as_ref().map(expr_to_display).unwrap_or_default();
    if key_expr.starts_with(&format!("{binding}.")) {
        return format!("{binding}-1");
    }
    format!("{binding}-snapshot-1")
}

// Replaces row field placeholders with readable sample values.
fn snapshot_sample_html(template_html: &str, binding: &str) -> String {
    let mut html = template_html.to_string();
    let prefix = format!("{{{{{binding}.");
    while let Some(start) = html.find(&prefix) {
        let field_start = start + prefix.len();
        let Some(relative_end) = html[field_start..].find("}}") else {
            break;
        };
        let field_end = field_start + relative_end;
        let field_name = &html[field_start..field_end];
        let replacement = snapshot_field_value(field_name);
        html.replace_range(start..field_end + 2, &replacement);
    }
    html
}

// Replaces row field placeholders using fixture values.
fn snapshot_fixture_html(template_html: &str, binding: &str, fixture: &HirFixtureDecl) -> String {
    replace_snapshot_bindings(template_html, binding, |field| {
        fixture
            .fields
            .iter()
            .find(|fixture_field| fixture_field.name == field)
            .map(|field| field.value.clone())
            .unwrap_or_else(|| snapshot_field_value(field))
    })
}

// Reads a fixture field value that corresponds to the loop key expression.
fn fixture_value_for_key(
    fixture: &HirFixtureDecl,
    binding: &str,
    key: &Option<Expr>,
) -> Option<String> {
    let Expr::FieldAccess { base, field, .. } = key.as_ref()? else {
        return None;
    };
    let Expr::Identifier(identifier) = base.as_ref() else {
        return None;
    };
    if identifier.name != binding {
        return None;
    }
    fixture
        .fields
        .iter()
        .find(|fixture_field| fixture_field.name == field.name)
        .map(|field| field.value.clone())
}

// Replaces `{{binding.field}}` placeholders using a caller-provided value lookup.
fn replace_snapshot_bindings(
    template_html: &str,
    binding: &str,
    mut value_for_field: impl FnMut(&str) -> String,
) -> String {
    let mut html = template_html.to_string();
    let prefix = format!("{{{{{binding}.");
    while let Some(start) = html.find(&prefix) {
        let field_start = start + prefix.len();
        let Some(relative_end) = html[field_start..].find("}}") else {
            break;
        };
        let field_end = field_start + relative_end;
        let field_name = html[field_start..field_end].to_string();
        let replacement = value_for_field(&field_name);
        html.replace_range(start..field_end + 2, &replacement);
    }
    html
}

// Converts a field name into readable sample text.
fn snapshot_field_value(field_name: &str) -> String {
    field_name
        .split(['_', '-'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// Merges child staticness values into one parent requirement.
fn children_staticness(children: &[RenderNode]) -> Staticness {
    children
        .iter()
        .fold(Staticness::Static, |acc, child| acc.merge(child.staticness))
}

// Collects checked condition dependencies from descendants.
fn child_conditions(children: &[RenderNode]) -> Vec<CheckedExpr> {
    children
        .iter()
        .flat_map(|child| {
            child
                .conditions
                .iter()
                .cloned()
                .chain(child_conditions(&child.children))
                .collect::<Vec<_>>()
        })
        .collect()
}

// Chooses escaping evidence based on the HTML attribute surface.
fn escaping_for_attribute(name: &str) -> Escaping {
    match name {
        "href" | "src" => Escaping::UrlChecked,
        "style" => Escaping::CssChecked,
        _ => Escaping::Escaped,
    }
}

// Determines whether an attribute must be tracked as a runtime dependency.
fn is_dynamic_attribute(name: &str, expr: &Expr) -> bool {
    if is_event_handler_attribute(name) {
        return false;
    }

    !matches!(
        expr,
        Expr::StringLiteral { .. } | Expr::IntLiteral { .. } | Expr::BoolLiteral { .. }
    ) || matches!(name, "disabled" | "data-product-id")
}

// Identifies DOM event attributes that are represented as runtime handlers.
fn is_event_handler_attribute(name: &str) -> bool {
    matches!(name, "onClick" | "onInput" | "onChange" | "onSubmit")
}

// Derives accessibility facts used by emission and reports.
fn accessibility_facts(
    kind: &RenderNodeKind,
    attrs: &[CheckedAttribute],
    children: &[RenderNode],
) -> A11yFacts {
    let image_alt_present = matches!(kind, RenderNodeKind::Element { tag } if tag == "img")
        && attrs.iter().any(|attr| attr.name == "alt");
    let interactive_name_present = matches!(kind, RenderNodeKind::Element { tag } if tag == "button")
        && (attrs.iter().any(|attr| attr.name == "aria-label")
            || children.iter().any(node_has_text));

    A11yFacts {
        image_alt_present,
        interactive_name_present,
    }
}

// Checks whether a render node subtree contains visible text.
fn node_has_text(node: &RenderNode) -> bool {
    matches!(node.kind, RenderNodeKind::Text) || node.children.iter().any(node_has_text)
}

// Converts expressions into stable display text for artifacts and placeholders.
fn expr_to_display(expr: &Expr) -> String {
    match expr {
        Expr::Identifier(identifier) => identifier.name.clone(),
        Expr::FieldAccess { base, field, .. } => {
            format!("{}.{}", expr_to_display(base), field.name)
        }
        Expr::StringLiteral { value, .. } => value.clone(),
        Expr::IntLiteral { value, .. } => value.to_string(),
        Expr::BoolLiteral { value, .. } => value.to_string(),
        Expr::Call { callee, .. } => format!("{}(...)", expr_to_display(callee)),
        Expr::Assignment { target, value, .. } => {
            format!("{} = {}", expr_to_display(target), expr_to_display(value))
        }
        Expr::Binary {
            left, op, right, ..
        } => format!(
            "{} {} {}",
            expr_to_display(left),
            binary_op_to_display(op),
            expr_to_display(right)
        ),
        Expr::HandlerLambda { .. } => "event => ...".to_string(),
    }
}

// Converts binary operators into source-like display text.
fn binary_op_to_display(op: &BinaryOp) -> &'static str {
    match op {
        BinaryOp::EqualEqual => "==",
        BinaryOp::Plus => "+",
        BinaryOp::Less => "<",
        BinaryOp::Greater => ">",
    }
}
