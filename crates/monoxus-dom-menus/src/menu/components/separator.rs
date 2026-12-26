use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props},
    shared::{Orientation, use_stable_id},
};
use crate::menu::{MenuPart, MenuRootContext, MenuSeparatorAttributes};

#[derive(Props, Clone, PartialEq)]
pub struct MenuSeparatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub orientation: Option<Orientation>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Non-focusable visual divider (`role="separator"`, `aria-orientation="horizontal"`).
#[component]
pub fn MenuSeparator(props: MenuSeparatorProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let id = use_stable_id(props.id.map(Into::into)).into_owned();
    let orientation = props.orientation.unwrap_or(Orientation::Horizontal);
    let attrs = MenuSeparatorAttributes::new(id, root.variant).with_orientation(orientation);
    let part_attr = MenuPart::Separator.static_data_attr_name(root.variant);

    let data_orientation = attrs.data_orientation();
    let base = vec![
        Attribute::new("id", attrs.id, None, false),
        Attribute::new("role", attrs.role, None, false),
        Attribute::new("aria-orientation", attrs.aria_orientation, None, false),
        Attribute::new("data-orientation", data_orientation, None, false),
        Attribute::new(part_attr, "", None, false),
    ];
    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
        }
    }
}
