use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::PointerData;
use oxidase::{
    WatcherGuard,
    dom::{Element, TouchMoveEvent, observe_touch_move_non_passive},
};
use ui_sdk::drawer::{
    AXIS_LOCK_BIAS, AXIS_LOCK_SLOP, DRAWER_CONTENT_DATA_ATTR, DrawerSwipeDirection,
    is_at_dismiss_edge, should_yield_cross_axis_for_direction,
};

pub(crate) const DRAWER_HANDLE_SELECTOR: &str =
    "[data-drawer-swipe-handle], [data-drawer-handle], [data-slot=\"drawer-handle\"]";
const DRAWER_FORM_CONTROL_SELECTOR: &str =
    "input, textarea, select, [contenteditable]:not([contenteditable=\"false\"])";
const DRAWER_INTERACTIVE_SELECTOR: &str =
    "a[href], button, label, summary, [role=\"button\"], [role=\"link\"], [role=\"slider\"], [tabindex]:not([tabindex=\"-1\"])";
const DRAWER_PREVENT_DEFAULT_EXCLUDED_SELECTOR: &str = "button, a, input, textarea, select";

/// Returns `true` for composite navigation keys whose bubble propagation is stopped at
/// `DrawerPopup` so inner interactions do not leak to ancestor composite widgets.
pub(crate) fn is_composite_key(key: &Key) -> bool {
    matches!(
        key,
        Key::Named(
            NamedKey::ArrowUp
                | NamedKey::ArrowDown
                | NamedKey::ArrowLeft
                | NamedKey::ArrowRight
                | NamedKey::Home
                | NamedKey::End
        )
    )
}

/// Result of checking swipe-ignore attributes and `<input type="range">` along the target ancestry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SwipeIgnoreCheck {
    None,
    IgnoreAll,
    CrossAxisOnly,
}

/// Walks ancestors from `target` up to `boundary_id` inspecting `<input type="range">`,
/// `[data-drawer-no-drag]`, `[data-swipe-ignore]`, and `[data-base-ui-swipe-ignore]` (`""|"x"|"y"`).
pub(crate) fn classify_swipe_ignore(
    target: &Element,
    boundary_id: &str,
    swipe_dir: DrawerSwipeDirection,
) -> SwipeIgnoreCheck {
    let mut current = Some(target.clone());
    let mut cross_axis_only = false;

    while let Some(el) = current {
        if is_range_input(&el) || el.has_attribute("data-drawer-no-drag") {
            return SwipeIgnoreCheck::IgnoreAll;
        }

        for attr_name in ["data-swipe-ignore", "data-base-ui-swipe-ignore"] {
            if let Some(val) = el.get_attribute(attr_name) {
                let trimmed = val.trim();
                if trimmed.eq_ignore_ascii_case("x") {
                    if swipe_dir.is_horizontal() {
                        return SwipeIgnoreCheck::IgnoreAll;
                    }
                    cross_axis_only = true;
                } else if trimmed.eq_ignore_ascii_case("y") {
                    if swipe_dir.is_vertical() {
                        return SwipeIgnoreCheck::IgnoreAll;
                    }
                    cross_axis_only = true;
                } else {
                    return SwipeIgnoreCheck::IgnoreAll;
                }
            }
        }

        if !boundary_id.is_empty() && el.id().as_deref() == Some(boundary_id) {
            break;
        }
        current = el.parent_element();
    }

    if cross_axis_only {
        SwipeIgnoreCheck::CrossAxisOnly
    } else {
        SwipeIgnoreCheck::None
    }
}

pub(crate) fn is_range_input(el: &Element) -> bool {
    el.tag_name().as_deref() == Some("input")
        && el
            .get_attribute("type")
            .is_some_and(|t| t.trim().eq_ignore_ascii_case("range"))
}

pub(crate) fn is_handle_target(target: &Element) -> bool {
    target.closest(DRAWER_HANDLE_SELECTOR).is_some()
}

/// Returns `true` when `target` is inside `[data-drawer-content]` (and not on an explicit
/// `DrawerSwipeHandle` inside it), excluding desktop mouse drags so body text remains selectable.
pub(crate) fn is_drawer_content_target(target: &Element, boundary_id: &str) -> bool {
    let mut current = Some(target.clone());
    while let Some(el) = current {
        if el.has_attribute("data-drawer-swipe-handle")
            || el.has_attribute("data-drawer-handle")
            || el.get_attribute("data-slot").as_deref() == Some("drawer-handle")
        {
            return false;
        }
        if el.has_attribute(DRAWER_CONTENT_DATA_ATTR) {
            return true;
        }
        if !boundary_id.is_empty() && el.id().as_deref() == Some(boundary_id) {
            break;
        }
        current = el.parent_element();
    }
    false
}

