use std::{
    cell::RefCell,
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll},
};

use dioxus::prelude::*;
use ui_sdk::{
    drawer::{DrawerReleaseDecision, MIN_SWIPE_THRESHOLD},
    kernel::{ChangeContext, ChangeReason, ChangeSource},
};

use monoxus_dom_foundation::foundation::{
    browser::{
        DocumentPointerStreamGuard, ResizeObserverBox, WatcherGuard, start_document_pointer_stream,
        start_document_pointer_up_observer, start_resize_monitor, try_release_pointer_capture,
        try_set_pointer_capture,
    },
    compose::{
        MergePropsConfig, collect_user_attrs, merge_props_with_config, push_attr_opt,
        push_event_handler,
    },
    state::{DataState, sync_signal},
};

use super::super::{
    context::{
        DrawerContext, DrawerViewportContext, try_use_drawer_portal_context,
        try_use_drawer_virtual_keyboard_context,
    },
    gesture::{
        GestureArbitrationOutcome, GestureArbitrationState, should_ignore_swipe_for_text_selection,
        start_non_passive_touch_move_observer,
    },
    runtime::{DrawerDragMoveOutcome, DrawerRuntime, DrawerSwipeReleaseResult},
};

#[derive(Default)]
struct YieldOnce {
    yielded: bool,
}

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

