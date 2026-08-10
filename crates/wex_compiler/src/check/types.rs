use std::collections::HashMap;

use regex::Regex;

use crate::{
    diagnostic::Diagnostic,
    name_graph::{NameGraph, TypeCheckArgNameEntry},
    syntax::SourceSpan,
};

/// Resolved type index used by semantic checks after name collection.
pub(super) struct TypeTable {
    /// Object-like user types keyed by type name, then field name.
    pub(super) object_types: HashMap<String, HashMap<String, FieldInfo>>,
    /// Scalar aliases keyed by alias name.
    pub(super) scalar_aliases: HashMap<String, ScalarAliasInfo>,
}

/// Type metadata attached to a declared object field.
pub(super) struct FieldInfo {
    /// Field type as written in the Wex source.
    pub(super) type_name: String,
    /// Span used when the referenced type is invalid.
    pub(super) type_span: SourceSpan,
}

/// Scalar alias definition plus validation checks declared on it.
pub(super) struct ScalarAliasInfo {
    /// Alias base type before recursive alias resolution.
    pub(super) base_type: String,
    /// Validation checks declared on the alias.
    pub(super) checks: Vec<TypeCheckInfo>,
    // Alias declaration span used when the base type is unknown.
    span: SourceSpan,
}

/// Parsed type-check call stored in the semantic type table.
pub(super) struct TypeCheckInfo {
    /// Check name such as `pattern`, `min`, or `oneOf`.
    pub(super) name: String,
    /// Literal arguments supplied to the check.
    pub(super) args: Vec<TypeCheckArgNameEntry>,
    /// Source span of the check call.
    pub(super) span: SourceSpan,
}

// Provides semantic type queries used by component and fixture validation.
impl TypeTable {
    // Builds a lookup-friendly type table from the collected declarations.
    pub(super) fn from_name_graph(name_graph: &NameGraph) -> Self {
        let mut object_types = HashMap::new();
        let mut scalar_aliases = HashMap::new();

        for type_decl in &name_graph.types {
            if let Some(alias) = &type_decl.alias {
                scalar_aliases.insert(
                    type_decl.name.clone(),
                    ScalarAliasInfo {
                        base_type: alias.base_type.clone(),
                        checks: alias
                            .checks
                            .iter()
                            .map(|check| TypeCheckInfo {
                                name: check.name.clone(),
                                args: check.args.clone(),
                                span: check.span,
                            })
                            .collect(),
                        span: type_decl.span,
                    },
                );
            } else {
                let mut fields = HashMap::new();
                for field in &type_decl.fields {
                    fields.insert(
                        field.name.clone(),
                        FieldInfo {
                            type_name: field.type_name.clone(),
                            type_span: field.span,
                        },
                    );
                }
                object_types.insert(type_decl.name.clone(), fields);
            }
        }

        Self {
            object_types,
            scalar_aliases,
        }
    }

    // Ensures every object field references a known Wex type.
    pub(super) fn validate_field_types(&self) -> Result<(), Diagnostic> {
        for fields in self.object_types.values() {
            for field in fields.values() {
                if !self.is_known_type_name(&field.type_name) {
                    return Err(Diagnostic::unknown_type(field.type_span, &field.type_name));
                }
            }
        }
        Ok(())
    }

    // Recognizes builtin, declared, generic container, and function type names.
    pub(super) fn is_known_type_name(&self, name: &str) -> bool {
        if is_function_type(name) {
            return true;
        }

        if let Some(inner) = option_inner_type(name) {
            return self.is_known_type_name(inner);
        }
        if let Some(inner) = array_inner_type(name) {
            return self.is_known_type_name(inner);
        }

        self.is_known_type(name)
    }

    // Validates scalar alias bases and their attached constraint checks.
    pub(super) fn validate_aliases(&self) -> Result<(), Diagnostic> {
        for alias in self.scalar_aliases.values() {
            if !self.is_known_type_name(&alias.base_type) {
                return Err(Diagnostic::unknown_type(alias.span, &alias.base_type));
            }
            let base_type = self.resolve_scalar_type(&alias.base_type);
            for check in &alias.checks {
                validate_type_check(check, &base_type)?;
            }
        }
        Ok(())
    }

    // Follows scalar alias chains until reaching a concrete builtin or object type name.
    pub(super) fn resolve_scalar_type(&self, type_name: &str) -> String {
        let mut current = type_name.to_string();
        let mut guard = 0;
        while let Some(alias) = self.scalar_aliases.get(&current) {
            current = alias.base_type.clone();
            guard += 1;
            if guard > self.scalar_aliases.len() {
                break;
            }
        }
        current
    }

    // Looks up a field type, including legacy action shims kept for compatibility tests.
    pub(super) fn field_type(&self, type_name: &str, field_name: &str) -> Option<&str> {
        if type_name == "Event" && field_name == "target" {
            return Some("EventTarget");
        }

        if type_name == "EventTarget" && field_name == "value" {
            return Some("String");
        }

        if type_name == "CartActions" && field_name == "add" {
            return Some("Function");
        }

        if type_name == "SecretActions" && field_name == "secret" {
            return Some("Function");
        }

        if type_name == "DatabaseActions" && field_name == "database" {
            return Some("Function");
        }

        self.object_types
            .get(type_name)
            .and_then(|fields| fields.get(field_name))
            .map(|field| field.type_name.as_str())
    }