/// Returns `true` if a pointer press target should be ignored immediately before gesture arbitration.
pub(crate) fn should_ignore_pointer_down(
    target: &Element,
    boundary_id: &str,
    swipe_dir: DrawerSwipeDirection,
    is_touch: bool,
) -> (bool, bool) {
    let ignore = classify_swipe_ignore(target, boundary_id, swipe_dir);
    match ignore {
        SwipeIgnoreCheck::IgnoreAll => return (true, false),
        SwipeIgnoreCheck::CrossAxisOnly => {
            if !is_touch {
                return (true, false);
            }
        }
        SwipeIgnoreCheck::None => {}
    }

    let is_handle = is_handle_target(target);
    if !is_touch {
        if is_drawer_content_target(target, boundary_id) {
            return (true, false);
        }
        if !is_handle
            && (target.closest(DRAWER_FORM_CONTROL_SELECTOR).is_some()
                || target.closest(DRAWER_INTERACTIVE_SELECTOR).is_some())
        {
            return (true, false);
        }
    } else if !is_handle && target.closest("[role=\"slider\"]").is_some() {
        return (true, false);
    }

    (false, ignore == SwipeIgnoreCheck::CrossAxisOnly)
}

/// Returns `true` when the active host document holds an expanded text selection inside `popup_id`
/// (or a non-collapsed document selection).
pub(crate) fn should_ignore_swipe_for_text_selection(popup_id: &str) -> bool {
    let Some(doc) = oxidase::dom::Document::current() else {
        return false;
    };
    if let Some(active) = doc.active_element()
        && matches!(active.tag_name().as_deref(), Some("input" | "textarea"))
    {
        let inside_popup = if popup_id.is_empty() {
            true
        } else {
            doc.element_by_id(popup_id)
                .is_none_or(|popup| popup.contains(&active))
        };
        if inside_popup
            && let Some((start, end)) = active.selection_range()
            && start < end
        {
            return true;
        }
    }
    doc.has_text_selection()
}

/// Walks arbitrary DOM ancestors from `start` up to `boundary_id` using `oxidase` `W0-2`
/// (`Element::parent_element` + `Element::computed_overflow` + `scroll_*_sync` / `client_*_sync`),
/// returning the nearest ancestor that has a user-scrollable computed overflow (`auto|scroll|overlay`)
/// AND overflows along the requested axis (`scrollSize > clientSize + 1`).
///
/// Strictly skips `overflow: visible`, `overflow: hidden`, and `overflow: clip`.
pub(crate) fn find_scrollable_ancestor(
    start: &Element,
    boundary_id: &str,
    stop_before_id: Option<&str>,
    is_vertical: bool,
) -> Option<Element> {
    let mut current = Some(start.clone());
    while let Some(el) = current {
        if let Some(stop_id) = stop_before_id
            && !stop_id.is_empty()
            && el.id().as_deref() == Some(stop_id)
        {
            break;
        }
        if let Some(overflow) = el.computed_overflow() {
            let axis_scrollable = if is_vertical {
                overflow.is_scrollable_y()
            } else {
                overflow.is_scrollable_x()
            };
            if axis_scrollable && has_scrollable_overflow(&el, is_vertical) {
                return Some(el);
            }
        }
        if !boundary_id.is_empty() && el.id().as_deref() == Some(boundary_id) {
            break;
        }
        current = el.parent_element();
    }
    None
}

pub(crate) fn has_scrollable_overflow(el: &Element, is_vertical: bool) -> bool {
    let (_, max_scroll) = scroll_metrics_for_axis(el, is_vertical);
    max_scroll > 1.0
}

pub(crate) fn scroll_metrics_for_axis(el: &Element, is_vertical: bool) -> (f64, f64) {
    if is_vertical {
        let scroll_top = el.scroll_y_sync().unwrap_or(0.0);
        let scroll_h = el.scroll_height_sync().unwrap_or(0.0);
        let client_h = el.client_height_sync().unwrap_or(0.0);
        if !scroll_top.is_finite() || !scroll_h.is_finite() || !client_h.is_finite() {
            return (0.0, 0.0);
        }
        (scroll_top, (scroll_h - client_h).max(0.0))
    } else {
        let scroll_left = el.scroll_x_sync().unwrap_or(0.0);
        let scroll_w = el.scroll_width_sync().unwrap_or(0.0);
        let client_w = el.client_width_sync().unwrap_or(0.0);
        if !scroll_left.is_finite() || !scroll_w.is_finite() || !client_w.is_finite() {
            return (0.0, 0.0);
        }
        (scroll_left, (scroll_w - client_w).max(0.0))
    }
}

pub(crate) fn is_scroll_target_at_dismiss_edge(
    el: &Element,
    swipe_dir: DrawerSwipeDirection,
) -> bool {
    let (offset, max_scroll) = scroll_metrics_for_axis(el, swipe_dir.is_vertical());
    is_at_dismiss_edge(offset, max_scroll, swipe_dir)
}

