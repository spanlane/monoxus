use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, join_styles, merge_props, push_attr_opt, push_event_handler,
    },
    keyboard::{is_escape_key, is_ime_composing_key},
    overlay::{
        DismissBehavior, FloatingCollisionAvoidance, FloatingPositionMethod, FloatingReadiness,
        OverlayBranchContext, PlacementAlign, PlacementSide, PresenceState, StickyStrategy,
        is_overlay_escape_consumed, is_topmost_overlay_layer, mark_overlay_escape_consumed,
        use_overlay_branch_provider, use_register_parent_overlay_branches, use_watcher_slot,
    },
    shared::{
        CloseAutoFocusEvent, Direction, EscapeKeyDownEvent, FocusOutsideEvent,
        InteractOutsideEvent, OpenAutoFocusEvent, PointerDownOutsideEvent, PreventableEvent,
        use_direction_context,
    },
    state::sync_signal,
};

use super::{
    attrs::{SelectBackdropAttributes, SelectPopupAttributes, SelectPositionerAttributes},
    portal::try_use_select_portal_context,
    types::{SELECT_ITEM_ALIGNED_CONTENT_MARGIN, SelectContext, SelectPosition},
};

/// Context provided by [`SelectPositioner`] to [`SelectPopup`],
/// [`crate::select::SelectArrow`], and scroll arrow parts.
#[derive(Clone, Copy, PartialEq)]
pub struct SelectPositionerContext {
    pub side: Signal<PlacementSide>,
    pub align: Signal<PlacementAlign>,
    pub data_side: Signal<&'static str>,
    pub anchor_hidden: Signal<bool>,
    pub arrow_x: Signal<Option<f32>>,
    pub arrow_y: Signal<Option<f32>>,
    pub arrow_uncentered: Signal<bool>,
    pub positioner_id: Signal<String>,
    pub item_aligned_active: Signal<bool>,
}

#[derive(Clone, PartialEq, Props)]
pub struct SelectBackdropProps {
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
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Optional backdrop overlay rendered beneath a select popup surface.
#[component]
pub fn SelectBackdrop(props: SelectBackdropProps) -> Element {
    let SelectBackdropProps {
        id,
        class,
        style,
        force_mount,
        keep_mounted,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<SelectContext>();
    let portal_ctx = try_use_select_portal_context();

    let backdrop_id = id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().backdrop_id());
    ctx.runtime.set_backdrop_id(Some(backdrop_id.clone()));

    {
        let drop_rt = ctx.runtime.clone();
        let drop_id = backdrop_id.clone();
        use_drop(move || {
            if drop_rt.backdrop_id().as_deref() == Some(drop_id.as_str()) {
                drop_rt.set_backdrop_id(None);
            }
        });
    }

    let effective_keep =
        keep_mounted || portal_ctx.as_ref().is_some_and(|p| *p.keep_mounted.read());
    let presence_mounted = ctx.runtime.should_render_content();
    let should_render = force_mount || effective_keep || presence_mounted;
    if !should_render {
        return rsx! {};
    }

    let is_open = ctx.runtime.is_open();
    let attrs = SelectBackdropAttributes::new(backdrop_id, is_open)
        .with_starting_style(ctx.runtime.data_starting_style().is_some())
        .with_ending_style(ctx.runtime.data_ending_style().is_some());

    let is_hidden = !force_mount && (!presence_mounted || ctx.runtime.is_hidden());
    let mut style_parts: Vec<&str> = Vec::with_capacity(2);
    style_parts.push("user-select: none; -webkit-user-select: none;");
    if !is_open {
        style_parts.push("pointer-events: none;");
    }
    let base_style = join_styles(style_parts);

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    push_attr_opt(&mut base, "style", base_style);
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("data-state", attrs.data_state_str(), None, false));
    push_attr_opt(&mut base, "data-open", attrs.data_open());
    push_attr_opt(&mut base, "data-closed", attrs.data_closed());
    push_attr_opt(&mut base, "data-starting-style", attrs.data_starting_style());
    push_attr_opt(&mut base, "data-ending-style", attrs.data_ending_style());

