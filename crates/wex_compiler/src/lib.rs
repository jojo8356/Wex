//! Public API surface for the Wex compiler crates.

/// Parsed syntax tree types and AST artifact emission.
pub mod ast;
/// Benchmark planning and report helpers.
pub mod benchmark;
/// Browser/Web API binding planning.
pub mod bindings;
/// Browser host adapter emission.
pub mod browser_host_adapter;
/// Static browser capability tables.
pub mod capabilities;
/// Semantic checking from HIR to checked program data.
pub mod check;
/// Structured compiler diagnostics.
pub mod diagnostic;
/// CSS planning and emission.
pub mod emit_css;
/// HTML planning and emission.
pub mod emit_html;
/// Wasm runtime planning, generation, and build helpers.
pub mod emit_wasm;
/// High-level intermediate representation lowering.
pub mod hir;
/// Lucide Icon catalog and rendering engine.
pub mod icons;
/// Interactivity classification for render nodes.
pub mod interactivity;
/// Render IR types and artifact emission.
pub mod ir;
/// HIR-to-render-IR lowering.
pub mod lower;
/// Name collection and lookup graph.
pub mod name_graph;
/// Keyed-list patch planning.
pub mod patch_plan;
/// Compiler report and budget policy planning.
pub mod report;
/// Runtime adapter planning.
pub mod runtime_adapter;
/// Schema graph artifact emission.
pub mod schema;
/// Schema boundary planning for strict input validation.
pub mod schema_boundary;
/// Lexer, parser, and source span primitives.
pub mod syntax;
/// Tailwind class planning.
pub mod tailwind_adapter;
/// Typed IR lowering and artifact emission.
pub mod typed_ir;
/// Wasm loading manifest planning.
pub mod wasm_loading;
/// Wex MIR planning for runtime behavior.
pub mod wex_mir;

