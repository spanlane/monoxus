use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use dioxus::{html::input_data::MouseButton, prelude::*};
use oxidase::dom::{CaptureEventKind, CaptureEventMask, observe_capture_events_with_mask};
use ui_sdk::{
    agent::AgentHints,
    drawer::{
        DRAWER_CSS_VAR_HEIGHT, DRAWER_CSS_VAR_SWIPE_MOVEMENT_X, DRAWER_CSS_VAR_SWIPE_MOVEMENT_Y,
        DRAWER_CSS_VAR_SWIPE_PROGRESS, DrawerSwipeDirection, DrawerVelocityTracker,
        MIN_SWIPE_START_DISTANCE, compute_swipe_open_movement, evaluate_swipe_open_release,
    },
    kernel::{ChangeContext, ChangeReason, ChangeSource},
};

use monoxus_dom_foundation::foundation::{
    browser::{
        DocumentPointerStreamGuard, WatcherGuard, get_element_client_rect,
        start_document_pointer_stream, start_document_pointer_up_observer,
        try_release_pointer_capture, try_set_pointer_capture,
    },
    compose::{
        MergePropsConfig, collect_user_attrs, merge_props_with_config, push_attr_opt,
        push_event_handler,
    },
    state::sync_signal,
};

use super::super::{
    context::{DrawerContext, DrawerProviderContext, try_use_drawer_provider_context},
    gesture::start_element_non_passive_touch_move_observer,
};

#[derive(Clone, Copy, Debug)]
struct SwipeOpenSession {
    is_touch: bool,
    pointer_id: Option<i32>,
    captured_pointer_id: Option<i32>,
    start_x: f64,
    start_y: f64,
    last_x: f64,
    last_y: f64,
    drag_dx: f64,
    drag_dy: f64,
    intended_direction: Option<DrawerSwipeDirection>,
    swiping: bool,
    opened_by_swipe: bool,
    closed_offset: Option<f64>,
    velocity_tracker: DrawerVelocityTracker,
    saw_primary_buttons_on_move: bool,
    branch_registered: bool,
}

#[derive(Clone)]
struct SwipeAreaConfig {
    ctx: DrawerContext,
    provider: Option<DrawerProviderContext>,
    swipe_area_id: String,
    disabled: bool,
    swipe_direction: DrawerSwipeDirection,
    dismiss_direction: DrawerSwipeDirection,
}

#[derive(Clone)]
struct SwipeAreaShared {
    config: Rc<RefCell<SwipeAreaConfig>>,
    session: Rc<RefCell<Option<SwipeOpenSession>>>,
    swipe_active: Signal<bool>,
    doc_move_guard: Rc<RefCell<DocumentPointerStreamGuard>>,
    doc_up_guard: Rc<RefCell<WatcherGuard>>,
    release_guard: Rc<RefCell<WatcherGuard>>,
    release_guard_disarmed: Rc<RefCell<Rc<Cell<bool>>>>,
}

impl SwipeAreaShared {
    fn new(config: SwipeAreaConfig, swipe_active: Signal<bool>) -> Self {
        Self {
            config: Rc::new(RefCell::new(config)),
            session: Rc::new(RefCell::new(None)),
            swipe_active,
            doc_move_guard: Rc::new(RefCell::new(DocumentPointerStreamGuard::noop())),
            doc_up_guard: Rc::new(RefCell::new(WatcherGuard::noop())),
            release_guard: Rc::new(RefCell::new(WatcherGuard::noop())),
            release_guard_disarmed: Rc::new(RefCell::new(Rc::new(Cell::new(true)))),
        }
    }

    fn stop_doc_pointer_guards(&self) {
        self.doc_move_guard.borrow_mut().stop();
        let prev_up = std::mem::replace(&mut *self.doc_up_guard.borrow_mut(), WatcherGuard::noop());
        prev_up.stop();
    }

    fn stop_release_guard(&self) {
        self.release_guard_disarmed.borrow().set(true);
        let prev = std::mem::replace(&mut *self.release_guard.borrow_mut(), WatcherGuard::noop());
        prev.stop();
    }
}

