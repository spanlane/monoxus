use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt},
    shared::use_stable_id,
    state::sync_signal,
};

use crate::toolbar::components::{
    ToolbarGroupContext, ToolbarRootContext, extract_id_attr, provide_toolbar_group_context,
    try_use_toolbar_group_context,
};

#[derive(Clone, PartialEq, Props)]
pub struct ToolbarGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn ToolbarGroup(props: ToolbarGroupProps) -> Element {
    let toolbar_ctx = use_context::<ToolbarRootContext>();
    let parent_group_ctx = try_use_toolbar_group_context();
    let toolbar_state = toolbar_ctx.runtime.state();

    let effective_disabled = toolbar_ctx.runtime.is_disabled()
        || parent_group_ctx.is_some_and(|g| g.is_disabled())
        || props.disabled;

    let mut disabled_sig = use_signal(|| effective_disabled);
    sync_signal(&mut disabled_sig, effective_disabled);
    provide_toolbar_group_context(ToolbarGroupContext {
        disabled: disabled_sig,
    });

    let stable_id = use_stable_id(None);
    let group_id = props
        .id
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| extract_id_attr(&props.attributes))
        .unwrap_or_else(|| toolbar_state.relationships().group_id(&stable_id));

    let attrs = toolbar_state.group_attributes(group_id, effective_disabled);

    let mut base = Vec::with_capacity(5);
    base.push(Attribute::new("id", attrs.id().to_string(), None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new(
        "data-orientation",
        attrs.data_orientation(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
    base.push(Attribute::new(
        "data-toolbar-group",
        attrs.data_toolbar_group(),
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
