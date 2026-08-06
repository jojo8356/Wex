use crate::{
    bindings::{BindingPlan, DomHandleNeed},
    capabilities::{is_report_strategy_allowed, is_web_api_binding_supported, BrowserBaseline},
    emit_css::{emit_critical_css, emit_css, emit_deferred_css, CssPlan},
    emit_html::{emit_html_document, HtmlNodePlan, HtmlPlan},
    emit_wasm::WasmPlan,
    interactivity::{InteractivityKind, InteractivityPlan},
    ir::{NodeId, RenderComponent},
    patch_plan::PatchPlan,
    tailwind_adapter::TailwindPlan,
    wasm_loading::WasmLoadingManifest,
};

use serde::Deserialize;

mod json;
/// Emits a report plan as JSON.
pub use json::emit_report_json;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Full compiler report plan for one built component.
pub struct ReportPlan {
    /// Report schema version.
    pub schema_version: String,
    /// Compiler identity.
    pub compiler: CompilerReport,
    /// Component identity.
    pub component: ComponentReport,
    /// Output artifact paths.
    pub outputs: OutputReport,
    /// Core runtime dependency facts.
    pub core: CoreReport,
    /// Capability table references.
    pub capability_tables: CapabilityTablesReport,
    /// Browser baseline requirements.
    pub baseline: BrowserBaselineReport,
    /// Feature strategy declarations.
    pub features: Vec<FeatureReport>,
    /// SEO facts.
    pub seo: SeoReport,
    /// Performance and loading facts.
    pub performance: PerformanceReport,
    /// Evidence linking artifacts back to nodes and bindings.
    pub evidence: EvidenceReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Compiler identity included in reports.
pub struct CompilerReport {
    /// Compiler binary name.
    pub name: String,
    /// Compiler version.
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Component identity included in reports.
pub struct ComponentReport {
    /// Component name.
    pub name: String,
    /// Source file or source label.
    pub source: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
/// Reported output artifact filenames.
pub struct OutputReport {
    /// HTML artifact path.
    pub html: String,
    /// CSS artifact path.
    pub css: String,
    /// Deferred CSS artifact path.
    pub deferred_css: String,
    /// Sitemap artifact path.
    pub sitemap: String,
    /// Wasm artifact path.
    pub wasm: String,
    /// Bindings artifact path.
    pub bindings: String,
    /// Patch plan artifact path.
    pub patch_plan: String,
    /// Compact patch buffer artifact path.
    pub patch_buffer_compact: String,
    /// Wasm loading manifest artifact path.
    pub wasm_loading_manifest: String,
    /// Runtime adapter artifact path.
    pub runtime_adapter: String,
    /// Compact runtime adapter artifact path.
    pub runtime_adapter_compact: String,
    /// Browser host adapter artifact path.
    pub browser_host_adapter: String,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
/// Output artifact kind used to iterate report outputs consistently.
pub enum OutputArtifact {
    /// HTML artifact.
    Html,
    /// CSS artifact.
    Css,
    /// Deferred CSS artifact.
    DeferredCss,
    /// Sitemap artifact.
    Sitemap,
    /// Wasm artifact.
    Wasm,
    /// Bindings artifact.
    Bindings,
    /// Patch plan artifact.
    PatchPlan,
    /// Compact patch buffer artifact.
    PatchBufferCompact,
    /// Wasm loading manifest artifact.
    WasmLoadingManifest,
    /// Runtime adapter artifact.
    RuntimeAdapter,
    /// Compact runtime adapter artifact.
    RuntimeAdapterCompact,
    /// Browser host adapter artifact.
    BrowserHostAdapter,
}

// Output artifact helpers.
impl OutputArtifact {
    /// Complete artifact list used by report serialization.
    pub const ALL: [Self; 12] = [
        Self::Html,
        Self::Css,
        Self::DeferredCss,
        Self::Sitemap,
        Self::Wasm,
        Self::Bindings,
        Self::PatchPlan,
        Self::PatchBufferCompact,
        Self::WasmLoadingManifest,
        Self::RuntimeAdapter,
        Self::RuntimeAdapterCompact,
        Self::BrowserHostAdapter,
    ];