pub use ast::{
    emit_ast_json, Attribute, AttributeValue, BinaryOp, BlockShell, ClientComponentDecl,
    ComponentBody, ElementNode, Expr, FieldDecl, FixtureDecl, FixtureField, FixtureValue,
    FragmentNode, Identifier, IfNode, ImportDecl, InlineStyleBlock, Item, MatchArm, MatchNode,
    MatchPattern, MediaRule, PageDecl, ParamDecl, Program, SeoDecl, SeoField, StateDecl,
    StyleDeclaration, StyleItem, StyleRule, StyleSheet, TailwindClassItem, TailwindClassSet,
    TextNode, TokenDecl, TokenSheet, TypeAliasDecl, TypeCheckArg, TypeCheckDecl, TypeDecl,
    TypeExpr, ViewBlock, ViewNode,
};
pub use benchmark::{
    emit_benchmark_run_json, emit_benchmark_suite_json, plan_default_benchmark_suite,
    BenchmarkRunMetrics, BenchmarkRunReport, BenchmarkRunVerdict, BenchmarkScenarioPlan,
    BenchmarkSuitePlan,
};
pub use bindings::{
    emit_bindings_json, plan_bindings, validate_binding_allowlist, BindingPlan, BindingPlanError,
    DomHandleNeed, WebApiBindingNeed,
};
pub use browser_host_adapter::{
    emit_browser_host_adapter_js, plan_browser_host_adapter, plan_browser_host_adapter_with_patch,
    BrowserHostAdapterPlan, BrowserHostImportPlan, DirectHostPlan,
};
pub use capabilities::{
    browser_baseline_v1_json, css_capabilities_v1_json, html_capabilities_v1_json,
    is_css_capability_supported, is_html_capability_supported, is_report_strategy_allowed,
    is_web_api_binding_supported, web_api_bindings_v1_json, BrowserBaseline,
};
pub use check::{
    check_hir_program, check_hir_program_with_name_graph, check_program, CheckedComponent,
    CheckedExpr, CheckedProgram, HandlerBinding,
};
pub use diagnostic::{Diagnostic, DiagnosticCode, Severity, DIAGNOSTIC_SCHEMA_VERSION};
pub use emit_css::{
    emit_critical_css, emit_css, emit_css_plan_json, emit_deferred_css, plan_css,
    CssDeclarationPlan, CssEmitError, CssPlan, CssRulePlan, InlineStylePlan,
};
pub use emit_html::{
    emit_html, emit_html_document, emit_html_document_with_assets, emit_html_plan_json,
    emit_runtime_bootstrap_js, emit_sitemap_xml, plan_html, HtmlAttributePlan, HtmlDocumentAssets,
    HtmlEmitError, HtmlNodeKind, HtmlNodePlan, HtmlPlan, HydrationStrategy,
};
pub use emit_wasm::{
    build_wasm_plan, emit_wasm_plan_json, plan_static_wasm_from_wex_mir, plan_wasm,
    plan_wasm_from_wex_mir, WasmBuildError, WasmBuildOutput, WasmHandlerPlan, WasmKeyedListPlan,
    WasmKeyedListSnapshotRow, WasmPlan,
};
pub use hir::{
    emit_hir_json, lower_program_to_hir, HirComponent, HirElementNode, HirFieldDecl,
    HirFixtureDecl, HirFixtureField, HirFixtureValue, HirFixtureValueKind, HirForNode,
    HirFragmentNode, HirHandlerFact, HirIfNode, HirMatchArm, HirMatchNode, HirParam, HirProgram,
    HirSeoDecl, HirSeoField, HirStateDecl, HirTextNode, HirTypeAliasDecl, HirTypeCheckArg,
    HirTypeCheckDecl, HirTypeDecl, HirViewNode,
};
pub use interactivity::{
    split_interactivity, InteractivityKind, InteractivityNode, InteractivityPlan,
};
pub use ir::{
    emit_render_ir_json, A11yFacts, CheckedAttribute, CheckedAttributeValue, ClassBinding,
    ComponentEvidence, Escaping, NodeId, RenderComponent, RenderNode, RenderNodeKind,
    RenderProgram, RenderProp, RepeatSnapshotRow, RepeatSource, SecurityEvidence, SeoMetadata,
    Staticness,
};
pub use lower::{
    lower_hir_to_render_ir, lower_hir_to_render_ir_with_typed_ir, lower_program_to_render_ir,
    lower_program_to_render_ir_with_typed_ir, LoweringError,
};
pub use name_graph::{
    build_name_graph, emit_name_graph_json, ComponentNameEntry, FieldNameEntry, NameEntry,
    NameGraph, TypeAliasNameEntry, TypeCheckArgNameEntry, TypeCheckNameEntry, TypeNameEntry,
};
pub use patch_plan::{
    emit_patch_buffer_compact_json, emit_patch_plan_json, plan_patch_from_wex_mir,
    KeyedListPatchPlan, PatchBufferOpPlan, PatchBufferPlan, PatchOpPlan, PatchPlan,
};
pub use report::{
    emit_report_json, initial_transfer_bytes, plan_report, record_wasm_artifact_size,
    validate_build_artifact_policy, validate_critical_css_budget,
    validate_host_boundary_call_budget, validate_initial_transfer_budget, validate_report_policy,
    validate_wasm_size_budget, BindingEvidenceReport, BrowserBaselineReport,
    CapabilityTablesReport, CommunityExtensionsReport, CompilerReport, ComponentReport,
    CompressedEstimateReport, CoreReport, DomHandleMemoryReport, EvidenceReport, FeatureReport,
    HandlerEvidenceReport, HydrationReport, InitialTransferReport, InteractivityEvidenceReport,
    LoadingReport, MemoryReport, NodeEvidenceReport, OutputArtifact, OutputReport,
    PerformanceReport, ReportInputs, ReportPlan, ReportPlanError, ReportPolicyError, RuntimeReport,
    SeoReport,
};
pub use runtime_adapter::{
    emit_runtime_adapter_compact_json, emit_runtime_adapter_json, plan_runtime_adapter,
    RuntimeAdapterPlan, RuntimeCleanupBinding, RuntimeDispatchBinding, RuntimeDomHandlePolicy,
    RuntimeKeyedListPatch, RuntimeListenerBinding,
};
pub use schema::{emit_schema_graph_json, SCHEMA_GRAPH_VERSION};
pub use schema_boundary::{
    emit_schema_boundary_plan_json, plan_schema_boundary, SchemaBoundaryCheck, SchemaBoundaryField,
    SchemaBoundaryPlan, SchemaBoundarySchema, SchemaBoundarySchemaKind, SCHEMA_BOUNDARY_VERSION,
};
pub use syntax::{
    emit_tokens_json, lex_source, parse_source, LineColumn, SourceFile, SourceId, SourceSpan,
    Token, TokenKind,
};
pub use tailwind_adapter::{plan_tailwind, TailwindAdapterError, TailwindClassPlan, TailwindPlan};
pub use typed_ir::{
    emit_typed_ir_json, lower_checked_program_to_typed_ir, TypedComponent, TypedExpression,
    TypedHandler, TypedProgram,
};
pub use wasm_loading::{
    emit_wasm_loading_manifest_json, plan_static_wasm_loading_manifest, plan_wasm_loading_manifest,
    WasmLoadingManifest,
};
pub use wex_mir::{
    emit_wex_mir_json, plan_wex_mir, WexMirBasicBlock, WexMirComponent, WexMirError, WexMirHandler,
    WexMirKeyedList, WexMirKeyedListSnapshotRow, WexMirStatement, WexMirTerminator,
};
