use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{collect_user_attrs, merge_props, push_attr_opt};

use crate::slider::runtime::use_slider_context;

/// Props for [`SliderControl`].
#[derive(Clone, PartialEq, Props)]
pub struct SliderControlProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub children: Element,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Interactive control wrapper containing the slider track, indicator, and thumbs.
#[component]
pub fn SliderControl(props: SliderControlProps) -> Element {
    let ctx = use_slider_context();
    let attrs = ctx.0.control_attrs();
    let control_id = props.id.unwrap_or(attrs.id);

    let mut base = Vec::with_capacity(6);
    base.push(Attribute::new("id", control_id, None, false));
    base.push(Attribute::new(
        "data-orientation",
        attrs.data_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    push_attr_opt(&mut base, "data-dragging", attrs.data_dragging);
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly);
    base.push(Attribute::new(
        "data-monoxus-slider-control",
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
