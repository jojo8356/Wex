use wex_compiler::{
    check_program, emit_html, emit_html_document, emit_html_document_with_assets,
    emit_html_plan_json, emit_sitemap_xml, lower_program_to_render_ir, parse_source, plan_html,
    HtmlDocumentAssets, HtmlNodeKind, HydrationStrategy, SourceFile,
};

// Test scenario: product_card_emits_direct_html_fragment.
#[test]
// Test helper: product_card_emits_direct_html_fragment.
fn product_card_emits_direct_html_fragment() {
    let plan = product_card_html_plan();
    let html = emit_html(&plan);

    assert!(html.contains("<article"));
    assert!(html.contains("data-wex-node-id="));
    assert!(html.contains("data-wex-hydration=\"runtime-boundary\""));
    assert!(html.contains("<img"));
    assert!(html.contains("src=\"{{product.imageUrl}}\""));
    assert!(html.contains("alt=\"Photo\""));
    assert!(html.contains("{{product.name}}"));
    assert!(html.contains("Indisponible"));
    assert!(html.contains("Ajouter"));
}

// Test scenario: dynamic_text_nodes_are_addressable_for_state_patches.
#[test]
// Test helper: dynamic_text_nodes_are_addressable_for_state_patches.
fn dynamic_text_nodes_are_addressable_for_state_patches() {
    let source = SourceFile::new(
        "ClickCounter.wex",
        "page ClickCounter { state count: Int = 0 view { button(onClick: event => count = count + 1) { text(\"Increment\") } text(count) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let plan = plan_html(&render.components[0]).expect("html plan");
    let html = emit_html(&plan);

    assert!(html.contains("<span data-wex-node-id="));
    assert!(html.contains(">0</span>"));
}

// Test scenario: product_card_emits_astro_like_static_seo_document.
#[test]
// Test helper: product_card_emits_astro_like_static_seo_document.
fn product_card_emits_astro_like_static_seo_document() {
    let plan = product_card_html_plan();
    let html = emit_html_document(&plan);

    assert!(html.starts_with("<!doctype html><html lang=\"fr\"><head>"));
    assert!(html.contains("<title>ProductCard - Wex</title>"));
    assert!(html.contains(
        r#"<meta name="description" content="Page produit prerendered avec SEO statique Wex.">"#
    ));
    assert!(html.contains(r#"<link rel="canonical" href="https://wex.dev/products/product-card">"#));
    assert!(html.contains(r#"<link rel="sitemap" href="/sitemap-index.xml">"#));
    assert!(html.contains(r#"<meta property="og:title" content="ProductCard - Wex">"#));
    assert!(html.contains("</head><body><article"));
    assert!(!html.contains("<script"));
}

// Test scenario: interactive_document_assets_emit_browser_runtime_bootstrap.
#[test]
// Test helper: interactive_document_assets_emit_browser_runtime_bootstrap.
fn interactive_document_assets_emit_browser_runtime_bootstrap() {
    let plan = product_card_html_plan();
    let html = emit_html_document_with_assets(
        &plan,
        &HtmlDocumentAssets {
            stylesheet_href: Some("./ProductCard.css".to_string()),
            host_adapter_src: Some("./ProductCard.host.js".to_string()),
            runtime_bootstrap_src: Some("./ProductCard.bootstrap.js".to_string()),
            runtime_adapter_src: Some("./ProductCard.runtimec.json".to_string()),
            patch_buffer_src: Some("./ProductCard.patchc.json".to_string()),
            wasm_src: Some("./ProductCard.wasm".to_string()),
        },
    );

    assert!(html.contains(r#"<link rel="stylesheet" href="./ProductCard.css">"#));
    assert!(html.contains(r#"data-wex-runtime-bootstrap="true""#));
    assert!(html.contains(r#"src="./ProductCard.bootstrap.js""#));
    assert!(html.contains(r#"data-wex-host="./ProductCard.host.js""#));
    assert!(html.contains(r#"data-wex-wasm="./ProductCard.wasm""#));
    assert!(html.contains(r#"data-wex-runtime="./ProductCard.runtimec.json""#));
    assert!(html.contains(r#"data-wex-patch="./ProductCard.patchc.json""#));
    assert!(!html.contains(r#"await import("#));
    assert!(!html.contains(r#"__WEX_BROWSER_HOST_ADAPTER__.bootstrap"#));
    assert!(!html.contains(r#"DOMContentLoaded"#));
    assert!(!html.contains(r#"WebAssembly.instantiateStreaming"#));
}

// Test scenario: sitemap_uses_explicit_canonical_without_inventing_default_domain.
#[test]
// Test helper: sitemap_uses_explicit_canonical_without_inventing_default_domain.
fn sitemap_uses_explicit_canonical_without_inventing_default_domain() {
    let plan = product_card_html_plan();
    let sitemap = emit_sitemap_xml(&plan, "ProductCard.html");

    assert!(sitemap.contains("<loc>https://wex.dev/products/product-card</loc>"));
    assert!(!sitemap.contains("wex.local"));
}

// Test scenario: sitemap_without_canonical_does_not_invent_default_domain.
#[test]
// Test helper: sitemap_without_canonical_does_not_invent_default_domain.
fn sitemap_without_canonical_does_not_invent_default_domain() {
    let source = SourceFile::new(
        "ProductList.wex",
        include_str!("../../../fixtures/ProductList.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let plan = plan_html(&render.components[0]).expect("html plan");
    let sitemap = emit_sitemap_xml(&plan, "NoCanonical.html");

    assert!(sitemap.starts_with(r#"<?xml version="1.0" encoding="UTF-8"?>"#));
    assert!(sitemap.contains(r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#));
    assert!(!sitemap.contains("<loc>"));
    assert!(!sitemap.contains("wex.local"));
}

// Test scenario: static_nodes_are_marked_hydration_none.
#[test]
// Test helper: static_nodes_are_marked_hydration_none.
fn static_nodes_are_marked_hydration_none() {
    let plan = product_card_html_plan();
    let nodes = flatten_html_nodes(&plan.root);

    assert!(nodes.iter().any(|node| {
        matches!(node.kind, HtmlNodeKind::Element { ref tag } if tag == "img")
            && node.hydration == HydrationStrategy::None
    }));
    assert!(nodes.iter().any(|node| {
        matches!(node.kind, HtmlNodeKind::Text { .. }) && node.hydration == HydrationStrategy::None
    }));
}

// Test scenario: escapes_text_and_attribute_values.
#[test]
// Test helper: escapes_text_and_attribute_values.
fn escapes_text_and_attribute_values() {
    let source = SourceFile::new(
        "escaping.wex",
        "client component Escaping() { view { article(data-title: \"<bad&attr>\") { text(\"<hello & bye>\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let plan = plan_html(&render.components[0]).expect("html plan");
    let html = emit_html(&plan);

    assert!(html.contains("data-title=\"&lt;bad&amp;attr&gt;\""));
    assert!(html.contains("&lt;hello &amp; bye&gt;"));
    assert!(!html.contains("<hello & bye>"));
}

// Test scenario: event_handlers_are_not_serialized_as_html_attributes.
#[test]
// Test helper: event_handlers_are_not_serialized_as_html_attributes.
fn event_handlers_are_not_serialized_as_html_attributes() {
    let plan = product_card_html_plan();
    let html = emit_html(&plan);

    assert!(!html.contains("onClick"));
    assert!(!html.contains("onclick"));
    assert!(!html.contains("cart.add"));
}

// Test scenario: plus_icon_emits_lucide_compatible_svg.
#[test]
// Test helper: plus_icon_emits_lucide_compatible_svg.
fn plus_icon_emits_lucide_compatible_svg() {
    let source = SourceFile::new(
        "IconButton.wex",
        r#"client component IconButton() { view { button(aria-label: "Add card") { icon(name: "plus") { } } } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let plan = plan_html(&render.components[0]).expect("html plan");
    let html = emit_html(&plan);

    assert!(html.contains(r#"<svg data-wex-node-id=""#));
    assert!(html.contains(r#"aria-hidden="true""#));
    assert!(html.contains(r#"viewBox="0 0 24 24""#));
    assert!(html.contains(r#"stroke="currentColor""#));
    assert!(html.contains(r#"<path d="M5 12h14"></path>"#));
    assert!(html.contains(r#"<path d="M12 5v14"></path>"#));
    assert!(!html.contains("<icon"));
    assert!(!html.contains(r#"name="plus""#));
}

// Test scenario: lucide_icons_import_and_render_all_variants.
#[test]
// Test helper: lucide_icons_import_and_render_all_variants.
fn lucide_icons_import_and_render_all_variants() {
    let source = SourceFile::new(
        "IconCatalog.wex",
        r#"
import icons from "lucide"

client component IconCatalog() {
  view {
    button(aria-label: "Cart action") {
      icon(name: "cart", size: "20") { }
    }
    button(aria-label: "Delete action") {
      icon(name: "trash-2", class: "danger-icon") { }
    }
    button(aria-label: "Search action") {
      icon(name: "search") { }
    }
  }
}
"#,
    );
    let program = parse_source(&source).expect("parse");
    assert_eq!(program.items.len(), 2);
    if let Item::Import(import) = &program.items[0] {
        assert!(import.is_icons);
        assert_eq!(import.provider, "lucide");
    } else {
        panic!("expected Item::Import");
    }

    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let plan = plan_html(&render.components[0]).expect("html plan");
    let html = emit_html(&plan);

    // Cart SVG
    assert!(html.contains(r#"width="20""#));
    assert!(html.contains(r#"height="20""#));
    assert!(html.contains(r#"<circle cx="8" cy="21" r="1"></circle>"#));

    // Trash-2 SVG with class
    assert!(html.contains(r#"class="danger-icon""#));
    assert!(html.contains(r#"<path d="M3 6h18"></path>"#));

    // Search SVG
    assert!(html.contains(r#"<circle cx="11" cy="11" r="8"></circle>"#));
}

// Test scenario: html_plan_json_is_machine_readable.
#[test]
// Test helper: html_plan_json_is_machine_readable.
fn html_plan_json_is_machine_readable() {
    let plan = product_card_html_plan();
    let json = emit_html_plan_json(&plan);

    assert!(json.contains(r#""component_name":"ProductCard""#));
    assert!(json.contains(r#""seo":{"title":"ProductCard - Wex""#));
    assert!(json.contains(r#""kind":"element""#));
    assert!(json.contains(r#""tag":"article""#));
    assert!(json.contains(r#""hydration":"runtime_boundary""#));
    assert!(json.contains(r#""attrs":["#));
}

// Test scenario: product_list_emits_keyed_repeat_template_boundary.
#[test]
// Test helper: product_list_emits_keyed_repeat_template_boundary.
fn product_list_emits_keyed_repeat_template_boundary() {
    let plan = product_list_html_plan();
    let html = emit_html(&plan);

    assert!(html.contains("<template"));
    assert!(html.contains("data-wex-repeat=\"keyed\""));
    assert!(html.contains("data-wex-key-type=\"ProductId\""));
    assert!(html.contains("<article data-wex-node-id="));
    assert!(html.contains("{{product.name}}"));
    assert!(html.contains(r#"data-wex-key="product-42""#));
    assert!(html.contains(">Real Product</article>"));
    assert!(html.contains(r#"data-wex-key="product-43""#));
    assert!(html.contains(">Second Product</article>"));
    assert!(!html.contains("<script"));
}

// Test scenario: product_list_html_plan_json_declares_keyed_repeat_template.
#[test]
// Test helper: product_list_html_plan_json_declares_keyed_repeat_template.
fn product_list_html_plan_json_declares_keyed_repeat_template() {
    let plan = product_list_html_plan();
    let json = emit_html_plan_json(&plan);

    assert!(json.contains(r#""kind":"repeated_template""#));
    assert!(json.contains(r#""key_type":"ProductId""#));
    assert!(json.contains(r#""snapshot_rows":[{"key":"product-42""#));
}

// Test helper: product_card_html_plan.
fn product_card_html_plan() -> wex_compiler::HtmlPlan {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    plan_html(&render.components[0]).expect("html plan")
}

// Test helper: product_list_html_plan.
fn product_list_html_plan() -> wex_compiler::HtmlPlan {
    let source = SourceFile::new(
        "ProductList.wex",
        include_str!("../../../fixtures/ProductList.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    plan_html(&render.components[0]).expect("html plan")
}

// Test helper: flatten_html_nodes.
fn flatten_html_nodes(root: &wex_compiler::HtmlNodePlan) -> Vec<&wex_compiler::HtmlNodePlan> {
    let mut nodes = vec![root];
    for child in &root.children {
        nodes.extend(flatten_html_nodes(child));
    }
    nodes
}
