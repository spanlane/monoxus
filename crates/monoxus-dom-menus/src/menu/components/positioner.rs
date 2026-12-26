use std::rc::Rc;

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, join_styles, merge_props, push_attr_opt, push_event_handler},
    overlay::{
        FloatingCollisionAvoidance, FloatingPositionMethod, FloatingReadiness,
        OverlayBranchContext, PlacementAlign, PlacementSide, Point2D, StickyStrategy,
        serialize_css_custom_properties, use_register_parent_overlay_branches,
    },
    shared::{Direction, Orientation},
    state::sync_signal,
};

use crate::menu::{
    ActiveCorridorSubmenu, MenuActivePortalSurface, MenuOpenFocusTarget, MenuPart,
    MenuPositionerAttributes, MenuRootContext, MenuSubContext, MenuVariant,
};

use super::portal::try_use_menu_portal_context;

/// Context provided by [`MenuPositioner`] to [`crate::menu::MenuPopup`],
/// [`crate::menu::MenuArrow`], and [`crate::menu::MenuViewport`].
#[derive(Clone, Copy, PartialEq)]
pub struct MenuPositionerContext {
    pub side: Signal<PlacementSide>,
    pub align: Signal<PlacementAlign>,
    pub anchor_hidden: Signal<bool>,
    pub arrow_x: Signal<Option<f32>>,
    pub arrow_y: Signal<Option<f32>>,
    pub arrow_uncentered: Signal<bool>,
    pub positioner_id: Signal<String>,
    pub is_submenu: bool,
}

#[derive(Props, Clone, PartialEq)]
pub struct MenuPositionerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub side: Option<PlacementSide>,
    #[props(default)]
    pub align: Option<PlacementAlign>,
    #[props(default = 0.0)]
    pub side_offset: f32,
    #[props(default = 0.0)]
    pub align_offset: f32,
    #[props(default = 5.0)]
    pub arrow_padding: f32,
    #[props(default = 5.0)]
    pub collision_padding: f32,
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    #[props(default)]
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default)]
    pub sticky: Option<StickyStrategy>,
    #[props(default = false)]
    pub hide_when_detached: bool,
    #[props(default)]
    pub position_method: Option<FloatingPositionMethod>,
    #[props(default = false)]
    pub disable_anchor_tracking: bool,
    #[props(default, into)]
    pub anchor: Option<String>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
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
    pub children: Element,
}