    let user = collect_user_attrs(class, style, attributes);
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

#[derive(Clone, PartialEq, Props)]
pub struct SelectPositionerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = true)]
    pub align_item_with_trigger: bool,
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

/// Floating positioning wrapper anchoring [`SelectPopup`] against the select trigger.
#[component]
pub fn SelectPositioner(props: SelectPositionerProps) -> Element {
    let SelectPositionerProps {
        id,
        class,
        style,
        align_item_with_trigger,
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

    let ctx = use_context::<SelectContext>();
    let portal_ctx = try_use_select_portal_context();

    let effective_keep =
        keep_mounted || portal_ctx.as_ref().is_some_and(|p| *p.keep_mounted.read());
    let positioner_id = id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().positioner_id());

    let next_side = side.unwrap_or(PlacementSide::Bottom);
    let next_align = align.unwrap_or(PlacementAlign::Center);
    let resolved_anchor = anchor.or(custom_anchor);
    let requested_position = if align_item_with_trigger {
        SelectPosition::ItemAligned
    } else {
        SelectPosition::Popper
    };

    ctx.runtime.set_uses_positioner(true);
    ctx.runtime.set_positioner_id(Some(positioner_id.clone()));
    ctx.runtime.set_is_static_content(false);
    ctx.runtime.set_position(requested_position);
    ctx.runtime.set_side(next_side);
    ctx.runtime.set_align(next_align);
    ctx.runtime.set_side_offset(side_offset);
    ctx.runtime.set_align_offset(align_offset);
    ctx.runtime.set_arrow_padding(arrow_padding);
    ctx.runtime.set_collision_padding(collision_padding);
    ctx.runtime.set_collision_boundary(collision_boundary);
    ctx.runtime.set_collision_avoidance(collision_avoidance);
    ctx.runtime.set_avoid_collisions(avoid_collisions);
    ctx.runtime.set_sticky(sticky);
    ctx.runtime.set_hide_when_detached(hide_when_detached);
    ctx.runtime.set_position_method(position_method);
    ctx.runtime
        .set_disable_anchor_tracking(disable_anchor_tracking);
    ctx.runtime.set_custom_anchor(resolved_anchor);
    ctx.runtime.set_force_mount(force_mount);
    ctx.runtime.set_keep_mounted(effective_keep);

    {
        let drop_rt = ctx.runtime.clone();
        let drop_pid = positioner_id.clone();
        use_drop(move || {
            if drop_rt.positioner_id().as_deref() == Some(drop_pid.as_str()) {
                drop_rt.set_positioner_id(None);
                drop_rt.set_uses_positioner(false);
            }
            drop_rt.set_collision_avoidance(None);
            drop_rt.set_disable_anchor_tracking(false);
            drop_rt.set_position_method(None);
            drop_rt.set_keep_mounted(false);
            drop_rt.set_popup_side(None);
        });
    }

    let is_open = ctx.runtime.is_open();
    let presence_mounted = ctx.runtime.should_render_content();
    let should_render = force_mount || effective_keep || presence_mounted;

    let parent_branch = try_consume_context::<OverlayBranchContext>();
    use_register_parent_overlay_branches(parent_branch, is_open, vec![positioner_id.clone()]);

    // Compute ItemAligned geometry once the floating layer has resolved initial layout,
    // and dismiss on window resize while item-aligned is active.
    let readiness_now = ctx.runtime.content_readiness();
    let placement_now = ctx.runtime.placement();
    let aligned_runtime = ctx.runtime.clone();
    let mut last_aligned_trigger = use_hook(|| {
        CopyValue::new(None::<monoxus_dom_foundation::foundation::overlay::Rect2D>)
    });
    let mut last_window_size = use_hook(|| CopyValue::new(None::<(f64, f64)>));
    use_effect(use_reactive(
        (
            &is_open,
            &align_item_with_trigger,
            &readiness_now,
            &placement_now,
        ),
        move |(open, item_aligned, readiness, placement)| {
            if !open || !item_aligned {
                let _ = last_aligned_trigger.try_write().map(|mut w| *w = None);
                let _ = last_window_size.try_write().map(|mut w| *w = None);
                return;
            }
            if readiness != FloatingReadiness::Ready || placement.is_none() {
                return;
            }
            let curr_win = oxidase::dom::document().inner_size();
            let prev_win = last_window_size.try_read().ok().and_then(|g| *g);
            if let Some((pw, ph)) = prev_win
                && ((pw - curr_win.0).abs() > 1.0 || (ph - curr_win.1).abs() > 1.0)
                && aligned_runtime.item_aligned_active()
            {
                let _ = last_window_size.try_write().map(|mut w| *w = Some(curr_win));
                aligned_runtime.close_dropdown();
                return;
            }
            let _ = last_window_size.try_write().map(|mut w| *w = Some(curr_win));

            let anchor_id = aligned_runtime
                .custom_anchor()
                .unwrap_or_else(|| aligned_runtime.current_trigger_id());
            let trigger_rect =
                monoxus_dom_foundation::foundation::browser::get_element_client_rect(&anchor_id);
            let already_computed = aligned_runtime
                .state
                .item_aligned_position
                .try_peek()
                .is_ok_and(|g| g.is_some());
            let trigger_moved = match (
                last_aligned_trigger.try_read().ok().and_then(|g| *g),
                trigger_rect,
            ) {
                (Some(prev), Some(curr)) => {
                    (prev.x - curr.x).abs() > 0.5
                        || (prev.y - curr.y).abs() > 0.5
                        || (prev.width - curr.width).abs() > 0.5
                        || (prev.height - curr.height).abs() > 0.5
                }
                _ => true,
            };
            if !already_computed || trigger_moved {
                let _ = last_aligned_trigger
                    .try_write()
                    .map(|mut w| *w = trigger_rect);
                let cid = aligned_runtime.current_content_id();
                let _ = aligned_runtime.compute_and_apply_item_aligned_position(&cid);
            }
        },
    ));

    let resolved_side = placement_now
        .as_ref()
        .map(|p| p.side())
        .unwrap_or(next_side);
    let resolved_align = placement_now
        .as_ref()
        .map(|p| p.align())
        .unwrap_or(next_align);
    let anchor_hidden = placement_now
        .as_ref()
        .is_some_and(|p| p.reference_hidden());
    let arrow_pos = placement_now.as_ref().map(|p| *p.arrow());
    let arrow_x_val = arrow_pos.and_then(|a| a.x());
    let arrow_y_val = arrow_pos.and_then(|a| a.y());
    let arrow_uncentered_val = arrow_pos.is_some_and(|a| a.uncentered());

    let item_aligned_opt = if align_item_with_trigger {
        ctx.runtime.item_aligned_position()
    } else {
        None
    };
    let item_aligned_active = align_item_with_trigger
        && !ctx.runtime.last_open_was_touch()
        && !item_aligned_opt.is_some_and(|p| p.fell_back_to_popper);
    let effective_data_side = if item_aligned_active {
        "none"
    } else {
        resolved_side.as_str()
    };
    ctx.runtime
        .set_popup_side(is_open.then_some(effective_data_side));

    let mut side_sig = use_signal(|| resolved_side);
    let mut align_sig = use_signal(|| resolved_align);
    let mut data_side_sig = use_signal(|| effective_data_side);
    let mut anchor_hidden_sig = use_signal(|| anchor_hidden);
    let mut arrow_x_sig = use_signal(|| arrow_x_val);
    let mut arrow_y_sig = use_signal(|| arrow_y_val);
    let mut arrow_uncentered_sig = use_signal(|| arrow_uncentered_val);
    let mut pos_id_sig = use_signal(|| positioner_id.clone());
    let mut aligned_active_sig = use_signal(|| item_aligned_active);

    sync_signal(&mut side_sig, resolved_side);
    sync_signal(&mut align_sig, resolved_align);
    sync_signal(&mut data_side_sig, effective_data_side);
    sync_signal(&mut anchor_hidden_sig, anchor_hidden);
    sync_signal(&mut arrow_x_sig, arrow_x_val);
    sync_signal(&mut arrow_y_sig, arrow_y_val);
    sync_signal(&mut arrow_uncentered_sig, arrow_uncentered_val);
    sync_signal(&mut pos_id_sig, positioner_id.clone());
    sync_signal(&mut aligned_active_sig, item_aligned_active);

    use_context_provider(|| SelectPositionerContext {
        side: side_sig,
        align: align_sig,
        data_side: data_side_sig,
        anchor_hidden: anchor_hidden_sig,
        arrow_x: arrow_x_sig,
        arrow_y: arrow_y_sig,
        arrow_uncentered: arrow_uncentered_sig,
        positioner_id: pos_id_sig,
        item_aligned_active: aligned_active_sig,
    });

    if !should_render {
        return rsx! {};
    }

    let is_ready = readiness_now == FloatingReadiness::Ready
        && placement_now.is_some()
        && (!align_item_with_trigger || item_aligned_opt.is_some());
    let is_hidden = !force_mount && (!presence_mounted || ctx.runtime.is_hidden());
    let content_z_index = ctx.runtime.content_z_index();

    let pos_style = if is_ready {
        if let Some(aligned) = item_aligned_opt.filter(|p| !p.fell_back_to_popper) {
            let (_, window_h) = oxidase::dom::document().inner_size();
            let max_h = (window_h - SELECT_ITEM_ALIGNED_CONTENT_MARGIN * 2.0)
                .max(aligned.height)
                .max(0.0);
            let z_part = content_z_index
                .as_deref()
                .map(|z| format!(" z-index: {z};"))
                .unwrap_or_default();
            format!(
                "position: fixed; left: {}px; top: {}px; min-width: {}px; height: {}px; max-height: {}px; display: flex; flex-direction: column; visibility: visible; pointer-events: auto;{z_part}",
                aligned.left, aligned.top, aligned.min_width, aligned.height, max_h,
            )
        } else {
            placement_now
                .as_ref()
                .expect("is_ready implies placement_now is Some")
                .wrapper_style(readiness_now, content_z_index.as_deref())
        }
    } else {
        FloatingReadiness::wrapper_measuring_style_for_method(
            ctx.runtime.effective_position_method(),
            content_z_index.as_deref(),
        )
    };

    let css_vars = if is_ready {
        ctx.runtime.content_css_custom_properties()
    } else {
        monoxus_dom_foundation::foundation::overlay::GeometryVars::unprefixed_seeded_css_custom_properties()
            .to_string()
    };
    let pointer_style = if !is_open || !is_ready {
        "pointer-events: none;"
    } else {
        ""
    };
    let base_style = join_styles([pos_style.as_str(), css_vars.as_str(), pointer_style]);

    let attrs = SelectPositionerAttributes::new(
        positioner_id,
        is_open,
        effective_data_side,
        resolved_align.as_str(),
    )
    .with_anchor_hidden(anchor_hidden)
    .with_instant(ctx.runtime.instant_reason());

    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new(
        "data-monoxus-floating-content-wrapper",
        "",
        None,
        false,
    ));
    push_attr_opt(&mut base, "style", base_style);
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("data-state", attrs.data_state_str(), None, false));
    push_attr_opt(&mut base, "data-open", attrs.data_open());
    push_attr_opt(&mut base, "data-closed", attrs.data_closed());
    base.push(Attribute::new("data-side", attrs.data_side(), None, false));
    base.push(Attribute::new("data-align", attrs.data_align(), None, false));
    push_attr_opt(&mut base, "data-anchor-hidden", attrs.data_anchor_hidden());
    push_attr_opt(&mut base, "data-instant", attrs.data_instant());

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

