use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr, push_event_handler,
    },
    overlay::use_popup_viewport,
};

use crate::menu::{MenuActivePortalSurface, MenuPart, MenuRootContext, MenuViewportAttributes};

#[derive(Props, Clone, PartialEq)]
pub struct MenuViewportProps {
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
    pub children: Element,
}

/// Morphing viewport container inside [`MenuPopup`](crate::menu::MenuPopup) coordinating `[data-current]`/`[data-previous]` transitions across triggers.
#[component]
pub fn MenuViewport(props: MenuViewportProps) -> Element {
    let MenuViewportProps {
        id,
        class,
        style,
        child,
        on_mounted,
        attributes,
        children,
    } = props;

    let root = use_context::<MenuRootContext>();
    let surface = try_use_context::<MenuActivePortalSurface>()
        .map(|s| s.0)
        .unwrap_or_else(|| root.root_surface.clone());

    let viewport_id = id.unwrap_or_else(|| {
        if surface.is_submenu {
            format!("{}-viewport", surface.surface_key)
        } else {
            root.relationships.viewport_id().to_owned()
        }
    });

    let is_open = (surface.open)();
    let is_present = surface.should_render_content() && !surface.is_presence_hidden();
    let data_state = if is_open { "open" } else { "closed" };
    let activation_direction = root.activation_direction();
    let prev_size_hint = (!surface.is_submenu)
        .then(|| root.auto_resize().and_then(|ar| ar.previous_size()))
        .flatten();

    let vp = use_popup_viewport(
        &viewport_id,
        is_open,
        is_present,
        root.content_key(),
        prev_size_hint,
    );

    if !surface.is_submenu {
        root.register_viewport_ids(vp.current_id.clone(), vp.previous_id.clone());
        root.set_viewport_transitioning(vp.is_transitioning);
    }

    let drop_root = root.clone();
    let is_root_menu = !surface.is_submenu;
    use_drop(move || {
        if is_root_menu {
            drop_root.set_viewport_transitioning(false);
            drop_root.unregister_viewport_ids();
        }
    });

    let attrs = MenuViewportAttributes::new(viewport_id, root.variant)
        .with_transitioning(vp.is_transitioning)
        .with_instant(
            root.instant_reason
                .try_read()
                .ok()
                .and_then(|g| *g)
                .and_then(|r| r.resolve_for_open(is_open)),
        );
    let part_attr = MenuPart::Viewport.static_data_attr_name(root.variant);

    let data_transitioning = attrs.data_transitioning();

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", is_open);
    push_bool_data_attr(&mut base, "data-closed", !is_open);
    push_attr_opt(&mut base, "data-activation-direction", activation_direction);
    push_attr_opt(&mut base, "data-transitioning", data_transitioning);
    push_attr_opt(&mut base, "data-instant", root.data_instant());
    base.push(Attribute::new(part_attr, "", None, false));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            if vp.show_previous {
                for k in [&vp.content_key] {
                    div {
                        key: "prev-{k}",
                        id: "{vp.previous_id}",
                        "data-previous": "",
                        "inert": true,
                        aria_hidden: "true",
                        "data-ending-style": vp.previous_ending_style,
                        style: "{vp.previous_style}",
                    }
                }
            }
            for k in [&vp.content_key] {
                div {
                    key: "{k}",
                    id: "{vp.current_id}",
                    "data-current": "",
                    "data-starting-style": vp.current_starting_style,
                    {children.clone()}
                }
            }
        }
    }
}
