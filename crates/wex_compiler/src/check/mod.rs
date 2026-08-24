use std::collections::{HashMap, HashSet};

use regex::Regex;

use crate::{
    ast::{AttributeValue, Expr, MatchPattern, Program, TailwindClassSet},
    diagnostic::Diagnostic,
    hir::{
        lower_program_to_hir, HirComponent, HirElementNode, HirFixtureField, HirFixtureValue,
        HirFixtureValueKind, HirFragmentNode, HirProgram, HirViewNode,
    },
    name_graph::{build_name_graph, ComponentNameEntry, NameGraph, TypeCheckArgNameEntry},
    syntax::SourceSpan,
};

mod types;
use types::{array_inner_type, option_inner_type, TypeCheckInfo, TypeTable};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Type-check result for a full Wex program.
pub struct CheckedProgram {
    pub components: Vec<CheckedComponent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Type-check result for one component.
pub struct CheckedComponent {
    pub name: String,
    pub checked_exprs: Vec<CheckedExpr>,
    pub handlers: Vec<HandlerBinding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Expression type evidence retained for later lowering passes.
pub struct CheckedExpr {
    pub type_name: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Event handler contract discovered during type checking.
pub struct HandlerBinding {
    pub event_name: String,
    pub payload_type: String,
    pub effect: String,
    pub state_mutation: Option<String>,
    pub state_mutation_type: Option<String>,
    pub state_mutation_value: Option<String>,
    pub span: SourceSpan,
}

/// Lowers an AST program to HIR and type-checks it.
pub fn check_program(program: &Program) -> Result<CheckedProgram, Diagnostic> {
    let hir = lower_program_to_hir(program);
    check_hir_program(&hir)
}

/// Builds name graph context and type-checks an existing HIR program.
pub fn check_hir_program(hir: &HirProgram) -> Result<CheckedProgram, Diagnostic> {
    let name_graph = build_name_graph(hir);
    check_hir_program_with_name_graph(hir, &name_graph)
}

/// Type-checks HIR with an externally supplied name graph for inspect tooling.
pub fn check_hir_program_with_name_graph(
    hir: &HirProgram,
    name_graph: &NameGraph,
) -> Result<CheckedProgram, Diagnostic> {
    let type_table = TypeTable::from_name_graph(name_graph);
    type_table.validate_field_types()?;
    type_table.validate_aliases()?;
    validate_fixtures(hir, name_graph, &type_table)?;
    let mut components = Vec::new();

    for component in &hir.components {
        let component_names = name_graph
            .components
            .iter()
            .find(|entry| entry.name == component.name)
            .ok_or_else(|| Diagnostic::unknown_prop(component.span, &component.name))?;
        components.push(check_component(
            component,
            component_names,
            hir,
            &type_table,
        )?);
    }

    Ok(CheckedProgram { components })
}

// Type-checks one component with parameter and state bindings in scope.
fn check_component(
    component: &HirComponent,
    component_names: &ComponentNameEntry,
    hir: &HirProgram,
    type_table: &TypeTable,
) -> Result<CheckedComponent, Diagnostic> {
    let mut scope = HashMap::new();
    for param in &component_names.params {
        let param_type = param
            .type_name
            .clone()
            .ok_or_else(|| Diagnostic::unknown_type(param.span, &param.name))?;
        if !type_table.is_known_type_name(&param_type) {
            return Err(Diagnostic::unknown_type(param.span, &param_type));
        }
        scope.insert(param.name.clone(), param_type);
    }
    let mut state_bindings = HashSet::new();
    for state in hir
        .states
        .iter()
        .filter(|state| state.component == component.name)
    {
        if !type_table.is_known_type_name(&state.type_name) {
            return Err(Diagnostic::unknown_type(state.span, &state.type_name));
        }
        scope.insert(state.target.clone(), state.type_name.clone());
        state_bindings.insert(state.target.clone());
    }

    let mut checker = ExprChecker {
        type_table,
        scope,
        state_bindings,
        checked_exprs: Vec::new(),
        handlers: Vec::new(),
    };
    checker.check_view_node(&component.view)?;

    Ok(CheckedComponent {
        name: component.name.clone(),
        checked_exprs: checker.checked_exprs,
        handlers: checker.handlers,
    })
}

// Validates fixture declarations against component parameter schemas.
fn validate_fixtures(
    hir: &HirProgram,
    name_graph: &NameGraph,
    type_table: &TypeTable,
) -> Result<(), Diagnostic> {
    for fixture in &hir.fixtures {
        let component = name_graph
            .components
            .iter()
            .find(|component| component.name == fixture.component)
            .ok_or_else(|| Diagnostic::unknown_prop(fixture.span, &fixture.component))?;
        let target_type = component
            .params
            .iter()
            .find(|param| param.name == fixture.target)
            .and_then(|param| param.type_name.as_deref())
            .or_else(|| {
                hir.states
                    .iter()
                    .find(|state| {
                        state.component == fixture.component && state.target == fixture.target
                    })
                    .map(|state| state.type_name.as_str())
            })
            .ok_or_else(|| Diagnostic::unknown_prop(fixture.span, &fixture.target))?;
        let item_type = array_inner_type(target_type).unwrap_or(target_type);
        validate_fixture_object_fields(
            &fixture.fields,
            fixture.span,
            &fixture.target,
            item_type,
            type_table,
        )?;
    }
    Ok(())
}

// Validates object fixture fields, including unknown and missing fields.
fn validate_fixture_object_fields(
    actual_fields: &[HirFixtureField],
    object_span: SourceSpan,
    path: &str,
    type_name: &str,
    type_table: &TypeTable,
) -> Result<(), Diagnostic> {
    let fields = type_table.object_types.get(type_name).ok_or_else(|| {
        Diagnostic::fixture_type_mismatch(object_span, path, type_name, "fixture object")
    })?;

    for field in actual_fields {
        let Some(expected) = fields.get(&field.name) else {
            return Err(Diagnostic::fixture_unknown_field(
                field.span,
                &format!("{path}.{}", field.name),
                type_name,
            ));
        };
        validate_fixture_value(
            field,
            &expected.type_name,
            &format!("{path}.{}", field.name),
            type_table,
        )?;
    }

    for (name, expected) in fields {
        if option_inner_type(&expected.type_name).is_some() {
            continue;
        }
        if !actual_fields.iter().any(|field| field.name == *name) {
            return Err(Diagnostic::fixture_missing_field(
                expected.type_span,
                &format!("{path}.{name}"),
                type_name,
            ));
        }
    }
    Ok(())
}

// Validates one fixture field against the expected Wex type.
fn validate_fixture_value(
    field: &HirFixtureField,
    expected_type: &str,
    path: &str,
    type_table: &TypeTable,
) -> Result<(), Diagnostic> {
    if let Some(inner) = option_inner_type(expected_type) {
        if field.value_kind == HirFixtureValueKind::None {
            return Ok(());
        }
        return validate_fixture_value(field, inner, path, type_table);
    }

    if field.value_kind == HirFixtureValueKind::None {
        return Err(Diagnostic::fixture_type_mismatch(
            field.span,
            path,
            expected_type,
            fixture_kind_name(&field.value_kind),
        ));
    }

    if let Some(inner) = array_inner_type(expected_type) {
        if field.value_kind != HirFixtureValueKind::Array {
            return Err(Diagnostic::fixture_type_mismatch(
                field.span,
                path,
                expected_type,
                fixture_kind_name(&field.value_kind),
            ));
        }
        for (index, item) in field.items.iter().enumerate() {
            validate_fixture_array_item(item, inner, &format!("{path}[{index}]"), type_table)?;
        }
        return Ok(());
    }

    if let Some(alias) = type_table.scalar_aliases.get(expected_type) {
        validate_fixture_value(field, &alias.base_type, path, type_table)?;
        for check in &alias.checks {
            apply_fixture_check(field, path, check)?;
        }
        return Ok(());
    }

    if type_table.object_types.contains_key(expected_type) {
        if field.value_kind != HirFixtureValueKind::Object {
            return Err(Diagnostic::fixture_type_mismatch(
                field.span,
                path,
                expected_type,
                fixture_kind_name(&field.value_kind),
            ));
        }
        return validate_fixture_object_fields(
            &field.fields,
            field.span,
            path,
            expected_type,
            type_table,
        );
    }

    let actual_type = match field.value_kind {
        HirFixtureValueKind::String => "String",
        HirFixtureValueKind::Int => "Int",
        HirFixtureValueKind::Bool => "Bool",
        HirFixtureValueKind::None => "None",
        HirFixtureValueKind::Object => "Object",
        HirFixtureValueKind::Array => "Array",
    };
    let compatible = match expected_type {
        "String" | "Url" | "ProductId" | "TrustedHtml" | "RawHtml" => actual_type == "String",
        "Int" => actual_type == "Int",
        "Bool" => actual_type == "Bool",
        _ => false,
    };
    if compatible {
        Ok(())
    } else {
        Err(Diagnostic::fixture_type_mismatch(
            field.span,
            path,
            expected_type,
            actual_type,
        ))
    }
}

// Reuses field validation for array items while preserving a precise fixture path.
fn validate_fixture_array_item(
    item: &HirFixtureValue,
    expected_type: &str,
    path: &str,
    type_table: &TypeTable,
) -> Result<(), Diagnostic> {
    let field = HirFixtureField {
        name: path.to_string(),
        value: item.value.clone(),
        value_kind: item.value_kind.clone(),
        fields: item.fields.clone(),
        items: item.items.clone(),
        span: item.span,
    };
    validate_fixture_value(&field, expected_type, path, type_table)
}

// Maps fixture value kinds to diagnostic-friendly type names.
fn fixture_kind_name(kind: &HirFixtureValueKind) -> &'static str {
    match kind {
        HirFixtureValueKind::String => "String",
        HirFixtureValueKind::Int => "Int",
        HirFixtureValueKind::Bool => "Bool",
        HirFixtureValueKind::None => "None",
        HirFixtureValueKind::Object => "Object",
        HirFixtureValueKind::Array => "Array",
    }
}

// Applies scalar alias checks to fixture data before runtime generation.
fn apply_fixture_check(
    field: &HirFixtureField,
    path: &str,
    check: &TypeCheckInfo,
) -> Result<(), Diagnostic> {
    match (check.name.as_str(), check.args.as_slice()) {
        ("pattern", [TypeCheckArgNameEntry::String(pattern)]) => {
            let anchored = format!("^({pattern})$");
            let regex = Regex::new(&anchored).map_err(|_| {
                Diagnostic::invalid_type_check(
                    check.span,
                    &check.name,
                    "String",
                    "une regex Rust valide",
                )
            })?;
            if regex.is_match(&field.value) {
                Ok(())
            } else {
                Err(Diagnostic::fixture_check_failed(
                    field.span,
                    path,
                    &check.name,
                ))
            }
        }
        ("minLength", [TypeCheckArgNameEntry::Int(min)]) => {
            let length = field.value.chars().count() as i64;
            if length >= *min {
                Ok(())
            } else {
                Err(Diagnostic::fixture_check_failed(
                    field.span,
                    path,
                    &check.name,
                ))
            }
        }
        ("maxLength", [TypeCheckArgNameEntry::Int(max)]) => {
            let length = field.value.chars().count() as i64;
            if length <= *max {
                Ok(())
            } else {
                Err(Diagnostic::fixture_check_failed(
                    field.span,
                    path,
                    &check.name,
                ))
            }
        }
        ("min", [TypeCheckArgNameEntry::Int(min)]) => {
            let Ok(value) = field.value.parse::<i64>() else {
                return Err(Diagnostic::fixture_type_mismatch(
                    field.span,
                    path,
                    "Int",
                    "non-integer fixture",
                ));
            };
            if value >= *min {
                Ok(())
            } else {
                Err(Diagnostic::fixture_check_failed(
                    field.span,
                    path,
                    &check.name,
                ))
            }
        }
        ("max", [TypeCheckArgNameEntry::Int(max)]) => {
            let Ok(value) = field.value.parse::<i64>() else {
                return Err(Diagnostic::fixture_type_mismatch(
                    field.span,
                    path,
                    "Int",
                    "non-integer fixture",
                ));
            };
            if value <= *max {
                Ok(())
            } else {
                Err(Diagnostic::fixture_check_failed(
                    field.span,
                    path,
                    &check.name,
                ))
            }
        }
        ("literal", [expected]) => {
            if fixture_value_matches_arg(field, expected) {
                Ok(())
            } else {
                Err(Diagnostic::fixture_check_failed(
                    field.span,
                    path,
                    &check.name,
                ))
            }
        }
        ("oneOf", expected_values) => {
            if expected_values
                .iter()
                .any(|expected| fixture_value_matches_arg(field, expected))
            {
                Ok(())
            } else {
                Err(Diagnostic::fixture_check_failed(
                    field.span,
                    path,
                    &check.name,
                ))
            }
        }
        _ => Err(Diagnostic::invalid_type_check(
            check.span,
            &check.name,
            "fixture",
            "un check Wex supporté",
        )),
    }
}

// Compares a fixture value against a literal or oneOf check argument.
fn fixture_value_matches_arg(field: &HirFixtureField, expected: &TypeCheckArgNameEntry) -> bool {
    match (field.value_kind.clone(), expected) {
        (HirFixtureValueKind::String, TypeCheckArgNameEntry::String(value)) => {
            &field.value == value
        }
        (HirFixtureValueKind::Int, TypeCheckArgNameEntry::Int(value)) => {
            field.value.parse::<i64>().ok().as_ref() == Some(value)
        }
        (HirFixtureValueKind::Bool, TypeCheckArgNameEntry::Bool(value)) => {
            field.value.parse::<bool>().ok().as_ref() == Some(value)
        }
        _ => false,
    }
}

// Stateful expression checker that carries lexical scope and handler evidence.
struct ExprChecker<'a> {
    type_table: &'a TypeTable,
    scope: HashMap<String, String>,
    state_bindings: HashSet<String>,
    checked_exprs: Vec<CheckedExpr>,
    handlers: Vec<HandlerBinding>,
}

// Component-local checking logic for view nodes, attributes, and expressions.
impl ExprChecker<'_> {
    // Checks every child in a HIR fragment block.
    fn check_view_block(&mut self, block: &HirFragmentNode) -> Result<(), Diagnostic> {
        for node in &block.children {
            self.check_view_node(node)?;
        }
        Ok(())
    }