    /// Returns the JSON key for this artifact.
    pub fn json_key(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Css => "css",
            Self::DeferredCss => "deferred_css",
            Self::Sitemap => "sitemap",
            Self::Wasm => "wasm",
            Self::Bindings => "bindings",
            Self::PatchPlan => "patch_plan",
            Self::PatchBufferCompact => "patch_buffer_compact",
            Self::WasmLoadingManifest => "wasm_loading_manifest",
            Self::RuntimeAdapter => "runtime_adapter",
            Self::RuntimeAdapterCompact => "runtime_adapter_compact",
            Self::BrowserHostAdapter => "browser_host_adapter",
        }
    }
}

// Output path accessors.
impl OutputReport {
    /// Returns the output path for one artifact kind.
    pub fn get(&self, artifact: OutputArtifact) -> &str {
        match artifact {
            OutputArtifact::Html => &self.html,
            OutputArtifact::Css => &self.css,
            OutputArtifact::DeferredCss => &self.deferred_css,
            OutputArtifact::Sitemap => &self.sitemap,
            OutputArtifact::Wasm => &self.wasm,
            OutputArtifact::Bindings => &self.bindings,
            OutputArtifact::PatchPlan => &self.patch_plan,
            OutputArtifact::PatchBufferCompact => &self.patch_buffer_compact,
            OutputArtifact::WasmLoadingManifest => &self.wasm_loading_manifest,
            OutputArtifact::RuntimeAdapter => &self.runtime_adapter,
            OutputArtifact::RuntimeAdapterCompact => &self.runtime_adapter_compact,
            OutputArtifact::BrowserHostAdapter => &self.browser_host_adapter,
        }
    }

    /// Returns a mutable output path for one artifact kind.
    pub fn get_mut(&mut self, artifact: OutputArtifact) -> &mut String {
        match artifact {
            OutputArtifact::Html => &mut self.html,
            OutputArtifact::Css => &mut self.css,
            OutputArtifact::DeferredCss => &mut self.deferred_css,
            OutputArtifact::Sitemap => &mut self.sitemap,
            OutputArtifact::Wasm => &mut self.wasm,
            OutputArtifact::Bindings => &mut self.bindings,
            OutputArtifact::PatchPlan => &mut self.patch_plan,
            OutputArtifact::PatchBufferCompact => &mut self.patch_buffer_compact,
            OutputArtifact::WasmLoadingManifest => &mut self.wasm_loading_manifest,
            OutputArtifact::RuntimeAdapter => &mut self.runtime_adapter,
            OutputArtifact::RuntimeAdapterCompact => &mut self.runtime_adapter_compact,
            OutputArtifact::BrowserHostAdapter => &mut self.browser_host_adapter,
        }
    }

    /// Iterates every output artifact and path.
    pub fn entries(&self) -> impl Iterator<Item = (OutputArtifact, &str)> {
        OutputArtifact::ALL
            .into_iter()
            .map(|artifact| (artifact, self.get(artifact)))
    }

