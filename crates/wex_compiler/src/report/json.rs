use super::*;
use crate::ir::NodeId;

/// Serializes a compiler report as compact JSON.
pub fn emit_report_json(plan: &ReportPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "schema_version", &plan.schema_version);
    comma(&mut json);
    json.push_str(r#""compiler":{"#);
    field_str(&mut json, "name", &plan.compiler.name);
    comma(&mut json);
    field_str(&mut json, "version", &plan.compiler.version);
    json.push('}');
    comma(&mut json);
    json.push_str(r#""component":{"#);
    field_str(&mut json, "name", &plan.component.name);
    comma(&mut json);
    field_str(&mut json, "source", &plan.component.source);
    json.push('}');
    comma(&mut json);
    json.push_str(r#""outputs":{"#);
    for (index, (artifact, output)) in plan.outputs.entries().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        field_str(&mut json, artifact.json_key(), output);
    }
    json.push('}');
    comma(&mut json);
    emit_core(&mut json, &plan.core);
    comma(&mut json);
    emit_capability_tables(&mut json, &plan.capability_tables);
    comma(&mut json);
    emit_baseline(&mut json, &plan.baseline);
    comma(&mut json);
    emit_features(&mut json, &plan.features);
    comma(&mut json);
    emit_seo(&mut json, &plan.seo);
    comma(&mut json);
    emit_performance(&mut json, &plan.performance);
    comma(&mut json);
    emit_evidence(&mut json, &plan.evidence);
    json.push('}');
    json
}

// Appends core runtime dependency facts as JSON.
fn emit_core(json: &mut String, core: &CoreReport) {
    json.push_str(r#""core":{"#);
    json.push_str(r#""js_dependency":["#);
    for (index, dependency) in core.js_dependency.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        string_value(json, dependency);
    }
    json.push(']');
    comma(json);
    field_u32(json, "js_dependency_bytes", core.js_dependency_bytes);
    comma(json);
    field_bool(json, "uses_application_js", core.uses_application_js);
    comma(json);
    field_bool(
        json,
        "uses_js_framework_runtime",
        core.uses_js_framework_runtime,
    );
    comma(json);
    json.push_str(r#""community_extensions_js":{"#);
    field_bool(json, "allowed", core.community_extensions_js.allowed);
    comma(json);
    field_bool(json, "core", core.community_extensions_js.core);
    json.push_str("}}");
}

// Appends capability table references as JSON.
fn emit_capability_tables(json: &mut String, tables: &CapabilityTablesReport) {
    json.push_str(r#""capability_tables":{"#);
    field_str(json, "html_capabilities", &tables.html_capabilities);
    comma(json);
    field_str(json, "css_capabilities", &tables.css_capabilities);
    comma(json);
    field_str(json, "web_api_bindings", &tables.web_api_bindings);
    comma(json);
    field_str(json, "browser_baseline", &tables.browser_baseline);
    json.push('}');
}

// Appends browser baseline requirements as JSON.
fn emit_baseline(json: &mut String, baseline: &BrowserBaselineReport) {
    json.push_str(r#""baseline":{"#);
    field_str(json, "name", &baseline.name);
    comma(json);
    field_str(json, "version", &baseline.version);
    comma(json);
    field_bool(json, "requires_wasm", baseline.requires_wasm);
    comma(json);
    field_bool(
        json,
        "requires_event_target",
        baseline.requires_event_target,
    );
    json.push('}');
}

// Appends feature strategy declarations as JSON.
fn emit_features(json: &mut String, features: &[FeatureReport]) {
    json.push_str(r#""features":["#);
    for (index, feature) in features.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "name", &feature.name);
        comma(json);
        field_str(json, "strategy", &feature.strategy);
        json.push('}');
    }
    json.push(']');
}

// Appends SEO report data as JSON.
fn emit_seo(json: &mut String, seo: &SeoReport) {
    json.push_str(r#""seo":{"#);
    field_bool(json, "prerendered_html", seo.prerendered_html);
    comma(json);
    field_bool(json, "head_static", seo.head_static);
    comma(json);
    field_str(json, "title", &seo.title);
    comma(json);
    match &seo.description {
        Some(description) => field_str(json, "description", description),
        None => field_null(json, "description"),
    }
    comma(json);
    match &seo.canonical {
        Some(canonical) => field_str(json, "canonical", canonical),
        None => field_null(json, "canonical"),
    }
    comma(json);
    field_str(json, "lang", &seo.lang);
    comma(json);
    match &seo.image {
        Some(image) => field_str(json, "image", image),
        None => field_null(json, "image"),
    }
    comma(json);
    field_str(json, "sitemap", &seo.sitemap);
    comma(json);
    field_bool(json, "open_graph", seo.open_graph);
    comma(json);
    field_bool(json, "social_preview_static", seo.social_preview_static);
    json.push('}');
}

// Appends performance report sections as JSON.
fn emit_performance(json: &mut String, performance: &PerformanceReport) {
    json.push_str(r#""performance":{"#);
    json.push_str(r#""hydration":{"#);
    field_node_id_array(json, "static_nodes", &performance.hydration.static_nodes);
    comma(json);
    field_node_id_array(
        json,
        "interactive_nodes",
        &performance.hydration.interactive_nodes,
    );
    comma(json);
    field_str(json, "strategy", &performance.hydration.strategy);
    json.push('}');
    comma(json);
    json.push_str(r#""initial_transfer":{"#);
    field_u64(json, "html_bytes", performance.initial_transfer.html_bytes);
    comma(json);
    field_u64(json, "css_bytes", performance.initial_transfer.css_bytes);
    comma(json);
    field_u64(
        json,
        "critical_css_bytes",
        performance.initial_transfer.critical_css_bytes,
    );
    comma(json);
    field_u64(
        json,
        "deferred_css_bytes",
        performance.initial_transfer.deferred_css_bytes,
    );
    comma(json);
    field_u64(json, "wasm_bytes", performance.initial_transfer.wasm_bytes);
    comma(json);
    field_u64(json, "js_bytes", performance.initial_transfer.js_bytes);
    comma(json);
    json.push_str(r#""compressed_estimate":{"#);
    field_optional_u64(
        json,
        "brotli_bytes",
        performance
            .initial_transfer
            .compressed_estimate
            .brotli_bytes,
    );
    comma(json);
    field_optional_u64(
        json,
        "gzip_bytes",
        performance.initial_transfer.compressed_estimate.gzip_bytes,
    );
    comma(json);
    field_bool(
        json,
        "measured",
        performance.initial_transfer.compressed_estimate.measured,
    );
    json.push('}');
    json.push('}');
    comma(json);
    emit_loading(json, &performance.loading);
    comma(json);
    emit_runtime(json, &performance.runtime);
    comma(json);
    emit_memory(json, &performance.memory);
    json.push('}');
}

// Appends loading and Wasm startup facts as JSON.
fn emit_loading(json: &mut String, loading: &LoadingReport) {
    json.push_str(r#""loading":{"#);
    match loading.lcp_candidate_node_id {
        Some(node_id) => field_node_id(json, "lcp_candidate_node_id", node_id),
        None => field_null(json, "lcp_candidate_node_id"),
    }
    comma(json);
    field_bool(
        json,
        "lcp_resource_discoverable_from_html",
        loading.lcp_resource_discoverable_from_html,
    );
    comma(json);
    field_str(
        json,
        "lcp_resource_fetchpriority",
        &loading.lcp_resource_fetchpriority,
    );
    comma(json);
    field_u64(
        json,
        "render_blocking_css_bytes",
        loading.render_blocking_css_bytes,
    );
    comma(json);
    field_u64(
        json,
        "parser_blocking_script_bytes",
        loading.parser_blocking_script_bytes,
    );
    comma(json);
    field_bool(
        json,
        "wasm_blocks_first_render",
        loading.wasm_blocks_first_render,
    );
    comma(json);
    field_str(
        json,
        "wasm_instantiate_strategy",
        &loading.wasm_instantiate_strategy,
    );
    comma(json);
    field_str(json, "wasm_mime_required", &loading.wasm_mime_required);
    comma(json);
    field_str(json, "wasm_fallback", &loading.wasm_fallback);
    comma(json);
    field_str_array(
        json,
        "wasm_lazy_trigger_events",
        &loading.wasm_lazy_trigger_events,
    );
    comma(json);
    field_str(
        json,
        "wasm_readiness_contract",
        &loading.wasm_readiness_contract,
    );
    json.push('}');
}

// Appends runtime interaction facts as JSON.
fn emit_runtime(json: &mut String, runtime: &RuntimeReport) {
    json.push_str(r#""runtime":{"#);
    field_node_id_array(json, "interactive_nodes", &runtime.interactive_nodes);
    comma(json);
    field_u32(json, "event_listener_count", runtime.event_listener_count);
    comma(json);
    field_u32(
        json,
        "host_boundary_call_sites",
        runtime.host_boundary_call_sites,
    );
    comma(json);
    field_u32(
        json,
        "patch_ops_max_per_interaction",
        runtime.patch_ops_max_per_interaction,
    );
    comma(json);
    field_str(
        json,
        "dom_batching_strategy",
        &runtime.dom_batching_strategy,
    );
    comma(json);
    field_u32(json, "long_task_budget_ms", runtime.long_task_budget_ms);
    comma(json);
    field_u32(json, "inp_budget_ms", runtime.inp_budget_ms);
    json.push('}');
}

// Appends component memory and cleanup facts as JSON.
fn emit_memory(json: &mut String, memory: &MemoryReport) {
    json.push_str(r#""memory":{"#);
    field_u32(json, "component_instances", memory.component_instances);
    comma(json);
    field_u32(json, "dom_handles", memory.dom_handles);
    comma(json);
    emit_dom_handle_policy(json, &memory.dom_handle_policy);
    comma(json);
    field_bool(
        json,
        "listener_cleanup_complete",
        memory.listener_cleanup_complete,
    );
    comma(json);
    field_bool(json, "patch_buffer_reused", memory.patch_buffer_reused);
    json.push('}');
}

// Appends DOM handle policy entries as JSON.
fn emit_dom_handle_policy(json: &mut String, handles: &[DomHandleMemoryReport]) {
    json.push_str(r#""dom_handle_policy":["#);
    for (index, handle) in handles.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "handle_id", &handle.handle_id);
        comma(json);
        field_node_id(json, "render_node_id", handle.render_node_id);
        comma(json);
        field_str(json, "owner", &handle.owner);
        comma(json);
        field_str(json, "lifetime", &handle.lifetime);
        comma(json);
        field_bool(json, "opaque", handle.opaque);
        comma(json);
        field_bool(json, "exported", handle.exported);
        comma(json);
        field_str(json, "cleanup_binding", &handle.cleanup_binding);
        json.push('}');
    }
    json.push(']');
}

// Appends cross-artifact evidence sections as JSON.
fn emit_evidence(json: &mut String, evidence: &EvidenceReport) {
    json.push_str(r#""evidence":{"#);
    emit_node_evidence_array(json, "html_nodes", &evidence.html_nodes);
    comma(json);
    emit_node_evidence_array(json, "inline_styles", &evidence.inline_styles);
    comma(json);
    emit_node_evidence_array(json, "tailwind_classes", &evidence.tailwind_classes);
    comma(json);
    emit_handler_evidence(json, &evidence.handlers);
    comma(json);
    emit_binding_evidence(json, &evidence.bindings);
    comma(json);
    emit_interactivity_evidence(json, &evidence.interactivity);
    json.push('}');
}

// Appends a node evidence array as JSON.
fn emit_node_evidence_array(json: &mut String, name: &str, nodes: &[NodeEvidenceReport]) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":["#);
    for (index, node) in nodes.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_node_id(json, "render_node_id", node.render_node_id);
        json.push('}');
    }
    json.push(']');
}

// Appends handler evidence entries as JSON.
fn emit_handler_evidence(json: &mut String, handlers: &[HandlerEvidenceReport]) {
    json.push_str(r#""handlers":["#);
    for (index, handler) in handlers.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "event", &handler.event);
        comma(json);
        field_node_id(json, "render_node_id", handler.render_node_id);
        comma(json);
        field_str(json, "entrypoint", &handler.entrypoint);
        json.push('}');
    }
    json.push(']');
}

// Appends Web API binding evidence entries as JSON.
fn emit_binding_evidence(json: &mut String, bindings: &[BindingEvidenceReport]) {
    json.push_str(r#""bindings":["#);
    for (index, binding) in bindings.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "name", &binding.name);
        comma(json);
        field_node_id(json, "render_node_id", binding.render_node_id);
        comma(json);
        field_str(json, "wasm_entrypoint", &binding.wasm_entrypoint);
        comma(json);
        field_bool(json, "cleanup_required", binding.cleanup_required);
        comma(json);
        field_bool(
            json,
            "approved_by_architecture",
            binding.approved_by_architecture,
        );
        json.push('}');
    }
    json.push(']');
}

// Appends interactivity evidence entries as JSON.
fn emit_interactivity_evidence(json: &mut String, nodes: &[InteractivityEvidenceReport]) {
    json.push_str(r#""interactivity":["#);
    for (index, node) in nodes.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_node_id(json, "render_node_id", node.render_node_id);
        comma(json);
        field_str(json, "kind", &node.kind);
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

// Appends a JSON boolean field name and value.
fn field_bool(json: &mut String, name: &str, value: bool) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(if value { "true" } else { "false" });
}

// Appends a JSON u32 field name and value.
fn field_u32(json: &mut String, name: &str, value: u32) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(&value.to_string());
}

// Appends a JSON u64 field name and value.
fn field_u64(json: &mut String, name: &str, value: u64) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(&value.to_string());
}

// Appends a JSON nullable u64 field name and value.
fn field_optional_u64(json: &mut String, name: &str, value: Option<u64>) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    match value {
        Some(value) => json.push_str(&value.to_string()),
        None => json.push_str("null"),
    }
}

// Appends a JSON null field.
fn field_null(json: &mut String, name: &str) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str("null");
}

// Appends a render node id field.
fn field_node_id(json: &mut String, name: &str, value: NodeId) {
    field_u32(json, name, value.0);
}

// Appends a render node id array field.
fn field_node_id_array(json: &mut String, name: &str, values: &[NodeId]) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":["#);
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push_str(&value.0.to_string());
    }
    json.push(']');
}

// Appends a JSON array field containing string values.
fn field_str_array(json: &mut String, name: &str, values: &[String]) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":["#);
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        string_value(json, value);
    }
    json.push(']');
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