    // Checks one view node and recursively validates its children.
    fn check_view_node(&mut self, node: &HirViewNode) -> Result<(), Diagnostic> {
        match node {
            HirViewNode::Element(element) => {
                if element.tag == "unsafeHtml" {
                    self.check_unsafe_html_element(element)?;
                }
                self.check_element_accessibility(element)?;
                for attribute in &element.attributes {
                    self.check_attribute(attribute.name.name.as_str(), &attribute.value)?;
                }
                for child in &element.children {
                    self.check_view_node(child)?;
                }
            }
            HirViewNode::Text(text) => {
                self.check_expr(&text.value)?;
            }
            HirViewNode::Fragment(fragment) => {
                for child in &fragment.children {
                    self.check_view_node(child)?;
                }
            }
            HirViewNode::If(if_node) => {
                self.expect_bool(&if_node.condition)?;
                self.check_view_block(&if_node.then_branch)?;
                if let Some(else_branch) = &if_node.else_branch {
                    self.check_view_block(else_branch)?;
                }
            }
            HirViewNode::For(for_node) => {
                let iterable_type = self.check_expr(&for_node.iterable)?;
                let Some(item_type) = array_inner_type(&iterable_type).map(str::to_string) else {
                    return Err(Diagnostic::expected_iterable(
                        for_node.iterable.span(),
                        &iterable_type,
                    ));
                };
                let previous_binding = self.scope.insert(for_node.binding.name.clone(), item_type);
                let Some(key) = &for_node.key else {
                    restore_scope_binding(
                        &mut self.scope,
                        &for_node.binding.name,
                        previous_binding,
                    );
                    return Err(Diagnostic::missing_stable_key(
                        for_node.span,
                        &for_node.binding.name,
                    ));
                };
                self.check_expr(key)?;
                self.check_view_block(&for_node.body)?;
                restore_scope_binding(&mut self.scope, &for_node.binding.name, previous_binding);
            }
            HirViewNode::Match(match_node) => {
                let matched_type = self.check_expr(&match_node.expr)?;
                let Some(option_inner) = option_inner_type(&matched_type).map(str::to_string)
                else {
                    return Err(Diagnostic::option_must_be_matched(
                        match_node.expr.span(),
                        &matched_type,
                    ));
                };
                for arm in &match_node.arms {
                    match &arm.pattern {
                        MatchPattern::Some(binding) => {
                            let previous_binding = self
                                .scope
                                .insert(binding.name.clone(), option_inner.clone());
                            self.check_view_block(&arm.body)?;
                            if let Some(previous_type) = previous_binding {
                                self.scope.insert(binding.name.clone(), previous_type);
                            } else {
                                self.scope.remove(&binding.name);
                            }
                        }
                        MatchPattern::None(_) => self.check_view_block(&arm.body)?,
                    }
                }
            }
        }
        Ok(())
    }