fn apply_swipe_release_result(
    result: DrawerSwipeReleaseResult,
    runtime: &DrawerRuntime,
    ctx: DrawerContext,
) {
    let source = if result.is_touch {
        ChangeSource::Touch
    } else {
        ChangeSource::Mouse
    };

    match result.decision {
        DrawerReleaseDecision::Dismiss => {
            let prev_snap = ctx.active_snap_point.try_peek().ok().and_then(|v| *v);
            let had_snap_points = runtime.has_snap_points();

            // Fire cancelable `on_snap_point_change_details(None)` BEFORE setting `data-ending-style`.
            if had_snap_points {
                let snap_outcome = ctx.snap_ctl.set_with_context(
                    None,
                    ChangeContext::new(ChangeReason::Swipe, source),
                );
                if snap_outcome.is_canceled() {
                    runtime.revert_swipe_dismiss();
                    return;
                }
            }

            // Synchronously apply `data-swipe-dismiss=""` and `data-ending-style=""`.
            runtime.begin_swipe_dismiss(result.release_strength);
            runtime.mark_pointer_dismiss();

            let open_outcome = ctx.open_ctl.set_with_context(
                false,
                ChangeContext::new(ChangeReason::Swipe, source),
            );
            if open_outcome.is_canceled() {
                if had_snap_points && prev_snap.is_some() {
                    let _ = ctx.snap_ctl.set_with_context(
                        prev_snap,
                        ChangeContext::new(ChangeReason::Swipe, source),
                    );
                }
                runtime.revert_swipe_dismiss();
                runtime.clear_pointer_dismiss();
                return;
            }

            // Controlled rejection revert: if parent keeps `open: Some(true)`, revert swipe offset,
            // `data-swipe-dismiss`, `data-ending-style`, and snap point after VDOM flush / frame.
            if ctx.open_ctl.is_controlled() {
                let open_sig = ctx.open;
                let runtime_sig = ctx.runtime;
                let snap_ctl = ctx.snap_ctl;
                spawn(async move {
                    YieldOnce::default().await;
                    let still_open = open_sig.try_peek().map(|v| *v).unwrap_or(false);
                    if still_open {
                        if had_snap_points && prev_snap.is_some() {
                            let _ = snap_ctl.set_with_context(
                                prev_snap,
                                ChangeContext::new(ChangeReason::Swipe, source),
                            );
                        }
                        if let Ok(rt) = runtime_sig.try_peek() {
                            rt.revert_swipe_dismiss();
                            rt.clear_pointer_dismiss();
                        }
                        return;
                    }
                    let _ = oxidase::frame::next_frame().await;
                    if open_sig.try_peek().map(|v| *v).unwrap_or(false) {
                        if had_snap_points && prev_snap.is_some() {
                            let _ = snap_ctl.set_with_context(
                                prev_snap,
                                ChangeContext::new(ChangeReason::Swipe, source),
                            );
                        }
                        if let Ok(rt) = runtime_sig.try_peek() {
                            rt.revert_swipe_dismiss();
                            rt.clear_pointer_dismiss();
                        }
                    }
                });
            }
        }
        DrawerReleaseDecision::AttemptDismiss => {
            runtime.clear_swipe_release();
            if let Some(handler) = ctx.on_dismiss_attempt.try_read().ok().and_then(|g| *g) {
                handler.call(());
            }
            if let Some(first_point) = runtime.first_snap_point() {
                let _ = ctx.snap_ctl.set_with_context(
                    Some(first_point),
                    ChangeContext::new(ChangeReason::Swipe, source),
                );
            }
        }
        DrawerReleaseDecision::SnapTo { point, .. } => {
            runtime.clear_swipe_release();
            let _ = ctx.snap_ctl.set_with_context(
                Some(point),
                ChangeContext::new(ChangeReason::Swipe, source),
            );
        }
        DrawerReleaseDecision::SpringBack => {
            runtime.clear_swipe_release();
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerViewportProps {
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
    pub children: Element,
}

/// Positioning and swipe-gesture container wrapping [`crate::drawer::DrawerPopup`].
///
/// Owns all pointer/touch swipe gestures, the Web non-passive `touchmove` capture observer
/// (strictly active while `open && mounted`), arbitrary CSS-scrollable ancestor handoff,
/// cross-axis locking, multi-touch passthrough, and snap-point release physics.
#[component]
pub fn DrawerViewport(props: DrawerViewportProps) -> Element {
    let DrawerViewportProps {
        id,
        class,
        style,
        force_mount,
        keep_mounted,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<DrawerContext>();
    let portal_ctx = try_use_drawer_portal_context();
    let vkb_ctx = try_use_drawer_virtual_keyboard_context();
    let effective_keep =
        keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());

    let runtime = ctx.runtime.read().clone();
    if effective_keep {
        runtime.set_popup_keep_mounted(true);
    }

    let should_render = force_mount || effective_keep || runtime.should_render_popup();
    let viewport_attrs = runtime.viewport();
    let viewport_id = id.unwrap_or_else(|| viewport_attrs.id().to_string());

    let latest_vid = use_hook(|| Rc::new(RefCell::new(viewport_id.clone())));
    {
        let mut prev = latest_vid.borrow_mut();
        if *prev != viewport_id {
            runtime.unregister_viewport_id(&prev);
            *prev = viewport_id.clone();
        }
    }
    if should_render {
        runtime.register_viewport_id(&viewport_id);
    } else {
        runtime.unregister_viewport_id(&viewport_id);
    }

    let mut viewport_id_sig = use_signal(|| Some(viewport_id.clone()));
    sync_signal(&mut viewport_id_sig, Some(viewport_id.clone()));
    let mut swiping_sig = use_signal(|| runtime.is_dragging_reactive());
    sync_signal(&mut swiping_sig, runtime.is_dragging_reactive());
    let mut swipe_dismiss_sig = use_signal(|| runtime.is_swipe_dismiss_reactive());
    sync_signal(&mut swipe_dismiss_sig, runtime.is_swipe_dismiss_reactive());
    let mut swipe_strength_sig = use_signal(|| runtime.swipe_strength_reactive());
    sync_signal(&mut swipe_strength_sig, runtime.swipe_strength_reactive());

    use_context_provider(|| DrawerViewportContext {
        viewport_id: viewport_id_sig,
        swiping: swiping_sig,
        swipe_dismiss: swipe_dismiss_sig,
        swipe_strength: swipe_strength_sig,
    });

    let arbitration = use_hook(|| Rc::new(RefCell::new(Option::<GestureArbitrationState>::None)));
    let active_touches = use_hook(|| Rc::new(RefCell::new(Vec::<i32>::new())));
    let doc_move_guard = use_hook(|| Rc::new(RefCell::new(DocumentPointerStreamGuard::noop())));
    let doc_up_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    let touch_move_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    let resize_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    let stop_doc_drag_guards = {
        let move_g = Rc::clone(&doc_move_guard);
        let up_g = Rc::clone(&doc_up_guard);
        move || {
            move_g.borrow_mut().stop();
            let prev_up = std::mem::replace(&mut *up_g.borrow_mut(), WatcherGuard::noop());
            prev_up.stop();
        }
    };

    let is_open = (ctx.open)();

    // Tear down active document drag observers and arbitration state if the drawer closes externally.
    {
        let stop_on_close = stop_doc_drag_guards.clone();
        let arb_on_close = Rc::clone(&arbitration);
        let touches_on_close = Rc::clone(&active_touches);
        use_effect(use_reactive((&is_open,), move |(open_now,)| {
            if !open_now {
                stop_on_close();
                *arb_on_close.borrow_mut() = None;
                touches_on_close.borrow_mut().clear();
            }
        }));
    }

    // Install Web non-passive `touchmove` capture observer strictly while `open && mounted`.
    {
        let touch_guard_eff = Rc::clone(&touch_move_guard);
        let arb_for_touch = Rc::clone(&arbitration);
        let runtime_sig_touch = ctx.runtime;
        let stop_for_touch = stop_doc_drag_guards.clone();
        use_effect(use_reactive(
            (&is_open, &should_render, &viewport_id),
            move |(open_now, rendered, vid)| {
                let prev = std::mem::replace(
                    &mut *touch_guard_eff.borrow_mut(),
                    WatcherGuard::noop(),
                );
                prev.stop();
                if !open_now || !rendered || vid.is_empty() {
                    return;
                }
                let arb = Rc::clone(&arb_for_touch);
                let stop_doc = stop_for_touch.clone();
                let next_guard = start_non_passive_touch_move_observer(move |evt| {
                    let rt = runtime_sig_touch.peek().clone();
                    if !rt.is_open() || rt.nested_open_count_peek() > 0 {
                        return false;
                    }
                    // Multi-touch passthrough (pinch-zoom / two-finger gesture).
                    if evt.touch_count > 1 {
                        if rt.has_drag_session() {
                            rt.cancel_drag();
                            stop_doc();
                        }
                        *arb.borrow_mut() = None;
                        return false;
                    }
                    let popup_id = rt.popup_element_id();
                    if should_ignore_swipe_for_text_selection(&popup_id) {
                        return false;
                    }
                    let outcome = {
                        let mut guard = arb.borrow_mut();
                        let Some(state) = guard.as_mut() else {
                            return false;
                        };
                        if !state.is_touch {
                            return false;
                        }
                        state.arbitrate_move(
                            evt.client_x,
                            evt.client_y,
                            rt.swipe_direction(),
                            evt.cancelable,
                        )
                    };
                    match outcome {
                        GestureArbitrationOutcome::Yield => {
                            if rt.has_drag_session() {
                                rt.cancel_drag();
                                stop_doc();
                            }
                            false
                        }
                        GestureArbitrationOutcome::Pending => false,
                        GestureArbitrationOutcome::AllowSwipe => {
                            let pid = arb.borrow().as_ref().and_then(|s| s.pointer_id);
                            let _ = rt.advance_drag(evt.client_x, evt.client_y, pid);
                            evt.cancelable
                        }
                    }
                });
                *touch_guard_eff.borrow_mut() = next_guard;
            },
        ));
    }

    // Synchronously measure the viewport container extent and observe resizes so scoped
    // `Drawer::Viewport` containers stay accurate without being clobbered by window size.
    {
        let resize_guard_eff = Rc::clone(&resize_guard);
        let runtime_sig_resize = ctx.runtime;
        use_effect(use_reactive(
            (&should_render, &viewport_id),
            move |(rendered, vid)| {
                let prev = std::mem::replace(
                    &mut *resize_guard_eff.borrow_mut(),
                    WatcherGuard::noop(),
                );
                prev.stop();
                let rt = runtime_sig_resize.peek().clone();
                if !rendered || vid.is_empty() {
                    rt.clear_measured_viewport_extent_px();
                    return;
                }
                if let Some(doc) = oxidase::dom::Document::current()
                    && let Some(el) = doc.element_by_id(&vid)
                    && let Some(rect) = el.offset_rect()
                {
                    let extent = if rt.direction().is_vertical() {
                        rect.height
                    } else {
                        rect.width
                    };
                    if extent.is_finite() && extent > 0.0 {
                        rt.set_measured_viewport_extent_px(extent);
                    }
                }
                let vid_cb = vid.clone();
                let next_guard =
                    start_resize_monitor(&vid, ResizeObserverBox::BorderBox, move |size| {
                        let rt_cb = runtime_sig_resize.peek().clone();
                        let (h, w) = oxidase::dom::Document::current()
                            .and_then(|doc| doc.element_by_id(&vid_cb))
                            .and_then(|el| el.offset_rect())
                            .map(|r| (r.height, r.width))
                            .unwrap_or((size.height, size.width));
                        let extent = if rt_cb.direction().is_vertical() {
                            h
                        } else {
                            w
                        };
                        if extent.is_finite() && extent > 0.0 {
                            rt_cb.set_measured_viewport_extent_px(extent);
                        }
                    });
                *resize_guard_eff.borrow_mut() = next_guard;
            },
        ));
    }

    // Cleanup on drop.
    {
        let vid_for_drop = Rc::clone(&latest_vid);
        let rt_for_drop = runtime.clone();
        let stop_for_drop = stop_doc_drag_guards.clone();
        let touch_guard_drop = Rc::clone(&touch_move_guard);
        let resize_guard_drop = Rc::clone(&resize_guard);
        use_drop(move || {
            stop_for_drop();
            let prev_touch = std::mem::replace(
                &mut *touch_guard_drop.borrow_mut(),
                WatcherGuard::noop(),
            );
            prev_touch.stop();
            let prev_resize = std::mem::replace(
                &mut *resize_guard_drop.borrow_mut(),
                WatcherGuard::noop(),
            );
            prev_resize.stop();
            rt_for_drop.clear_measured_viewport_extent_px();
            rt_for_drop.unregister_viewport_id(&vid_for_drop.borrow());
        });
    }

    if !should_render {
        return rsx! {};
    }

    let data_state = viewport_attrs.data_state().as_str();
    let is_closed_state = *viewport_attrs.data_state() == DataState::Closed;
    let has_pointer_events = style
        .as_deref()
        .is_some_and(|s| s.contains("pointer-events:"));

    let mut base = Vec::with_capacity(15);
    base.push(Attribute::new("id", viewport_id.clone(), None, false));
    if !is_open || is_closed_state || !runtime.is_modal() {
        base.push(Attribute::new("style", "pointer-events: none;", None, false));
    } else if !has_pointer_events {
        base.push(Attribute::new("style", "pointer-events: auto;", None, false));
    }
    base.push(Attribute::new("data-state", data_state, None, false));
    push_attr_opt(&mut base, "data-open", viewport_attrs.data_open());
    push_attr_opt(&mut base, "data-closed", viewport_attrs.data_closed());
    push_attr_opt(
        &mut base,
        "data-starting-style",
        viewport_attrs.data_starting_style(),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        viewport_attrs.data_ending_style(),
    );
    push_attr_opt(&mut base, "data-nested", viewport_attrs.data_nested());
    push_attr_opt(&mut base, "data-modal", viewport_attrs.data_modal());
    push_attr_opt(
        &mut base,
        "data-virtual-keyboard",
        vkb_ctx.is_some_and(|v| v.enabled).then_some(""),
    );
    if !force_mount && runtime.is_popup_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }

    // Gesture handlers owned by DrawerViewport.
    let runtime_sig = ctx.runtime;
    let vid_for_down = viewport_id.clone();
    let arb_for_down = Rc::clone(&arbitration);
    let touches_for_down = Rc::clone(&active_touches);
    let stop_for_down = stop_doc_drag_guards.clone();

    let vid_for_move = viewport_id.clone();
    let arb_for_move = Rc::clone(&arbitration);
    let move_guard_for_move = Rc::clone(&doc_move_guard);
    let up_guard_for_move = Rc::clone(&doc_up_guard);
    let stop_for_move = stop_doc_drag_guards.clone();

    let vid_for_up = viewport_id.clone();
    let arb_for_up = Rc::clone(&arbitration);
    let touches_for_up = Rc::clone(&active_touches);
    let stop_for_up = stop_doc_drag_guards.clone();

    let vid_for_cancel = viewport_id;
    let arb_for_cancel = Rc::clone(&arbitration);
    let touches_for_cancel = Rc::clone(&active_touches);
    let stop_for_cancel = stop_doc_drag_guards;

    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |evt: PointerEvent| {
            let rt = runtime_sig.peek().clone();
            if !rt.is_open() || rt.nested_open_count_peek() > 0 {
                return;
            }
            let data = evt.data();
            let pid = oxidase::dom::extract_pointer_id(&data);
            let is_touch = evt.pointer_type() == "touch";

            if is_touch {
                let mut touches = touches_for_down.borrow_mut();
                if !touches.contains(&pid) {
                    touches.push(pid);
                }
                if touches.len() > 1 {
                    // Multi-touch passthrough: cancel any active single-finger drag.
                    if rt.has_drag_session() {
                        rt.cancel_drag();
                        stop_for_down();
                    }
                    *arb_for_down.borrow_mut() = None;
                    return;
                }
                let popup_id = rt.popup_element_id();
                if should_ignore_swipe_for_text_selection(&popup_id) {
                    return;
                }
            } else if evt
                .trigger_button()
                .is_some_and(|b| b != dioxus::html::input_data::MouseButton::Primary)
            {
                return;
            }

            let coords = data.client_coordinates();
            let popup_id = rt.popup_element_id();
            let Some(arb_state) = GestureArbitrationState::from_pointer_down(
                &data,
                coords.x,
                coords.y,
                Some(pid),
                is_touch,
                &vid_for_down,
                &popup_id,
                rt.swipe_direction(),
            ) else {
                *arb_for_down.borrow_mut() = None;
                return;
            };

            if !is_touch && !arb_state.is_interactive_target {
                evt.prevent_default();
            }

            *arb_for_down.borrow_mut() = Some(arb_state);
            let _ = rt.begin_pending_drag(coords.x, coords.y, Some(pid), is_touch);
        })),
    );

    push_event_handler(
        &mut base,
        "onpointermove",
        Some(EventHandler::new(move |evt: PointerEvent| {
            let rt = runtime_sig.peek().clone();
            if !rt.has_drag_session() {
                return;
            }
            if rt.nested_open_count_peek() > 0 {
                let pid = oxidase::dom::extract_pointer_id(&evt.data());
                let captured_pid = rt.active_drag_pointer_id().or(Some(pid));
                let vp_el = oxidase::dom::Document::current()
                    .and_then(|doc| doc.element_by_id(&vid_for_move));
                try_release_pointer_capture(Some(&evt), vp_el.as_ref(), captured_pid);
                rt.cancel_drag();
                *arb_for_move.borrow_mut() = None;
                stop_for_move();
                return;
            }
            let data = evt.data();
            let coords = data.client_coordinates();
            let pid = oxidase::dom::extract_pointer_id(&data);
            let is_touch = data.pointer_type() == "touch";

            let mut end_after_move = false;
            if !is_touch {
                let held = data.held_buttons();
                let has_primary = held.contains(dioxus::html::input_data::MouseButton::Primary);
                let mut cancel_non_primary = false;
                let mut finish_inactive_released = false;
                let mut pointer_mismatch = false;

                if let Some(state) = arb_for_move.borrow_mut().as_mut() {
                    if let Some(expected) = state.pointer_id
                        && expected != pid
                    {
                        pointer_mismatch = true;
                    } else if !state.is_touch {
                        if has_primary {
                            state.saw_primary_buttons_on_move = true;
                        } else if !held.is_empty() {
                            cancel_non_primary = true;
                        } else if state.saw_primary_buttons_on_move {
                            if !rt.is_dragging() {
                                finish_inactive_released = true;
                            } else {
                                end_after_move = true;
                            }
                        }
                    }
                }

                if pointer_mismatch {
                    return;
                }
                if cancel_non_primary || finish_inactive_released {
                    let captured_pid = rt.active_drag_pointer_id().or(Some(pid));
                    let vp_el = oxidase::dom::Document::current()
                        .and_then(|doc| doc.element_by_id(&vid_for_move));
                    try_release_pointer_capture(Some(&evt), vp_el.as_ref(), captured_pid);
                    rt.cancel_drag();
                    *arb_for_move.borrow_mut() = None;
                    stop_for_move();
                    if let Some(parent) = ctx.parent_nesting {
                        parent.propagate_swiping_up(ctx.drawer_id, false, 0.0);
                    }
                    return;
                }
            }

            let already_dragging = rt.is_dragging();
            if !already_dragging {
                let outcome = {
                    let mut guard = arb_for_move.borrow_mut();
                    match guard.as_mut() {
                        Some(state) => {
                            if let Some(expected) = state.pointer_id
                                && expected != pid
                            {
                                return;
                            }
                            state.arbitrate_move(coords.x, coords.y, rt.swipe_direction(), true)
                        }
                        None => GestureArbitrationOutcome::AllowSwipe,
                    }
                };

                match outcome {
                    GestureArbitrationOutcome::Yield => {
                        let captured_pid = rt.active_drag_pointer_id().or(Some(pid));
                        let vp_el = oxidase::dom::Document::current()
                            .and_then(|doc| doc.element_by_id(&vid_for_move));
                        try_release_pointer_capture(Some(&evt), vp_el.as_ref(), captured_pid);
                        rt.cancel_drag();
                        *arb_for_move.borrow_mut() = None;
                        stop_for_move();
                        return;
                    }
                    GestureArbitrationOutcome::Pending => return,
                    GestureArbitrationOutcome::AllowSwipe => {}
                }
            } else if !is_touch {
                evt.prevent_default();
            }

            match rt.advance_drag(coords.x, coords.y, Some(pid)) {
                DrawerDragMoveOutcome::Started {
                    offset_px,
                    progress,
                    pointer_id,
                } => {
                    if !is_touch {
                        evt.prevent_default();
                    }
                    if let Some(parent) = ctx.parent_nesting {
                        let active =
                            offset_px.abs() >= MIN_SWIPE_THRESHOLD || progress > 0.0;
                        parent.propagate_swiping_up(ctx.drawer_id, active, progress);
                    }
                    let vp_el = oxidase::dom::Document::current()
                        .and_then(|doc| doc.element_by_id(&vid_for_move));
                    let captured = try_set_pointer_capture(&data, vp_el.as_ref()).is_some();

                    if !captured {
                        let rt_sig_stream = runtime_sig;
                        let next_move_guard = start_document_pointer_stream(move |point| {
                            let rt_inner = rt_sig_stream.peek().clone();
                            if rt_inner.is_dragging() {
                                match rt_inner.advance_drag(point.x, point.y, pointer_id) {
                                    DrawerDragMoveOutcome::Started {
                                        offset_px,
                                        progress,
                                        ..
                                    }
                                    | DrawerDragMoveOutcome::Moved {
                                        offset_px,
                                        progress,
                                    } => {
                                        if let Some(parent) = ctx.parent_nesting {
                                            let active = offset_px.abs() >= MIN_SWIPE_THRESHOLD
                                                || progress > 0.0;
                                            parent.propagate_swiping_up(
                                                ctx.drawer_id,
                                                active,
                                                progress,
                                            );
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        });
                        let mut prev_move = std::mem::replace(
                            &mut *move_guard_for_move.borrow_mut(),
                            next_move_guard,
                        );
                        prev_move.stop();
                    }

                    let rt_sig_up = runtime_sig;
                    let stop_doc = stop_for_move.clone();
                    let vid_doc_up = vid_for_move.clone();
                    let arb_doc_up = Rc::clone(&arb_for_move);
                    let next_up_guard = start_document_pointer_up_observer(move || {
                        let rt_inner = rt_sig_up.peek().clone();
                        if !rt_inner.has_drag_session() {
                            stop_doc();
                            return;
                        }
                        let cap_pid = rt_inner.active_drag_pointer_id().or(pointer_id);
                        *arb_doc_up.borrow_mut() = None;
                        stop_doc();
                        if let Some(parent) = ctx.parent_nesting {
                            parent.propagate_swiping_up(ctx.drawer_id, false, 0.0);
                        }
                        let el = oxidase::dom::Document::current()
                            .and_then(|doc| doc.element_by_id(&vid_doc_up));
                        try_release_pointer_capture(None, el.as_ref(), cap_pid);
                        if let Some(release) = rt_inner.finish_drag_with_details(cap_pid) {
                            apply_swipe_release_result(release, &rt_inner, ctx);
                        }
                    });
                    let prev_up =
                        std::mem::replace(&mut *up_guard_for_move.borrow_mut(), next_up_guard);
                    prev_up.stop();
                }
                DrawerDragMoveOutcome::Moved {
                    offset_px,
                    progress,
                } => {
                    if !is_touch && !already_dragging {
                        evt.prevent_default();
                    }
                    if let Some(parent) = ctx.parent_nesting {
                        let active =
                            offset_px.abs() >= MIN_SWIPE_THRESHOLD || progress > 0.0;
                        parent.propagate_swiping_up(ctx.drawer_id, active, progress);
                    }
                }
                DrawerDragMoveOutcome::Aborted => {
                    let captured_pid = rt.active_drag_pointer_id().or(Some(pid));
                    let vp_el = oxidase::dom::Document::current()
                        .and_then(|doc| doc.element_by_id(&vid_for_move));
                    try_release_pointer_capture(Some(&evt), vp_el.as_ref(), captured_pid);
                    *arb_for_move.borrow_mut() = None;
                    stop_for_move();
                    if let Some(parent) = ctx.parent_nesting {
                        parent.propagate_swiping_up(ctx.drawer_id, false, 0.0);
                    }
                }
                DrawerDragMoveOutcome::Pending | DrawerDragMoveOutcome::Ignored => {}
            }

            if end_after_move {
                let captured_pid = rt.active_drag_pointer_id().or(Some(pid));
                *arb_for_move.borrow_mut() = None;
                stop_for_move();
                if let Some(parent) = ctx.parent_nesting {
                    parent.propagate_swiping_up(ctx.drawer_id, false, 0.0);
                }
                let vp_el = oxidase::dom::Document::current()
                    .and_then(|doc| doc.element_by_id(&vid_for_move));
                try_release_pointer_capture(Some(&evt), vp_el.as_ref(), captured_pid);
                if let Some(release) = rt.finish_drag_with_details(Some(pid)) {
                    apply_swipe_release_result(release, &rt, ctx);
                }
            }
        })),
    );

    push_event_handler(
        &mut base,
        "onpointerup",
        Some(EventHandler::new(move |evt: PointerEvent| {
            let pid = oxidase::dom::extract_pointer_id(&evt.data());
            touches_for_up.borrow_mut().retain(|&id| id != pid);
            let rt = runtime_sig.peek().clone();
            if !rt.has_drag_session() {
                *arb_for_up.borrow_mut() = None;
                return;
            }
            let captured_pid = rt.active_drag_pointer_id().or(Some(pid));
            *arb_for_up.borrow_mut() = None;
            stop_for_up();
            if let Some(parent) = ctx.parent_nesting {
                parent.propagate_swiping_up(ctx.drawer_id, false, 0.0);
            }
            let vp_el = oxidase::dom::Document::current()
                .and_then(|doc| doc.element_by_id(&vid_for_up));
            try_release_pointer_capture(Some(&evt), vp_el.as_ref(), captured_pid);
            if let Some(release) = rt.finish_drag_with_details(Some(pid)) {
                apply_swipe_release_result(release, &rt, ctx);
            }
        })),
    );

    push_event_handler(
        &mut base,
        "onpointercancel",
        Some(EventHandler::new(move |evt: PointerEvent| {
            let pid = oxidase::dom::extract_pointer_id(&evt.data());
            touches_for_cancel.borrow_mut().retain(|&id| id != pid);
            let rt = runtime_sig.peek().clone();
            if !rt.has_drag_session() {
                *arb_for_cancel.borrow_mut() = None;
                return;
            }
            let captured_pid = rt.active_drag_pointer_id().or(Some(pid));
            if rt.cancel_drag_for_pointer(Some(pid)) {
                *arb_for_cancel.borrow_mut() = None;
                stop_for_cancel();
                if let Some(parent) = ctx.parent_nesting {
                    parent.propagate_swiping_up(ctx.drawer_id, false, 0.0);
                }
                let vp_el = oxidase::dom::Document::current()
                    .and_then(|doc| doc.element_by_id(&vid_for_cancel));
                try_release_pointer_capture(Some(&evt), vp_el.as_ref(), captured_pid);
            }
        })),
    );

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &["onpointermove", "onpointerup", "onpointercancel"],
        },
    );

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
