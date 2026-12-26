use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, join_styles, merge_props, push_attr_opt, push_event_handler},
    overlay::{
        FloatingCollisionAvoidance, FloatingHandle, FloatingMonitorSpec, FloatingPositionMethod,
        FloatingReadiness, OverlayBranchContext, PlacementAlign, PlacementSide, RootBoundary,
        use_cancellable_delay, use_floating_layer, use_overlay_branch_provider,
        use_register_parent_overlay_branches, use_watcher_slot,
    },
};

use super::{
    super::runtime::{NavigationMenuContext, format_css_vars, update_signal_if_changed},
    portal::NavigationMenuPortalContext,
};

const RESIZE_INSTANT_DURATION_MS: u64 = 100;

/// Context provided by `NavigationMenuPositioner` to `NavigationMenuPopup`, `NavigationMenuArrow`,
/// and `NavigationMenuViewport`.
#[derive(Clone, Copy, PartialEq)]
pub struct NavigationMenuPositionerContext {
    pub floating: FloatingHandle,
    pub side: Signal<PlacementSide>,
    pub align: Signal<PlacementAlign>,
    pub anchor_hidden: Signal<bool>,
    pub arrow_x: Signal<Option<f32>>,
    pub arrow_y: Signal<Option<f32>>,
    pub arrow_uncentered: Signal<bool>,
    pub positioner_id: Signal<String>,
}

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuPositionerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub anchor: Option<String>,
    #[props(default = FloatingPositionMethod::Absolute)]
    pub position_method: FloatingPositionMethod,
    #[props(default = PlacementSide::Bottom)]
    pub side: PlacementSide,
    #[props(default = PlacementAlign::Center)]
    pub align: PlacementAlign,
    #[props(default = 0.0)]
    pub side_offset: f32,
    #[props(default = 0.0)]
    pub align_offset: f32,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    #[props(default = 5.0)]
    pub collision_padding: f32,
    #[props(default)]
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    #[props(default = 5.0)]
    pub arrow_padding: f32,
    #[props(default = false)]
    pub sticky: bool,
    #[props(default = false)]
    pub disable_anchor_tracking: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn NavigationMenuPositioner(props: NavigationMenuPositionerProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let _portal_ctx = use_context::<NavigationMenuPortalContext>();
    let parent_branch = try_consume_context::<OverlayBranchContext>();

    let positioner_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.relationships.positioner_id().to_owned());

    let open = ctx.is_open();
    let mounted = ctx.is_popup_mounted();
    let dir = ctx.current_dir();

    ctx.register_positioner(positioner_id.clone());

    use_register_parent_overlay_branches(parent_branch, mounted, vec![positioner_id.clone()]);
    {
        let reg_ctx = ctx.clone();
        let unreg_ctx = ctx.clone();
        let branch_ctx = use_overlay_branch_provider();
        monoxus_dom_foundation::foundation::overlay::bind_overlay_branch_callbacks(
            &branch_ctx,
            move |branch: String| reg_ctx.register_branch(branch),
            move |branch: &str| unreg_ctx.unregister_branch(branch),
        );
    }

    let drop_ctx = ctx.clone();
    let drop_pos_id = positioner_id.clone();
    use_drop(move || {
        drop_ctx.unregister_positioner(&drop_pos_id);
    });

    let effective_anchor_id = props
        .anchor
        .clone()
        .or_else(|| ctx.current_active_trigger_id())
        .unwrap_or_default();

    let effective_collision_avoidance = props.collision_avoidance.unwrap_or_else(|| {
        if ctx.nested {
            FloatingCollisionAvoidance::popup()
        } else {
            FloatingCollisionAvoidance::dropdown()
        }
    });

    // Native Blitz portals remain in-place (no VDOM reparenting or CSS Top Layer yet),
    // so resolve Absolute -> Fixed to avoid ancestor `overflow: hidden` clipping.
    // Tracked at spanlane/blitz#62 (ah:01M9SEBWKNA9RX348V8RYCB2NX).
    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
    let effective_position_method = match props.position_method {
        FloatingPositionMethod::Absolute | FloatingPositionMethod::Fixed => {
            FloatingPositionMethod::Fixed
        }
    };
    #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
    let effective_position_method = props.position_method;

    let mut spec = FloatingMonitorSpec::new(effective_anchor_id.clone(), positioner_id.clone());
    spec.side = props.side;
    spec.align = props.align;
    spec.direction = dir;
    spec.side_offset = props.side_offset;
    spec.align_offset = props.align_offset;
    spec.avoid_collisions = props.avoid_collisions;
    spec.boundary_id = props.collision_boundary.clone();
    spec.collision_padding = props.collision_padding;
    spec.arrow_padding = props.arrow_padding;
    spec.hide_when_detached = true;
    spec.sticky = props.sticky;
    spec.namespace = Some("navigation-menu".to_string());
    spec.position_method = effective_position_method;
    spec.collision_avoidance = Some(effective_collision_avoidance);
    spec.shift_root_boundary = Some(RootBoundary::LayoutViewport);
    spec.limit_shift = true;
    spec.adaptive_origin = true;
    spec.emit_unprefixed_vars = true;

    let mut locked_once = use_hook(|| CopyValue::new(false));
    let active_floating = mounted && !effective_anchor_id.is_empty() && (!props.disable_anchor_tracking || !locked_once.try_read().is_ok_and(|v| *v));
    let floating = use_floating_layer(active_floating, spec, None);

    // Recompute floating placement whenever `--positioner-width` / `--positioner-height` or the
    // active anchor updates so Flip/Shift immediately realigns against the new popup dimensions.
    let positioner_size = ctx.sizing_state.read().positioner_size();
    use_effect(use_reactive(
        (&active_floating, &positioner_size, &effective_anchor_id),
        move |(is_active, size_opt, _anchor_id)| {
            if is_active && size_opt.is_some() {
                floating.refresh();
            }
        },
    ));

    let readiness = floating.readiness();
    let placement = floating.placement();
    if readiness == FloatingReadiness::Ready {
        let _ = locked_once.try_write().map(|mut w| *w = true);
    } else if !mounted {
        let _ = locked_once.try_write().map(|mut w| *w = false);
    }

    // Track `data-instant`: Frame 0 before first lock + double-rAF after initial open + 100ms on window resize.
    let initial_instant = use_signal(|| true);
    let resize_instant = use_signal(|| false);
    let mut needs_initial_reset = use_hook(|| CopyValue::new(true));
    let mut prev_open = use_hook(|| CopyValue::new(open));
    let mut prev_ready = use_hook(|| CopyValue::new(false));
    let initial_frame_gen = use_hook(|| CopyValue::new(0_u64));
    let initial_frame_guard =
        use_hook(|| CopyValue::new(Option::<oxidase::frame::FrameRequestGuard>::None));
    let resize_delay = use_cancellable_delay();
    let resize_watcher = use_watcher_slot();

    let was_open = prev_open.try_read().map(|v| *v).unwrap_or(open);
    if was_open != open {
        let _ = prev_open.try_write().map(|mut w| *w = open);
        if !open && !mounted {
            let _ = needs_initial_reset.try_write().map(|mut w| *w = true);
            update_signal_if_changed(initial_instant, true);
            update_signal_if_changed(resize_instant, false);
            resize_delay.cancel();
        }
    }
    if !mounted {
        let _ = needs_initial_reset.try_write().map(|mut w| *w = true);
        update_signal_if_changed(initial_instant, true);
        update_signal_if_changed(resize_instant, false);
    }

    let is_ready = readiness == FloatingReadiness::Ready;
    let was_ready = prev_ready.try_read().map(|v| *v).unwrap_or(false);
    if was_ready != is_ready {
        let _ = prev_ready.try_write().map(|mut w| *w = is_ready);
        if is_ready {
            let _ = needs_initial_reset.try_write().map(|mut w| *w = true);
            update_signal_if_changed(initial_instant, true);
        }
    }
    let ctx_for_instant = ctx.clone();
    use_effect(use_reactive(
        (&open, &mounted, &is_ready),
        move |(is_open, is_mounted, ready)| {
            let mut gen_slot = initial_frame_gen;
            let expected_gen = gen_slot
                .try_write()
                .map(|mut g| {
                    *g = g.wrapping_add(1);
                    *g
                })
                .unwrap_or(0);
            let mut guard_slot = initial_frame_guard;
            let _ = guard_slot.try_write().map(|mut g| g.take());

            if !is_mounted {
                let _ = needs_initial_reset.try_write().map(|mut w| *w = true);
                update_signal_if_changed(initial_instant, true);
                return;
            }
            if !is_open || !ready {
                return;
            }
            if !needs_initial_reset.try_read().is_ok_and(|v| *v) {
                return;
            }

            let runtime = dioxus::core::Runtime::try_current();
            let alive_ref = ctx_for_instant.clone();
            let delay_check = resize_delay;
            match oxidase::frame::request_next_frame(move |_| {
                let _rt_guard = runtime
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                if !alive_ref.is_alive() {
                    return;
                }
                if initial_frame_gen
                    .try_read()
                    .is_ok_and(|g| *g != expected_gen)
                {
                    return;
                }

                let runtime_inner = runtime.clone();
                let alive_inner = alive_ref.clone();
                match oxidase::frame::request_next_frame(move |_| {
                    let _rt_guard = runtime_inner
                        .as_ref()
                        .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                    if !alive_inner.is_alive() {
                        return;
                    }
                    if initial_frame_gen
                        .try_read()
                        .is_ok_and(|g| *g != expected_gen)
                    {
                        return;
                    }
                    let mut gslot = initial_frame_guard;
                    let _ = gslot.try_write().map(|mut g| g.take());
                    let mut reset_slot = needs_initial_reset;
                    let _ = reset_slot.try_write().map(|mut w| *w = false);
                    if !delay_check.is_pending() {
                        update_signal_if_changed(initial_instant, false);
                    }
                }) {
                    Ok(inner_guard) => {
                        let mut gslot = initial_frame_guard;
                        if let Ok(mut w) = gslot.try_write() {
                            *w = Some(inner_guard);
                        }
                    }
                    Err(_) => {
                        let mut gslot = initial_frame_guard;
                        let _ = gslot.try_write().map(|mut g| g.take());
                        let mut reset_slot = needs_initial_reset;
                        let _ = reset_slot.try_write().map(|mut w| *w = false);
                        if !delay_check.is_pending() {
                            update_signal_if_changed(initial_instant, false);
                        }
                    }
                }
            }) {
                Ok(guard) => {
                    if let Ok(mut w) = guard_slot.try_write() {
                        *w = Some(guard);
                    }
                }
                Err(_) => {
                    let mut reset_slot = needs_initial_reset;
                    let _ = reset_slot.try_write().map(|mut w| *w = false);
                    if !resize_delay.is_pending() {
                        update_signal_if_changed(initial_instant, false);
                    }
                }
            }
        },
    ));

    // Observe window resize via `oxidase::dom::observer::observe_window_resize` and arm
    // `data-instant` for 100ms (`FM-NM-2`).
    let ctx_for_resize = ctx.clone();
    use_effect(use_reactive((&open,), move |(is_open,)| {
        resize_watcher.clear();
        if !is_open {
            resize_delay.cancel();
            update_signal_if_changed(resize_instant, false);
            return;
        }
        let live_scope =
            monoxus_dom_foundation::foundation::browser::LiveScopeHandle::capture_current();
        let ctx_cb = ctx_for_resize.clone();
        resize_watcher.arm_with(move |expected_gen| {
            oxidase::dom::observer::observe_window_resize(move || {
                let run = || {
                    if !ctx_cb.is_alive() || resize_watcher.generation() != expected_gen {
                        return;
                    }
                    update_signal_if_changed(resize_instant, true);
                    let _ = floating.recalculate_sync();
                    ctx_cb.sync_popup_size_immediately();
                    let alive_timer = ctx_cb.clone();
                    resize_delay.schedule(RESIZE_INSTANT_DURATION_MS, move || {
                        if !alive_timer.is_alive() {
                            return;
                        }
                        update_signal_if_changed(resize_instant, false);
                    });
                };
                if let Some(scope) = &live_scope {
                    scope.run(run);
                } else {
                    run();
                }
            })
            .unwrap_or_else(|_| monoxus_dom_foundation::foundation::browser::WatcherGuard::noop())
        });
    }));

    use_drop(move || {
        let mut gen_slot = initial_frame_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        let mut guard_slot = initial_frame_guard;
        let _ = guard_slot.try_write().map(|mut g| g.take());
        resize_watcher.clear();
        resize_delay.cancel();
    });

    let resolved_side = placement
        .as_ref()
        .map(|p| p.side().to_logical(props.side, dir))
        .unwrap_or(props.side);
    let resolved_align = placement.as_ref().map(|p| p.align()).unwrap_or(props.align);
    let anchor_hidden = placement.as_ref().is_some_and(|p| p.reference_hidden());
    let arrow_pos = placement.as_ref().map(|p| *p.arrow());
    let arrow_x_val = arrow_pos.and_then(|a| a.x());
    let arrow_y_val = arrow_pos.and_then(|a| a.y());
    let arrow_uncentered_val = arrow_pos.is_some_and(|a| a.uncentered());

    let side_sig = use_signal(|| resolved_side);
    let align_sig = use_signal(|| resolved_align);
    let anchor_hidden_sig = use_signal(|| anchor_hidden);
    let arrow_x_sig = use_signal(|| arrow_x_val);
    let arrow_y_sig = use_signal(|| arrow_y_val);
    let arrow_uncentered_sig = use_signal(|| arrow_uncentered_val);
    let pos_id_sig = use_signal(|| positioner_id.clone());

    update_signal_if_changed(side_sig, resolved_side);
    update_signal_if_changed(align_sig, resolved_align);
    update_signal_if_changed(anchor_hidden_sig, anchor_hidden);
    update_signal_if_changed(arrow_x_sig, arrow_x_val);
    update_signal_if_changed(arrow_y_sig, arrow_y_val);
    update_signal_if_changed(arrow_uncentered_sig, arrow_uncentered_val);
    update_signal_if_changed(pos_id_sig, positioner_id.clone());

    use_context_provider(|| NavigationMenuPositionerContext {
        floating,
        side: side_sig,
        align: align_sig,
        anchor_hidden: anchor_hidden_sig,
        arrow_x: arrow_x_sig,
        arrow_y: arrow_y_sig,
        arrow_uncentered: arrow_uncentered_sig,
        positioner_id: pos_id_sig,
    });

    let is_instant = !is_ready || (open && *initial_instant.read()) || *resize_instant.read();

    let mut wrapper_style = floating.wrapper_style_adaptive(Some(effective_position_method));
    if !open {
        wrapper_style = wrapper_style.replace("pointer-events: auto;", "pointer-events: none;");
    }
    let unprefixed_vars = floating.unprefixed_css_custom_properties();
    let pos_size_vars = format_css_vars(&ctx.sizing_state.read().positioner_css_variables());
    let combined_style = join_styles([
        wrapper_style.as_str(),
        unprefixed_vars.as_str(),
        pos_size_vars.as_str(),
    ])
    .unwrap_or_default();

    let pos_attrs = ctx.positioner_attributes(
        open,
        mounted,
        resolved_side,
        resolved_align,
        anchor_hidden,
        is_instant,
        Some(positioner_id),
        Some(&combined_style),
    );

    let on_pointer_enter = {
        let ctx = ctx.clone();
        EventHandler::new(move |_: PointerEvent| {
            ctx.on_content_enter();
        })
    };

    let on_pointer_leave = {
        let ctx = ctx.clone();
        EventHandler::new(move |evt: PointerEvent| {
            if evt.pointer_type() != "mouse" {
                return;
            }
            if ctx.active_item_open_on_hover() {
                ctx.on_content_leave(ctx.active_item_open_on_hover_opt());
            }
        })
    };

    let on_internal_mounted = EventHandler::new(move |evt: MountedEvent| {
        floating.capture_content(evt.data());
    });

    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new("id", pos_attrs.id().to_owned(), None, false));
    push_attr_opt(
        &mut base,
        "style",
        (!pos_attrs.style().is_empty()).then(|| pos_attrs.style().to_owned()),
    );
    push_attr_opt(&mut base, "data-open", pos_attrs.data_open());
    push_attr_opt(&mut base, "data-closed", pos_attrs.data_closed());
    base.push(Attribute::new("data-side", pos_attrs.data_side(), None, false));
    base.push(Attribute::new(
        "data-align",
        pos_attrs.data_align(),
        None,
        false,
    ));
    push_attr_opt(
        &mut base,
        "data-anchor-hidden",
        pos_attrs.data_anchor_hidden(),
    );
    push_attr_opt(&mut base, "data-instant", pos_attrs.data_instant());
    if pos_attrs.is_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }
    if pos_attrs.is_inert() {
        base.push(Attribute::new("inert", true, None, false));
    }
    push_event_handler::<PointerData>(&mut base, "onpointerenter", Some(on_pointer_enter));
    push_event_handler::<PointerData>(&mut base, "onpointerleave", Some(on_pointer_leave));
    push_event_handler::<MountedData>(&mut base, "onmounted", Some(on_internal_mounted));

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