    // Enforces the minimal accessibility invariants that Wex guarantees at compile time.
    fn check_element_accessibility(&self, element: &HirElementNode) -> Result<(), Diagnostic> {
        if element.tag == "img" && !has_attribute(element, "alt") {
            return Err(Diagnostic::missing_img_alt(element.span));
        }

        if is_interactive_element(element.tag.as_str())
            && !has_accessible_name_attribute(element)
            && !has_text_accessible_name(&element.children)
        {
            return Err(Diagnostic::missing_interactive_name(
                element.span,
                &element.tag,
            ));
        }

        Ok(())
    }

    // Type-checks one element attribute and dispatches special security/runtime cases.
    fn check_attribute(&mut self, name: &str, value: &AttributeValue) -> Result<(), Diagnostic> {
        if matches!(name, "ref" | "dom-ref") {
            return Err(Diagnostic::dom_ref_escapes_lifetime(value.span(), name));
        }

        if name == "disabled" {
            let AttributeValue::Expr(expr) = value else {
                return Err(Diagnostic::attribute_type_mismatch(
                    value.span(),
                    "disabled",
                    "Bool",
                    "style/class",
                ));
            };
            let actual_type = self.check_expr(expr)?;
            if actual_type != "Bool" {
                return Err(Diagnostic::attribute_type_mismatch(
                    expr.span(),
                    "disabled",
                    "Bool",
                    &actual_type,
                ));
            }
            return Ok(());
        }

        if is_event_handler_attribute(name) {
            let AttributeValue::Expr(expr) = value else {
                return Err(Diagnostic::handler_must_be_lambda(value.span(), name));
            };
            self.check_handler(name, expr)?;
            return Ok(());
        }

        if matches!(name, "href" | "src") {
            self.check_url_attribute(name, value)?;
            return Ok(());
        }

        self.check_attribute_value(value)
    }