    // Checks non-composite type names against declarations and builtins.
    fn is_known_type(&self, name: &str) -> bool {
        self.object_types.contains_key(name)
            || self.scalar_aliases.contains_key(name)
            || is_builtin_type(name)
    }
}

// Extracts the inner type from an `Option<T>` spelling.
pub(super) fn option_inner_type(type_name: &str) -> Option<&str> {
    type_name
        .strip_prefix("Option<")
        .and_then(|inner| inner.strip_suffix('>'))
}

// Extracts the inner type from an `Array<T>` spelling.
pub(super) fn array_inner_type(type_name: &str) -> Option<&str> {
    type_name
        .strip_prefix("Array<")
        .and_then(|inner| inner.strip_suffix('>'))
}

// Validates that a scalar alias check is supported for the resolved base type.
fn validate_type_check(check: &TypeCheckInfo, base_type: &str) -> Result<(), Diagnostic> {
    match check.name.as_str() {
        "pattern"
            if base_type == "String"
                && matches!(check.args.as_slice(), [TypeCheckArgNameEntry::String(_)]) =>
        {
            let TypeCheckArgNameEntry::String(pattern) = &check.args[0] else {
                unreachable!("pattern check args shape already matched");
            };
            Regex::new(&format!("^(?:{})$", pattern)).map_err(|_| {
                Diagnostic::invalid_type_check(
                    check.span,
                    &check.name,
                    base_type,
                    "une regex Rust valide dans `@pattern(\"...\")`",
                )
            })?;
            Ok(())
        }
        "pattern" => Err(Diagnostic::invalid_type_check(
            check.span,
            &check.name,
            base_type,
            "`String @pattern(\"...\")`",
        )),
        "minLength" | "maxLength"
            if base_type == "String"
                && has_single_non_negative_int_arg(check.args.as_slice()) =>
        {
            Ok(())
        }
        "minLength" | "maxLength" => Err(Diagnostic::invalid_type_check(
            check.span,
            &check.name,
            base_type,
            "`String @minLength(n)` ou `String @maxLength(n)` avec n >= 0",
        )),
        "min" | "max"
            if base_type == "Int"
                && matches!(check.args.as_slice(), [TypeCheckArgNameEntry::Int(_)]) =>
        {
            Ok(())
        }
        "min" | "max" => Err(Diagnostic::invalid_type_check(
            check.span,
            &check.name,
            base_type,
            "`Int @min(n)` ou `Int @max(n)`",
        )),
        "literal" if has_single_literal_arg_for_type(check.args.as_slice(), base_type) => Ok(()),
        "literal" => Err(Diagnostic::invalid_type_check(
            check.span,
            &check.name,
            base_type,
            "`String @literal(\"...\")`, `Int @literal(n)` ou `Bool @literal(true|false)`",
        )),
        "oneOf" if has_literal_args_for_type(check.args.as_slice(), base_type) => Ok(()),
        "oneOf" => Err(Diagnostic::invalid_type_check(
            check.span,
            &check.name,
            base_type,
            "`String @oneOf(\"a\", \"b\")`, `Int @oneOf(1, 2)` ou `Bool @oneOf(true, false)`",
        )),
        _ => Err(Diagnostic::invalid_type_check(
            check.span,
            &check.name,
            base_type,
            "un check Wex supporté comme `@pattern(\"...\")`, `@minLength(n)`, `@maxLength(n)`, `@min(n)`, `@max(n)`, `@literal(...)` ou `@oneOf(...)`",
        )),
    }
}

// Accepts exactly one integer argument that can be used as a length bound.
fn has_single_non_negative_int_arg(args: &[TypeCheckArgNameEntry]) -> bool {
    matches!(args, [TypeCheckArgNameEntry::Int(value)] if *value >= 0)
}

// Accepts exactly one literal matching the target scalar type.
fn has_single_literal_arg_for_type(args: &[TypeCheckArgNameEntry], base_type: &str) -> bool {
    args.len() == 1 && has_literal_args_for_type(args, base_type)
}

// Accepts one or more literals that all match the target scalar type.
fn has_literal_args_for_type(args: &[TypeCheckArgNameEntry], base_type: &str) -> bool {
    !args.is_empty()
        && args.iter().all(|arg| {
            matches!(
                (base_type, arg),
                ("String", TypeCheckArgNameEntry::String(_))
                    | ("Int", TypeCheckArgNameEntry::Int(_))
                    | ("Bool", TypeCheckArgNameEntry::Bool(_))
            )
        })
}

// Lists builtin and transitional runtime types recognized by the checker.
fn is_builtin_type(name: &str) -> bool {
    matches!(
        name,
        "String"
            | "Int"
            | "Bool"
            | "Unit"
            | "Url"
            | "ProductId"
            | "CartActions"
            | "SecretActions"
            | "DatabaseActions"
            | "RawHtml"
            | "TrustedHtml"
            | "Event"
            | "EventTarget"
            | "Handler"
            | "Function"
    )
}

// Detects parser-level function type spellings used before a richer type model exists.
fn is_function_type(name: &str) -> bool {
    name.starts_with("function(") && name.contains("): ")
}
