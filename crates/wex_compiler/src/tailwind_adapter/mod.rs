use crate::{
    check::CheckedExpr,
    ir::{ClassBinding, RenderComponent, RenderNode},
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Tailwind classes collected for one component.
pub struct TailwindPlan {
    /// Component name.
    pub component_name: String,
    /// Tailwind class entries.
    pub classes: Vec<TailwindClassPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Tailwind class list attached to one render node.
pub struct TailwindClassPlan {
    /// Render node id.
    pub node_id: crate::ir::NodeId,
    /// Individual Tailwind classes.
    pub classes: Vec<String>,
    /// Optional checked condition for conditional classes.
    pub condition: Option<CheckedExpr>,
    /// Origin of this class plan.
    pub origin: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Error raised while validating Tailwind class usage.
pub struct TailwindAdapterError {
    /// Human-readable Tailwind adapter error.
    pub message: String,
}

// Constructors for Tailwind adapter errors.
impl TailwindAdapterError {
    // Creates a Tailwind adapter error from an owned or borrowed message.
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Builds a Tailwind plan from render node class bindings.
pub fn plan_tailwind(component: &RenderComponent) -> Result<TailwindPlan, TailwindAdapterError> {
    Ok(TailwindPlan {
        component_name: component.name.clone(),
        classes: collect_tailwind_classes(&component.root)?,
    })
}

// Recursively collects and validates Tailwind classes from a render tree.
fn collect_tailwind_classes(
    node: &RenderNode,
) -> Result<Vec<TailwindClassPlan>, TailwindAdapterError> {
    let mut plans = Vec::new();
    for class in &node.classes {
        match class {
            ClassBinding::Tailwind { classes, condition } => {
                let class_names = classes
                    .split_whitespace()
                    .map(str::to_string)
                    .collect::<Vec<_>>();
                for class_name in &class_names {
                    if !is_known_tailwind_class(class_name) {
                        return Err(TailwindAdapterError::new(format!(
                            "Unknown Tailwind class `{class_name}`."
                        )));
                    }
                }
                plans.push(TailwindClassPlan {
                    node_id: node.node_id,
                    classes: class_names,
                    condition: condition.clone(),
                    origin: "adapter".to_string(),
                });
            }
        }
    }

    for child in &node.children {
        plans.extend(collect_tailwind_classes(child)?);
    }

    Ok(plans)
}

// Checks the current MVP allowlist of Tailwind classes.
fn is_known_tailwind_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "product-card" | "grid" | "gap-3" | "opacity-50" | "rounded-md" | "border"
    )
}
