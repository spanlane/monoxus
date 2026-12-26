use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;
use keyboard_types::{Key, NamedKey};
use ui_sdk::agent::{
    ActionDescriptor, ActionDispatch, AgentHints, AgentSurface, ComponentSnapshot, SnapshotValue,
};

use monoxus_dom_foundation::agent::{DispatchExecResult, SurfaceMetaDefaults, use_agent_surface};
use monoxus_dom_foundation::foundation::{
    browser::{
        DocumentPointerStreamGuard, WatcherGuard, spawn_root_task,
        start_document_pointer_cancel_observer, start_document_pointer_stream,
        start_document_pointer_up_observer, try_release_pointer_capture,
        try_set_pointer_capture,
    },
    compose::{collect_user_attrs, merge_props, push_attr_opt},
    keyboard::is_ime_composing_key,
    overlay::Point2D,
};
use crate::toast::attrs::{ToastRootAttrs, ToastRootAttrsInput};
use crate::toast::components::positioner::ToastPositionerContext;
use crate::toast::components::provider::use_toast_toaster_id;
use crate::toast::gesture::{SwipeAction, SwipeAxis, SwipeGestureReducer, SwipeReducerConfig};
use crate::toast::layout::{ToastComputedStyle, ToastRawOffsetEntry};
use crate::toast::runtime::{
    default_fallback_viewport_id, toast, toast_now_ms, toast_store_signal, try_toast_store_signal,
};
use crate::toast::state::fire_on_remove_if_needed;
use crate::toast::types::{
    SwipeDirection, ToastId, ToastPhase, ToastPosition, ToastPriority, ToastTransitionStatus,
    ToastType, toast_dom_id,
};

const SWIPE_IGNORE_SELECTOR: &str =
    "button,a,input,textarea,select,[role='button'],[data-swipe-ignore],[data-base-ui-swipe-ignore]";

#[derive(Clone, Copy)]
pub(crate) struct ToastRootContext {
    pub toast_id: Signal<ToastId>,
    pub toaster_id: Signal<Option<String>>,
    pub toast_type: Signal<ToastType>,
    pub visible_index: Signal<Option<usize>>,
    pub expanded: Signal<bool>,
    pub title_id: Signal<Option<String>>,
    pub description_id: Signal<Option<String>>,
    pub recalculate_height: Callback<()>,
}

fn is_swipe_ignored_target(evt: &PointerData) -> bool {
    if oxidase::dom::is_interactive_button_target(evt) {
        return true;
    }
    oxidase::dom::pointer_event_target(evt)
        .and_then(|el| el.closest(SWIPE_IGNORE_SELECTOR))
        .is_some()
}

fn measure_toast_auto_height(dom_id: &str) -> Option<f64> {
    oxidase::dom::Document::current()
        .and_then(|doc| doc.measure_auto_height(dom_id))
        .filter(|&h| h.is_finite() && h > 0.0)
}

fn try_record_toast_height(toaster_id: Option<&str>, toast_id: ToastId, height: f64) {
    if !height.is_finite() || height <= 0.0 || dioxus::core::Runtime::try_current().is_none() {
        return;
    }
    let Some(mut store_sig) = try_toast_store_signal(toaster_id) else {
        return;
    };
    let should_write = store_sig.try_peek().is_ok_and(|store| {
        store.toasts.iter().any(|t| t.id == toast_id)
            && store
                .toast_height(toast_id)
                .is_none_or(|old_h| (old_h - height).abs() > 0.5)
    });
    if should_write {
        let _ = store_sig
            .try_write()
            .map(|mut s| s.set_toast_height(toast_id, height));
    }
}

fn blur_toast_card_if_active(toaster_id: Option<&str>, dom_id: &str) -> bool {
    let Some(doc) = oxidase::dom::Document::current() else {
        return false;
    };
    let Some(el) = doc.element_by_id(dom_id) else {
        return false;
    };
    if doc.is_element_active(dom_id) {
        let _ = el.blur_sync();
        let vp_id = crate::toast::hotkey::resolve_enclosing_viewport_id(dom_id)
            .unwrap_or_else(|| default_fallback_viewport_id(toaster_id));
        if dioxus::core::Runtime::try_current().is_some()
            && !crate::toast::hotkey::is_focus_within_any_viewport_for_toaster(toaster_id, &vp_id)
            && let Some(mut store_sig) = try_toast_store_signal(toaster_id)
            && store_sig
                .try_peek()
                .is_ok_and(|s| s.interaction_state.focused)
        {
            let _ = store_sig.try_write().map(|mut s| s.set_focused(false));
        }
    }
    true
}