pub(crate) fn can_swipe_from_scroll_edge_on_move(
    el: &Element,
    swipe_dir: DrawerSwipeDirection,
    axis_delta: f64,
) -> bool {
    let moving_toward_dismiss = (axis_delta * swipe_dir.dismiss_sign()) > 0.0;
    if !moving_toward_dismiss {
        return false;
    }
    is_scroll_target_at_dismiss_edge(el, swipe_dir)
}

/// Outcome of arbitrating a pointer/touch move against scrollable ancestors and cross-axis locks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GestureArbitrationOutcome {
    /// Yield to native scrolling or cross-axis gesture.
    Yield,
    /// Neither axis crossed slop yet; keep gesture pending without locking native scroll.
    Pending,
    /// Drawer swipe owns this gesture.
    AllowSwipe,
}

/// Per-gesture scroll-edge and cross-axis arbitration state owned by `DrawerViewport`.
#[derive(Clone, Debug)]
pub(crate) struct GestureArbitrationState {
    pub pointer_id: Option<i32>,
    pub is_touch: bool,
    pub is_interactive_target: bool,
    pub saw_primary_buttons_on_move: bool,
    pub start_x: f64,
    pub start_y: f64,
    pub last_x: f64,
    pub last_y: f64,
    pub scroll_target: Option<Element>,
    pub has_cross_axis_target: bool,
    pub allow_swipe: Option<bool>,
    pub preserve_cross_axis: bool,
    pub drawer_axis_attributed: bool,
    pub ignore_touch_swipe: bool,
}

impl GestureArbitrationState {
    #[allow(clippy::too_many_arguments)]
    pub fn from_pointer_down(
        data: &PointerData,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
        is_touch: bool,
        boundary_id: &str,
        popup_id: &str,
        swipe_dir: DrawerSwipeDirection,
    ) -> Option<Self> {
        let target = oxidase::dom::pointer_event_target(data);
        let mut has_cross_axis_target = false;
        let mut scroll_target = None;
        let mut is_interactive_target = false;

        if let Some(ref target_el) = target {
            let (ignore, cross_ignore) =
                should_ignore_pointer_down(target_el, boundary_id, swipe_dir, is_touch);
            if ignore {
                return None;
            }
            is_interactive_target = target_el
                .closest(DRAWER_PREVENT_DEFAULT_EXCLUDED_SELECTOR)
                .is_some();
            let is_handle = is_handle_target(target_el);
            if !is_handle {
                let is_vertical = swipe_dir.is_vertical();
                let stop_before_id = (!is_touch && !popup_id.is_empty()).then_some(popup_id);
                scroll_target =
                    find_scrollable_ancestor(target_el, boundary_id, stop_before_id, is_vertical);
                has_cross_axis_target = cross_ignore
                    || find_scrollable_ancestor(
                        target_el,
                        boundary_id,
                        stop_before_id,
                        !is_vertical,
                    )
                    .is_some();
            } else {
                has_cross_axis_target = cross_ignore;
            }
        }

        let allow_swipe = if let Some(ref scroll_el) = scroll_target {
            if is_scroll_target_at_dismiss_edge(scroll_el, swipe_dir) {
                None
            } else {
                Some(false)
            }
        } else {
            None
        };

        Some(Self {
            pointer_id,
            is_touch,
            is_interactive_target,
            saw_primary_buttons_on_move: false,
            start_x: client_x,
            start_y: client_y,
            last_x: client_x,
            last_y: client_y,
            scroll_target,
            has_cross_axis_target,
            allow_swipe,
            preserve_cross_axis: false,
            drawer_axis_attributed: false,
            ignore_touch_swipe: false,
        })
    }