#[inline]
fn format_compact_f64(value: f64) -> String {
    if !value.is_finite() || value == 0.0 {
        return String::from("0");
    }
    let rounded = (value * 10_000.0).round() / 10_000.0;
    if rounded == 0.0 {
        return String::from("0");
    }
    let mut formatted = format!("{rounded:.4}");
    if formatted.contains('.') {
        while formatted.ends_with('0') {
            formatted.pop();
        }
        if formatted.ends_with('.') {
            formatted.pop();
        }
    }
    if formatted == "-0" {
        String::from("0")
    } else {
        formatted
    }
}

#[inline]
fn displacement_for(direction: DrawerSwipeDirection, dx: f64, dy: f64) -> f64 {
    let raw = if direction.is_vertical() { dy } else { dx };
    if !raw.is_finite() {
        return 0.0;
    }
    raw * direction.dismiss_sign()
}

#[inline]
fn intended_swipe_direction(dx: f64, dy: f64) -> Option<DrawerSwipeDirection> {
    if !dx.is_finite() || !dy.is_finite() || (dx == 0.0 && dy == 0.0) {
        return None;
    }
    if dx.abs() >= dy.abs() {
        if dx > 0.0 {
            Some(DrawerSwipeDirection::Right)
        } else {
            Some(DrawerSwipeDirection::Left)
        }
    } else if dy > 0.0 {
        Some(DrawerSwipeDirection::Down)
    } else {
        Some(DrawerSwipeDirection::Up)
    }
}

fn resolve_popup_axis_size(
    ctx: &DrawerContext,
    dismiss_direction: DrawerSwipeDirection,
) -> Option<f64> {
    let rt = ctx.runtime.peek().clone();
    let pid = rt.popup_element_id();

    if let Some(doc) = oxidase::dom::Document::current()
        && let Some(el) = doc.element_by_id(&pid)
        && let Some(rect) = el.offset_rect()
    {
        let size = if dismiss_direction.is_horizontal() {
            rect.width
        } else {
            rect.height
        };
        if size.is_finite() && size > 0.0 {
            return Some(size);
        }
    }

    if let Some(measured) = rt.measured_extent_px()
        && measured.is_finite()
        && measured > 0.0
    {
        return Some(measured);
    }

    if let Some(rect) = get_element_client_rect(&pid) {
        let size = if dismiss_direction.is_horizontal() {
            rect.width
        } else {
            rect.height
        };
        if size.is_finite() && size > 0.0 {
            return Some(size);
        }
    }

    None
}

fn apply_swipe_movement(shared: &SwipeAreaShared) {
    let cfg = shared.config.borrow().clone();
    let rt = cfg.ctx.runtime.peek().clone();

    let is_open = cfg.ctx.open.try_peek().map(|v| *v).unwrap_or(false);
    if !is_open {
        return;
    }

    let (drag_dx, drag_dy, closed_offset) = {
        let mut guard = shared.session.borrow_mut();
        let Some(session) = guard.as_mut() else {
            return;
        };
        if !session.swiping {
            return;
        }
        if session.closed_offset.is_none() {
            session.closed_offset = resolve_popup_axis_size(&cfg.ctx, cfg.dismiss_direction);
        }
        (session.drag_dx, session.drag_dy, session.closed_offset)
    };

    rt.set_swipe_area_active(true);

    let Some(closed_offset) = closed_offset else {
        // Popup has not mounted/measured yet; `DrawerPopup::onmounted` / layout effect
        // will invoke `trigger_swipe_open_reapply()` immediately once measured (`FM-W2-DR-6`).
        return;
    };

    let displacement = displacement_for(cfg.swipe_direction, drag_dx, drag_dy);
    let frame = compute_swipe_open_movement(displacement, closed_offset, cfg.dismiss_direction);
    rt.set_swipe_open_frame(Some(frame));

    let frontmost_height = cfg
        .ctx
        .frontmost_height
        .try_peek()
        .map(|v| *v)
        .unwrap_or(0.0);

    if let Some(doc) = oxidase::dom::Document::current() {
        let popup_id = rt.popup_element_id();
        if let Some(popup_el) = doc.element_by_id(&popup_id) {
            let _ = popup_el.set_style_property(
                DRAWER_CSS_VAR_SWIPE_MOVEMENT_X,
                &format!("{}px", format_compact_f64(frame.movement_x)),
            );
            let _ = popup_el.set_style_property(
                DRAWER_CSS_VAR_SWIPE_MOVEMENT_Y,
                &format!("{}px", format_compact_f64(frame.movement_y)),
            );
            popup_el.set_attribute("data-swiping", "");
            let _ = popup_el.set_style_property("transition", "none");
        }

        let backdrop_id = rt.backdrop_element_id();
        if let Some(backdrop_el) = doc.element_by_id(&backdrop_id) {
            backdrop_el.set_attribute("data-swiping", "");
            let _ = backdrop_el.set_style_property(
                DRAWER_CSS_VAR_SWIPE_PROGRESS,
                &format_compact_f64(frame.backdrop_progress),
            );
            if frame.open_progress > 0.0 && frontmost_height > 0.0 {
                let _ = backdrop_el.set_style_property(
                    DRAWER_CSS_VAR_HEIGHT,
                    &format!("{}px", format_compact_f64(frontmost_height)),
                );
            } else {
                let _ = backdrop_el.remove_style_property(DRAWER_CSS_VAR_HEIGHT);
            }
        }
    }

    if let Some(provider) = cfg.provider {
        let provider_height = if frame.open_progress > 0.0 {
            frontmost_height
        } else {
            0.0
        };
        provider.set_visual_state(Some(frame.open_progress), Some(provider_height));
    }
}