#[derive(Clone, PartialEq, Props)]
pub struct SelectPopupProps {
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
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_focus_outside: Option<EventHandler<FocusOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    #[props(default)]
    pub on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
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

/// Interactive select popup surface rendered inside [`SelectPositioner`].
///
/// Owns `role="presentation"` when a descendant [`crate::select::SelectList`] is mounted,
/// or `role="listbox"` (with `aria-multiselectable`, `aria-readonly`, and scroll-container
/// fallback) when items are rendered directly inside `SelectPopup`.
#[component]
pub fn SelectPopup(props: SelectPopupProps) -> Element {
    let SelectPopupProps {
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

    let ctx = use_context::<SelectContext>();
    let positioner_ctx = try_consume_context::<SelectPositionerContext>();
    let context_dir = use_direction_context(None);
    let runtime_dir = *ctx.runtime.state.dir.read();
    let effective_dir = if runtime_dir != Direction::Ltr {
        runtime_dir
    } else {
        context_dir
    };

    let rels = ctx.runtime.select().relationships().clone();
    let default_content_id = rels.content_id().to_owned();
    let popup_id = id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| default_content_id.clone());
    ctx.runtime.set_content_id(popup_id.clone());
    ctx.runtime.set_final_focus(final_focus);
    ctx.runtime
        .set_escape_key_down_behavior(escape_key_down_behavior);
    ctx.runtime
        .set_interact_outside_behavior(interact_outside_behavior);
    ctx.runtime.set_on_escape_key_down(on_escape_key_down);
    ctx.runtime
        .set_on_pointer_down_outside(on_pointer_down_outside);
    ctx.runtime.set_on_focus_outside(on_focus_outside);
    ctx.runtime.set_on_interact_outside(on_interact_outside);
    ctx.runtime.set_on_open_auto_focus(on_open_auto_focus);
    ctx.runtime.set_on_close_auto_focus(on_close_auto_focus);

    let has_list = ctx.runtime.is_list_mounted();
    if !has_list {
        ctx.runtime.set_viewport_id(popup_id.clone());
    }

    let is_open = ctx.runtime.is_open();
    let is_suspended = ctx.runtime.presence_state() == PresenceState::Suspended;
    let should_render = ctx.runtime.should_render_content()
        || ctx.runtime.force_mount()
        || ctx.runtime.keep_mounted();
    let is_hidden = !ctx.runtime.force_mount() && ctx.runtime.is_hidden();

    let parent_branch = try_consume_context::<OverlayBranchContext>();
    use_register_parent_overlay_branches(parent_branch, is_open, vec![popup_id.clone()]);

    {
        let dismiss_handle = ctx.runtime.state.dismiss;
        let branch_ctx = use_overlay_branch_provider();
        branch_ctx.set_on_change(Some(std::rc::Rc::new(move |ids: &[String]| {
            if let Some(d) = dismiss_handle {
                d.set_context_branches(ids);
            }
        })));
    }

    // Focus popup & scroll highlighted item into view once open and ready.
    let readiness_now = ctx.runtime.content_readiness();
    let has_placement = ctx.runtime.placement().is_some();
    let is_item_aligned_requested = ctx.runtime.position().is_item_aligned();
    let item_aligned_ready =
        !is_item_aligned_requested || ctx.runtime.item_aligned_position().is_some();
    let focus_cid = popup_id.clone();
    let scroll_runtime = ctx.runtime.clone();
    let mut aligned_for_open = use_signal(|| false);
    use_effect(use_reactive(
        (&is_open, &readiness_now, &has_placement, &item_aligned_ready),
        move |(open, readiness, positioned, aligned_ready)| {
            if !open {
                if *aligned_for_open.peek() {
                    aligned_for_open.set(false);
                }
                return;
            }
            if readiness == FloatingReadiness::Ready
                && positioned
                && aligned_ready
                && !*aligned_for_open.peek()
            {
                aligned_for_open.set(true);
                monoxus_dom_foundation::foundation::browser::focus_element_reliable(
                    &focus_cid,
                    monoxus_dom_foundation::foundation::browser::FocusOptions::new(true),
                );
                let item_aligned_owns_scroll = scroll_runtime.position().is_item_aligned()
                    && scroll_runtime
                        .state
                        .item_aligned_position
                        .try_peek()
                        .ok()
                        .and_then(|g| *g)
                        .is_some_and(|p| !p.fell_back_to_popper);
                if !item_aligned_owns_scroll
                    && let Some(ref v) = scroll_runtime.highlighted_value_untracked()
                {
                    let item_id = scroll_runtime.relationships().item_id(v);
                    let vp_id = scroll_runtime.current_viewport_id();
                    super::viewport::scroll_item_within_container(&vp_id, &focus_cid, &item_id);
                }
            }
        },
    ));

    // Synchronize mounted DOM order when open or registry changes.
    let order_cid = popup_id.clone();
    let order_runtime = ctx.runtime.clone();
    let reg_sig = ctx.runtime.state.registry;
    use_effect(use_reactive((&is_open,), move |(open,)| {
        if open {
            let _ = reg_sig.read();
            order_runtime.sync_dom_order(&order_cid);
        }
    }));

    // Refresh scroll arrow metrics when opening without a dedicated `SelectList`
    // (including `keep_mounted` / `force_mount` reopens).
    {
        let scroll_sync_rt = ctx.runtime.clone();
        use_effect(use_reactive((&is_open, &has_list), move |(open, list_mounted)| {
            if open && !list_mounted {
                scroll_sync_rt.sync_viewport_scroll_state();
            }
        }));
    }

    // Trigger pointer-drag guard.
    let trigger_move_watcher = use_watcher_slot();
    let trigger_up_watcher = use_watcher_slot();
    let has_trigger_pointer_down = ctx.runtime.trigger_pointer_down_pos().is_some();
    let drag_runtime = ctx.runtime.clone();
    use_effect(use_reactive(
        (&is_open, &has_trigger_pointer_down),
        move |(open, active_press)| {
            if !open || !active_press {
                trigger_move_watcher.clear();
                trigger_up_watcher.clear();
                return;
            }
            let move_rt = drag_runtime.clone();
            trigger_move_watcher.arm_with(move |_gen| {
                monoxus_dom_foundation::foundation::browser::start_document_pointer_stream(
                    move |pt| {
                        move_rt.record_trigger_drag_pos(pt.x, pt.y);
                    },
                )
                .into_watcher_guard()
            });
            let up_rt = drag_runtime.clone();
            trigger_up_watcher.arm_with(move |expected_gen| {
                monoxus_dom_foundation::foundation::browser::start_document_pointer_up_observer(
                    move || {
                        if trigger_up_watcher.generation() != expected_gen
                            || up_rt.trigger_pointer_down_pos_untracked().is_none()
                        {
                            return;
                        }
                        let rt_deferred = up_rt.clone();
                        monoxus_dom_foundation::foundation::browser::spawn_root_task(async move {
                            if rt_deferred.trigger_pointer_down_pos_untracked().is_none() {
                                return;
                            }
                            let exceeded = rt_deferred.last_trigger_drag_exceeds_threshold();
                            let saw_content = rt_deferred.take_content_saw_pointer_up();
                            rt_deferred.clear_trigger_pointer_down_pos();
                            if !saw_content && exceeded && rt_deferred.is_open() {
                                rt_deferred.mark_pointer_dismiss();
                                rt_deferred.close_dropdown();
                            }
                        });
                    },
                )
            });
        },
    ));

    {
        let drop_rt = ctx.runtime.clone();
        let drop_cid = popup_id.clone();
        let drop_default_cid = default_content_id;
        use_drop(move || {
            drop_rt.clear_content_z_index();
            drop_rt.set_final_focus(None);
            if drop_rt.current_content_id() == drop_cid {
                drop_rt.set_content_id(drop_default_cid);
            }
        });
    }

    if !should_render {
        return rsx! {};
    }

    let hl = ctx.runtime.highlighted_value();
    let activedescendant = (!has_list)
        .then(|| hl.as_ref().map(|v| rels.item_id(v)))
        .flatten();
    let is_multiple = ctx.runtime.select().is_multiple();
    let is_read_only = ctx.runtime.is_read_only();

    let (data_side_str, data_align_str) = if let Some(pos_ctx) = positioner_ctx {
        (*pos_ctx.data_side.read(), pos_ctx.align.read().as_str())
    } else {
        (
            if ctx.runtime.item_aligned_active() {
                "none"
            } else {
                ctx.runtime.side().as_str()
            },
            ctx.runtime.align().as_str(),
        )
    };

    let attrs = SelectPopupAttributes::new(
        popup_id.clone(),
        has_list,
        is_open,
        data_side_str,
        data_align_str,
    )
    .with_aria_activedescendant(activedescendant)
    .with_multiselectable(!has_list && is_multiple)
    .with_readonly(!has_list && is_read_only)
    .with_instant(ctx.runtime.instant_reason())
    .with_starting_style(ctx.runtime.data_starting_style().is_some())
    .with_ending_style(ctx.runtime.data_ending_style().is_some());

    let is_ready = readiness_now == FloatingReadiness::Ready
        && has_placement
        && item_aligned_ready;
    let display_style = if !is_open && !is_suspended && ctx.runtime.force_mount() {
        "display: none;"
    } else {
        "display: flex;"
    };
    let pointer_events_style = if !is_ready || !is_open {
        "pointer-events: none;"
    } else {
        "pointer-events: auto;"
    };
    let origin_override_style = ctx
        .runtime
        .transform_origin_override()
        .map(|origin| format!("--transform-origin: {origin};"))
        .unwrap_or_default();
    let hide_scrollbar = !has_list && ctx.runtime.should_hide_native_scrollbar();
    let overflow_style = if !has_list {
        "overflow-y: auto; max-height: 100%;"
    } else {
        "max-height: 100%;"
    };
    let mut style_parts: Vec<&str> = Vec::with_capacity(8);
    style_parts.push(display_style);
    style_parts.push("position: relative; flex-direction: column; box-sizing: border-box; outline: none;");
    style_parts.push(overflow_style);
    if ctx.runtime.item_aligned_active() {
        style_parts.push("height: 100%;");
    }
    if hide_scrollbar {
        style_parts.push("scrollbar-width: none; -ms-overflow-style: none;");
    }
    if !origin_override_style.is_empty() {
        style_parts.push(origin_override_style.as_str());
    }
    style_parts.push(pointer_events_style);
    #[cfg(not(target_arch = "wasm32"))]
    if !is_ready {
        style_parts.push("animation-name: none;");
    }
    let base_style = join_styles(style_parts);

    let kd_runtime = ctx.runtime.clone();
    let kd_cid = popup_id.clone();
    let user_kd = on_key_down;
    let internal_key_down = EventHandler::new(move |evt: KeyboardEvent| {
        if let Some(ref cb) = user_kd {
            cb.call(evt.clone());
        }
        if is_ime_composing_key(&evt) {
            return;
        }
        if is_escape_key(&evt.key()) {
            let esc_behavior = kd_runtime
                .escape_key_down_behavior()
                .unwrap_or(DismissBehavior::Close);
            if !esc_behavior.dismisses() {
                return;
            }
            if !kd_runtime.is_open() {
                evt.prevent_default();
                evt.stop_propagation();
                return;
            }
            if let Some(dismiss_handle) = kd_runtime.state.dismiss {
                let _ = dismiss_handle.handle_keydown(&evt);
                return;
            }
            if is_overlay_escape_consumed() || !is_topmost_overlay_layer(&kd_cid) {
                return;
            }
            let esc_evt: EscapeKeyDownEvent = PreventableEvent::empty();
            if let Some(cb) = kd_runtime
                .state
                .on_escape_key_down
                .try_read()
                .ok()
                .and_then(|s| *s)
            {
                cb.call(esc_evt.clone());
            }
            mark_overlay_escape_consumed();
            evt.prevent_default();
            evt.stop_propagation();
            if !esc_evt.is_default_prevented() {
                kd_runtime.close_dropdown();
            }
            return;
        }

        let now_ms = oxidase::time::monotonic_now_ms();
        kd_runtime.handle_content_keydown(&evt, now_ms);
    });

    let mount_rt = ctx.runtime.clone();
    let user_mounted = on_mounted;
    let focus_in_rt = ctx.runtime.clone();
    let focus_out_rt = ctx.runtime.clone();
    let content_up_rt = ctx.runtime.clone();
    let scroll_rt = ctx.runtime.clone();

    let mut base = Vec::with_capacity(24);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new(
        "tabindex",
        attrs.tabindex().to_string(),
        None,
        false,
    ));
    base.push(Attribute::new("dir", effective_dir.as_str(), None, false));
    push_attr_opt(
        &mut base,
        "aria-activedescendant",
        attrs.aria_activedescendant().map(str::to_owned),
    );
    push_attr_opt(&mut base, "aria-multiselectable", attrs.aria_multiselectable());
    push_attr_opt(&mut base, "aria-readonly", attrs.aria_readonly());
    push_attr_opt(&mut base, "style", base_style);
    if hide_scrollbar {
        base.push(Attribute::new(
            "data-monoxus-select-hide-scrollbar",
            "",
            None,
            false,
        ));
    }
    #[cfg(target_arch = "wasm32")]
    if !is_ready {
        base.push(Attribute::new("animation-name", "none", Some("style"), false));
    }
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("data-state", attrs.data_state_str(), None, false));
    push_attr_opt(&mut base, "data-open", attrs.data_open());
    push_attr_opt(&mut base, "data-closed", attrs.data_closed());
    base.push(Attribute::new("data-side", attrs.data_side(), None, false));
    base.push(Attribute::new("data-align", attrs.data_align(), None, false));
    push_attr_opt(&mut base, "data-instant", attrs.data_instant());
    push_attr_opt(&mut base, "data-starting-style", attrs.data_starting_style());
    push_attr_opt(&mut base, "data-ending-style", attrs.data_ending_style());
    push_event_handler(&mut base, "onkeydown", Some(internal_key_down));
    push_event_handler(
        &mut base,
        "onpointerup",
        Some(EventHandler::new(move |_evt: PointerEvent| {
            if content_up_rt.trigger_pointer_down_pos_untracked().is_some() {
                content_up_rt.mark_content_saw_pointer_up();
                content_up_rt.clear_trigger_pointer_down_pos();
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onfocusin",
        Some(EventHandler::new(move |evt: FocusEvent| {
            focus_in_rt.notify_composite_focus_in(evt);
        })),
    );
    push_event_handler(
        &mut base,
        "onfocusout",
        Some(EventHandler::new(move |evt: FocusEvent| {
            focus_out_rt.notify_composite_focus_out(evt);
        })),
    );
    if !has_list {
        push_event_handler(
            &mut base,
            "onscroll",
            Some(EventHandler::new(move |_evt: ScrollEvent| {
                scroll_rt.sync_viewport_scroll_state();
            })),
        );
    }
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            mount_rt.capture_content_mount(evt.data());
            if !mount_rt.is_list_mounted() {
                mount_rt.sync_viewport_scroll_state();
            }
            if let Some(ref cb) = user_mounted {
                cb.call(evt);
            }
        })),
    );

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        let rendered_child = child.call(merged);
        if hide_scrollbar {
            return rsx! {
                style { "{super::viewport::SELECT_HIDE_SCROLLBAR_CSS}" }
                {rendered_child}
            };
        }
        return rendered_child;
    }

    if hide_scrollbar {
        return rsx! {
            style { "{super::viewport::SELECT_HIDE_SCROLLBAR_CSS}" }
            div {
                ..merged,
                {children}
            }
        };
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}
