use crate::ir::{RenderComponent, RenderNode, RenderNodeKind, Staticness};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Component-level classification of nodes by runtime interactivity need.
pub struct InteractivityPlan {
    /// Component name.
    pub component_name: String,
    /// Flattened node interactivity entries.
    pub nodes: Vec<InteractivityNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Interactivity classification for one render node.
pub struct InteractivityNode {
    /// Render node identifier.
    pub node_id: crate::ir::NodeId,
    /// Element tag when the node is an element.
    pub tag: Option<String>,
    /// Runtime interactivity kind.
    pub kind: InteractivityKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Runtime interactivity level derived from render staticness.
pub enum InteractivityKind {
    /// Fully static content.
    Static,
    /// Dynamic but not interactive content.
    Dynamic,
    /// Interactive content requiring runtime support.
    Interactive,
}

/// Produces a flat interactivity plan from a render component tree.
pub fn split_interactivity(component: &RenderComponent) -> InteractivityPlan {
    InteractivityPlan {
        component_name: component.name.clone(),
        nodes: collect_nodes(&component.root),
    }
}

// Recursively flattens render nodes into interactivity entries.
fn collect_nodes(node: &RenderNode) -> Vec<InteractivityNode> {
    let mut nodes = vec![InteractivityNode {
        node_id: node.node_id,
        tag: tag_name(node),
        kind: interactivity_kind(node.staticness),
    }];

    for child in &node.children {
        nodes.extend(collect_nodes(child));
    }

    nodes
}

// Returns the HTML tag for element nodes.
fn tag_name(node: &RenderNode) -> Option<String> {
    match &node.kind {
        RenderNodeKind::Element { tag } => Some(tag.clone()),
        RenderNodeKind::Text
        | RenderNodeKind::Fragment
        | RenderNodeKind::Conditional
        | RenderNodeKind::Repeated
        | RenderNodeKind::Match => None,
    }
}

// Converts render staticness into public interactivity categories.
fn interactivity_kind(staticness: Staticness) -> InteractivityKind {
    match staticness {
        Staticness::Static => InteractivityKind::Static,
        Staticness::Dynamic => InteractivityKind::Dynamic,
        Staticness::Interactive => InteractivityKind::Interactive,
    }
}