fn clear_swipe_styles(shared: &SwipeAreaShared) {
    let cfg = shared.config.borrow().clone();
    let rt = cfg.ctx.runtime.peek().clone();

    rt.set_swipe_open_frame(None);
    rt.set_swipe_area_active(false);

    if let Some(doc) = oxidase::dom::Document::current() {
        let popup_id = rt.popup_element_id();
        if let Some(popup_el) = doc.element_by_id(&popup_id) {
            let _ = popup_el.remove_style_property(DRAWER_CSS_VAR_SWIPE_MOVEMENT_X);
            let _ = popup_el.remove_style_property(DRAWER_CSS_VAR_SWIPE_MOVEMENT_Y);
            popup_el.remove_attribute("data-swiping");
            let _ = popup_el.remove_style_property("transition");
        }

        let backdrop_id = rt.backdrop_element_id();
        if let Some(backdrop_el) = doc.element_by_id(&backdrop_id) {
            backdrop_el.remove_attribute("data-swiping");
            let _ = backdrop_el.set_style_property(DRAWER_CSS_VAR_SWIPE_PROGRESS, "0");
            let _ = backdrop_el.remove_style_property(DRAWER_CSS_VAR_HEIGHT);
        }
    }

    if let Some(provider) = cfg.provider {
        provider.set_visual_state(Some(0.0), Some(0.0));
    }
}

fn disarm_release_guard(shared: &SwipeAreaShared) {
    shared.stop_release_guard();
    let cfg = shared.config.borrow().clone();
    let rt = cfg.ctx.runtime.peek().clone();
    rt.disarm_swipe_release_guard();
}

/// Arms the trailing-click release guard (`W2-GAP-1`, `FM-W2-DR-4`):
/// suppresses the physical release `click` (`is_trusted && detail != 0`) while
/// disarming on the next fresh `PointerDown` or non-physical/keyboard `Click`
/// (`detail == 0 || !is_trusted`).
fn arm_release_guard(shared: &SwipeAreaShared) {
    shared.stop_release_guard();

    let cfg = shared.config.borrow().clone();
    let rt = cfg.ctx.runtime.peek().clone();
    rt.arm_swipe_release_guard();

    let disarmed = Rc::new(Cell::new(false));
    *shared.release_guard_disarmed.borrow_mut() = Rc::clone(&disarmed);

    let runtime_sig = cfg.ctx.runtime;
    let disarmed_cb = Rc::clone(&disarmed);
    let dx_runtime = dioxus::core::Runtime::try_current();
    let dx_scope = dx_runtime.as_ref().and_then(|r| r.try_current_scope_id());

    let guard = observe_capture_events_with_mask(
        CaptureEventMask::POINTER_DOWN | CaptureEventMask::CLICK,
        move |evt| {
            if disarmed_cb.get() {
                return;
            }
            let should_disarm = match evt.kind {
                CaptureEventKind::PointerDown { .. } => true,
                CaptureEventKind::Click {
                    is_trusted, detail, ..
                } => !is_trusted || detail == 0,
                _ => false,
            };
            if !should_disarm {
                return;
            }
            disarmed_cb.set(true);
            let disarm = || {
                if let Ok(rt_inner) = runtime_sig.try_peek() {
                    rt_inner.disarm_swipe_release_guard();
                }
            };
            if let Some(ref dx_rt) = dx_runtime {
                dx_rt.in_scope(dx_scope.unwrap_or(dioxus::core::ScopeId::ROOT), disarm);
            } else {
                disarm();
            }
        },
    )
    .unwrap_or_else(|_| WatcherGuard::noop());

    *shared.release_guard.borrow_mut() = guard;
}

