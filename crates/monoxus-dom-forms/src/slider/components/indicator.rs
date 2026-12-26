use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{collect_user_attrs, merge_props, push_attr_opt};

use crate::slider::runtime::use_slider_context;

/// Props for [`SliderIndicator`].
#[derive(Clone, PartialEq, Props)]
pub struct SliderIndicatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub children: Option<Element>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual filled indicator reflecting the active span along the slider track.
#[component]
pub fn SliderIndicator(props: SliderIndicatorProps) -> Element {
    let ctx = use_slider_context();
    let attrs = ctx.0.indicator_attrs();
    let indicator_id = props.id.unwrap_or_else(|| attrs.id().to_string());

    let base_style = super::format_slider_positioning_style(attrs.style(), true);
    let mut base = Vec::with_capacity(7);
    base.push(Attribute::new("id", indicator_id, None, false));
    if !base_style.is_empty() {
        base.push(Attribute::new("style", base_style, None, false));
    }
    base.push(Attribute::new(
        "data-orientation",
        attrs.data_orientation(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
    push_attr_opt(&mut base, "data-dragging", attrs.data_dragging);
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly);
    base.push(Attribute::new(
        "data-monoxus-slider-indicator",
        "",
        None,
        false,
    ));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