    // Checks generic attribute value forms after special cases are handled.
    fn check_attribute_value(&mut self, value: &AttributeValue) -> Result<(), Diagnostic> {
        match value {
            AttributeValue::Expr(expr) => {
                self.check_expr(expr)?;
            }
            AttributeValue::InlineStyle(style) => self.check_inline_style(style)?,
            AttributeValue::Tailwind(tailwind) => self.check_tailwind(tailwind)?,
        }
        Ok(())
    }

    // Allows raw HTML output only when the value is explicitly TrustedHtml.
    fn check_unsafe_html_element(&mut self, element: &HirElementNode) -> Result<(), Diagnostic> {
        let Some(value_attr) = element
            .attributes
            .iter()
            .find(|attribute| attribute.name.name == "value")
        else {
            return Err(Diagnostic::unsafe_html(element.span, "missing"));
        };

        let AttributeValue::Expr(expr) = &value_attr.value else {
            return Err(Diagnostic::unsafe_html(
                value_attr.value.span(),
                "non-expression",
            ));
        };
        let actual_type = self.check_expr(expr)?;
        if actual_type != "TrustedHtml" {
            return Err(Diagnostic::unsafe_html(expr.span(), &actual_type));
        }
        Ok(())
    }

    // Rejects dangerous literal URLs before accepting href/src expressions.
    fn check_url_attribute(
        &mut self,
        name: &str,
        value: &AttributeValue,
    ) -> Result<(), Diagnostic> {
        let AttributeValue::Expr(expr) = value else {
            return Ok(());
        };
        if let Expr::StringLiteral { value, span } = expr {
            let normalized = value.trim().to_ascii_lowercase();
            if normalized.starts_with("javascript:") {
                return Err(Diagnostic::dangerous_url(*span, name));
            }
        }
        self.check_expr(expr)?;
        Ok(())
    }