fn start_gesture(
    shared: &SwipeAreaShared,
    client_x: f64,
    client_y: f64,
    pointer_id: Option<i32>,
    is_touch: bool,
    captured_pointer_id: Option<i32>,
) -> bool {
    let cfg = shared.config.borrow().clone();
    if cfg.disabled {
        return false;
    }
    let is_open = cfg.ctx.open.try_peek().map(|v| *v).unwrap_or(false);
    if is_open {
        return false;
    }

    shared.stop_doc_pointer_guards();
    disarm_release_guard(shared);

    let now_ms = oxidase::time::monotonic_now_ms();
    let mut velocity_tracker = DrawerVelocityTracker::new();
    velocity_tracker.push(0.0, now_ms);

    *shared.session.borrow_mut() = Some(SwipeOpenSession {
        is_touch,
        pointer_id,
        captured_pointer_id,
        start_x: client_x,
        start_y: client_y,
        last_x: client_x,
        last_y: client_y,
        drag_dx: 0.0,
        drag_dy: 0.0,
        intended_direction: None,
        swiping: false,
        opened_by_swipe: false,
        closed_offset: None,
        velocity_tracker,
        saw_primary_buttons_on_move: false,
        branch_registered: false,
    });
    true
}

fn move_gesture(
    shared: &SwipeAreaShared,
    client_x: f64,
    client_y: f64,
    pointer_id: Option<i32>,
    is_touch: bool,
) -> bool {
    let cfg = shared.config.borrow().clone();
    if cfg.disabled {
        return false;
    }

    let mut should_open_now = false;
    let is_swiping_now = {
        let mut guard = shared.session.borrow_mut();
        let Some(session) = guard.as_mut() else {
            return false;
        };
        if session.is_touch != is_touch {
            return false;
        }
        if let (Some(expected), Some(actual)) = (session.pointer_id, pointer_id)
            && expected != actual
        {
            return false;
        }
        if session.swiping
            && (client_x - session.last_x).abs() == 0.0
            && (client_y - session.last_y).abs() == 0.0
        {
            return true;
        }

        let dx = client_x - session.start_x;
        let dy = client_y - session.start_y;
        session.last_x = client_x;
        session.last_y = client_y;
        session.drag_dx = dx;
        session.drag_dy = dy;

        if session.intended_direction.is_none() && (dx != 0.0 || dy != 0.0) {
            session.intended_direction = intended_swipe_direction(dx, dy);
        }

        let displacement = displacement_for(cfg.swipe_direction, dx, dy);
        let now_ms = oxidase::time::monotonic_now_ms();
        session.velocity_tracker.push(displacement, now_ms);

        if !session.swiping {
            let direction_matches = session.intended_direction == Some(cfg.swipe_direction);
            if direction_matches && displacement >= MIN_SWIPE_START_DISTANCE {
                session.swiping = true;
                let rt = cfg.ctx.runtime.peek().clone();
                if !session.branch_registered {
                    rt.register_branch(cfg.swipe_area_id.clone());
                    session.branch_registered = true;
                }
                rt.begin_swipe_release_guard();
                rt.set_swipe_area_active(true);

                let was_open = cfg.ctx.open.try_peek().map(|v| *v).unwrap_or(false);
                if !was_open {
                    session.opened_by_swipe = true;
                    should_open_now = true;
                }
            }
        }
        session.swiping
    };

    if is_swiping_now {
        let mut active_sig = shared.swipe_active;
        sync_signal(&mut active_sig, true);
    }

    if should_open_now {
        let rt = cfg.ctx.runtime.peek().clone();
        rt.clear_pointer_dismiss();
        let source = if is_touch {
            ChangeSource::Touch
        } else {
            ChangeSource::Mouse
        };
        let outcome = cfg
            .ctx
            .open_ctl
            .set_with_context(true, ChangeContext::new(ChangeReason::Swipe, source));
        if outcome.is_canceled()
            && let Some(session) = shared.session.borrow_mut().as_mut()
        {
            session.opened_by_swipe = false;
        }
    }

    if is_swiping_now {
        apply_swipe_movement(shared);
    }

    is_swiping_now
}

