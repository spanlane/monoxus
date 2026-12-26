use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{
    collect_user_attrs, join_styles, merge_props, push_attr_opt, push_event_handler,
};

use crate::menu::{
    MenuActivePortalSurface, MenuBackdropAttributes, MenuPart, MenuRootContext, MenuVariant,
};

use super::portal::try_use_menu_portal_context;

#[derive(Props, Clone, PartialEq)]
pub struct MenuBackdropProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Optional backdrop overlay rendered beneath a floating menu surface.
#[component]
pub fn MenuBackdrop(props: MenuBackdropProps) -> Element {
    let MenuBackdropProps {
        id,
        class,
        style,
        force_mount,
        keep_mounted,
        child,
        on_mounted,
        attributes,
        children,
    } = props;

    let root = use_context::<MenuRootContext>();
    let portal_ctx = try_use_menu_portal_context();
    let surface = try_use_context::<MenuActivePortalSurface>()
        .map(|s| s.0)
        .unwrap_or_else(|| root.root_surface.clone());

    let effective_keep = keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());
    let presence_mounted = surface.should_render_content();
    let should_render = force_mount || effective_keep || presence_mounted;
    if !should_render {
        return rsx! {};
    }

    let is_open = (surface.open)();
    let backdrop_id = id.unwrap_or_else(|| {
        if surface.is_submenu {
            format!("{}-backdrop", surface.surface_key)
        } else {
            root.relationships.backdrop_id().to_owned()
        }
    });
    let starting_style = surface.data_starting_style().is_some();
    let ending_style = surface.data_ending_style().is_some();
    let attrs = MenuBackdropAttributes::new(backdrop_id, is_open, root.variant)
        .with_starting_style(starting_style)
        .with_ending_style(ending_style);

    let is_hidden = !force_mount && (!presence_mounted || surface.is_presence_hidden());
    let part_attr = MenuPart::Backdrop.static_data_attr_name(root.variant);
    let data_state = attrs.data_state.as_str();

    let mut style_parts: Vec<&str> = Vec::with_capacity(3);
    style_parts.push("user-select: none; -webkit-user-select: none;");
    if root.is_opened_via_hover() || !is_open {
        style_parts.push("pointer-events: none;");
    }
    let base_style = join_styles(style_parts);

    let data_open = attrs.data_open();
    let data_closed = attrs.data_closed();
    let data_starting = attrs.data_starting_style();
    let data_ending = attrs.data_ending_style();

    let mut base = Vec::with_capacity(13);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new("role", "presentation", None, false));
    push_attr_opt(&mut base, "style", base_style);
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("data-state", data_state, None, false));
    push_attr_opt(&mut base, "data-open", data_open);
    push_attr_opt(&mut base, "data-closed", data_closed);
    push_attr_opt(&mut base, "data-starting-style", data_starting);
    push_attr_opt(&mut base, "data-ending-style", data_ending);
    base.push(Attribute::new(part_attr, "", None, false));
    if root.variant == MenuVariant::ContextMenu {
        push_event_handler::<MouseData>(
            &mut base,
            "oncontextmenu",
            Some(EventHandler::new(move |evt: MouseEvent| {
                evt.prevent_default();
            })),
        );
    }

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}
