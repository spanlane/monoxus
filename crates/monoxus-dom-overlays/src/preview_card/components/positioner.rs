use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, join_styles, merge_props, push_attr_opt, push_bool_data_attr,
        push_event_handler,
    },
    overlay::{
        FloatingCollisionAvoidance, FloatingHandle, FloatingPositionMethod, OverlayBranchContext,
        PlacementAlign, PlacementSide, StickyStrategy, use_register_parent_overlay_branches,
    },
    shared::use_active_direction_context,
    state::sync_signal,
};

use crate::preview_card::runtime::PreviewCardFloatingOverrides;

use super::{PreviewCardRootContext, portal::try_use_preview_card_portal_context};

/// Context provided by [`PreviewCardPositioner`] to [`crate::preview_card::PreviewCardPopup`],
/// [`crate::preview_card::PreviewCardArrow`], and [`crate::preview_card::PreviewCardViewport`].
#[derive(Clone, Copy, PartialEq)]
pub struct PreviewCardPositionerContext {
    pub floating: FloatingHandle,
    pub side: Signal<PlacementSide>,
    pub align: Signal<PlacementAlign>,
    pub anchor_hidden: Signal<bool>,
    pub arrow_x: Signal<Option<f32>>,
    pub arrow_y: Signal<Option<f32>>,
    pub arrow_uncentered: Signal<bool>,
    pub positioner_id: Signal<String>,
}