    /// Arbitrates a move event at `(client_x, client_y)` against cross-axis lock (`6px`/`2px`)
    /// and scroll-edge handoff rules.
    pub fn arbitrate_move(
        &mut self,
        client_x: f64,
        client_y: f64,
        swipe_dir: DrawerSwipeDirection,
        cancelable: bool,
    ) -> GestureArbitrationOutcome {
        if self.ignore_touch_swipe || self.preserve_cross_axis || self.allow_swipe == Some(false) {
            self.last_x = client_x;
            self.last_y = client_y;
            return GestureArbitrationOutcome::Yield;
        }
        if self.allow_swipe == Some(true) {
            self.last_x = client_x;
            self.last_y = client_y;
            return GestureArbitrationOutcome::AllowSwipe;
        }

        let is_vertical = swipe_dir.is_vertical();
        let total_dx = client_x - self.start_x;
        let total_dy = client_y - self.start_y;
        let step_drawer_delta = if is_vertical {
            client_y - self.last_y
        } else {
            client_x - self.last_x
        };
        let total_drawer_delta = if is_vertical { total_dy } else { total_dx };

        self.last_x = client_x;
        self.last_y = client_y;

        // 1. Cross-axis lock arbitration.
        // Non-touch mouse/pen drags skip cross-axis lock arbitration when no cross-axis target
        // exists, matching Base UI `useSwipeDismiss.ts:513-546, 1203-1208`.
        if self.has_cross_axis_target && !self.drawer_axis_attributed {
            if !cancelable {
                self.preserve_cross_axis = true;
                return GestureArbitrationOutcome::Yield;
            }
            if should_yield_cross_axis_for_direction(
                total_dx,
                total_dy,
                swipe_dir,
                AXIS_LOCK_SLOP,
                AXIS_LOCK_BIAS,
            ) {
                self.preserve_cross_axis = true;
                return GestureArbitrationOutcome::Yield;
            }
            if total_drawer_delta.abs() >= AXIS_LOCK_SLOP {
                self.drawer_axis_attributed = true;
            } else {
                return GestureArbitrationOutcome::Pending;
            }
        } else if self.is_touch && !self.drawer_axis_attributed {
            if should_yield_cross_axis_for_direction(
                total_dx,
                total_dy,
                swipe_dir,
                AXIS_LOCK_SLOP,
                AXIS_LOCK_BIAS,
            ) {
                self.preserve_cross_axis = true;
                return GestureArbitrationOutcome::Yield;
            }
            if total_drawer_delta.abs() >= AXIS_LOCK_SLOP {
                self.drawer_axis_attributed = true;
            }
        }

        // 2. Scroll-edge handoff on the drawer axis.
        if let Some(ref scroll_el) = self.scroll_target {
            if !has_scrollable_overflow(scroll_el, is_vertical) {
                self.drawer_axis_attributed = true;
                self.allow_swipe = Some(true);
                return GestureArbitrationOutcome::AllowSwipe;
            }
            let effective_delta = if step_drawer_delta.abs() > 0.0 {
                step_drawer_delta
            } else {
                total_drawer_delta
            };
            if effective_delta != 0.0 && self.allow_swipe.is_none() {
                if !cancelable {
                    self.allow_swipe = Some(false);
                    return GestureArbitrationOutcome::Yield;
                }
                if can_swipe_from_scroll_edge_on_move(scroll_el, swipe_dir, effective_delta) {
                    self.drawer_axis_attributed = true;
                    self.allow_swipe = Some(true);
                } else {
                    return GestureArbitrationOutcome::Pending;
                }
            }
            return match self.allow_swipe {
                Some(true) => GestureArbitrationOutcome::AllowSwipe,
                Some(false) => GestureArbitrationOutcome::Yield,
                None => GestureArbitrationOutcome::Pending,
            };
        }

        self.drawer_axis_attributed = true;
        self.allow_swipe = Some(true);
        GestureArbitrationOutcome::AllowSwipe
    }
}

/// Starts a document capture-phase non-passive `touchmove` observer via `oxidase` `W0-3`,
/// executing `callback` inside the active Dioxus runtime scope.
///
/// The callback returns `true` to invoke `preventDefault()` when `evt.cancelable` is `true`,
/// or `false` to preserve native scroll / pinch-zoom behavior.
pub(crate) fn start_non_passive_touch_move_observer(
    mut callback: impl FnMut(TouchMoveEvent) -> bool + 'static,
) -> WatcherGuard {
    let live_scope = monoxus_dom_foundation::foundation::browser::LiveScopeHandle::capture_current();
    observe_touch_move_non_passive(None, move |evt: TouchMoveEvent| {
        if let Some(scope) = &live_scope {
            scope.run(|| callback(evt))
        } else {
            callback(evt)
        }
    })
    .unwrap_or_else(|_| WatcherGuard::noop())
}

/// Starts a target-scoped non-passive `touchmove` observer on `element_id` via
/// `oxidase::dom::observe_touch_move_non_passive(Some(element_id), ...)`, executing
/// `callback` inside the active Dioxus runtime scope.
pub(crate) fn start_element_non_passive_touch_move_observer(
    element_id: &str,
    mut callback: impl FnMut(TouchMoveEvent) -> bool + 'static,
) -> WatcherGuard {
    if element_id.is_empty() {
        return WatcherGuard::noop();
    }
    let live_scope = monoxus_dom_foundation::foundation::browser::LiveScopeHandle::capture_current();
    observe_touch_move_non_passive(Some(element_id), move |evt: TouchMoveEvent| {
        if let Some(scope) = &live_scope {
            scope.run(|| callback(evt))
        } else {
            callback(evt)
        }
    })
    .unwrap_or_else(|_| WatcherGuard::noop())
}