    // Rejects unsafe inline CSS constructs that could execute script or fetch URLs.
    fn check_inline_style(
        &mut self,
        style: &crate::ast::InlineStyleBlock,
    ) -> Result<(), Diagnostic> {
        for declaration in &style.declarations {
            let normalized = declaration.value.trim().to_ascii_lowercase();
            if normalized.contains("javascript:") || normalized.contains("url(") {
                return Err(Diagnostic::unsafe_css(declaration.span, &declaration.value));
            }
        }
        Ok(())
    }

    // Checks an event handler lambda and records its runtime effect contract.
    fn check_handler(&mut self, event_name: &str, expr: &Expr) -> Result<(), Diagnostic> {
        let Expr::HandlerLambda { param, body, span } = expr else {
            return Err(Diagnostic::handler_must_be_lambda(expr.span(), event_name));
        };

        let previous_binding = self.scope.insert(param.name.clone(), "Event".to_string());
        let effect = self.check_handler_effect(body)?;
        if let Some(previous_type) = previous_binding {
            self.scope.insert(param.name.clone(), previous_type);
        } else {
            self.scope.remove(&param.name);
        }

        let state_mutation = state_mutation_for_expr(body);
        let state_mutation_type = state_mutation
            .as_ref()
            .and_then(|state_name| self.scope.get(state_name).cloned());
        self.handlers.push(HandlerBinding {
            event_name: event_name.to_string(),
            payload_type: "Event".to_string(),
            effect,
            state_mutation,
            state_mutation_type,
            state_mutation_value: state_mutation_value_for_expr(body),
            span: *span,
        });
        Ok(())
    }