fn finish_gesture(
    shared: &SwipeAreaShared,
    pointer_id: Option<i32>,
    is_touch: bool,
    cancel: bool,
    evt_opt: Option<&PointerEvent>,
) {
    let session = {
        let mut guard = shared.session.borrow_mut();
        let Some(current) = guard.as_ref() else {
            return;
        };
        if current.is_touch != is_touch {
            return;
        }
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return;
        }
        guard.take()
    };
    let Some(session) = session else {
        return;
    };

    shared.stop_doc_pointer_guards();

    let cfg = shared.config.borrow().clone();
    let rt = cfg.ctx.runtime.peek().clone();

    if !is_touch {
        let area_el = oxidase::dom::Document::current()
            .and_then(|doc| doc.element_by_id(&cfg.swipe_area_id));
        try_release_pointer_capture(evt_opt, area_el.as_ref(), session.captured_pointer_id);
    }
    if session.branch_registered {
        rt.unregister_branch(&cfg.swipe_area_id);
    }

    let mut active_sig = shared.swipe_active;
    sync_signal(&mut active_sig, false);

    if !session.swiping {
        rt.set_swipe_area_active(false);
        return;
    }

    let direction_matches = session.intended_direction == Some(cfg.swipe_direction);
    let displacement = displacement_for(cfg.swipe_direction, session.drag_dx, session.drag_dy);
    let now_ms = oxidase::time::monotonic_now_ms();
    let release_velocity = session.velocity_tracker.velocity_at(now_ms);
    let popup_size = session
        .closed_offset
        .or_else(|| resolve_popup_axis_size(&cfg.ctx, cfg.dismiss_direction));

    let should_open = !cancel
        && evaluate_swipe_open_release(
            direction_matches,
            displacement,
            release_velocity,
            popup_size,
            cfg.disabled,
        );

    clear_swipe_styles(shared);
    arm_release_guard(shared);

    let currently_open = cfg.ctx.open.try_peek().map(|v| *v).unwrap_or(false);
    let source = if is_touch {
        ChangeSource::Touch
    } else {
        ChangeSource::Mouse
    };

    if should_open {
        if !currently_open {
            let _ = cfg
                .ctx
                .open_ctl
                .set_with_context(true, ChangeContext::new(ChangeReason::Swipe, source));
        }
    } else if session.opened_by_swipe && currently_open {
        let _ = cfg
            .ctx
            .open_ctl
            .set_with_context(false, ChangeContext::new(ChangeReason::Swipe, source));
        let open_after = cfg.ctx.open.try_peek().map(|v| *v).unwrap_or(false);
        if !open_after {
            disarm_release_guard(shared);
        }
    } else if !currently_open {
        disarm_release_guard(shared);
    }
}

