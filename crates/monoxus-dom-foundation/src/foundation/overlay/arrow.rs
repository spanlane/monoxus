use dioxus::prelude::*;

use crate::foundation::compose::{
    join_styles, merge_attributes_with_part, merge_global_attributes,
};

use super::floating::{
    FloatingArrowPosition, PlacementAlign, PlacementSide, compute_arrow_wrapper_style,
};

/// Plain Rust specification for [`render_floating_arrow`] (zero internal `#[component]` overhead,
/// compliant with `Dioxus #5894`).
#[doc(hidden)]
pub struct FloatingArrowSpec {
    pub id: String,
    pub side: PlacementSide,
    pub align: PlacementAlign,
    pub data_state: &'static str,
    pub arrow: Option<FloatingArrowPosition>,
    pub width: f32,
    pub height: f32,
    pub arrow_padding: f32,
    /// Retained for internal call-site compatibility; all floating arrows anchor uniformly
    /// to the outer content edge via [`compute_arrow_wrapper_style`].
    pub edge_offset: bool,
    pub class: Option<String>,
    pub style: Option<String>,
    pub part_attr: Option<&'static str>,
    pub attributes: Vec<Attribute>,
    pub children: Option<Element>,
}

/// Plain Rust render helper for floating overlay arrows (`PopoverArrow`, `TooltipArrow`,
/// `PreviewCardArrow`, `MenuArrow`, `SelectArrow`, `ComboboxArrow`) using Radix Popper's
/// two-element structure:
/// - outer `<span>` carries `id`, `data-state`, `data-side`, `data-align`, `aria-hidden="true"`,
///   and 4-side edge-anchor positioning/rotation via [`compute_arrow_wrapper_style`];
/// - inner `<svg>` (or `<div>` when custom `children` are provided) receives consumer `class`,
///   `style` (with `display: block;`), `part_attr`, `viewBox="0 0 30 10"`, and a downward-pointing
///   `<polygon points="0,0 30,0 15,10" />` with no `fill` presentation attribute.
#[doc(hidden)]
pub fn render_floating_arrow(spec: FloatingArrowSpec) -> Element {
    let _ = (spec.arrow_padding, spec.edge_offset);
    if spec.arrow.is_some_and(|pos| pos.hidden()) {
        return rsx! {};
    }

    let wrapper_style = compute_arrow_wrapper_style(
        spec.side,
        spec.arrow.map(|pos| (pos.x(), pos.y())),
        false,
    );

    let inner_base_style = match spec.style.as_deref() {
        Some(custom) => join_styles(["display: block;", custom]),
        None => Some(String::from("display: block;")),
    };

    let outer_part_attrs: Vec<Attribute> = spec
        .part_attr
        .into_iter()
        .map(|part_attr| Attribute::new(part_attr, "", None, false))
        .collect();

    let attrs_with_part = match spec.part_attr {
        Some(part_attr) => merge_attributes_with_part(spec.attributes, part_attr),
        None => spec.attributes,
    };

    let merged = merge_global_attributes(
        spec.class.as_deref(),
        inner_base_style.as_deref(),
        attrs_with_part,
    );

    let side_str = spec.side.as_str();
    let align_str = spec.align.as_str();

    if let Some(children) = spec.children {
        return rsx! {
            span {
                id: "{spec.id}",
                style: "{wrapper_style}",
                "data-state": spec.data_state,
                "data-side": side_str,
                "data-align": align_str,
                "aria-hidden": "true",
                ..outer_part_attrs,
                div {
                    class: merged.class.as_deref(),
                    style: merged.style.as_deref(),
                    ..merged.rest,
                    {children}
                }
            }
        };
    }

    rsx! {
        span {
            id: "{spec.id}",
            style: "{wrapper_style}",
            "data-state": spec.data_state,
            "data-side": side_str,
            "data-align": align_str,
            "aria-hidden": "true",
            ..outer_part_attrs,
            svg {
                class: merged.class.as_deref(),
                style: merged.style.as_deref(),
                width: "{spec.width}",
                height: "{spec.height}",
                view_box: "0 0 30 10",
                preserve_aspect_ratio: "none",
                ..merged.rest,
                polygon {
                    points: "0,0 30,0 15,10",
                }
            }
        }
    }
}
