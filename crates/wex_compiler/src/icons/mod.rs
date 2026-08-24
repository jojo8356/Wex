//! Lucide Icon provider and SVG rendering engine for Wex.

pub mod lucide;

pub use lucide::lucide_svg_paths;

// Quality-lint function: render_icon_svg.
/// Renders an inline SVG for an icon node with Lucide paths and given attributes.
pub fn render_icon_svg(node_id: u64, name: &str, attrs: &[(&str, &str)]) -> String {
    let mut size = "24";
    let mut stroke_width = "2";
    let mut class_attr = "";
    let mut aria_label_attr = "";
    let mut role_attr = "";

    for (k, v) in attrs {
        match *k {
            "size" => size = *v,
            "stroke-width" => stroke_width = *v,
            "class" => class_attr = *v,
            "aria-label" => aria_label_attr = *v,
            "role" => role_attr = *v,
            _ => {}
        }
    }

    let paths = match lucide_svg_paths(name) {
        Some(p) => p,
        None => {
            // Fallback for unrecognized icon name
            return format!(
                r#"<span data-wex-node-id="{node_id}" data-icon="{name}" aria-hidden="true"></span>"#
            );
        }
    };

    let mut svg = String::with_capacity(128 + paths.len());
    svg.push_str("<svg data-wex-node-id=\"");
    svg.push_str(&node_id.to_string());
    svg.push_str("\" xmlns=\"http://www.w3.org/2000/svg\"");

    if !size.is_empty() && size != "24" {
        svg.push_str(" width=\"");
        svg.push_str(size);
        svg.push_str("\" height=\"");
        svg.push_str(size);
        svg.push('"');
    }

    svg.push_str(" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"");
    svg.push_str(stroke_width);
    svg.push_str("\" stroke-linecap=\"round\" stroke-linejoin=\"round\"");

    if !class_attr.is_empty() {
        svg.push_str(" class=\"");
        svg.push_str(class_attr);
        svg.push('"');
    }

    if !aria_label_attr.is_empty() {
        svg.push_str(" role=\"");
        svg.push_str(if role_attr.is_empty() { "img" } else { role_attr });
        svg.push_str("\" aria-label=\"");
        svg.push_str(aria_label_attr);
        svg.push('"');
    } else {
        svg.push_str(" aria-hidden=\"true\"");
    }

    svg.push('>');
    svg.push_str(paths);
    svg.push_str("</svg>");
    svg
}