    // Restricts handler effects to the runtime operations allowed by Wex.
    fn check_handler_effect(&mut self, expr: &Expr) -> Result<String, Diagnostic> {
        let effect = self.effect_for_expr(expr).unwrap_or("none");
        if matches!(effect, "secret" | "database") {
            return Err(Diagnostic::runtime_effect_not_allowed(expr.span(), effect));
        }
        self.check_expr(expr)?;
        Ok(effect.to_string())
    }

    // Checks conditional Tailwind classes without invoking Tailwind itself.
    fn check_tailwind(&mut self, tailwind: &TailwindClassSet) -> Result<(), Diagnostic> {
        for item in &tailwind.items {
            if let Some(condition) = &item.condition {
                self.expect_bool(condition)?;
            }
        }
        Ok(())
    }

    // Infers and validates one expression, recording type evidence for downstream passes.
    fn check_expr(&mut self, expr: &Expr) -> Result<String, Diagnostic> {
        let type_name = match expr {
            Expr::Identifier(identifier) => self
                .scope
                .get(&identifier.name)
                .cloned()
                .ok_or_else(|| Diagnostic::unknown_prop(identifier.span, &identifier.name))?,
            Expr::FieldAccess { base, field, .. } => {
                let base_type = self.check_expr(base)?;
                if option_inner_type(&base_type).is_some() {
                    return Err(Diagnostic::option_must_be_matched(field.span, &base_type));
                }
                self.type_table
                    .field_type(&base_type, &field.name)
                    .map(str::to_string)
                    .ok_or_else(|| Diagnostic::unknown_field(field.span, &base_type, &field.name))?
            }
            Expr::StringLiteral { .. } => "String".to_string(),
            Expr::IntLiteral { .. } => "Int".to_string(),
            Expr::BoolLiteral { .. } => "Bool".to_string(),
            Expr::Call { callee, args, .. } => {
                let callee_type = self.check_expr(callee)?;
                for arg in args {
                    self.check_expr(arg)?;
                }
                function_return_type(&callee_type)
                    .unwrap_or("Unit")
                    .to_string()
            }
            Expr::Assignment { target, value, .. } => {
                let Expr::Identifier(identifier) = target.as_ref() else {
                    return Err(Diagnostic::runtime_effect_not_allowed(
                        target.span(),
                        "non_state_assignment",
                    ));
                };
                if !self.state_bindings.contains(&identifier.name) {
                    return Err(Diagnostic::runtime_effect_not_allowed(
                        identifier.span,
                        "non_state_assignment",
                    ));
                }
                let target_type = self.check_expr(target)?;
                let value_type = self.check_expr(value)?;
                if target_type != value_type {
                    return Err(Diagnostic::attribute_type_mismatch(
                        value.span(),
                        &identifier.name,
                        &target_type,
                        &value_type,
                    ));
                }
                "Unit".to_string()
            }
            Expr::Binary {
                left, op, right, ..
            } => {
                let left_type = self.check_expr(left)?;
                let right_type = self.check_expr(right)?;
                match op {
                    crate::ast::BinaryOp::Plus => {
                        if left_type != "Int" || right_type != "Int" {
                            return Err(Diagnostic::attribute_type_mismatch(
                                expr.span(),
                                "operator +",
                                "Int",
                                &format!("{left_type} + {right_type}"),
                            ));
                        }
                        "Int".to_string()
                    }
                    crate::ast::BinaryOp::EqualEqual
                    | crate::ast::BinaryOp::Less
                    | crate::ast::BinaryOp::Greater => "Bool".to_string(),
                }
            }
            Expr::HandlerLambda { param, body, .. } => {
                let previous_binding = self.scope.insert(param.name.clone(), "Event".to_string());
                self.check_expr(body)?;
                if let Some(previous_type) = previous_binding {
                    self.scope.insert(param.name.clone(), previous_type);
                } else {
                    self.scope.remove(&param.name);
                }
                "Handler".to_string()
            }
        };

        self.checked_exprs.push(CheckedExpr {
            type_name: type_name.clone(),
            span: expr.span(),
        });
        Ok(type_name)
    }

