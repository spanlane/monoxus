use dioxus::prelude::*;

use crate::combobox::runtime::use_combobox_context;
use monoxus_dom_foundation::foundation::compose::{collect_user_attrs, merge_props, push_attr_opt};

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxEmptyProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn ComboboxEmpty(props: ComboboxEmptyProps) -> Element {
    let ctx = use_combobox_context();
    let is_empty = ctx.runtime.is_empty();
    let uses_positioner = ctx.runtime.uses_positioner();
    if !is_empty && !props.force_mount && !uses_positioner {
        return rsx! {};
    }

    let empty_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.runtime.relationships().empty_id().to_owned());
    let attrs = ctx.runtime.empty_attributes(empty_id);

    let id_str = attrs.id().to_owned();
    let role_str = attrs.role();
    let aria_live = attrs.aria_live();
    let aria_atomic = attrs.aria_atomic();
    let data_empty = attrs.data_empty();

    let mut base = Vec::with_capacity(6);
    base.push(Attribute::new("id", id_str, None, false));
    base.push(Attribute::new("role", role_str, None, false));
    base.push(Attribute::new("aria-live", aria_live, None, false));
    base.push(Attribute::new("aria-atomic", aria_atomic, None, false));
    base.push(Attribute::new("data-combobox-empty", "", None, false));
    push_attr_opt(&mut base, "data-empty", data_empty);

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            if is_empty || props.force_mount {
                {props.children}
            }
        }
    }
}
