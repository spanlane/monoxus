use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{
    collect_user_attrs, merge_props, push_attr_opt, push_event_handler,
};

use super::super::runtime::NavigationMenuContext;

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuBackdropProps {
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
pub fn NavigationMenuBackdrop(props: NavigationMenuBackdropProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let open = ctx.is_open();
    let mounted = ctx.is_popup_mounted();
    let transition_status = ctx.popup_transition_status();

    let backdrop_attrs =
        ctx.backdrop_attributes(open, mounted, transition_status, props.id.clone(), None);

    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new(
        "id",
        backdrop_attrs.id().to_owned(),
        None,
        false,
    ));
    base.push(Attribute::new("role", backdrop_attrs.role(), None, false));
    if backdrop_attrs.is_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }
    push_attr_opt(
        &mut base,
        "style",
        (!backdrop_attrs.style().is_empty()).then(|| backdrop_attrs.style().to_owned()),
    );
    push_attr_opt(&mut base, "data-open", backdrop_attrs.data_open());
    push_attr_opt(&mut base, "data-closed", backdrop_attrs.data_closed());
    push_attr_opt(
        &mut base,
        "data-starting-style",
        backdrop_attrs.data_starting_style(),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        backdrop_attrs.data_ending_style(),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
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
