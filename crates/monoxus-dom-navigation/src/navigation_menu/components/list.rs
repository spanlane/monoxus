use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    shared::Orientation,
};

use super::{
    super::runtime::{NavigationMenuContext, NavigationMenuInContent},
    indicator::NavigationMenuIndicatorSlot,
};

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuListProps {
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
    pub children: Element,
}

#[component]
pub fn NavigationMenuList(props: NavigationMenuListProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    use_context_provider(|| NavigationMenuInContent(false));

    let list_attrs = ctx.list_attributes(props.id.clone());
    let track_attrs = ctx.list_track_attributes(None);
    let track_id = track_attrs.id().to_owned();
    let list_id = list_attrs.id().to_owned();
    let is_open = ctx.is_open();

    ctx.register_track_id(track_id.clone());
    ctx.roving.set_root_dom_id(&list_id);

    let cleanup_ctx = ctx.clone();
    let cleanup_track_id = track_id;
    use_drop(move || {
        cleanup_ctx.unregister_track_id(&cleanup_track_id);
    });

    // Top-level list stops boundary arrow propagation (`NavigationMenuList.tsx:77-90`).
    // Nested lists skip this guard so arrow keys reach parent Content composite navigation.
    let on_key_down = (!ctx.nested).then(|| {
        let ctx = ctx.clone();
        EventHandler::new(move |evt: KeyboardEvent| {
            let orientation = ctx.current_orientation();
            let should_stop = match orientation {
                Orientation::Vertical => {
                    matches!(evt.key(), Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown))
                }
                Orientation::Horizontal | Orientation::Both => {
                    matches!(
                        evt.key(),
                        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight)
                    )
                }
            };
            if should_stop {
                evt.stop_propagation();
            }
        })
    });

    let mut base = Vec::with_capacity(6);
    base.push(Attribute::new(
        "id",
        list_attrs.id().to_owned(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        list_attrs.data_orientation(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-open", is_open.then_some(""));
    base.push(Attribute::new(
        "data-monoxus-navigation-menu-list",
        list_attrs.data_monoxus_navigation_menu_list(),
        None,
        false,
    ));
    push_event_handler::<KeyboardData>(&mut base, "onkeydown", on_key_down);

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
    let merged = merge_props(base, user);

    let list_el = if let Some(child) = props.child {
        child.call(merged)
    } else {
        rsx! {
            ul {
                ..merged,
                {props.children}
            }
        }
    };

    let has_indicator = ctx.indicator_config.read().is_some();
    let track_style = if has_indicator {
        "display: block; position: relative;"
    } else {
        "display: contents;"
    };
    let track_marker = has_indicator.then_some(track_attrs.data_monoxus_navigation_menu_track());

    rsx! {
        div {
            id: "{track_attrs.id()}",
            style: "{track_style}",
            "data-monoxus-navigation-menu-track": track_marker,
            {list_el}
            NavigationMenuIndicatorSlot {}
        }
    }
}