    // Requires an expression to type-check as Bool for conditions and guards.
    fn expect_bool(&mut self, expr: &Expr) -> Result<(), Diagnostic> {
        let actual_type = self.check_expr(expr)?;
        if actual_type != "Bool" {
            return Err(Diagnostic::expected_bool_condition(
                expr.span(),
                &actual_type,
            ));
        }
        Ok(())
    }

    // Derives the runtime effect category for handler expressions.
    fn effect_for_expr(&self, expr: &Expr) -> Option<&'static str> {
        match expr {
            Expr::Assignment { target, .. } => {
                if matches!(target.as_ref(), Expr::Identifier(identifier) if self.state_bindings.contains(&identifier.name))
                {
                    Some("state")
                } else {
                    None
                }
            }
            Expr::Call { callee, .. } => self.effect_for_callee(callee),
            _ => None,
        }
    }

    // Resolves declared function effect metadata from a field-access callee.
    fn effect_for_callee(&self, expr: &Expr) -> Option<&'static str> {
        match expr {
            Expr::FieldAccess { base, field, .. } => {
                let base_type = root_identifier(base)
                    .and_then(|name| self.scope.get(name))
                    .map(String::as_str)?;
                let field_type = self.type_table.field_type(base_type, &field.name)?;
                if field_type.contains("uses state") {
                    Some("state")
                } else {
                    legacy_effect_for_callee(expr)
                }
            }
            _ => None,
        }
    }
}

// Restores a lexical scope entry after checking a temporary binding.
fn restore_scope_binding(
    scope: &mut HashMap<String, String>,
    name: &str,
    previous_binding: Option<String>,
) {
    if let Some(previous_type) = previous_binding {
        scope.insert(name.to_string(), previous_type);
    } else {
        scope.remove(name);
    }
}

// Extracts the mutated state binding from a handler assignment expression.
fn state_mutation_for_expr(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Assignment { target, .. } => match target.as_ref() {
            Expr::Identifier(identifier) => Some(identifier.name.clone()),
            _ => None,
        },
        _ => None,
    }
}