#[derive(Props, Clone, PartialEq)]
pub struct PreviewCardPositionerProps {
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

#[component]
pub fn PreviewCardPositioner(props: PreviewCardPositionerProps) -> Element {
    let PreviewCardPositionerProps {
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

    let ctx = use_context::<PreviewCardRootContext>();
    let portal_ctx = try_use_preview_card_portal_context();
    let runtime = ctx.runtime.read().clone();

    let effective_keep = keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());
    runtime.set_keep_mounted(effective_keep);

    let pos_attrs = runtime.positioner();
    let positioner_id = id.unwrap_or_else(|| pos_attrs.id().to_string());
    let active_dir = use_active_direction_context();

    runtime.set_floating_overrides(PreviewCardFloatingOverrides {
        side,
        side_offset: Some(side_offset),
        align,
        align_offset: Some(align_offset),
        avoid_collisions: Some(avoid_collisions),
        collision_boundary,
        collision_padding: Some(collision_padding),
        collision_avoidance,
        arrow_padding: Some(arrow_padding),
        sticky,
        hide_when_detached: Some(hide_when_detached),
        custom_anchor: anchor.or(custom_anchor),
        position_method,
        dir: active_dir,
        positioner_id: Some(positioner_id.clone()),
        adaptive_origin: true,
        include_arrow_height_in_offset: Some(false),
        disable_anchor_tracking,
    });

    let should_render = force_mount || effective_keep || runtime.should_render_content();
    let is_open = runtime.is_open();

    let parent_branch = try_consume_context::<OverlayBranchContext>();
    use_register_parent_overlay_branches(parent_branch, is_open, vec![positioner_id.clone()]);

    let latest_pid = use_hook(|| Rc::new(RefCell::new(positioner_id.clone())));
    {
        let mut prev = latest_pid.borrow_mut();
        if *prev != positioner_id {
            runtime.unregister_positioner_id(&prev);
            *prev = positioner_id.clone();
        }
    }
    if should_render {
        runtime.register_positioner_id(&positioner_id);
    } else {
        runtime.unregister_positioner_id(&positioner_id);
    }

    let pid_for_drop = Rc::clone(&latest_pid);
    let rt_for_drop = runtime.clone();
    use_drop(move || {
        let current = pid_for_drop.borrow().clone();
        rt_for_drop.unregister_positioner_id(&current);
        rt_for_drop.clear_content_z_index();
        rt_for_drop.set_floating_overrides(PreviewCardFloatingOverrides::default());
        rt_for_drop.set_keep_mounted(false);
    });

    let placement = runtime.placement();
    let resolved_side = placement
        .as_ref()
        .map(|p| p.side())
        .or(side)
        .unwrap_or(PlacementSide::Bottom);
    let resolved_align = placement
        .as_ref()
        .map(|p| p.align())
        .or(align)
        .unwrap_or(PlacementAlign::Center);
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

    let floating = runtime.floating_handle();
    use_context_provider(|| PreviewCardPositionerContext {
        floating,
        side: side_sig,
        align: align_sig,
        anchor_hidden: anchor_hidden_sig,
        arrow_x: arrow_x_sig,
        arrow_y: arrow_y_sig,
        arrow_uncentered: arrow_uncentered_sig,
        positioner_id: pos_id_sig,
    });

    if !should_render {
        return rsx! {};
    }

    let mut wrapper_style = floating.wrapper_style_adaptive(position_method);
    if !is_open {
        wrapper_style = wrapper_style.replace("pointer-events: auto;", "pointer-events: none;");
    }
    let unprefixed_vars = floating.unprefixed_css_custom_properties();
    let positioner_size_vars = runtime
        .positioner_size_vars()
        .unwrap_or_else(|| floating.unprefixed_positioner_size_css_properties());
    let suppress_mount_transition = runtime.floating_readiness()
        == monoxus_dom_foundation::foundation::overlay::FloatingReadiness::Measuring
        || runtime.data_starting_style().is_some();
    let mut style_parts: Vec<&str> = Vec::with_capacity(4);
    if !wrapper_style.trim().is_empty() {
        style_parts.push(wrapper_style.as_str());
    }
    if !unprefixed_vars.trim().is_empty() {
        style_parts.push(unprefixed_vars.as_str());
    }
    if !positioner_size_vars.trim().is_empty() {
        style_parts.push(positioner_size_vars.as_str());
    }
    if !is_open && !wrapper_style.contains("pointer-events:") {
        style_parts.push("pointer-events: none;");
    }
    let combined_style = join_styles(style_parts);

    let data_state = pos_attrs.data_state().as_str();
    let is_hidden = !force_mount && (!runtime.should_render_content() || runtime.is_presence_hidden());
    let active_dir_str = active_dir.map(|d| d.as_str());

    let rt_mount = runtime.clone();
    let mut on_pointer_enter = runtime.content_pointer_enter();
    let mut on_pointer_leave = runtime.content_pointer_leave();

    let mut base = Vec::with_capacity(17);
    base.push(Attribute::new("id", positioner_id, None, false));
    base.push(Attribute::new("role", "presentation", None, false));
    push_attr_opt(&mut base, "dir", active_dir_str);
    push_attr_opt(&mut base, "style", combined_style);
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", pos_attrs.data_open());
    push_bool_data_attr(&mut base, "data-closed", pos_attrs.data_closed());
    base.push(Attribute::new(
        "data-side",
        resolved_side.as_str(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-align",
        resolved_align.as_str(),
        None,
        false,
    ));
    push_bool_data_attr(&mut base, "data-anchor-hidden", anchor_hidden);
    let effective_instant = runtime
        .data_instant()
        .or_else(|| suppress_mount_transition.then_some("measuring"));
    push_attr_opt(&mut base, "data-instant", effective_instant);
    base.push(Attribute::new(
        "data-monoxus-preview-card-positioner",
        pos_attrs.data_monoxus_preview_card_positioner(),
        None,
        false,
    ));
    push_event_handler::<MountedData>(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            rt_mount.capture_positioner(evt.data());
        })),
    );
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerenter",
        Some(EventHandler::new(move |evt: PointerEvent| {
            on_pointer_enter(evt);
        })),
    );
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerleave",
        Some(EventHandler::new(move |evt: PointerEvent| {
            on_pointer_leave(evt);
        })),
    );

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
