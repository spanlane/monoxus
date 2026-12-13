use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{
    collect_user_attrs, merge_props, push_attr_opt, push_event_handler,
};

use super::super::runtime::{NavigationMenuContext, NavigationMenuItemContext};

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuIconProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn NavigationMenuIcon(props: NavigationMenuIconProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let item_ctx = use_context::<NavigationMenuItemContext>();
    let item_value = item_ctx.value_str();

    let icon_attrs = ctx.icon_attributes(&item_value, props.id.clone());

    let mut base = Vec::with_capacity(4);
    base.push(Attribute::new(
        "id",
        icon_attrs.id().to_owned(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-hidden",
        icon_attrs.aria_hidden(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-popup-open", icon_attrs.data_popup_open());

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        span {
            ..merged,
            if let Some(children) = props.children {
                {children}
            } else {
                "▼"
            }
        }
    }
}
