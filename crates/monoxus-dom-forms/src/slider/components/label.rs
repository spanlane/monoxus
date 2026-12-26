use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{collect_user_attrs, merge_props, push_attr_opt};

use crate::slider::runtime::use_slider_context;

/// Props for [`SliderLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct SliderLabelProps {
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

/// Accessible label linked to the slider root and thumbs via `aria-labelledby`.
#[component]
pub fn SliderLabel(props: SliderLabelProps) -> Element {
    let ctx = use_slider_context();
    let attrs = ctx.0.label_attrs();
    let label_id = props.id.unwrap_or(attrs.id);

    let registered_id = use_hook(|| Rc::new(RefCell::new(None::<String>)));
    if registered_id.borrow().as_deref() != Some(label_id.as_str()) {
        if let Some(prev) = registered_id.borrow_mut().replace(label_id.clone()) {
            ctx.0.unregister_label_id(&prev);
        }
        ctx.0.register_label_id(label_id.clone());
    }
    use_drop({
        let runtime = ctx.0.clone();
        let registered_id = registered_id.clone();
        move || {
            if let Some(prev) = registered_id.borrow_mut().take() {
                runtime.unregister_label_id(&prev);
            }
        }
    });

    let mut base = Vec::with_capacity(6);
    base.push(Attribute::new("id", label_id, None, false));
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
        "data-monoxus-slider-label",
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
        span {
            ..merged,
            {props.children}
        }
    }
}