    /// Iterates only output artifacts with non-empty paths.
    pub fn present_entries(&self) -> impl Iterator<Item = (OutputArtifact, &str)> {
        self.entries().filter(|(_, output)| !output.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Report facts proving the core does not depend on JavaScript.
pub struct CoreReport {
    /// Core JavaScript dependency names.
    pub js_dependency: Vec<String>,
    /// Total core JavaScript dependency bytes.
    pub js_dependency_bytes: u32,
    /// Whether application JavaScript is used in core output.
    pub uses_application_js: bool,
    /// Whether a JavaScript framework runtime is used.
    pub uses_js_framework_runtime: bool,
    /// Community JavaScript extension policy.
    pub community_extensions_js: CommunityExtensionsReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Community JavaScript extension policy.
pub struct CommunityExtensionsReport {
    /// Whether extensions may use JavaScript outside the core.
    pub allowed: bool,
    /// Whether JavaScript extensions are part of the core.
    pub core: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Capability table artifact references.
pub struct CapabilityTablesReport {
    /// HTML capability table id.
    pub html_capabilities: String,
    /// CSS capability table id.
    pub css_capabilities: String,
    /// Web API binding table id.
    pub web_api_bindings: String,
    /// Browser baseline table id.
    pub browser_baseline: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Browser baseline requirements included in the report.
pub struct BrowserBaselineReport {
    /// Baseline name.
    pub name: String,
    /// Baseline version.
    pub version: String,
    /// Whether this component requires Wasm.
    pub requires_wasm: bool,
    /// Whether this component requires EventTarget support.
    pub requires_event_target: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Feature strategy declaration for one compiler feature.
pub struct FeatureReport {
    /// Feature name.
    pub name: String,
    /// Runtime or compile strategy.
    pub strategy: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// SEO facts emitted for a component.
pub struct SeoReport {
    /// Whether HTML is prerendered.
    pub prerendered_html: bool,
    /// Whether head metadata is statically emitted.
    pub head_static: bool,
    /// Page title.
    pub title: String,
    /// Optional description.
    pub description: Option<String>,
    /// Optional canonical URL.
    pub canonical: Option<String>,
    /// Document language.
    pub lang: String,
    /// Optional social image.
    pub image: Option<String>,
    /// Sitemap path.
    pub sitemap: String,
    /// Whether Open Graph metadata is emitted.
    pub open_graph: bool,
    /// Whether social preview metadata is static.
    pub social_preview_static: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Performance report sections.
pub struct PerformanceReport {
    /// Hydration facts.
    pub hydration: HydrationReport,
    /// Initial transfer byte facts.
    pub initial_transfer: InitialTransferReport,
    /// Loading facts.
    pub loading: LoadingReport,
    /// Runtime interaction facts.
    pub runtime: RuntimeReport,
    /// Memory and cleanup facts.
    pub memory: MemoryReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Hydration strategy facts.
pub struct HydrationReport {
    /// Nodes that stay static.
    pub static_nodes: Vec<NodeId>,
    /// Nodes that require interactivity.
    pub interactive_nodes: Vec<NodeId>,
    /// Hydration strategy name.
    pub strategy: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Initial transfer byte budget facts.
pub struct InitialTransferReport {
    /// HTML bytes.
    pub html_bytes: u64,
    /// CSS bytes.
    pub css_bytes: u64,
    /// Critical CSS bytes.
    pub critical_css_bytes: u64,
    /// Deferred CSS bytes.
    pub deferred_css_bytes: u64,
    /// Wasm bytes.
    pub wasm_bytes: u64,
    /// JavaScript bytes.
    pub js_bytes: u64,
    /// Compression estimate facts.
    pub compressed_estimate: CompressedEstimateReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Optional compressed transfer estimates.
pub struct CompressedEstimateReport {
    /// Brotli estimate in bytes.
    pub brotli_bytes: Option<u64>,
    /// Gzip estimate in bytes.
    pub gzip_bytes: Option<u64>,
    /// Whether estimates came from measurement.
    pub measured: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Loading and Wasm startup facts.
pub struct LoadingReport {
    /// LCP candidate render node id.
    pub lcp_candidate_node_id: Option<NodeId>,
    /// Whether the LCP resource is discoverable from HTML.
    pub lcp_resource_discoverable_from_html: bool,
    /// Fetch priority for the LCP resource.
    pub lcp_resource_fetchpriority: String,
    /// Render-blocking CSS bytes.
    pub render_blocking_css_bytes: u64,
    /// Parser-blocking script bytes.
    pub parser_blocking_script_bytes: u64,
    /// Whether Wasm blocks first render.
    pub wasm_blocks_first_render: bool,
    /// Wasm instantiation strategy.
    pub wasm_instantiate_strategy: String,
    /// Required Wasm MIME type.
    pub wasm_mime_required: String,
    /// Wasm fallback strategy.
    pub wasm_fallback: String,
    /// Events that lazily trigger Wasm loading.
    pub wasm_lazy_trigger_events: Vec<String>,
    /// Readiness contract for dispatch after Wasm load.
    pub wasm_readiness_contract: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Runtime interaction budget facts.
pub struct RuntimeReport {
    /// Interactive render nodes.
    pub interactive_nodes: Vec<NodeId>,
    /// Event listener count.
    pub event_listener_count: u32,
    /// Host boundary call site count.
    pub host_boundary_call_sites: u32,
    /// Max patch ops per interaction.
    pub patch_ops_max_per_interaction: u32,
    /// DOM batching strategy.
    pub dom_batching_strategy: String,
    /// Long task budget in milliseconds.
    pub long_task_budget_ms: u32,
    /// INP budget in milliseconds.
    pub inp_budget_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Memory and cleanup facts.
pub struct MemoryReport {
    /// Component instance count.
    pub component_instances: u32,
    /// DOM handle count.
    pub dom_handles: u32,
    /// DOM handle policies.
    pub dom_handle_policy: Vec<DomHandleMemoryReport>,
    /// Whether listener cleanup is complete.
    pub listener_cleanup_complete: bool,
    /// Whether patch buffers are reused.
    pub patch_buffer_reused: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// DOM handle memory policy entry.
pub struct DomHandleMemoryReport {
    /// Opaque handle id.
    pub handle_id: String,
    /// Render node id referenced by the handle.
    pub render_node_id: NodeId,
    /// Handle owner.
    pub owner: String,
    /// Handle lifetime policy.
    pub lifetime: String,
    /// Whether the handle is opaque.
    pub opaque: bool,
    /// Whether the handle escapes exports.
    pub exported: bool,
    /// Cleanup binding tied to the handle.
    pub cleanup_binding: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Evidence linking report facts to concrete compiler artifacts.
pub struct EvidenceReport {
    /// HTML render node evidence.
    pub html_nodes: Vec<NodeEvidenceReport>,
    /// Inline style node evidence.
    pub inline_styles: Vec<NodeEvidenceReport>,
    /// Tailwind class node evidence.
    pub tailwind_classes: Vec<NodeEvidenceReport>,
    /// Handler evidence entries.
    pub handlers: Vec<HandlerEvidenceReport>,
    /// Web API binding evidence entries.
    pub bindings: Vec<BindingEvidenceReport>,
    /// Interactivity evidence entries.
    pub interactivity: Vec<InteractivityEvidenceReport>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Evidence entry for a render node.
pub struct NodeEvidenceReport {
    /// Render node id.
    pub render_node_id: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Evidence entry for a handler export.
pub struct HandlerEvidenceReport {
    /// Event name.
    pub event: String,
    /// Wasm entrypoint.
    pub entrypoint: String,
    /// Render node id tied to the handler.
    pub render_node_id: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Evidence entry for a browser/Web API binding.
pub struct BindingEvidenceReport {
    /// Binding name.
    pub name: String,
    /// Render node id tied to the binding.
    pub render_node_id: NodeId,
    /// Wasm entrypoint connected to the binding.
    pub wasm_entrypoint: String,
    /// Whether cleanup is required.
    pub cleanup_required: bool,
    /// Whether architecture approved this binding.
    pub approved_by_architecture: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Evidence entry for interactivity classification.
pub struct InteractivityEvidenceReport {
    /// Render node id.
    pub render_node_id: NodeId,
    /// Interactivity kind.
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Error raised while building a report plan.
pub struct ReportPlanError {
    /// Human-readable report planning error.
    pub message: String,
}

// Constructors for report planning errors.
impl ReportPlanError {
    // Creates a report planning error from an owned or borrowed message.
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Error raised when report policy validation fails.
pub struct ReportPolicyError {
    /// Human-readable report policy error.
    pub message: String,
}

// Constructors for report policy errors.
impl ReportPolicyError {
    // Creates a report policy error from an owned or borrowed message.
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
/// Inputs required to build a compiler report.
pub struct ReportInputs<'a> {
    /// Render component being reported.
    pub component: &'a RenderComponent,
    /// HTML plan.
    pub html: &'a HtmlPlan,
    /// CSS plan.
    pub css: &'a CssPlan,
    /// Wasm plan.
    pub wasm: &'a WasmPlan,
    /// Binding plan.
    pub bindings: &'a BindingPlan,
    /// Tailwind plan.
    pub tailwind: &'a TailwindPlan,
    /// Interactivity plan.
    pub interactivity: &'a InteractivityPlan,
    /// Patch plan.
    pub patch_plan: &'a PatchPlan,
    /// Wasm loading manifest.
    pub wasm_loading: &'a WasmLoadingManifest,
    /// Source label.
    pub source: &'a str,
}

/// Builds a compiler report from all artifact plans.
pub fn plan_report(inputs: ReportInputs<'_>) -> Result<ReportPlan, ReportPlanError> {
    let ReportInputs {
        component,
        html,
        css,
        wasm,
        bindings,
        tailwind,
        interactivity,
        patch_plan,
        wasm_loading,
        source,
    } = inputs;
    let html_output = emit_html_document(html);
    let css_output = emit_css(css);
    let critical_css_output = emit_critical_css(css);
    let deferred_css_output = emit_deferred_css(css);
    let requires_wasm = !wasm.handlers.is_empty()
        || interactivity
            .nodes
            .iter()
            .any(|node| node.kind == InteractivityKind::Interactive);
    let mut features = vec![
        FeatureReport {
            name: "html".to_string(),
            strategy: "native_html".to_string(),
        },
        FeatureReport {
            name: "seo_metadata".to_string(),
            strategy: "static_head_html".to_string(),
        },
        FeatureReport {
            name: "css".to_string(),
            strategy: "native_css".to_string(),
        },
    ];
    if requires_wasm {
        features.push(FeatureReport {
            name: "handler".to_string(),
            strategy: "wasm".to_string(),
        });
    }
    if !bindings.bindings.is_empty() {
        features.push(FeatureReport {
            name: "event_binding".to_string(),
            strategy: "wasm+web_api_binding".to_string(),
        });
    }
    let handlers = wasm
        .handlers
        .iter()
        .map(|handler| {
            let render_node_id = bindings
                .bindings
                .iter()
                .find(|binding| binding.wasm_entrypoint == handler.entrypoint)
                .map(|binding| binding.render_node_id)
                .ok_or_else(|| {
                    ReportPlanError::new(format!(
                        "Missing RenderIR NodeId evidence for handler `{}`.",
                        handler.entrypoint
                    ))
                })?;

            Ok(HandlerEvidenceReport {
                event: handler.event_name.clone(),
                entrypoint: handler.entrypoint.clone(),
                render_node_id,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(ReportPlan {
        schema_version: "wex.report.v1".to_string(),
        compiler: CompilerReport {
            name: "wexc".to_string(),
            version: "0.1.0".to_string(),
        },
        component: ComponentReport {
            name: component.name.clone(),
            source: source.to_string(),
        },
        outputs: OutputReport {
            html: format!("{}.html", component.name),
            css: format!("{}.css", component.name),
            deferred_css: format!("{}.deferred.css", component.name),
            sitemap: sitemap_output_name(html),
            wasm: optional_wasm_output(requires_wasm, component.name.as_str(), ".wasm"),
            bindings: format!("{}.bindings.json", component.name),
            patch_plan: format!("{}.patch.json", component.name),
            patch_buffer_compact: format!("{}.patchc.json", component.name),
            wasm_loading_manifest: optional_wasm_output(
                requires_wasm,
                component.name.as_str(),
                ".wexload.json",
            ),
            runtime_adapter: optional_wasm_output(
                requires_wasm,
                component.name.as_str(),
                ".runtime.json",
            ),
            runtime_adapter_compact: optional_wasm_output(
                requires_wasm,
                component.name.as_str(),
                ".runtimec.json",
            ),
            browser_host_adapter: optional_wasm_output(
                requires_wasm,
                component.name.as_str(),
                ".host.js",
            ),
        },
        core: CoreReport {
            js_dependency: Vec::new(),
            js_dependency_bytes: 0,
            uses_application_js: false,
            uses_js_framework_runtime: false,
            community_extensions_js: CommunityExtensionsReport {
                allowed: true,
                core: false,
            },
        },
        capability_tables: CapabilityTablesReport {
            html_capabilities: "html_capabilities.v1".to_string(),
            css_capabilities: "css_capabilities.v1".to_string(),
            web_api_bindings: "web_api_bindings.v1".to_string(),
            browser_baseline: "browser_baseline.v1".to_string(),
        },
        baseline: {
            let baseline = BrowserBaseline::v1();
            BrowserBaselineReport {
                name: baseline.name.to_string(),
                version: baseline.version.to_string(),
                requires_wasm,
                requires_event_target: !bindings.bindings.is_empty(),
            }
        },
        features,
        seo: {
            let seo = html.seo.as_ref();
            SeoReport {
                prerendered_html: true,
                head_static: true,
                title: seo
                    .map(|metadata| metadata.title.clone())
                    .unwrap_or_else(|| component.name.clone()),
                description: seo.and_then(|metadata| metadata.description.clone()),
                canonical: seo.and_then(|metadata| metadata.canonical.clone()),
                lang: seo
                    .map(|metadata| metadata.lang.clone())
                    .unwrap_or_else(|| "en".to_string()),
                image: seo.and_then(|metadata| metadata.image.clone()),
                sitemap: seo
                    .map(|metadata| metadata.sitemap.clone())
                    .unwrap_or_else(|| "/sitemap-index.xml".to_string()),
                open_graph: seo.is_some(),
                social_preview_static: seo.is_some(),
            }
        },
        performance: PerformanceReport {
            hydration: HydrationReport {
                static_nodes: interactivity
                    .nodes
                    .iter()
                    .filter(|node| node.kind == InteractivityKind::Static)
                    .map(|node| node.node_id)
                    .collect(),
                interactive_nodes: interactivity
                    .nodes
                    .iter()
                    .filter(|node| node.kind == InteractivityKind::Interactive)
                    .map(|node| node.node_id)
                    .collect(),
                strategy: "none_for_static_nodes".to_string(),
            },
            initial_transfer: InitialTransferReport {
                html_bytes: html_output.len() as u64,
                css_bytes: css_output.len() as u64,
                critical_css_bytes: critical_css_output.len() as u64,
                deferred_css_bytes: deferred_css_output.len() as u64,
                wasm_bytes: 0,
                js_bytes: 0,
                compressed_estimate: CompressedEstimateReport {
                    brotli_bytes: None,
                    gzip_bytes: None,
                    measured: false,
                },
            },
            loading: LoadingReport {
                lcp_candidate_node_id: first_image_node_id(&html.root),
                lcp_resource_discoverable_from_html: first_image_node_id(&html.root).is_some(),
                lcp_resource_fetchpriority: "auto".to_string(),
                render_blocking_css_bytes: critical_css_output.len() as u64,
                parser_blocking_script_bytes: 0,
                wasm_blocks_first_render: wasm_loading.blocks_first_render,
                wasm_instantiate_strategy: wasm_loading.instantiate.clone(),
                wasm_mime_required: wasm_loading.mime.clone(),
                wasm_fallback: wasm_loading.fallback.clone(),
                wasm_lazy_trigger_events: wasm_loading.trigger_events.clone(),
                wasm_readiness_contract: wasm_loading.readiness_contract.clone(),
            },
            runtime: RuntimeReport {
                interactive_nodes: interactivity
                    .nodes
                    .iter()
                    .filter(|node| node.kind == InteractivityKind::Interactive)
                    .map(|node| node.node_id)
                    .collect(),
                event_listener_count: bindings
                    .bindings
                    .iter()
                    .filter(|binding| binding.name == "listener.attach")
                    .count() as u32,
                host_boundary_call_sites: bindings
                    .bindings
                    .iter()
                    .filter(|binding| binding.name == "dom.apply_patch_batch")
                    .count() as u32,
                patch_ops_max_per_interaction: patch_plan.max_ops_per_interaction,
                dom_batching_strategy: patch_plan.batching_strategy.clone(),
                long_task_budget_ms: 50,
                inp_budget_ms: 200,
            },
            memory: MemoryReport {
                component_instances: if interactivity
                    .nodes
                    .iter()
                    .any(|node| node.kind == InteractivityKind::Interactive)
                {
                    1
                } else {
                    0
                },
                dom_handles: bindings
                    .bindings
                    .iter()
                    .filter(|binding| binding.name == "dom.handle")
                    .count() as u32,
                dom_handle_policy: bindings
                    .dom_handles
                    .iter()
                    .map(dom_handle_memory_report)
                    .collect(),
                listener_cleanup_complete: listener_cleanup_complete(bindings),
                patch_buffer_reused: !patch_plan.ops.is_empty(),
            },
        },
        evidence: EvidenceReport {
            html_nodes: collect_html_node_evidence(&html.root),
            inline_styles: css
                .inline_styles
                .iter()
                .map(|style| NodeEvidenceReport {
                    render_node_id: style.node_id,
                })
                .collect(),
            tailwind_classes: tailwind
                .classes
                .iter()
                .map(|class| NodeEvidenceReport {
                    render_node_id: class.node_id,
                })
                .collect(),
            handlers,
            bindings: bindings
                .bindings
                .iter()
                .map(|binding| BindingEvidenceReport {
                    name: binding.name.clone(),
                    render_node_id: binding.render_node_id,
                    wasm_entrypoint: binding.wasm_entrypoint.clone(),
                    cleanup_required: binding.cleanup_required,
                    approved_by_architecture: binding.approved_by_architecture,
                })
                .collect(),
            interactivity: interactivity
                .nodes
                .iter()
                .map(|node| InteractivityEvidenceReport {
                    render_node_id: node.node_id,
                    kind: interactivity_kind_to_report(node.kind).to_string(),
                })
                .collect(),
        },
    })
}

// Returns a Wasm-related output name only when the component requires Wasm.
fn optional_wasm_output(requires_wasm: bool, component_name: &str, suffix: &str) -> String {
    if requires_wasm {
        format!("{component_name}{suffix}")
    } else {
        String::new()
    }
}

// Derives the sitemap output path from SEO metadata or the default sitemap name.
fn sitemap_output_name(html: &HtmlPlan) -> String {
    html.seo
        .as_ref()
        .map(|seo| seo.sitemap.trim_start_matches('/').to_string())
        .filter(|sitemap| !sitemap.trim().is_empty())
        .unwrap_or_else(|| "sitemap-index.xml".to_string())
}

// Finds the first image node as a simple LCP candidate heuristic.
fn first_image_node_id(node: &HtmlNodePlan) -> Option<NodeId> {
    if let crate::emit_html::HtmlNodeKind::Element { tag } = &node.kind {
        if tag == "img" {
            return Some(node.node_id);
        }
    }

    node.children.iter().find_map(first_image_node_id)
}

// Checks that every listener attach has a cleanup-required detach binding.
fn listener_cleanup_complete(bindings: &BindingPlan) -> bool {
    let attach_count = bindings
        .bindings
        .iter()
        .filter(|binding| binding.name == "listener.attach")
        .count();
    let detach_count = bindings
        .bindings
        .iter()
        .filter(|binding| binding.name == "listener.detach" && binding.cleanup_required)
        .count();

    attach_count == detach_count
}

// Converts a binding-layer DOM handle need into report memory evidence.
fn dom_handle_memory_report(handle: &DomHandleNeed) -> DomHandleMemoryReport {
    DomHandleMemoryReport {
        handle_id: handle.handle_id.clone(),
        render_node_id: handle.render_node_id,
        owner: handle.owner.clone(),
        lifetime: handle.lifetime.clone(),
        opaque: handle.opaque,
        exported: handle.exported,
        cleanup_binding: handle.cleanup_binding.clone(),
    }
}

/// Validates architecture policy invariants recorded in a report.
pub fn validate_report_policy(plan: &ReportPlan) -> Result<(), ReportPolicyError> {
    if !plan.core.js_dependency.is_empty() {
        return Err(ReportPolicyError::new(format!(
            "Report policy failed: core JS dependency must be empty, found {:?}.",
            plan.core.js_dependency
        )));
    }

    if plan.core.js_dependency_bytes != 0 {
        return Err(ReportPolicyError::new(format!(
            "Report policy failed: core JS dependency bytes must be 0, found {}.",
            plan.core.js_dependency_bytes
        )));
    }

    if plan.core.uses_application_js {
        return Err(ReportPolicyError::new(
            "Report policy failed: application JS is not allowed in core.",
        ));
    }

    if plan.core.uses_js_framework_runtime {
        return Err(ReportPolicyError::new(
            "Report policy failed: JS framework runtime is not allowed in core.",
        ));
    }

    if plan.performance.initial_transfer.js_bytes != 0 {
        return Err(ReportPolicyError::new(format!(
            "Report policy failed: core JS transfer bytes must be 0, found {}.",
            plan.performance.initial_transfer.js_bytes
        )));
    }

    if plan.performance.loading.parser_blocking_script_bytes != 0 {
        return Err(ReportPolicyError::new(format!(
            "Report policy failed: parser blocking script bytes must be 0, found {}.",
            plan.performance.loading.parser_blocking_script_bytes
        )));
    }

    if plan.performance.loading.wasm_blocks_first_render {
        return Err(ReportPolicyError::new(
            "Report policy failed: Wasm must not block first render by default.",
        ));
    }

    if !plan.performance.memory.listener_cleanup_complete {
        return Err(ReportPolicyError::new(
            "Report policy failed: listener cleanup is incomplete.",
        ));
    }

    for binding in &plan.evidence.bindings {
        if !binding.approved_by_architecture {
            return Err(ReportPolicyError::new(format!(
                "Report policy failed: binding `{}` is not approved by architecture.",
                binding.name
            )));
        }
        if !is_web_api_binding_supported(&binding.name) {
            return Err(ReportPolicyError::new(format!(
                "Report policy failed: binding `{}` is not in web_api_bindings.v1.",
                binding.name
            )));
        }
    }

    for feature in &plan.features {
        if feature.strategy == "optional_javascript" {
            return Err(ReportPolicyError::new(format!(
                "Report policy failed: feature `{}` uses optional_javascript in core.",
                feature.name
            )));
        }
        if !is_report_strategy_allowed(&feature.strategy) {
            return Err(ReportPolicyError::new(format!(
                "Report policy failed: feature `{}` uses unsupported strategy `{}`.",
                feature.name, feature.strategy
            )));
        }
    }

    Ok(())
}

/// Validates report policy plus required artifact presence for a build.
pub fn validate_build_artifact_policy(
    plan: &ReportPlan,
    wasm_artifact_written: bool,
) -> Result<(), ReportPolicyError> {
    validate_report_policy(plan)?;

    let requires_wasm = !plan.evidence.handlers.is_empty()
        || plan
            .evidence
            .interactivity
            .iter()
            .any(|node| node.kind == "interactive");

    if requires_wasm && plan.outputs.wasm.is_empty() {
        return Err(ReportPolicyError::new(
            "Report policy failed: interactive component requires Wasm output, but report output path is empty.",
        ));
    }

    if requires_wasm && !wasm_artifact_written {
        return Err(ReportPolicyError::new(
            "Report policy failed: interactive component requires Wasm output, but no Wasm artifact was written.",
        ));
    }

    if requires_wasm && plan.performance.initial_transfer.wasm_bytes == 0 {
        return Err(ReportPolicyError::new(
            "Report policy failed: interactive component requires Wasm bytes greater than 0.",
        ));
    }

    Ok(())
}

/// Records the measured Wasm artifact size in an existing report plan.
pub fn record_wasm_artifact_size(plan: &mut ReportPlan, wasm_bytes: u64) {
    plan.performance.initial_transfer.wasm_bytes = wasm_bytes;
}

/// Returns total initial transfer bytes counted by the report.
pub fn initial_transfer_bytes(plan: &ReportPlan) -> u64 {
    let transfer = &plan.performance.initial_transfer;
    transfer.html_bytes + transfer.css_bytes + transfer.wasm_bytes + transfer.js_bytes
}

/// Validates the total initial transfer byte budget.
pub fn validate_initial_transfer_budget(
    plan: &ReportPlan,
    max_initial_bytes: u64,
) -> Result<(), ReportPolicyError> {
    let actual = initial_transfer_bytes(plan);
    if actual > max_initial_bytes {
        return Err(ReportPolicyError::new(format!(
            "Report policy failed: initial transfer budget exceeded, found {actual} bytes with max {max_initial_bytes} bytes.",
        )));
    }

    Ok(())
}

/// Validates the critical CSS byte budget.
pub fn validate_critical_css_budget(
    plan: &ReportPlan,
    max_critical_css_bytes: u64,
) -> Result<(), ReportPolicyError> {
    let actual = plan.performance.initial_transfer.critical_css_bytes;
    if actual > max_critical_css_bytes {
        return Err(ReportPolicyError::new(format!(
            "Report policy failed: critical CSS budget exceeded, found {actual} bytes with max {max_critical_css_bytes} bytes.",
        )));
    }

    Ok(())
}

/// Validates the Wasm artifact size budget.
pub fn validate_wasm_size_budget(
    plan: &ReportPlan,
    max_wasm_bytes: u64,
) -> Result<(), ReportPolicyError> {
    let actual = plan.performance.initial_transfer.wasm_bytes;
    if actual > max_wasm_bytes {
        return Err(ReportPolicyError::new(format!(
            "Report policy failed: Wasm size budget exceeded, found {actual} bytes with max {max_wasm_bytes} bytes.",
        )));
    }

    Ok(())
}

/// Validates the host boundary call-site budget.
pub fn validate_host_boundary_call_budget(
    plan: &ReportPlan,
    max_host_boundary_calls: u32,
) -> Result<(), ReportPolicyError> {
    let actual = plan.performance.runtime.host_boundary_call_sites;
    if actual > max_host_boundary_calls {
        return Err(ReportPolicyError::new(format!(
            "Report policy failed: host boundary call budget exceeded, found {actual} call sites with max {max_host_boundary_calls} call sites.",
        )));
    }

    Ok(())
}

// Collects render node evidence from an HTML plan tree.
fn collect_html_node_evidence(node: &HtmlNodePlan) -> Vec<NodeEvidenceReport> {
    let mut nodes = vec![NodeEvidenceReport {
        render_node_id: node.node_id,
    }];
    for child in &node.children {
        nodes.extend(collect_html_node_evidence(child));
    }
    nodes
}

// Converts interactivity kinds into report string values.
fn interactivity_kind_to_report(kind: InteractivityKind) -> &'static str {
    match kind {
        InteractivityKind::Static => "static",
        InteractivityKind::Dynamic => "dynamic",
        InteractivityKind::Interactive => "interactive",
    }
}
