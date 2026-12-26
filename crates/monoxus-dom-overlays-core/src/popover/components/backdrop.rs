use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{
    collect_user_attrs, join_styles, merge_props, push_attr_opt, push_bool_data_attr,
    push_event_handler,
};

use super::{PopoverContext, portal::try_use_popover_portal_context};

#[derive(Props, Clone, PartialEq)]
pub struct PopoverBackdropProps {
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

#[component]
pub fn PopoverBackdrop(props: PopoverBackdropProps) -> Element {
    let PopoverBackdropProps {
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

    let ctx = use_context::<PopoverContext>();
    let portal_ctx = try_use_popover_portal_context();
    let runtime = ctx.runtime.read().clone();

    let effective_keep = keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());
    let presence_mounted = runtime.should_render_content();
    let should_render = force_mount || effective_keep || presence_mounted;
    if !should_render {
        return rsx! {};
    }

    let backdrop = runtime.backdrop();
    let backdrop_id = id.unwrap_or_else(|| backdrop.id().to_string());
    let is_open = runtime.is_open();
    let is_hidden = !force_mount && (!presence_mounted || runtime.is_hidden());
    let data_state = backdrop.data_state().as_str();

    let mut style_parts: Vec<&str> = Vec::with_capacity(3);
    style_parts.push("user-select: none; -webkit-user-select: none;");
    if runtime.is_opened_via_hover() || !is_open {
        style_parts.push("pointer-events: none;");
    }
    let base_style = join_styles(style_parts);

    let mut base = Vec::with_capacity(11);
    base.push(Attribute::new("id", backdrop_id, None, false));
    base.push(Attribute::new("role", "presentation", None, false));
    push_attr_opt(&mut base, "style", base_style);
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", backdrop.data_open());
    push_bool_data_attr(&mut base, "data-closed", backdrop.data_closed());
    push_attr_opt(
        &mut base,
        "data-starting-style",
        runtime.data_starting_style(),
    );
    push_attr_opt(&mut base, "data-ending-style", runtime.data_ending_style());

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