/// Floating positioning wrapper anchoring [`MenuPopup`](crate::menu::MenuPopup) against the menu trigger or submenu trigger.
#[component]
pub fn MenuPositioner(props: MenuPositionerProps) -> Element {
    let MenuPositionerProps {
        id,
        class,
        style,
        side,
        align,
        side_offset,
        align_offset,
        arrow_padding,
        collision_padding,
        collision_boundary,
        collision_avoidance,
        avoid_collisions,
        sticky,
        hide_when_detached,
        position_method,
        disable_anchor_tracking,
        anchor,
        custom_anchor,
        force_mount,
        keep_mounted,
        child,
        on_mounted,
        attributes,
        children,
    } = props;

    let root = use_context::<MenuRootContext>();
    let menubar_ctx = try_use_context::<crate::menubar::MenubarRuntimeContext>();
    let portal_ctx = try_use_menu_portal_context();
    let surface = try_use_context::<MenuActivePortalSurface>()
        .map(|s| s.0)
        .unwrap_or_else(|| root.root_surface.clone());
    let sub_ctx = if surface.is_submenu {
        try_use_context::<MenuSubContext>()
    } else {
        None
    };

    let effective_keep = keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());

    let positioner_id = id.unwrap_or_else(|| {
        if surface.is_submenu {
            format!("{}-positioner", surface.surface_key)
        } else {
            root.relationships.positioner_id().to_owned()
        }
    });

    let is_vertical_menubar = root.variant == MenuVariant::Menubar
        && !surface.is_submenu
        && menubar_ctx
            .as_ref()
            .is_some_and(|mb| mb.state.read().orientation() == Orientation::Vertical);
    let default_side = if surface.is_submenu || is_vertical_menubar {
        match root.direction() {
            Direction::Ltr => PlacementSide::Right,
            Direction::Rtl => PlacementSide::Left,
        }
    } else {
        PlacementSide::Bottom
    };
    let default_align = if surface.is_submenu
        || matches!(root.variant, MenuVariant::ContextMenu | MenuVariant::Menubar)
    {
        PlacementAlign::Start
    } else {
        PlacementAlign::Center
    };

    let next_side = side.unwrap_or(default_side);
    let next_align = align.unwrap_or(default_align);
    let resolved_anchor = anchor.or(custom_anchor);
    let resolved_position_method = if root.variant == MenuVariant::ContextMenu {
        Some(FloatingPositionMethod::Fixed)
    } else {
        position_method
    };

    {
        let mut static_sig = surface.is_static_surface;
        sync_signal(&mut static_sig, false);
        let mut pid_sig = surface.positioner_id;
        sync_signal(&mut pid_sig, Some(positioner_id.clone()));
        let mut wid_sig = surface.wrapper_id;
        sync_signal(&mut wid_sig, positioner_id.clone());
        if !surface.is_submenu {
            let mut aid = surface.anchor_id;
            sync_signal(&mut aid, root.resolved_anchor_id());
        }
        let mut ca_sig = surface.custom_anchor;
        sync_signal(&mut ca_sig, resolved_anchor);
        let mut pm_sig = surface.position_method;
        sync_signal(&mut pm_sig, resolved_position_method);
        let mut side_sig = surface.side;
        sync_signal(&mut side_sig, next_side);
        let mut align_sig = surface.align;
        sync_signal(&mut align_sig, next_align);
        let mut so_sig = surface.side_offset;
        sync_signal(&mut so_sig, side_offset);
        let mut ao_sig = surface.align_offset;
        sync_signal(&mut ao_sig, align_offset);
        let mut ap_sig = surface.arrow_padding;
        sync_signal(&mut ap_sig, arrow_padding);
        let mut cp_sig = surface.collision_padding;
        sync_signal(&mut cp_sig, collision_padding);
        let mut cb_sig = surface.collision_boundary;
        sync_signal(&mut cb_sig, collision_boundary);
        let mut cav_sig = surface.collision_avoidance;
        sync_signal(&mut cav_sig, collision_avoidance);
        let mut ac_sig = surface.avoid_collisions;
        sync_signal(&mut ac_sig, avoid_collisions);
        let mut st_sig = surface.sticky;
        sync_signal(&mut st_sig, sticky.unwrap_or(StickyStrategy::Partial));
        let mut hwd_sig = surface.hide_when_detached;
        sync_signal(&mut hwd_sig, hide_when_detached);
        let mut dat_sig = surface.disable_anchor_tracking;
        sync_signal(&mut dat_sig, disable_anchor_tracking);
        let mut ao_orig = surface.adaptive_origin;
        sync_signal(&mut ao_orig, true);
        let mut iah_sig = surface.include_arrow_height_in_offset;
        sync_signal(&mut iah_sig, Some(false));
        let mut fm_sig = surface.force_mount;
        sync_signal(&mut fm_sig, force_mount);
        let mut km_sig = surface.keep_mounted;
        sync_signal(&mut km_sig, effective_keep);
    }

    let drop_surface = surface.clone();
    use_drop(move || {
        let mut pid_sig = drop_surface.positioner_id;
        let _ = pid_sig.try_write().map(|mut w| *w = None);
        let mut ao_orig = drop_surface.adaptive_origin;
        let _ = ao_orig.try_write().map(|mut w| *w = false);
        let mut iah_sig = drop_surface.include_arrow_height_in_offset;
        let _ = iah_sig.try_write().map(|mut w| *w = None);
        let mut dat_sig = drop_surface.disable_anchor_tracking;
        let _ = dat_sig.try_write().map(|mut w| *w = false);
        let mut cb_sig = drop_surface.collision_boundary;
        let _ = cb_sig.try_write().map(|mut w| *w = None);
        let mut cav_sig = drop_surface.collision_avoidance;
        let _ = cav_sig.try_write().map(|mut w| *w = None);
        let mut km_sig = drop_surface.keep_mounted;
        let _ = km_sig.try_write().map(|mut w| *w = false);
    });

    let is_open = (surface.open)();
    let should_render = force_mount || effective_keep || surface.should_render_content();

    let parent_branch = try_consume_context::<OverlayBranchContext>();
    use_register_parent_overlay_branches(parent_branch, is_open, vec![positioner_id.clone()]);

    let placement = surface.placement();
    let readiness = surface.readiness();
    let resolved_side = placement
        .as_ref()
        .map(|p| p.side())
        .unwrap_or(next_side);
    let resolved_align = placement
        .as_ref()
        .map(|p| p.align())
        .unwrap_or(next_align);
    let anchor_hidden = placement.as_ref().is_some_and(|p| p.reference_hidden());
    let arrow_pos = placement.as_ref().map(|p| *p.arrow());
    let arrow_x_val = arrow_pos.and_then(|a| a.x());
    let arrow_y_val = arrow_pos.and_then(|a| a.y());
    let arrow_uncentered_val = arrow_pos.is_some_and(|a| a.uncentered());

    let mut side_sig = use_signal(|| resolved_side);
    let mut align_sig = use_signal(|| resolved_align);
    let mut anchor_hidden_sig = use_signal(|| anchor_hidden);
    let mut arrow_x_sig = use_signal(|| arrow_x_val);
    let mut arrow_y_sig = use_signal(|| arrow_y_val);
    let mut arrow_uncentered_sig = use_signal(|| arrow_uncentered_val);
    let mut pos_id_sig = use_signal(|| positioner_id.clone());

    sync_signal(&mut side_sig, resolved_side);
    sync_signal(&mut align_sig, resolved_align);
    sync_signal(&mut anchor_hidden_sig, anchor_hidden);
    sync_signal(&mut arrow_x_sig, arrow_x_val);
    sync_signal(&mut arrow_y_sig, arrow_y_val);
    sync_signal(&mut arrow_uncentered_sig, arrow_uncentered_val);
    sync_signal(&mut pos_id_sig, positioner_id.clone());

    use_context_provider(|| MenuPositionerContext {
        side: side_sig,
        align: align_sig,
        anchor_hidden: anchor_hidden_sig,
        arrow_x: arrow_x_sig,
        arrow_y: arrow_y_sig,
        arrow_uncentered: arrow_uncentered_sig,
        positioner_id: pos_id_sig,
        is_submenu: surface.is_submenu,
    });

    if !should_render {
        return rsx! {};
    }

    let content_z_index = surface.content_z_index();
    let effective_position_method = surface.effective_position_method(&root);
    let floating_opt = surface.floating.try_read().ok().and_then(|g| *g);
    let base_wrapper_style = if let Some(fl) = floating_opt {
        fl.wrapper_style_adaptive(resolved_position_method)
    } else {
        match placement.as_ref() {
            Some(pl) if readiness == FloatingReadiness::Ready => {
                pl.wrapper_style(readiness, content_z_index.as_deref())
            }
            _ => FloatingReadiness::wrapper_measuring_style_adaptive_for_method(
                effective_position_method,
                content_z_index.as_deref(),
            ),
        }
    };
    let menu_css_vars = placement
        .as_ref()
        .map(|pl| serialize_css_custom_properties(&root.css_vars(pl)))
        .unwrap_or_default();
    let mut wrapper_style = format!("{base_wrapper_style}{menu_css_vars}");
    if !is_open {
        if wrapper_style.contains("pointer-events: auto;") {
            wrapper_style =
                wrapper_style.replace("pointer-events: auto;", "pointer-events: none;");
        } else if !wrapper_style.contains("pointer-events: none;") {
            wrapper_style.push_str(" pointer-events: none;");
        }
    }
    let unprefixed_vars = floating_opt
        .map(|fl| fl.unprefixed_css_custom_properties())
        .unwrap_or_default();
    let positioner_size_vars = (!surface.is_submenu)
        .then(|| root.positioner_size_vars())
        .flatten()
        .or_else(|| floating_opt.map(|fl| fl.unprefixed_positioner_size_css_properties()))
        .unwrap_or_default();
    let suppress_mount_transition = readiness == FloatingReadiness::Measuring
        || surface.data_starting_style().is_some();
    let mut style_parts: Vec<&str> = Vec::with_capacity(3);
    if !wrapper_style.trim().is_empty() {
        style_parts.push(wrapper_style.as_str());
    }
    if !unprefixed_vars.trim().is_empty() {
        style_parts.push(unprefixed_vars.as_str());
    }
    if !positioner_size_vars.trim().is_empty() {
        style_parts.push(positioner_size_vars.as_str());
    }
    let combined_style = join_styles(style_parts);

    let attrs = MenuPositionerAttributes::new(
        positioner_id,
        is_open,
        resolved_side.as_str(),
        resolved_align.as_str(),
        root.variant,
    )
    .with_nested(surface.is_submenu)
    .with_anchor_hidden(anchor_hidden);

    let is_hidden = !force_mount && (!surface.should_render_content() || surface.is_presence_hidden());
    let part_attr = MenuPart::Positioner.static_data_attr_name(root.variant);
    let data_state = attrs.data_state.as_str();
    let active_dir = root.direction().as_str();

    let mount_surface = surface.clone();
    let enter_root = root.clone();
    let enter_sub = sub_ctx.clone();
    let leave_root = root.clone();
    let leave_sub = sub_ctx;
    let leave_surface = surface;

    let data_open = attrs.data_open();
    let data_closed = attrs.data_closed();
    let data_nested = attrs.data_nested();
    let attr_data_side = attrs.data_side();
    let attr_data_align = attrs.data_align();
    let data_anchor_hidden = attrs.data_anchor_hidden();

    let mut base = Vec::with_capacity(18);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new("role", "presentation", None, false));
    base.push(Attribute::new("dir", active_dir, None, false));
    push_attr_opt(&mut base, "style", combined_style);
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "data-positioning",
        readiness.positioning_state(),
        None,
        false,
    ));
    base.push(Attribute::new("data-state", data_state, None, false));
    push_attr_opt(&mut base, "data-open", data_open);
    push_attr_opt(&mut base, "data-closed", data_closed);
    push_attr_opt(&mut base, "data-nested", data_nested);
    base.push(Attribute::new("data-side", attr_data_side, None, false));
    base.push(Attribute::new("data-align", attr_data_align, None, false));
    push_attr_opt(&mut base, "data-anchor-hidden", data_anchor_hidden);
    let effective_instant = root
        .data_instant()
        .or_else(|| suppress_mount_transition.then_some("measuring"));
    push_attr_opt(&mut base, "data-instant", effective_instant);
    base.push(Attribute::new(part_attr, "", None, false));
    push_event_handler::<MountedData>(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            mount_surface.capture_content_mount(evt.data());
        })),
    );
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerenter",
        Some(EventHandler::new(move |evt: PointerEvent| {
            enter_root.on_popup_hover_enter();
            if let Some(ref sub) = enter_sub {
                let coords = evt.data().client_coordinates();
                sub.parent_surface.record_pointer(coords.x, coords.y);
                sub.parent_surface.clear_corridor();
            }
        })),
    );
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerleave",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if evt.pointer_type() == "touch" {
                return;
            }
            if let Some(ref sub) = leave_sub {
                if sub.is_open() {
                    let coords = evt.data().client_coordinates();
                    let close_ctx = sub.clone();
                    sub.parent_surface.start_corridor(
                        ActiveCorridorSubmenu {
                            sub_id: sub.sub_id.clone(),
                            trigger_id: sub.surface.anchor_id.read().clone(),
                            content_id: leave_surface.current_content_id(),
                            side: sub.surface.resolved_side(),
                            close_sub: Rc::new(move || {
                                close_ctx.request_open(false, MenuOpenFocusTarget::None);
                            }),
                        },
                        Point2D::new(coords.x, coords.y),
                        true,
                    );
                }
            } else {
                let coords = evt.data().client_coordinates();
                leave_root.on_popup_hover_leave(Point2D::new(coords.x, coords.y));
            }
        })),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    let _ = readiness == FloatingReadiness::Measuring;

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}