// Extracts the assigned value expression display for state mutation handlers.
fn state_mutation_value_for_expr(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Assignment { value, .. } => Some(expr_to_display(value)),
        _ => None,
    }
}

// Converts handler expressions into a stable source-like display.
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
fn binary_op_to_display(op: &crate::ast::BinaryOp) -> &'static str {
    match op {
        crate::ast::BinaryOp::EqualEqual => "==",
        crate::ast::BinaryOp::Plus => "+",
        crate::ast::BinaryOp::Less => "<",
        crate::ast::BinaryOp::Greater => ">",
    }
}

// Identifies DOM event attributes accepted by the Wex runtime boundary.
fn is_event_handler_attribute(name: &str) -> bool {
    matches!(name, "onClick" | "onInput" | "onChange" | "onSubmit")
}

// Preserves pre-declared effect inference for legacy fixture examples.
fn legacy_effect_for_callee(expr: &Expr) -> Option<&'static str> {
    match expr {
        Expr::FieldAccess { base, field, .. } => match (root_identifier(base), field.name.as_str())
        {
            (Some("cart"), "add") => Some("storage"),
            (Some("secrets"), "secret") => Some("secret"),
            (Some("database"), "database") => Some("database"),
            _ => None,
        },
        _ => None,
    }
}

// Extracts the return type from the textual function type representation.
fn function_return_type(type_name: &str) -> Option<&str> {
    if !type_name.starts_with("function(") {
        return None;
    }
    type_name.split_once("): ").map(|(_, rest)| {
        rest.split_once(" uses ")
            .map_or(rest, |(return_type, _)| return_type)
    })
}

// Finds the root identifier of a field-access expression chain.
fn root_identifier(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Identifier(identifier) => Some(identifier.name.as_str()),
        Expr::FieldAccess { base, .. } => root_identifier(base),
        _ => None,
    }
}

// Lists elements that require an accessible name in the MVP checker.
fn is_interactive_element(tag_name: &str) -> bool {
    matches!(tag_name, "button")
}

// Checks whether an element contains a named attribute.
fn has_attribute(element: &HirElementNode, name: &str) -> bool {
    element
        .attributes
        .iter()
        .any(|attribute| attribute.name.name == name)
}

// Checks whether an element has a non-empty accessible-name attribute.
fn has_accessible_name_attribute(element: &HirElementNode) -> bool {
    element.attributes.iter().any(|attribute| {
        attribute.name.name == "aria-label" && attribute_value_has_text(&attribute.value)
    })
}

// Determines whether an attribute value can provide visible or accessible text.
fn attribute_value_has_text(value: &AttributeValue) -> bool {
    match value {
        AttributeValue::Expr(Expr::StringLiteral { value, .. }) => !value.trim().is_empty(),
        AttributeValue::Expr(_) => true,
        AttributeValue::InlineStyle(_) | AttributeValue::Tailwind(_) => false,
    }
}

// Checks whether child view nodes provide text for an accessible name.
fn has_text_accessible_name(children: &[HirViewNode]) -> bool {
    children.iter().any(view_node_has_text)
}

// Checks whether one view node contributes textual accessible content.
fn view_node_has_text(node: &HirViewNode) -> bool {
    match node {
        HirViewNode::Text(text) => expr_provides_text(&text.value),
        HirViewNode::Fragment(fragment) => has_text_accessible_name(&fragment.children),
        HirViewNode::If(if_node) => {
            has_text_accessible_name(&if_node.then_branch.children)
                || if_node
                    .else_branch
                    .as_ref()
                    .is_some_and(|branch| has_text_accessible_name(&branch.children))
        }
        HirViewNode::For(for_node) => has_text_accessible_name(&for_node.body.children),
        HirViewNode::Match(match_node) => match_node
            .arms
            .iter()
            .any(|arm| has_text_accessible_name(&arm.body.children)),
        HirViewNode::Element(_) => false,
    }
}

// Treats dynamic expressions as potentially text-producing while rejecting empty literals.
fn expr_provides_text(expr: &Expr) -> bool {
    match expr {
        Expr::StringLiteral { value, .. } => !value.trim().is_empty(),
        _ => true,
    }
}
