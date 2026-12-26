use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{collect_user_attrs, merge_props, push_attr_opt};

use crate::slider::runtime::use_slider_context;

/// Props for [`SliderValue`].
#[allow(clippy::type_complexity)]
#[derive(Clone, PartialEq, Props)]
pub struct SliderValueProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub render: Option<Callback<(Vec<String>, Vec<f64>), Element>>,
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

/// Displays the current slider value(s) in an `<output aria-live="off">` element.
#[component]
pub fn SliderValue(props: SliderValueProps) -> Element {
    let ctx = use_slider_context();
    let attrs = ctx.0.value_attrs();
    let value_id = props.id.unwrap_or(attrs.id);
    let formatted_values = ctx.0.formatted_values();
    let raw_values = ctx.0.current_values();
    let default_text = ctx.0.formatted_output();

    let mut base = Vec::with_capacity(7);
    base.push(Attribute::new("id", value_id, None, false));
    base.push(Attribute::new("aria-live", attrs.aria_live, None, false));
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
        "data-monoxus-slider-value",
        "",
        None,
        false,
    ));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    let content = if let Some(render) = props.render {
        render.call((formatted_values, raw_values))
    } else {
        rsx! { {default_text} }
    };

    rsx! {
        output {
            ..merged,
            {content}
        }
    }
}