fn stop_active_swipe_on_disable(shared: &SwipeAreaShared) {
    let session = shared.session.borrow_mut().take();
    shared.stop_doc_pointer_guards();

    let cfg = shared.config.borrow().clone();
    let rt = cfg.ctx.runtime.peek().clone();

    if let Some(session) = session {
        if !session.is_touch {
            let area_el = oxidase::dom::Document::current()
                .and_then(|doc| doc.element_by_id(&cfg.swipe_area_id));
            try_release_pointer_capture(None, area_el.as_ref(), session.captured_pointer_id);
        }
        if session.branch_registered {
            rt.unregister_branch(&cfg.swipe_area_id);
        }
    }

    clear_swipe_styles(shared);
    let mut active_sig = shared.swipe_active;
    sync_signal(&mut active_sig, false);
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerSwipeAreaProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    /// Disables edge swipe-to-open gestures when `true`.
    #[props(default = false)]
    pub disabled: bool,
    /// Optional swipe-open gesture direction override (defaults to the opposite of
    /// the root drawer's dismiss `swipe_direction`).
    #[props(default)]
    pub swipe_direction: Option<DrawerSwipeDirection>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Edge swipe-to-open gesture zone for a [`crate::drawer::DrawerRoot`] or
/// [`crate::drawer::DrawerNestedRoot`].
///
/// Renders a presentational `<div>` (`role="presentation"`, `aria-hidden="true"`) that
/// intercepts pointer and non-passive touch gestures along `swipe_direction` (defaulting
/// to the opposite of the root drawer's dismiss direction) to interactively drag the
/// drawer open from a closed state.
#[component]
pub fn DrawerSwipeArea(props: DrawerSwipeAreaProps) -> Element {
    let DrawerSwipeAreaProps {
        id,
        class,
        style,
        disabled,
        swipe_direction,
        on_mounted,
        child,
        attributes,
        agent,
        children,
    } = props;
    let _ = agent;

    let ctx = use_context::<DrawerContext>();
    let provider = try_use_drawer_provider_context();
    let runtime = ctx.runtime.read().clone();
    let _is_open = (ctx.open)();

    let resolved_swipe_direction =
        swipe_direction.unwrap_or_else(|| ctx.swipe_direction().opposite());
    let dismiss_direction = resolved_swipe_direction.opposite();
    let swipe_area_id =
        id.unwrap_or_else(|| runtime.relationships().swipe_area_id().to_string());

    let mut swipe_active = use_signal(|| false);
    let shared = use_hook(|| {
        SwipeAreaShared::new(
            SwipeAreaConfig {
                ctx,
                provider,
                swipe_area_id: swipe_area_id.clone(),
                disabled,
                swipe_direction: resolved_swipe_direction,
                dismiss_direction,
            },
            swipe_active,
        )
    });

    // Keep closure config fresh on every render.
    *shared.config.borrow_mut() = SwipeAreaConfig {
        ctx,
        provider,
        swipe_area_id: swipe_area_id.clone(),
        disabled,
        swipe_direction: resolved_swipe_direction,
        dismiss_direction,
    };

    // Mid-gesture `disabled: false -> true` synchronously clears swipe styles and arms
    // trailing-click suppression (`FM-W2-DR-7`).
    if disabled {
        let had_active_swipe = shared
            .session
            .borrow()
            .as_ref()
            .is_some_and(|s| s.swiping);
        if shared.session.borrow().is_some() {
            stop_active_swipe_on_disable(&shared);
        } else if *swipe_active.peek() {
            sync_signal(&mut swipe_active, false);
        }
        if had_active_swipe {
            arm_release_guard(&shared);
        }
    }

    // Register popup-mount reapply hook so initially unmounted popups receive live
    // swipe-open movement immediately after mount/measurement (`FM-W2-DR-6`).
    {
        let shared_reapply = shared.clone();
        runtime.set_swipe_open_reapply(Some(Rc::new(move || {
            apply_swipe_movement(&shared_reapply);
        })));
    }

    // Non-passive `touchmove` observer scoped to this swipe area element.
    let touch_move_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    {
        let guard_slot = Rc::clone(&touch_move_guard);
        let shared_tm = shared.clone();
        use_effect(use_reactive((&swipe_area_id,), move |(aid,)| {
            let prev = std::mem::replace(&mut *guard_slot.borrow_mut(), WatcherGuard::noop());
            prev.stop();
            if aid.is_empty() {
                return;
            }
            let shared_cb = shared_tm.clone();
            let next = start_element_non_passive_touch_move_observer(&aid, move |tm| {
                if tm.touch_count != 1 {
                    finish_gesture(&shared_cb, None, true, true, None);
                    return false;
                }
                move_gesture(&shared_cb, tm.client_x, tm.client_y, None, true)
            });
            *guard_slot.borrow_mut() = next;
        }));
    }

    // Clean up all observers, inline styles, branches, and release guard on unmount.
    {
        let shared_drop = shared.clone();
        let tm_drop = Rc::clone(&touch_move_guard);
        use_drop(move || {
            let prev_tm = std::mem::replace(&mut *tm_drop.borrow_mut(), WatcherGuard::noop());
            prev_tm.stop();
            stop_active_swipe_on_disable(&shared_drop);
            disarm_release_guard(&shared_drop);
            let cfg = shared_drop.config.borrow().clone();
            if let Ok(rt) = cfg.ctx.runtime.try_peek() {
                rt.set_swipe_open_reapply(None);
            }
        });
    }

    let is_swiping = *swipe_active.read();
    let swipe_attrs = runtime
        .drawer()
        .swipe_area(resolved_swipe_direction, is_swiping, disabled);

    let has_pointer_events = style
        .as_deref()
        .is_some_and(|s| s.contains("pointer-events:"));
    let mut style_parts = Vec::with_capacity(2);
    if !has_pointer_events {
        if swipe_attrs.pointer_events_none() {
            style_parts.push(String::from("pointer-events: none;"));
        } else {
            style_parts.push(String::from("pointer-events: auto;"));
        }
    }
    style_parts.push(format!("touch-action: {};", swipe_attrs.touch_action()));
    let base_style = style_parts.join(" ");

    let shared_pd = shared.clone();
    let shared_pm = shared.clone();
    let shared_pu = shared.clone();
    let shared_pc = shared.clone();
    let shared_ts = shared.clone();
    let shared_te = shared.clone();
    let shared_tc = shared;

    let mut base = Vec::with_capacity(18);
    base.push(Attribute::new("id", swipe_area_id, None, false));
    base.push(Attribute::new("role", swipe_attrs.role(), None, false));
    base.push(Attribute::new(
        "aria-hidden",
        swipe_attrs.aria_hidden(),
        None,
        false,
    ));
    base.push(Attribute::new("style", base_style, None, false));
    push_attr_opt(&mut base, "data-open", swipe_attrs.data_open());
    push_attr_opt(&mut base, "data-closed", swipe_attrs.data_closed());
    push_attr_opt(&mut base, "data-swiping", swipe_attrs.data_swiping());
    base.push(Attribute::new(
        "data-swipe-direction",
        swipe_attrs.data_swipe_direction(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-disabled", swipe_attrs.data_disabled());

    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |evt: PointerEvent| {
            let data = evt.data();
            let is_touch = data.pointer_type() == "touch";
            #[cfg(target_arch = "wasm32")]
            if is_touch {
                return;
            }
            if !is_touch
                && evt
                    .trigger_button()
                    .is_some_and(|button| button != MouseButton::Primary)
            {
                finish_gesture(&shared_pd, None, false, true, Some(&evt));
                return;
            }
            if !is_touch {
                evt.prevent_default();
            }

            let coords = data.client_coordinates();
            let pid = oxidase::dom::extract_pointer_id(&data);
            let captured_pid = if !is_touch {
                let area_id = shared_pd.config.borrow().swipe_area_id.clone();
                let area_el =
                    oxidase::dom::Document::current().and_then(|doc| doc.element_by_id(&area_id));
                try_set_pointer_capture(&data, area_el.as_ref())
            } else {
                None
            };

            if !start_gesture(
                &shared_pd,
                coords.x,
                coords.y,
                Some(pid),
                is_touch,
                captured_pid,
            ) {
                if let Some(cap) = captured_pid {
                    let area_id = shared_pd.config.borrow().swipe_area_id.clone();
                    let area_el = oxidase::dom::Document::current()
                        .and_then(|doc| doc.element_by_id(&area_id));
                    try_release_pointer_capture(Some(&evt), area_el.as_ref(), Some(cap));
                }
                return;
            }

            if !is_touch {
                let shared_doc_move = shared_pd.clone();
                let move_guard = start_document_pointer_stream(move |point| {
                    let _ = move_gesture(&shared_doc_move, point.x, point.y, Some(pid), false);
                });
                let mut prev_move =
                    std::mem::replace(&mut *shared_pd.doc_move_guard.borrow_mut(), move_guard);
                prev_move.stop();

                let shared_doc_up = shared_pd.clone();
                let up_guard = start_document_pointer_up_observer(move || {
                    finish_gesture(&shared_doc_up, Some(pid), false, false, None);
                });
                let prev_up =
                    std::mem::replace(&mut *shared_pd.doc_up_guard.borrow_mut(), up_guard);
                prev_up.stop();
            }
        })),
    );

    push_event_handler(
        &mut base,
        "onpointermove",
        Some(EventHandler::new(move |evt: PointerEvent| {
            let data = evt.data();
            let is_touch = data.pointer_type() == "touch";
            #[cfg(target_arch = "wasm32")]
            if is_touch {
                return;
            }
            let pid = oxidase::dom::extract_pointer_id(&data);
            let coords = data.client_coordinates();

            let mut end_after_move = false;
            if !is_touch {
                let held = data.held_buttons();
                let has_primary = held.contains(MouseButton::Primary);
                let mut cancel_non_primary = false;
                let mut finish_inactive_released = false;

                if let Some(session) = shared_pm.session.borrow_mut().as_mut() {
                    if session.is_touch {
                        return;
                    }
                    if let Some(expected) = session.pointer_id
                        && expected != pid
                    {
                        return;
                    }
                    if has_primary {
                        session.saw_primary_buttons_on_move = true;
                    } else if !held.is_empty() {
                        cancel_non_primary = true;
                    } else if session.saw_primary_buttons_on_move {
                        if !session.swiping {
                            finish_inactive_released = true;
                        } else {
                            end_after_move = true;
                        }
                    }
                } else {
                    return;
                }

                if cancel_non_primary {
                    finish_gesture(&shared_pm, Some(pid), false, true, Some(&evt));
                    return;
                }
                if finish_inactive_released {
                    finish_gesture(&shared_pm, Some(pid), false, false, Some(&evt));
                    return;
                }
            }

            let _ = move_gesture(&shared_pm, coords.x, coords.y, Some(pid), is_touch);

            if end_after_move {
                finish_gesture(&shared_pm, Some(pid), false, false, Some(&evt));
            }
        })),
    );

    push_event_handler(
        &mut base,
        "onpointerup",
        Some(EventHandler::new(move |evt: PointerEvent| {
            let data = evt.data();
            let is_touch = data.pointer_type() == "touch";
            #[cfg(target_arch = "wasm32")]
            if is_touch {
                return;
            }
            let pid = oxidase::dom::extract_pointer_id(&data);
            finish_gesture(&shared_pu, Some(pid), is_touch, false, Some(&evt));
        })),
    );

    push_event_handler(
        &mut base,
        "onpointercancel",
        Some(EventHandler::new(move |evt: PointerEvent| {
            let data = evt.data();
            let is_touch = data.pointer_type() == "touch";
            #[cfg(target_arch = "wasm32")]
            if is_touch {
                return;
            }
            let pid = oxidase::dom::extract_pointer_id(&data);
            finish_gesture(&shared_pc, Some(pid), is_touch, true, Some(&evt));
        })),
    );

    push_event_handler(
        &mut base,
        "ontouchstart",
        Some(EventHandler::new(move |evt: TouchEvent| {
            let touches = evt.data().touches();
            if touches.len() != 1 {
                finish_gesture(&shared_ts, None, true, true, None);
                return;
            }
            let coords = touches[0].client_coordinates();
            let _ = start_gesture(&shared_ts, coords.x, coords.y, None, true, None);
        })),
    );

    push_event_handler(
        &mut base,
        "ontouchend",
        Some(EventHandler::new(move |_evt: TouchEvent| {
            finish_gesture(&shared_te, None, true, false, None);
        })),
    );

    push_event_handler(
        &mut base,
        "ontouchcancel",
        Some(EventHandler::new(move |_evt: TouchEvent| {
            finish_gesture(&shared_tc, None, true, true, None);
        })),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler(&mut user, "onmounted", on_mounted);

    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &[
                "onpointermove",
                "onpointerup",
                "onpointercancel",
                "ontouchend",
                "ontouchcancel",
            ],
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