#[derive(Props, Clone, PartialEq)]
pub struct ToastRootProps {
    pub id: ToastId,
    #[props(default, into)]
    pub dom_id: Option<String>,
    /// Optional toaster isolation identifier (`None` inherits from enclosing viewport/provider).
    #[props(default, into)]
    pub toaster_id: Option<String>,
    #[props(default)]
    pub toast_type: ToastType,
    #[props(default)]
    pub phase: ToastPhase,
    #[props(default = true)]
    pub dismissible: bool,
    #[props(default)]
    pub position: Option<ToastPosition>,
    /// Optional per-root allowed swipe directions (`None` inherits store config, default
    /// `[SwipeDirection::Bottom, SwipeDirection::Right]`; empty slice disables swipe).
    #[props(default)]
    pub swipe_direction: Option<Vec<SwipeDirection>>,
    /// Content revision counter triggering auto-height re-measurement when incremented.
    #[props(default)]
    pub content_generation: u64,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

pub(crate) struct ToastRootSpec {
    pub id: ToastId,
    pub dom_id: Option<String>,
    pub toaster_id: Option<String>,
    pub toast_type: ToastType,
    pub phase: ToastPhase,
    pub index: usize,
    pub visible_limit: usize,
    pub expanded: bool,
    pub dismissible: bool,
    pub position: Option<ToastPosition>,
    pub swipe_direction: Option<Vec<SwipeDirection>>,
    pub test_id: Option<String>,
    pub class: Option<String>,
    pub style: Option<String>,
    pub computed_style: Option<ToastComputedStyle>,
    pub raw_offset: Option<ToastRawOffsetEntry>,
    pub content_generation: u64,
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    pub agent: Option<AgentHints>,
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[derive(Props, Clone, PartialEq)]
pub(crate) struct ManagedToastRootProps {
    pub id: ToastId,
    #[props(default, into)]
    pub toaster_id: Option<String>,
    #[props(default)]
    pub toast_type: ToastType,
    #[props(default)]
    pub phase: ToastPhase,
    #[props(default)]
    pub index: usize,
    #[props(default = 3)]
    pub visible_limit: usize,
    #[props(default)]
    pub expanded: bool,
    #[props(default = true)]
    pub dismissible: bool,
    #[props(default)]
    pub position: Option<ToastPosition>,
    #[props(default)]
    pub test_id: Option<String>,
    #[props(default)]
    pub computed_style: Option<ToastComputedStyle>,
    #[props(default)]
    pub raw_offset: Option<ToastRawOffsetEntry>,
    #[props(default)]
    pub content_generation: u64,
    #[props(default)]
    pub children: Element,
}

#[component]
pub(crate) fn ManagedToastRoot(props: ManagedToastRootProps) -> Element {
    render_toast_root(ToastRootSpec {
        id: props.id,
        dom_id: None,
        toaster_id: props.toaster_id,
        toast_type: props.toast_type,
        phase: props.phase,
        index: props.index,
        visible_limit: props.visible_limit,
        expanded: props.expanded,
        dismissible: props.dismissible,
        position: props.position,
        swipe_direction: None,
        test_id: props.test_id,
        class: None,
        style: None,
        computed_style: props.computed_style,
        raw_offset: props.raw_offset,
        content_generation: props.content_generation,
        child: None,
        agent: None,
        attributes: Vec::new(),
        children: props.children,
    })
}

/// Headless toast card container (`<div role="dialog" | "alertdialog">` by default; `<li>` inside
/// opt-in `monoxus::compat::toast::SonnerCompat`) providing `ToastRootContext`, `FM-T4` entrance
/// transitions, `Escape` dismissal, and pointer/touch swipe gestures.
#[component]
pub fn ToastRoot(props: ToastRootProps) -> Element {
    render_toast_root(ToastRootSpec {
        id: props.id,
        dom_id: props.dom_id,
        toaster_id: props.toaster_id,
        toast_type: props.toast_type,
        phase: props.phase,
        index: 0,
        visible_limit: 3,
        expanded: false,
        dismissible: props.dismissible,
        position: props.position,
        swipe_direction: props.swipe_direction,
        test_id: None,
        class: props.class,
        style: props.style,
        computed_style: None,
        raw_offset: None,
        content_generation: props.content_generation,
        child: props.child,
        agent: props.agent,
        attributes: props.attributes,
        children: props.children,
    })
}

pub(crate) fn render_toast_root(spec: ToastRootSpec) -> Element {
    let sonner_compat = crate::compat::toast::is_sonner_compat_active();
    let resolved_toaster_id = use_toast_toaster_id(spec.toaster_id.as_deref());
    let dom_id = spec
        .dom_id
        .clone()
        .unwrap_or_else(|| toast_dom_id(resolved_toaster_id.as_deref(), spec.id));

    let store_sig = toast_store_signal(resolved_toaster_id.as_deref());
    let (
        effective_toast_type,
        effective_phase,
        effective_priority,
        effective_transition_status,
        effective_limited,
        effective_expanded,
        effective_focused,
        effective_dismissible,
        effective_position,
        effective_test_id,
        effective_dom_index,
        effective_visible_index,
        effective_offset_y,
        effective_height,
        effective_generation,
        effective_content_gen,
        effective_visible_limit,
        item_has_anchor,
    ) = {
        let store = store_sig.read();
        let store_item = store.toasts.iter().find(|t| t.id == spec.id);
        let metrics = store.item_metrics(spec.id);
        match store_item {
            Some(item) => {
                let dom_idx = spec
                    .raw_offset
                    .map(|r| r.dom_index)
                    .or_else(|| metrics.map(|m| m.dom_index))
                    .unwrap_or(spec.index);
                let vis_idx = spec
                    .raw_offset
                    .map(|r| r.visible_index)
                    .unwrap_or_else(|| metrics.and_then(|m| m.visible_index));
                let offset_y = spec
                    .raw_offset
                    .map(|r| r.offset_y)
                    .or_else(|| metrics.map(|m| m.offset_y))
                    .unwrap_or(0.0);
                let height = if item.height.is_finite() && item.height > 0.0 {
                    Some(item.height)
                } else {
                    store.toast_height(spec.id).filter(|h| h.is_finite() && *h > 0.0)
                };
                let dismissible = spec.dismissible
                    && item.meta.dismissible != Some(false)
                    && item.toast_type != ToastType::Loading;
                let has_anchor = item
                    .meta
                    .positioner_props
                    .as_ref()
                    .and_then(|p| p.anchor.as_deref())
                    .is_some_and(|a| !a.is_empty());
                (
                    item.toast_type,
                    item.phase,
                    item.priority,
                    item.transition_status,
                    item.limited,
                    store.expanded,
                    store.interaction_state.focused,
                    dismissible,
                    spec.position
                        .or(item.meta.position)
                        .unwrap_or(store.config.position),
                    spec.test_id.clone().or_else(|| item.meta.test_id.clone()),
                    dom_idx,
                    vis_idx,
                    offset_y,
                    height,
                    item.generation,
                    item.content_generation.max(spec.content_generation),
                    store.config.visible_toasts,
                    has_anchor,
                )
            }
            None => {
                let transition_status = if matches!(spec.phase, ToastPhase::Dismissing | ToastPhase::Removed) {
                    ToastTransitionStatus::Ending
                } else {
                    ToastTransitionStatus::Active
                };
                let dismissible = spec.dismissible && spec.toast_type != ToastType::Loading;
                (
                    spec.toast_type,
                    spec.phase,
                    ToastPriority::Low,
                    transition_status,
                    spec.index >= spec.visible_limit,
                    spec.expanded,
                    false,
                    dismissible,
                    spec.position.unwrap_or(ToastPosition::BottomRight),
                    spec.test_id.clone(),
                    spec.index,
                    if matches!(spec.phase, ToastPhase::Active) {
                        Some(spec.index)
                    } else {
                        None
                    },
                    0.0,
                    spec.computed_style
                        .map(|cs| cs.height)
                        .filter(|h| h.is_finite() && *h > 0.0),
                    0,
                    spec.content_generation,
                    spec.visible_limit,
                    false,
                )
            }
        }
    };
    let is_anchored = item_has_anchor
        || try_consume_context::<ToastPositionerContext>().is_some_and(|ctx| ctx.is_anchored());

    // Provide ToastRootContext for ToastContent, ToastTitle, ToastDescription, ToastAction, ToastClose.
    let mut toast_id_sig = use_signal(|| spec.id);
    if *toast_id_sig.peek() != spec.id {
        toast_id_sig.set(spec.id);
    }
    let mut toaster_id_sig = use_signal(|| resolved_toaster_id.clone());
    if *toaster_id_sig.peek() != resolved_toaster_id {
        toaster_id_sig.set(resolved_toaster_id.clone());
    }
    let mut toast_type_sig = use_signal(|| effective_toast_type);
    if *toast_type_sig.peek() != effective_toast_type {
        toast_type_sig.set(effective_toast_type);
    }
    let mut visible_index_sig = use_signal(|| effective_visible_index);
    if *visible_index_sig.peek() != effective_visible_index {
        visible_index_sig.set(effective_visible_index);
    }
    let mut expanded_sig = use_signal(|| effective_expanded);
    if *expanded_sig.peek() != effective_expanded {
        expanded_sig.set(effective_expanded);
    }
    let title_id_sig = use_signal(|| None::<String>);
    let description_id_sig = use_signal(|| None::<String>);

    let dom_id_for_recalc = dom_id.clone();
    let tid_for_recalc = resolved_toaster_id.clone();
    let id_for_recalc = spec.id;
    let recalculate_height = use_callback(move |(): ()| {
        if let Some(h) = measure_toast_auto_height(&dom_id_for_recalc) {
            try_record_toast_height(tid_for_recalc.as_deref(), id_for_recalc, h);
        }
    });

    use_context_provider(|| ToastRootContext {
        toast_id: toast_id_sig,
        toaster_id: toaster_id_sig,
        toast_type: toast_type_sig,
        visible_index: visible_index_sig,
        expanded: expanded_sig,
        title_id: title_id_sig,
        description_id: description_id_sig,
        recalculate_height,
    });

    // Agent surface registration
    let agent_toast_id = spec.id;
    let agent_tid = resolved_toaster_id.clone();
    let agent_tid_exec = resolved_toaster_id.clone();
    let is_closed = matches!(effective_phase, ToastPhase::Dismissing | ToastPhase::Removed);
    let mut effective_hints = spec.agent.clone().unwrap_or_default();
    if is_closed {
        effective_hints.hidden = true;
    }
    let build_toast_snapshot = move || {
        let store_sig = toast_store_signal(agent_tid.as_deref());
        let store = store_sig.peek();
        let paused = store.paused;
        let title = store
            .toasts
            .iter()
            .find(|t| t.id == agent_toast_id)
            .map(|t| t.title.clone());
        let mut snap = ComponentSnapshot::new()
            .with_field("open", SnapshotValue::Bool(!is_closed))
            .with_field("paused", SnapshotValue::Bool(paused))
            .with_field("dismissible", SnapshotValue::Bool(effective_dismissible));
        if let Some(t) = title {
            snap = snap.with_text(t);
        }
        snap
    };
    let reader_snap = build_toast_snapshot.clone();
    use_agent_surface(
        Some(&effective_hints),
        SurfaceMetaDefaults::new(),
        move || {
            let mut actions = vec![ActionDescriptor::new(
                "pause",
                "Pause toast auto-dismiss timer",
                false,
            )];
            if effective_dismissible {
                actions.insert(
                    0,
                    ActionDescriptor::new("dismiss", "Dismiss this toast", false),
                );
            }
            AgentSurface::new("toast", "Toast")
                .with_snapshot(build_toast_snapshot())
                .with_actions(actions)
        },
        move || {
            let tid_exec = agent_tid_exec.clone();
            Rc::new(
                move |dispatch: &ActionDispatch| match dispatch.action.as_str() {
                    "dismiss" => {
                        if !effective_dismissible {
                            return DispatchExecResult::ok()
                                .with_host_error("toast is not dismissible");
                        }
                        toast::dismiss_for_toaster(tid_exec.as_deref(), Some(agent_toast_id));
                        DispatchExecResult::ok()
                    }
                    "pause" => {
                        toast_store_signal(tid_exec.as_deref()).write().pause_all();
                        DispatchExecResult::ok()
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unsupported toast action: {other}")),
                },
            )
        },
        move || Rc::new(reader_snap.clone()),
    );

    let mut is_mounted = use_signal(|| false);
    let mut mount_rev = use_signal(|| 0u64);
    let mut swipe_delta_x = use_signal(|| 0.0f64);
    let mut swipe_delta_y = use_signal(|| 0.0f64);
    let mut is_swiping_local = use_signal(|| false);
    let mut pointer_active_local = use_signal(|| false);
    let mut frozen_transform = use_signal(|| None::<String>);
    let mut swipe_out = use_signal(|| false);
    let mut swipe_direction_live = use_signal(|| None::<SwipeDirection>);

    let active_reducer = use_hook(|| Rc::new(RefCell::new(None::<SwipeGestureReducer>)));
    let mounted_root = use_hook(|| Rc::new(RefCell::new(None::<oxidase::Element>)));
    let captured_pointer_id = use_hook(|| Rc::new(RefCell::new(None::<i32>)));
    let pointer_stream_guard =
        use_hook(|| Rc::new(RefCell::new(None::<DocumentPointerStreamGuard>)));
    let pointer_end_guards =
        use_hook(|| Rc::new(RefCell::new(None::<(WatcherGuard, WatcherGuard)>)));
    let touch_move_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    // FM-T8: Reset local swipe state & pointer capture when the same ToastId is replaced
    // (generation incremented) and re-run Starting -> Active transition if retained.
    let last_generation = use_hook(|| Cell::new(effective_generation));
    if last_generation.get() != effective_generation {
        last_generation.set(effective_generation);
        *active_reducer.borrow_mut() = None;
        *captured_pointer_id.borrow_mut() = None;
        let _stream_guard = pointer_stream_guard.borrow_mut().take();
        drop(_stream_guard);
        let _end_guards = pointer_end_guards.borrow_mut().take();
        drop(_end_guards);
        if *swipe_delta_x.peek() != 0.0 {
            swipe_delta_x.set(0.0);
        }
        if *swipe_delta_y.peek() != 0.0 {
            swipe_delta_y.set(0.0);
        }
        let had_swiping = *is_swiping_local.peek();
        let had_pointer_active = *pointer_active_local.peek();
        if had_swiping {
            is_swiping_local.set(false);
        }
        if had_pointer_active {
            pointer_active_local.set(false);
        }
        if frozen_transform.peek().is_some() {
            frozen_transform.set(None);
        }
        if (had_swiping || had_pointer_active)
            && let Some(mut sig) = try_toast_store_signal(resolved_toaster_id.as_deref())
        {
            let _ = sig.try_write().map(|mut s| {
                if had_swiping {
                    s.set_swiping(false);
                }
                if had_pointer_active {
                    s.set_pointer_active(false);
                }
            });
        }
        if *swipe_out.peek() {
            swipe_out.set(false);
        }
        if swipe_direction_live.peek().is_some() {
            swipe_direction_live.set(None);
        }
        if effective_transition_status == ToastTransitionStatus::Starting
            && mounted_root.borrow().is_some()
        {
            let dom_id_async = dom_id.clone();
            let tid_async = resolved_toaster_id.clone();
            let toast_id_async = spec.id;
            spawn_root_task(async move {
                let _ = oxidase::frame::next_frame().await;
                let measured = measure_toast_auto_height(&dom_id_async);
                if let Some(mut sig) = try_toast_store_signal(tid_async.as_deref()) {
                    let _ = sig.try_write().map(|mut store| {
                        if let Some(h) = measured {
                            store.set_toast_height(toast_id_async, h);
                        }
                        store.set_transition_status(toast_id_async, ToastTransitionStatus::Active);
                    });
                }
            });
        }
    }

    // Re-measure when content_generation increments or height is still missing after mount.
    let needs_measurement = effective_height.is_none();
    {
        let dom_id_for_remeasure = dom_id.clone();
        let toast_id = spec.id;
        let tid_remeasure = resolved_toaster_id.clone();
        let last_unmeasured = use_hook(|| Cell::new(false));
        let last_content_gen = use_hook(|| Cell::new(effective_content_gen));
        let was_unmeasured = last_unmeasured.replace(needs_measurement);
        let content_gen_changed =
            effective_content_gen != last_content_gen.replace(effective_content_gen);
        if mounted_root.borrow().is_some()
            && ((needs_measurement && !was_unmeasured) || content_gen_changed)
        {
            spawn_root_task(async move {
                let _ = oxidase::frame::next_frame().await;
                if let Some(h) = measure_toast_auto_height(&dom_id_for_remeasure) {
                    try_record_toast_height(tid_remeasure.as_deref(), toast_id, h);
                }
            });
        }
    }

    // W0-3 & FM-W2-TO-5: Web non-passive touchmove listener preventing native scroll while
    // swiping this toast; automatically disabled when anchored.
    let swipe_enabled = !is_anchored
        && effective_dismissible
        && spec
            .swipe_direction
            .as_ref()
            .is_none_or(|dirs| !dirs.is_empty());
    use_effect(use_reactive((&dom_id, &swipe_enabled), {
        let touch_move_guard = Rc::clone(&touch_move_guard);
        let active_reducer_for_touch = Rc::clone(&active_reducer);
        move |(id, enabled)| {
            let _ = mount_rev();
            let prev =
                std::mem::replace(&mut *touch_move_guard.borrow_mut(), WatcherGuard::noop());
            prev.stop();
            if !enabled {
                return;
            }
            let reducer_check = Rc::clone(&active_reducer_for_touch);
            let next = oxidase::dom::observer::observe_touch_move_non_passive(
                Some(&id),
                move |_ev| reducer_check.borrow().is_some(),
            )
            .unwrap_or_else(|_| WatcherGuard::noop());
            *touch_move_guard.borrow_mut() = next;
        }
    }));

    use_drop({
        let stream_guard_cell = pointer_stream_guard.clone();
        let end_guards_cell = pointer_end_guards.clone();
        let touch_guard_cell = touch_move_guard.clone();
        let swiping_sig = is_swiping_local;
        let pointer_active_sig = pointer_active_local;
        let tid_drop = resolved_toaster_id.clone();
        move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _stream_guard = stream_guard_cell.borrow_mut().take();
                drop(_stream_guard);
                let _end_guards = end_guards_cell.borrow_mut().take();
                drop(_end_guards);
                let prev = std::mem::replace(
                    &mut *touch_guard_cell.borrow_mut(),
                    WatcherGuard::noop(),
                );
                prev.stop();
                if dioxus::core::Runtime::try_current().is_some()
                    && (*swiping_sig.peek() || *pointer_active_sig.peek())
                    && let Some(mut sig) = try_toast_store_signal(tid_drop.as_deref())
                {
                    let _ = sig.try_write().map(|mut s| {
                        if *swiping_sig.peek() {
                            s.set_swiping(false);
                        }
                        if *pointer_active_sig.peek() {
                            s.set_pointer_active(false);
                        }
                    });
                }
            }));
        }
    });

    let handle_pointer_end = {
        let reducer_cell = active_reducer.clone();
        let root_cell = mounted_root.clone();
        let captured_pid_cell = captured_pointer_id.clone();
        let guard_cell = pointer_stream_guard.clone();
        let end_guards_cell = pointer_end_guards.clone();
        let mut sx = swipe_delta_x;
        let mut sy = swipe_delta_y;
        let mut swiping_sig = is_swiping_local;
        let mut pointer_active_sig = pointer_active_local;
        let mut frozen_tf_sig = frozen_transform;
        let mut swipe_out_sig = swipe_out;
        let mut swipe_dir_sig = swipe_direction_live;
        let dom_id_for_end = dom_id.clone();
        let tid_end = resolved_toaster_id.clone();

        move |evt_opt: Option<&PointerEvent>, is_cancel: bool| {
            let _stream_guard = guard_cell.borrow_mut().take();
            drop(_stream_guard);
            let _end_guards = end_guards_cell.borrow_mut().take();
            drop(_end_guards);

            let pid = captured_pid_cell.borrow_mut().take();
            {
                let root_ref = root_cell.borrow();
                try_release_pointer_capture(evt_opt, root_ref.as_ref(), pid);
            }

            if evt_opt.is_some_and(|e| e.data().pointer_type() == "touch")
                && let Some(mut sig) = try_toast_store_signal(tid_end.as_deref())
            {
                let _ = sig.try_write().map(|mut s| s.set_touch_active(false));
            }

            let was_pointer_active = *pointer_active_sig.peek();
            if was_pointer_active {
                pointer_active_sig.set(false);
            }
            if frozen_tf_sig.peek().is_some() {
                frozen_tf_sig.set(None);
            }

            let now_ms = toast_now_ms();
            let reducer_opt = reducer_cell.borrow_mut().take();

            if let Some(reducer) = reducer_opt {
                let was_swiping = reducer.is_swiping();
                let action = if is_cancel {
                    reducer.handle_cancel()
                } else {
                    reducer.handle_release(now_ms)
                };

                if *swiping_sig.peek() {
                    swiping_sig.set(false);
                }

                match action {
                    SwipeAction::Dismiss(id) => {
                        let dir = reducer.current_swipe_direction().unwrap_or(match reducer.axis() {
                            Some(SwipeAxis::X) => {
                                if reducer.state.delta_x() > 0.0 {
                                    SwipeDirection::Right
                                } else {
                                    SwipeDirection::Left
                                }
                            }
                            Some(SwipeAxis::Y) => {
                                if reducer.state.delta_y() > 0.0 {
                                    SwipeDirection::Bottom
                                } else {
                                    SwipeDirection::Top
                                }
                            }
                            None => SwipeDirection::Right,
                        });
                        swipe_out_sig.set(true);
                        swipe_dir_sig.set(Some(dir));
                        toast::dismiss_for_toaster(tid_end.as_deref(), Some(ToastId(id)));
                    }
                    SwipeAction::SnapBack => {
                        sx.set(0.0);
                        sy.set(0.0);
                        swipe_out_sig.set(false);
                        swipe_dir_sig.set(None);
                        if !blur_toast_card_if_active(tid_end.as_deref(), &dom_id_for_end) {
                            let dom_id_blur = dom_id_for_end.clone();
                            let tid_blur = tid_end.clone();
                            spawn_root_task(async move {
                                let _ = oxidase::frame::next_frame().await;
                                blur_toast_card_if_active(tid_blur.as_deref(), &dom_id_blur);
                            });
                        }
                    }
                    SwipeAction::Update { .. } => {}
                }

                if let Some(mut store_sig) = try_toast_store_signal(tid_end.as_deref()) {
                    let clear_swiping = was_swiping
                        || store_sig
                            .try_peek()
                            .is_ok_and(|s| s.interaction_state.swiping);
                    let clear_pointer = was_pointer_active
                        || store_sig
                            .try_peek()
                            .is_ok_and(|s| s.interaction_state.pointer_active);
                    if clear_swiping || clear_pointer {
                        let _ = store_sig.try_write().map(|mut s| {
                            if clear_swiping {
                                s.set_swiping(false);
                            }
                            if clear_pointer {
                                s.set_pointer_active(false);
                            }
                        });
                    }
                }
            } else if was_pointer_active
                && let Some(mut store_sig) = try_toast_store_signal(tid_end.as_deref())
            {
                let _ = store_sig
                    .try_write()
                    .map(|mut s| s.set_pointer_active(false));
            }
        }
    };

    let swipe_dir_override = spec.swipe_direction.clone();
    let onpointerdown = {
        let reducer_cell = active_reducer.clone();
        let root_cell = mounted_root.clone();
        let captured_pid_cell = captured_pointer_id.clone();
        let guard_cell = pointer_stream_guard.clone();
        let end_guards_cell = pointer_end_guards.clone();
        let end_for_down = handle_pointer_end.clone();
        let toast_id = spec.id;
        let dom_id_for_down = dom_id.clone();
        let tid_down = resolved_toaster_id.clone();
        let swipe_dir_override = swipe_dir_override.clone();
        let mut pointer_active_sig = pointer_active_local;
        let mut frozen_tf_sig = frozen_transform;

        move |evt: PointerEvent| {
            if evt.trigger_button() == Some(dioxus::html::input_data::MouseButton::Secondary) {
                return;
            }
            if evt.data().pointer_type() == "touch"
                && let Some(mut sig) = try_toast_store_signal(tid_down.as_deref())
            {
                let _ = sig.try_write().map(|mut s| {
                    s.set_touch_active(true);
                    s.pause_all();
                });
            }
            if is_swipe_ignored_target(&evt.data()) {
                return;
            }
            if !effective_dismissible || !swipe_enabled {
                blur_toast_card_if_active(tid_down.as_deref(), &dom_id_for_down);
                let dom_id_blur = dom_id_for_down.clone();
                let tid_blur = tid_down.clone();
                spawn_root_task(async move {
                    let _ = oxidase::frame::next_frame().await;
                    blur_toast_card_if_active(tid_blur.as_deref(), &dom_id_blur);
                });
                return;
            }

            let store_config = toast_store_signal(tid_down.as_deref()).peek().config.clone();
            let allowed_dirs = swipe_dir_override.clone().unwrap_or_else(|| {
                store_config
                    .swipe_directions
                    .clone()
                    .unwrap_or_else(|| effective_position.default_swipe_directions())
            });
            if allowed_dirs.is_empty() {
                return;
            }
            let config = SwipeReducerConfig::new(store_config.swipe_threshold, allowed_dirs);

            // Drop any stale fallback observers before starting a new gesture.
            let _prev_stream = guard_cell.borrow_mut().take();
            drop(_prev_stream);
            let _prev_end = end_guards_cell.borrow_mut().take();
            drop(_prev_end);

            // Capture current visual computed transform before latching hover/expand so
            // mid-transition or varying-height cards freeze in place during press/drag.
            let computed_tf = oxidase::dom::Document::current()
                .and_then(|doc| doc.get_computed_transform(&dom_id_for_down));
            frozen_tf_sig.set(computed_tf);
            pointer_active_sig.set(true);
            if let Some(mut sig) = try_toast_store_signal(tid_down.as_deref()) {
                let _ = sig.try_write().map(|mut s| {
                    s.set_hovered(true);
                    s.set_pointer_active(true);
                });
            }

            let coords = evt.client_coordinates();
            let start_point = Point2D::new(coords.x, coords.y);
            let start_time = toast_now_ms();

            let reducer = SwipeGestureReducer::new(toast_id.0, start_point, start_time, config);
            *reducer_cell.borrow_mut() = Some(reducer);

            let captured_pid = {
                let root_ref = root_cell.borrow();
                try_set_pointer_capture(&evt.data(), root_ref.as_ref())
            };
            *captured_pid_cell.borrow_mut() = captured_pid;
            if captured_pid.is_none() {
                let reducer_for_stream = reducer_cell.clone();
                let mut sx = swipe_delta_x;
                let mut sy = swipe_delta_y;
                let mut swiping_sig = is_swiping_local;
                let mut swipe_dir_sig = swipe_direction_live;
                let tid_stream = tid_down.clone();

                let guard = start_document_pointer_stream(move |pt: Point2D| {
                    let mut cell = reducer_for_stream.borrow_mut();
                    if let Some(ref mut red) = *cell
                        && let SwipeAction::Update { delta_x, delta_y } = red.handle_move(pt)
                    {
                        sx.set(delta_x);
                        sy.set(delta_y);
                        let live_dir = red.current_swipe_direction();
                        if *swipe_dir_sig.peek() != live_dir {
                            swipe_dir_sig.set(live_dir);
                        }
                        if red.is_swiping() && !*swiping_sig.peek() {
                            swiping_sig.set(true);
                            if let Some(mut sig) = try_toast_store_signal(tid_stream.as_deref()) {
                                let _ = sig.try_write().map(|mut s| s.set_swiping(true));
                            }
                        }
                    }
                });
                *guard_cell.borrow_mut() = Some(guard);

                let mut end_for_doc_up = end_for_down.clone();
                let mut end_for_doc_cancel = end_for_down.clone();
                let up_guard = start_document_pointer_up_observer(move || {
                    end_for_doc_up(None, false);
                });
                let cancel_guard = start_document_pointer_cancel_observer(move || {
                    end_for_doc_cancel(None, true);
                });
                *end_guards_cell.borrow_mut() = Some((up_guard, cancel_guard));
            }
        }
    };

    let onpointermove = {
        let reducer_cell = active_reducer.clone();
        let mut sx = swipe_delta_x;
        let mut sy = swipe_delta_y;
        let mut swiping_sig = is_swiping_local;
        let mut swipe_dir_sig = swipe_direction_live;
        let tid_move = resolved_toaster_id.clone();

        move |evt: PointerEvent| {
            let mut cell = reducer_cell.borrow_mut();
            if let Some(ref mut red) = *cell {
                if evt.data().pointer_type() != "touch" {
                    evt.prevent_default();
                }
                let coords = evt.client_coordinates();
                let pt = Point2D::new(coords.x, coords.y);
                if let SwipeAction::Update { delta_x, delta_y } = red.handle_move(pt) {
                    sx.set(delta_x);
                    sy.set(delta_y);
                    let live_dir = red.current_swipe_direction();
                    if *swipe_dir_sig.peek() != live_dir {
                        swipe_dir_sig.set(live_dir);
                    }
                    if red.is_swiping() && !*swiping_sig.peek() {
                        swiping_sig.set(true);
                        if let Some(mut sig) = try_toast_store_signal(tid_move.as_deref()) {
                            let _ = sig.try_write().map(|mut s| s.set_swiping(true));
                        }
                    }
                }
            }
        }
    };

    let sx_val = *swipe_delta_x.read();
    let sy_val = *swipe_delta_y.read();
    let is_swiping_val = *is_swiping_local.read();
    let pointer_active_val = *pointer_active_local.read();
    let frozen_tf_val = frozen_transform.read().clone();
    let swipe_out_val = *swipe_out.read();
    let swipe_dir_val = *swipe_direction_live.read();

    let dom_id_for_mount = dom_id.clone();
    let dom_id_for_keydown = dom_id.clone();
    let toast_id = spec.id;
    let mounted_flag = *is_mounted.read();

    let mut on_pointer_down = onpointerdown;
    let mut on_pointer_move = onpointermove;
    let mut end_for_up = handle_pointer_end.clone();
    let mut end_for_cancel = handle_pointer_end.clone();
    let mut end_for_lost = handle_pointer_end;
    let reducer_for_lost = active_reducer.clone();
    let pointer_active_for_lost = pointer_active_local;
    let captured_for_lost = captured_pointer_id.clone();
    let root_for_mount = mounted_root.clone();

    let tid_mount = resolved_toaster_id.clone();
    let tid_keydown = resolved_toaster_id.clone();
    let tid_anim = resolved_toaster_id.clone();
    let tid_trans = resolved_toaster_id.clone();
    #[cfg(target_arch = "wasm32")]
    let dom_id_for_anim = dom_id.clone();
    #[cfg(target_arch = "wasm32")]
    let dom_id_for_trans = dom_id.clone();

    let mut base = Vec::with_capacity(32);
    base.push(Attribute::new("id", dom_id, None, false));
    push_attr_opt(&mut base, "data-toaster-id", resolved_toaster_id.clone());

    if sonner_compat {
        base.push(Attribute::new("tabindex", "0", None, false));
        let compat_attrs =
            crate::compat::toast::sonner_root_attrs(&crate::compat::toast::SonnerRootAttrsInput {
                toast_id: toast_id.0,
                toast_type: effective_toast_type,
                phase: effective_phase,
                index: effective_dom_index,
                visible_limit: effective_visible_limit,
                expanded: effective_expanded,
                mounted: mounted_flag,
                dismissible: effective_dismissible,
                position: effective_position,
                swipe_out: swipe_out_val,
                swiping: is_swiping_val,
                swipe_direction: swipe_dir_val,
                swipe_amount_x: sx_val,
                swipe_amount_y: sy_val,
                computed_style: spec.computed_style,
                test_id: effective_test_id.clone(),
            });
        base.extend(compat_attrs.to_attributes());
    } else {
        let root_attrs = ToastRootAttrs::from_input(&ToastRootAttrsInput {
            toast_type: effective_toast_type,
            priority: effective_priority,
            transition_status: effective_transition_status,
            dom_index: effective_dom_index,
            visible_index: effective_visible_index,
            offset_y: effective_offset_y,
            height: effective_height,
            expanded: effective_expanded,
            focused: effective_focused,
            limited: effective_limited,
            swiping: is_swiping_val,
            swipe_direction: swipe_dir_val,
            swipe_movement_x: sx_val,
            swipe_movement_y: sy_val,
            aria_labelledby: title_id_sig.read().clone(),
            aria_describedby: description_id_sig.read().clone(),
            test_id: effective_test_id.clone(),
        });

        let mut base_style = format!("pointer-events: auto; {}", root_attrs.style);
        if pointer_active_val && !is_swiping_val {
            base_style.push_str(" transition: none;");
        }
        if let Some(ref tf) = frozen_tf_val {
            if is_swiping_val && (sx_val != 0.0 || sy_val != 0.0) {
                base_style.push_str(&format!(
                    " transform: translate({sx_val}px, {sy_val}px) {tf};"
                ));
            } else {
                base_style.push_str(&format!(" transform: {tf};"));
            }
        }
        base.push(Attribute::new("role", root_attrs.role, None, false));
        base.push(Attribute::new("tabindex", root_attrs.tabindex, None, false));
        base.push(Attribute::new(
            "aria-modal",
            root_attrs.aria_modal,
            None,
            false,
        ));
        push_attr_opt(&mut base, "aria-labelledby", root_attrs.aria_labelledby);
        push_attr_opt(&mut base, "aria-describedby", root_attrs.aria_describedby);
        push_attr_opt(&mut base, "aria-hidden", root_attrs.aria_hidden);
        push_attr_opt(&mut base, "inert", root_attrs.inert);
        base.push(Attribute::new(
            "data-type",
            root_attrs.data_type,
            None,
            false,
        ));
        push_attr_opt(&mut base, "data-expanded", root_attrs.data_expanded);
        push_attr_opt(&mut base, "data-limited", root_attrs.data_limited);
        push_attr_opt(&mut base, "data-swiping", root_attrs.data_swiping);
        push_attr_opt(
            &mut base,
            "data-starting-style",
            root_attrs.data_starting_style,
        );
        push_attr_opt(
            &mut base,
            "data-ending-style",
            root_attrs.data_ending_style,
        );
        push_attr_opt(
            &mut base,
            "data-swipe-direction",
            root_attrs.data_swipe_direction,
        );
        base.push(Attribute::new(
            "data-position",
            effective_position.as_str(),
            None,
            false,
        ));
        base.push(Attribute::new(
            "data-x-position",
            effective_position.x_str(),
            None,
            false,
        ));
        base.push(Attribute::new(
            "data-y-position",
            effective_position.y_str(),
            None,
            false,
        ));
        push_attr_opt(&mut base, "data-testid", root_attrs.data_testid);
        base.push(Attribute::new("style", base_style, None, false));
    }

    // FM-T4 Blitz mount lifecycle:
    // Frame 0 renders `data-starting-style=""` -> `onmounted` measures initial height via
    // `measure_auto_height` -> awaits `oxidase::frame::next_frame().await` -> transitions
    // `Starting -> Active` (removing `data-starting-style`) in one batch!
    base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let mounted_evt = evt.map(|d| MountedData::from(d));
                let mounted_el = oxidase::Element::from_mounted(mounted_evt.data());
                *root_for_mount.borrow_mut() = Some(mounted_el);
                let next = (*mount_rev.peek()).wrapping_add(1);
                mount_rev.set(next);

                if let Some(h) = measure_toast_auto_height(&dom_id_for_mount) {
                    try_record_toast_height(tid_mount.as_deref(), toast_id, h);
                }

                let dom_id_async = dom_id_for_mount.clone();
                let tid_async = tid_mount.clone();
                spawn_root_task(async move {
                    let _ = oxidase::frame::next_frame().await;
                    let measured = measure_toast_auto_height(&dom_id_async);
                    if let Some(mut sig) = try_toast_store_signal(tid_async.as_deref()) {
                        let _ = sig.try_write().map(|mut store| {
                            if let Some(h) = measured {
                                store.set_toast_height(toast_id, h);
                            }
                            if store.toasts.iter().any(|t| {
                                t.id == toast_id
                                    && t.phase == ToastPhase::Active
                                    && t.transition_status == ToastTransitionStatus::Starting
                            }) {
                                store.set_transition_status(
                                    toast_id,
                                    ToastTransitionStatus::Active,
                                );
                            }
                        });
                    }
                    let _ = is_mounted.try_write().map(|mut m| *m = true);
                });
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onkeydown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let kb = evt.map(|d| KeyboardData::from(d));
                if kb.key() != Key::Named(NamedKey::Escape)
                    || is_ime_composing_key(&kb)
                    || !effective_dismissible
                    || monoxus_dom_foundation::foundation::overlay::is_overlay_escape_consumed()
                    || !monoxus_dom_foundation::foundation::overlay::active_overlay_layers_snapshot().is_empty()
                {
                    return;
                }
                if !crate::toast::hotkey::is_focus_within_element(&dom_id_for_keydown) {
                    return;
                }
                monoxus_dom_foundation::foundation::overlay::mark_overlay_escape_consumed();
                let vp_id = crate::toast::hotkey::resolve_enclosing_viewport_id(&dom_id_for_keydown)
                    .unwrap_or_else(|| default_fallback_viewport_id(tid_keydown.as_deref()));
                toast::dismiss_for_toaster(tid_keydown.as_deref(), Some(toast_id));
                crate::toast::hotkey::handle_post_dismiss_focus_for_toaster(
                    tid_keydown.as_deref(),
                    Some(toast_id),
                    &vp_id,
                );
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerdown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                on_pointer_down(evt.map(|d| PointerData::from(d)));
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointermove",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                on_pointer_move(evt.map(|d| PointerData::from(d)));
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerup",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt = evt.map(|d| PointerData::from(d));
                end_for_up(Some(&ptr_evt), false);
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointercancel",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt = evt.map(|d| PointerData::from(d));
                end_for_cancel(Some(&ptr_evt), true);
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onlostpointercapture",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                *captured_for_lost.borrow_mut() = None;
                if reducer_for_lost.borrow().is_some() || *pointer_active_for_lost.peek() {
                    end_for_lost(None, true);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onanimationend",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                #[cfg(target_arch = "wasm32")]
                if monoxus_dom_foundation::foundation::browser::is_element_animating(
                    &dom_id_for_anim,
                ) {
                    return;
                }
                let removed = try_toast_store_signal(tid_anim.as_deref()).and_then(|mut sig| {
                    let is_dismissing = sig.try_peek().is_ok_and(|s| {
                        s.toasts
                            .iter()
                            .any(|t| t.id == toast_id && t.phase == ToastPhase::Dismissing)
                    });
                    if is_dismissing {
                        sig.try_write()
                            .ok()
                            .and_then(|mut s| s.remove_toast_if_dismissing(toast_id))
                    } else {
                        None
                    }
                });
                fire_on_remove_if_needed(&removed);
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "ontransitionend",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                #[cfg(target_arch = "wasm32")]
                if monoxus_dom_foundation::foundation::browser::is_element_animating(
                    &dom_id_for_trans,
                ) {
                    return;
                }
                let removed = try_toast_store_signal(tid_trans.as_deref()).and_then(|mut sig| {
                    let is_dismissing = sig.try_peek().is_ok_and(|s| {
                        s.toasts
                            .iter()
                            .any(|t| t.id == toast_id && t.phase == ToastPhase::Dismissing)
                    });
                    if is_dismissing {
                        sig.try_write()
                            .ok()
                            .and_then(|mut s| s.remove_toast_if_dismissing(toast_id))
                    } else {
                        None
                    }
                });
                fire_on_remove_if_needed(&removed);
            })
            .erase(),
        ),
        None,
        false,
    ));

    let user = collect_user_attrs(spec.class, spec.style, spec.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = spec.child {
        return child.call(merged);
    }

    if sonner_compat {
        rsx! {
            li {
                ..merged,
                {spec.children}
            }
        }
    } else {
        rsx! {
            div {
                ..merged,
                {spec.children}
            }
        }
    }
}
