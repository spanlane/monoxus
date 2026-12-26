use std::rc::Rc;

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, join_styles, merge_props, push_attr_opt, push_event_handler},
    overlay::{
        DismissBehavior, FloatingReadiness, OverlayBranchContext, Point2D,
        use_overlay_branch_provider, use_register_parent_overlay_branches,
    },
    state::sync_signal,
};

use crate::menu::{
    MenuActivePortalSurface, MenuOutsideEvent, MenuPart, MenuPopupAttributes,
    MenuPreventableEvent, MenuRootContext, MenuSubContext, MenuSurfaceContext, MenuVariant,
};

use super::positioner::MenuPositionerContext;

#[derive(Props, Clone, PartialEq)]
pub struct MenuPopupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub final_focus: Option<String>,
    #[props(default)]
    pub escape_key_down_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub interact_outside_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<MenuOutsideEvent>>,
    #[props(default)]
    pub on_focus_outside: Option<EventHandler<MenuOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<MenuOutsideEvent>>,
    #[props(default)]
    pub on_open_auto_focus: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<MenuPreventableEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Interactive menu popup surface (`role="menu"`) rendered inside [`MenuPositioner`](crate::menu::MenuPositioner).
#[component]
pub fn MenuPopup(props: MenuPopupProps) -> Element {
    let MenuPopupProps {
        id,
        class,
        style,
        final_focus,
        escape_key_down_behavior,
        interact_outside_behavior,
        on_escape_key_down,
        on_pointer_down_outside,
        on_focus_outside,
        on_interact_outside,
        on_open_auto_focus,
        on_close_auto_focus,
        on_key_down,
        on_mounted,
        child,
        attributes,
        children,
    } = props;

    let root = use_context::<MenuRootContext>();
    let positioner_ctx = try_consume_context::<MenuPositionerContext>();
    let surface = try_use_context::<MenuActivePortalSurface>()
        .map(|s| s.0)
        .unwrap_or_else(|| root.root_surface.clone());
    let sub_ctx = if surface.is_submenu {
        try_use_context::<MenuSubContext>()
    } else {
        None
    };

    let popup_id = id.unwrap_or_else(|| {
        if let Some(ref sub) = sub_ctx {
            sub.content_id.clone()
        } else {
            root.relationships.content_id().to_owned()
        }
    });

    {
        let prev_cid = surface.content_id.try_peek().ok().map(|g| g.clone());
        let mut cid = surface.content_id;
        sync_signal(&mut cid, popup_id.clone());
        if let Some(ref sub) = sub_ctx {
            if let Some(prev) = prev_cid
                && prev != popup_id
            {
                sub.parent_surface.unregister_child_subcontent(&prev);
            }
            if sub.is_open()
                && !sub
                    .parent_surface
                    .child_subcontents
                    .try_peek()
                    .is_ok_and(|list| list.contains(&popup_id))
            {
                sub.parent_surface.register_child_subcontent(popup_id.clone());
            }
        }
        let mut ff_sig = surface.final_focus_target_id;
        sync_signal(&mut ff_sig, final_focus);
        let mut eb_sig = surface.escape_key_down_behavior;
        sync_signal(&mut eb_sig, escape_key_down_behavior.unwrap_or_default());
        let mut ob_sig = surface.interact_outside_behavior;
        sync_signal(&mut ob_sig, interact_outside_behavior.unwrap_or_default());

        let mut esc = surface.on_escape_key_down;
        esc.set(on_escape_key_down);
        let mut pd = surface.on_pointer_down_outside;
        pd.set(on_pointer_down_outside);
        let mut fo = surface.on_focus_outside;
        fo.set(on_focus_outside);
        let mut io = surface.on_interact_outside;
        io.set(on_interact_outside);
        let mut oa = surface.on_open_auto_focus;
        oa.set(on_open_auto_focus);
        let mut ca = surface.on_close_auto_focus;
        ca.set(on_close_auto_focus);
    }

    let is_open = (surface.open)();
    let should_render = surface.should_render_content();

    let portal_id = surface
        .portal_id
        .read()
        .clone()
        .unwrap_or_else(|| format!("{}-portal", surface.surface_key));
    let parent_branch = try_consume_context::<OverlayBranchContext>();
    use_register_parent_overlay_branches(
        parent_branch,
        is_open,
        vec![popup_id.clone(), portal_id],
    );

    {
        let surf_reg = surface.clone();
        let surf_unreg = surface.clone();
        let branch_ctx = use_overlay_branch_provider();
        monoxus_dom_foundation::foundation::overlay::bind_overlay_branch_callbacks(
            &branch_ctx,
            move |branch: String| surf_reg.register_branch(branch),
            move |branch: &str| surf_unreg.unregister_branch(branch),
        );
    }

    let close_this_submenu: Option<Rc<dyn Fn(bool)>> = sub_ctx.as_ref().map(|sub| {
        let close_fn_sub = sub.clone();
        let root_kb = root.using_keyboard;
        Rc::new(move |focus_trigger: bool| {
            let kb = root_kb.try_read().map(|g| *g).unwrap_or(true);
            close_fn_sub.close_and_focus_trigger(focus_trigger, kb);
        }) as Rc<dyn Fn(bool)>
    });

    let ctx_surface = surface.clone();
    let ctx_parent = sub_ctx.as_ref().map(|s| s.parent_surface.clone());
    use_context_provider(move || MenuSurfaceContext {
        surface: ctx_surface,
        parent_surface: ctx_parent,
        close_this_submenu,
    });

    {
        let drop_root = root.clone();
        let is_root_menu = !surface.is_submenu;
        use_drop(move || {
            if is_root_menu {
                drop_root.clear_popup_size();
            }
        });
    }

    if !should_render {
        return rsx! {};
    }

    let placement = surface.placement();
    let readiness = surface.readiness();
    let is_measuring = positioner_ctx.is_some() && readiness == FloatingReadiness::Measuring;
    let data_side = positioner_ctx
        .map(|p| p.side.read().as_str())
        .or_else(|| placement.as_ref().map(|p| p.side().as_str()))
        .unwrap_or_else(|| surface.side.read().as_str());
    let data_align = positioner_ctx
        .map(|p| p.align.read().as_str())
        .or_else(|| placement.as_ref().map(|p| p.align().as_str()))
        .unwrap_or_else(|| surface.align.read().as_str());

    let labelledby = if surface.is_submenu {
        Some(surface.anchor_id.read().clone())
    } else {
        match root.variant {
            MenuVariant::ContextMenu => None,
            _ => Some(root.trigger_id.read().clone()),
        }
    };

    let orientation = surface
        .orientation
        .try_read()
        .ok()
        .and_then(|g| *g)
        .unwrap_or_else(|| root.orientation());

    let starting_style = surface.data_starting_style().is_some();
    let ending_style = surface.data_ending_style().is_some();
    let instant_reason = root
        .instant_reason
        .try_read()
        .ok()
        .and_then(|g| *g)
        .and_then(|r| r.resolve_for_open(is_open));

    let attrs = MenuPopupAttributes::new(
        popup_id.clone(),
        labelledby,
        root.direction(),
        is_open,
        data_side,
        data_align,
        root.variant,
    )
    .with_orientation(orientation)
    .with_nested(surface.is_submenu)
    .with_instant(instant_reason)
    .with_starting_style(starting_style)
    .with_ending_style(ending_style);

    let is_presence_hidden = surface.is_presence_hidden();
    let part_attr = MenuPart::Popup.static_data_attr_name(root.variant);
    let data_state = attrs.data_state.as_str();

    let resolved_side = positioner_ctx
        .map(|p| *p.side.read())
        .or_else(|| placement.as_ref().map(|p| p.side()))
        .unwrap_or_else(|| *surface.side.read());
    let is_rtl = root.direction() == monoxus_dom_foundation::foundation::shared::Direction::Rtl;
    let popup_size_css = (!surface.is_submenu)
        .then(|| root.popup_size_vars())
        .flatten();
    let anchoring_css = (!surface.is_submenu)
        .then(|| root.popup_anchoring_style(resolved_side, is_rtl))
        .flatten();

    let has_pointer_events = style
        .as_deref()
        .is_some_and(|s| s.contains("pointer-events:"));
    let mut style_parts: Vec<&str> = Vec::with_capacity(5);
    if let Some(ref size_css) = popup_size_css {
        style_parts.push(size_css.as_str());
    }
    if let Some(anchor_css) = anchoring_css {
        style_parts.push(anchor_css);
    }
    if !is_open || is_measuring {
        style_parts.push("pointer-events: none; outline: none;");
    } else if !has_pointer_events {
        style_parts.push("pointer-events: auto; outline: none;");
    } else {
        style_parts.push("outline: none;");
    }
    let base_style = join_styles(style_parts);

    let kd_surface = surface.clone();
    let kd_root = root.clone();
    let on_key_down_base = EventHandler::new(move |evt: KeyboardEvent| {
        kd_surface.handle_keydown(&evt, &kd_root);
    });

    let mount_surface = surface.clone();
    let mount_root = root.clone();
    let pid_mount = popup_id;
    let has_positioner = positioner_ctx.is_some();
    let is_root_menu = !surface.is_submenu;

    let enter_root = root.clone();
    let leave_root = root.clone();

    let data_open = attrs.data_open();
    let data_closed = attrs.data_closed();
    let data_nested = attrs.data_nested();
    let attr_data_side = attrs.data_side();
    let attr_data_align = attrs.data_align();
    let data_starting = attrs.data_starting_style();
    let data_ending = attrs.data_ending_style();

    let mut base = Vec::with_capacity(24);
    base.push(Attribute::new("id", attrs.id, None, false));
    push_attr_opt(&mut base, "style", base_style);
    if is_presence_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("role", attrs.role, None, false));
    base.push(Attribute::new("tabindex", attrs.tabindex, None, false));
    base.push(Attribute::new("dir", attrs.dir, None, false));
    base.push(Attribute::new(
        "aria-orientation",
        attrs.aria_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-labelledby", attrs.aria_labelledby);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_attr_opt(&mut base, "data-open", data_open);
    push_attr_opt(&mut base, "data-closed", data_closed);
    push_attr_opt(&mut base, "data-nested", data_nested);
    base.push(Attribute::new("data-side", attr_data_side, None, false));
    base.push(Attribute::new("data-align", attr_data_align, None, false));
    push_attr_opt(&mut base, "data-instant", root.data_instant());
    push_attr_opt(&mut base, "data-starting-style", data_starting);
    push_attr_opt(&mut base, "data-ending-style", data_ending);
    base.push(Attribute::new(part_attr, "", None, false));
    push_event_handler::<MountedData>(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            if !has_positioner {
                mount_surface.capture_content_mount(evt.data());
            }
            if is_root_menu {
                mount_root.measure_popup_size(&pid_mount);
            }
        })),
    );
    push_event_handler::<KeyboardData>(&mut base, "onkeydown", Some(on_key_down_base));
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerenter",
        Some(EventHandler::new(move |_: PointerEvent| {
            enter_root.on_popup_hover_enter();
        })),
    );
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerleave",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if evt.pointer_type() != "touch" {
                let coords = evt.data().client_coordinates();
                leave_root.on_popup_hover_leave(Point2D::new(coords.x, coords.y));
            }
        })),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<KeyboardData>(&mut user, "onkeydown", on_key_down);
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
