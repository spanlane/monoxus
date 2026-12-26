use std::{cell::RefCell, ops::Deref, rc::Rc};

use dioxus::prelude::*;
use oxidase::dom::FocusOptions;
use oxidase::dom::observer::{
    CaptureEventKind, CaptureEventMask, observe_capture_events_with_mask,
};

use monoxus_core::{
    host::{HostGuard, HostHandle},
    navigation_menu::{
        NavigationMenuContext as CoreNavigationMenuContext, NavigationMenuHostAdapter,
        use_navigation_menu_root_runtime_with_host, use_navigation_menu_sub_runtime_with_host,
    },
};
pub use monoxus_core::navigation_menu::{
    ContentDismissConfig, FocusTrackerState, IndicatorMountData, NavigationMenuInContent,
    NavigationMenuItemContext, NavigationMenuRootDismissContext, RegisteredTrigger,
    ViewportContentData, advance_guard_token, format_css_vars, map_transition_status,
    update_signal_if_changed,
};
use monoxus_dom_foundation::foundation::{
    browser::{
        PresenceMonitorEvent, ResizeObserverBox, WatcherGuard, focus_element_by_id,
        focus_element_reliable as foundation_focus_element_reliable, get_element_offset_rect,
        get_tabbable_candidates, is_element_animating, query_selector_all_by_id,
        remove_from_tab_order, restore_focus_element_by_id_with_options, restore_tab_order,
        spawn_root_task, start_presence_monitor, start_resize_monitor,
    },
    host::dom_host,
    overlay::PresenceCloseCycleId,
    shared::{Direction, Orientation, ScopeHandle},
    state::ControllableSignal,
};

use super::{
    attrs::{
        NavigationMenuAriaOwnsAttributes, NavigationMenuArrowAttributes,
        NavigationMenuBackdropAttributes, NavigationMenuContentAttributes,
        NavigationMenuFocusProxyAttributes, NavigationMenuIconAttributes,
        NavigationMenuIndicatorAttributes, NavigationMenuItemAttributes,
        NavigationMenuLinkAttributes, NavigationMenuListAttributes,
        NavigationMenuListTrackAttributes, NavigationMenuPopupAttributes,
        NavigationMenuPositionerAttributes, NavigationMenuRootAttributes,
        NavigationMenuSubAttributes, NavigationMenuTriggerAttributes,
        NavigationMenuViewportAttributes,
    },
    state::NavigationMenuDef,
    types::{
        NavigationMenuActivationDirection, NavigationMenuActivationMode,
        NavigationMenuChangeEventDetails, NavigationMenuFocusProxySide,
        NavigationMenuIndicatorPosition, NavigationMenuMotion, NavigationMenuPopupSize,
        NavigationMenuTransitionStatus, NavigationMenuViewportSize,
    },
};
use monoxus_dom_foundation::foundation::overlay::{PlacementAlign, PlacementSide};

pub fn monotonic_now_ms_u64() -> u64 {
    oxidase::time::monotonic_now_ms().max(0.0) as u64
}

struct DomNavigationMenuHostAdapter;

impl NavigationMenuHostAdapter for DomNavigationMenuHostAdapter {
    fn element_offset_size(&self, id: &str) -> Option<(f64, f64)> {
        get_element_offset_rect(id).map(|r| (r.width() as f64, r.height() as f64))
    }

    fn measure_unconstrained_popup_size(
        &self,
        popup_id: &str,
        positioner_id: Option<&str>,
        active_content_id: Option<&str>,
    ) -> Option<NavigationMenuPopupSize> {
        measure_unconstrained_popup_size(popup_id, positioner_id, active_content_id)
    }

    fn write_positioner_size_vars(
        &self,
        positioner_id: Option<&str>,
        size: NavigationMenuPopupSize,
    ) {
        write_positioner_size_vars_imperatively(positioner_id, size);
    }

    fn clear_popup_and_positioner_size_vars(
        &self,
        positioner_id: Option<&str>,
        popup_id: Option<&str>,
    ) {
        clear_popup_and_positioner_size_vars_imperatively(positioner_id, popup_id);
    }

    fn is_focus_on_body_or_inside(&self, id: &str) -> bool {
        is_focus_on_body_or_inside(id)
    }

    fn is_navigation_menu_trigger_element(&self, element_id: Option<&str>) -> bool {
        is_navigation_menu_trigger_element(element_id)
    }

    fn remove_from_tab_order(&self, id: &str) {
        remove_from_tab_order(id);
    }

    fn focus_content_candidates(&self, content_id: &str, side: NavigationMenuFocusProxySide) -> bool {
        focus_content_candidates(content_id, side);
        true
    }

    fn restore_trigger_focus(&self, _host: HostHandle, trigger_id: &str, focus_visible: bool) {
        restore_focus_element_by_id_with_options(
            trigger_id,
            FocusOptions::with_focus_visible(true, Some(focus_visible)),
        );
    }

    fn schedule_size_frame(&self, on_frame: Rc<dyn Fn()>) -> Option<HostGuard> {
        oxidase::frame::request_next_frame(move |_| {
            on_frame();
        })
        .ok()
        .map(HostGuard::new)
    }

    fn start_auto_size_reset_watcher(
        &self,
        popup_id: &str,
        token_gen: u64,
        on_finish: Rc<dyn Fn()>,
    ) -> Option<HostGuard> {
        let cycle_id = PresenceCloseCycleId::from_raw(token_gen.max(1));
        let pid_check = popup_id.to_owned();
        let watcher = start_presence_monitor(popup_id, cycle_id, move |evt| match evt {
            PresenceMonitorEvent::AnimationEnd { .. }
            | PresenceMonitorEvent::AnimationCancel { .. }
            | PresenceMonitorEvent::TransitionEnd { .. }
            | PresenceMonitorEvent::TransitionCancel { .. } => {
                if !is_element_animating(&pid_check) {
                    on_finish();
                }
            }
            PresenceMonitorEvent::Fallback { .. } => {
                on_finish();
            }
            PresenceMonitorEvent::Stopped { .. } => {}
        });
        Some(HostGuard::new(watcher))
    }

    fn start_focus_capture_monitor(
        &self,
        tracker: Rc<RefCell<FocusTrackerState>>,
    ) -> Option<HostGuard> {
        let watcher = observe_capture_events_with_mask(CaptureEventMask::FOCUS_IN, move |event| {
            if matches!(event.kind, CaptureEventKind::FocusIn)
                && let Ok(mut ft) = tracker.try_borrow_mut()
            {
                ft.record_focus_in(event.target_id, event.path_ids);
            }
        })
        .unwrap_or_else(|_| WatcherGuard::noop());
        Some(HostGuard::new(watcher))
    }
}

static DOM_NAVIGATION_MENU_HOST_ADAPTER: DomNavigationMenuHostAdapter =
    DomNavigationMenuHostAdapter;

/// Thin DOM wrapper over [`monoxus_core::navigation_menu::NavigationMenuContext`].
#[derive(Clone, PartialEq)]
pub struct DomNavigationMenuContext {
    core: CoreNavigationMenuContext,
    pub value: Signal<String>,
    pub triggers: Signal<Vec<RegisteredTrigger>>,
}

pub type NavigationMenuContext = DomNavigationMenuContext;

impl Deref for DomNavigationMenuContext {
    type Target = CoreNavigationMenuContext;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DomNavigationMenuContext {
    /// Returns the DOM-compat `NavigationMenuDef` (`[KEEP-MONOXUS-BRAND]` `data-monoxus-*` attrs).
    pub fn def(&self) -> NavigationMenuDef {
        NavigationMenuDef::new(self.relationships.scope().clone())
            .with_is_root_menu(self.is_root_menu)
            .with_value(self.current_value())
            .with_previous_value(self.previous_value_str())
            .with_orientation(self.current_orientation())
            .with_dir(self.current_dir())
            .with_activation_mode(self.current_activation_mode())
            .with_delay_ms(*self.delay.read())
            .with_close_delay_ms(*self.close_delay.read())
            .with_disable_toggle(*self.disable_toggle.read())
            .with_aria_label(self.aria_label.read().clone())
    }

    pub fn root_attributes(&self, id_override: Option<String>) -> NavigationMenuRootAttributes {
        self.def().root_attributes(id_override)
    }

    pub fn sub_attributes(&self, id_override: Option<String>) -> NavigationMenuSubAttributes {
        self.def().sub_attributes(id_override)
    }

    pub fn list_track_attributes(
        &self,
        id_override: Option<String>,
    ) -> NavigationMenuListTrackAttributes {
        self.def().list_track_attributes(id_override)
    }

    pub fn list_attributes(&self, id_override: Option<String>) -> NavigationMenuListAttributes {
        self.def().list_attributes(id_override)
    }

    pub fn item_attributes(
        &self,
        value: &str,
        id_override: Option<String>,
    ) -> NavigationMenuItemAttributes {
        self.def().item_attributes(value, id_override)
    }

    pub fn trigger_attributes(
        &self,
        value: &str,
        disabled: bool,
        id_override: Option<String>,
        content_id_override: Option<String>,
    ) -> NavigationMenuTriggerAttributes {
        self.def()
            .trigger_attributes(value, disabled, id_override, content_id_override)
    }

    pub fn trigger_attributes_with_pressed(
        &self,
        value: &str,
        disabled: bool,
        pressed: bool,
        id_override: Option<String>,
        controls_id_override: Option<String>,
    ) -> NavigationMenuTriggerAttributes {
        self.def().trigger_attributes_with_pressed(
            value,
            disabled,
            pressed,
            id_override,
            controls_id_override,
        )
    }

    pub fn icon_attributes(
        &self,
        value: &str,
        id_override: Option<String>,
    ) -> NavigationMenuIconAttributes {
        self.def().icon_attributes(value, id_override)
    }

    pub fn focus_proxy_attributes(&self, value: &str) -> NavigationMenuFocusProxyAttributes {
        self.def().focus_proxy_attributes(value)
    }

    pub fn aria_owns_attributes(
        &self,
        value: &str,
        content_id_override: Option<String>,
    ) -> NavigationMenuAriaOwnsAttributes {
        self.def().aria_owns_attributes(value, content_id_override)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn content_attributes(
        &self,
        value: &str,
        open: bool,
        motion: Option<NavigationMenuMotion>,
        inline_mode: bool,
        id_override: Option<String>,
        trigger_id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuContentAttributes {
        self.def().content_attributes(
            value,
            open,
            motion,
            inline_mode,
            id_override,
            trigger_id_override,
            user_style,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn content_attributes_with_transition(
        &self,
        value: &str,
        open: bool,
        mounted: bool,
        focus_inside: bool,
        transition_status: NavigationMenuTransitionStatus,
        activation_direction: Option<NavigationMenuActivationDirection>,
        motion: Option<NavigationMenuMotion>,
        inline_mode: bool,
        id_override: Option<String>,
        trigger_id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuContentAttributes {
        self.def().content_attributes_with_transition(
            value,
            open,
            mounted,
            focus_inside,
            transition_status,
            activation_direction,
            motion,
            inline_mode,
            id_override,
            trigger_id_override,
            user_style,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn positioner_attributes(
        &self,
        open: bool,
        mounted: bool,
        side: PlacementSide,
        align: PlacementAlign,
        anchor_hidden: bool,
        instant: bool,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuPositionerAttributes {
        self.def().positioner_attributes(
            open,
            mounted,
            side,
            align,
            anchor_hidden,
            instant,
            id_override,
            user_style,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn popup_attributes(
        &self,
        open: bool,
        transition_status: NavigationMenuTransitionStatus,
        reopened_from_exit: bool,
        side: PlacementSide,
        align: PlacementAlign,
        anchor_hidden: bool,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuPopupAttributes {
        self.def().popup_attributes(
            open,
            transition_status,
            reopened_from_exit,
            side,
            align,
            anchor_hidden,
            id_override,
            user_style,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn arrow_attributes(
        &self,
        open: bool,
        side: PlacementSide,
        align: PlacementAlign,
        uncentered: bool,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuArrowAttributes {
        self.def()
            .arrow_attributes(open, side, align, uncentered, id_override, user_style)
    }

    pub fn backdrop_attributes(
        &self,
        open: bool,
        mounted: bool,
        transition_status: NavigationMenuTransitionStatus,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuBackdropAttributes {
        self.def()
            .backdrop_attributes(open, mounted, transition_status, id_override, user_style)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn link_attributes(
        &self,
        key: &str,
        href: Option<String>,
        target: Option<String>,
        rel: Option<String>,
        active: bool,
        focused: bool,
        id_override: Option<String>,
    ) -> NavigationMenuLinkAttributes {
        self.def()
            .link_attributes(key, href, target, rel, active, focused, id_override)
    }

    pub fn indicator_attributes(
        &self,
        is_visible: bool,
        position: NavigationMenuIndicatorPosition,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuIndicatorAttributes {
        self.def()
            .indicator_attributes(is_visible, position, id_override, user_style)
    }

    pub fn viewport_attributes(
        &self,
        open: bool,
        size: Option<NavigationMenuViewportSize>,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuViewportAttributes {
        self.def()
            .viewport_attributes(open, size, id_override, user_style)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn use_navigation_menu_root_runtime(
    parent_ctx: Option<NavigationMenuContext>,
    scope: ScopeHandle,
    dom_id: String,
    value_state: ControllableSignal<String>,
    delay_duration: u64,
    close_delay: u64,
    skip_delay_duration: u64,
    dir: Direction,
    orientation: Orientation,
    activation_mode: NavigationMenuActivationMode,
    aria_label: Option<String>,
    on_value_change_event: Option<EventHandler<NavigationMenuChangeEventDetails>>,
    on_open_change_complete: Option<EventHandler<bool>>,
) -> NavigationMenuContext {
    let core = use_navigation_menu_root_runtime_with_host(
        parent_ctx.as_ref().map(|p| &p.core),
        scope,
        dom_id,
        value_state,
        delay_duration,
        close_delay,
        skip_delay_duration,
        dir,
        orientation,
        activation_mode,
        aria_label,
        on_value_change_event,
        on_open_change_complete,
        dom_host(),
        &DOM_NAVIGATION_MENU_HOST_ADAPTER,
    );
    let value = core.value;
    let triggers = core.triggers;
    DomNavigationMenuContext {
        core,
        value,
        triggers,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn use_navigation_menu_sub_runtime(
    parent: &NavigationMenuContext,
    scope: ScopeHandle,
    dom_id: String,
    value_state: ControllableSignal<String>,
    orientation: Orientation,
    activation_mode: Option<NavigationMenuActivationMode>,
    disable_toggle: bool,
    parent_root_dismiss: Option<Callback<()>>,
) -> NavigationMenuContext {
    let core = use_navigation_menu_sub_runtime_with_host(
        &parent.core,
        scope,
        dom_id,
        value_state,
        orientation,
        activation_mode,
        disable_toggle,
        parent_root_dismiss,
        dom_host(),
        &DOM_NAVIGATION_MENU_HOST_ADAPTER,
    );
    let value = core.value;
    let triggers = core.triggers;
    DomNavigationMenuContext {
        core,
        value,
        triggers,
    }
}

pub fn active_element_id() -> Option<String> {
    oxidase::dom::Document::current()
        .and_then(|doc| doc.active_element())
        .and_then(|el| el.id())
}

pub fn is_active_element_inside(container_id: &str) -> bool {
    monoxus_dom_foundation::foundation::browser::is_focus_within_element(container_id)
}

pub fn is_focus_on_body_or_inside(container_id: &str) -> bool {
    let Some(doc) = oxidase::dom::Document::current() else {
        return false;
    };
    if doc.is_focus_within(container_id) {
        return true;
    }
    match doc.active_element() {
        None => true,
        Some(el) => matches!(el.tag_name().as_deref(), Some("body" | "html")),
    }
}

pub fn is_navigation_menu_trigger_element(element_id: Option<&str>) -> bool {
    let Some(id) = element_id.filter(|s| !s.is_empty()) else {
        return false;
    };
    let Some(doc) = oxidase::dom::Document::current() else {
        return false;
    };
    let Some(el) = doc.element_by_id(id) else {
        return false;
    };
    el.has_attribute("data-navigation-menu-trigger")
        || el.has_attribute("data-monoxus-navigation-menu-trigger")
        || el.has_attribute("data-base-ui-navigation-menu-trigger")
        || el
            .closest(
                "[data-navigation-menu-trigger], [data-monoxus-navigation-menu-trigger], [data-base-ui-navigation-menu-trigger]",
            )
            .is_some()
}

pub fn is_ignored_arrow_element_by_id(element_id: &str) -> bool {
    let Some(doc) = oxidase::dom::Document::current() else {
        return false;
    };
    let Some(el) = doc.element_by_id(element_id) else {
        return false;
    };
    matches!(el.tag_name().as_deref(), Some("input" | "textarea"))
}

pub fn first_data_focused_id(container_id: &str) -> Option<String> {
    query_selector_all_by_id(container_id, "[data-focused]")
        .into_iter()
        .find_map(|el| el.id())
}

pub fn focus_content_candidates(content_id: &str, side: NavigationMenuFocusProxySide) {
    restore_tab_order(content_id);
    let mut candidates = get_tabbable_candidates(content_id);
    if side == NavigationMenuFocusProxySide::End {
        candidates.reverse();
    }
    let _ = focus_first_candidate_id(&candidates);
}

pub fn focus_element_reliable(target_id: &str) {
    foundation_focus_element_reliable(target_id, FocusOptions::new(true));
}

pub fn focus_first_candidate_id(candidates: &[String]) -> bool {
    if candidates.is_empty() {
        return false;
    }
    let Some(doc) = oxidase::dom::Document::current() else {
        if let Some(first) = candidates.first() {
            focus_element_by_id(first);
            return true;
        }
        return false;
    };
    let prev_active_id = doc.active_element().and_then(|el| el.id());
    for id in candidates {
        if prev_active_id.as_deref() == Some(id.as_str()) {
            return true;
        }
        if let Some(el) = doc.element_by_id(id) {
            let _ = el.focus_sync_with_options(FocusOptions::new(true));
            if el.has_focus()
                || doc.active_element().and_then(|a| a.id()).as_deref() == Some(id.as_str())
            {
                return true;
            }
        }
    }
    if let Some(first) = candidates.first()
        && doc.element_by_id(first).is_some()
    {
        focus_element_by_id(first);
        return true;
    }
    false
}

/// Momentarily removes `aria-hidden`, focuses the `FocusProxy` guard, and restores `aria-hidden`
/// on the next frame so screen readers do not warn about hidden focused nodes.
pub fn handle_proxy_focus(proxy_id: &str) {
    let Some(doc) = oxidase::dom::Document::current() else {
        focus_element_by_id(proxy_id);
        return;
    };
    let Some(el) = doc.element_by_id(proxy_id) else {
        return;
    };
    let prev_aria_hidden = el.get_attribute("aria-hidden");
    el.remove_attribute("aria-hidden");
    let _ = el.focus_sync_with_options(FocusOptions::new(true));
    let pid = proxy_id.to_string();
    spawn_root_task(async move {
        let _ = oxidase::frame::next_frame().await;
        if let Some(doc) = oxidase::dom::Document::current()
            && let Some(el) = doc.element_by_id(&pid)
        {
            match prev_aria_hidden {
                Some(val) => el.set_attribute("aria-hidden", &val),
                None => el.set_attribute("aria-hidden", "true"),
            }
        }
    });
}

/// Measures untransformed CSSOM `offset_rect()` dimensions for `Viewport` sizing.
pub fn measure_viewport_offset_size(content_id: &str) -> Option<NavigationMenuViewportSize> {
    let rect = get_element_offset_rect(content_id)?;
    Some(NavigationMenuViewportSize {
        width: rect.width() as f64,
        height: rect.height() as f64,
    })
}

/// Measures unconstrained natural border-box dimensions of `popup_id` by temporarily clearing
/// `--available-width`/`--available-height`/`--positioner-width`/`--positioner-height` on
/// `positioner_id` and `--popup-width`/`--popup-height` on `popup_id`, matching Base UI's
/// `clearFixedSizes(popup, positioner); getCssDimensions(popup)`.
pub fn measure_unconstrained_popup_size(
    popup_id: &str,
    positioner_id: Option<&str>,
    active_content_id: Option<&str>,
) -> Option<NavigationMenuPopupSize> {
    if let Some(doc) = oxidase::dom::Document::current() {
        let measured = if let Some(pos_id) = positioner_id {
            doc.measure_with_style_overrides(
                popup_id,
                &[
                    (
                        pos_id,
                        &[
                            ("--available-width", None),
                            ("--available-height", None),
                            ("--positioner-width", None),
                            ("--positioner-height", None),
                        ],
                    ),
                    (
                        popup_id,
                        &[("--popup-width", None), ("--popup-height", None)],
                    ),
                ],
            )
        } else {
            doc.measure_with_style_overrides(
                popup_id,
                &[(
                    popup_id,
                    &[
                        ("--available-width", None),
                        ("--available-height", None),
                        ("--popup-width", None),
                        ("--popup-height", None),
                    ],
                )],
            )
        };
        if let Some((w, h)) = measured {
            let sz = NavigationMenuPopupSize::new(w, h);
            if sz.is_positive() {
                return Some(sz);
            }
        }
    }
    measure_popup_or_content_offset_size(popup_id, active_content_id)
}

/// Imperatively writes `--positioner-width` / `--positioner-height` onto the positioner DOM element
/// so layout and Floating UI recalculations observe the target box immediately before the next paint.
fn write_positioner_size_vars_imperatively(
    positioner_id: Option<&str>,
    size: NavigationMenuPopupSize,
) {
    let Some(pos_id) = positioner_id else {
        return;
    };
    let Some(doc) = oxidase::dom::Document::current() else {
        return;
    };
    let Some(el) = doc.element_by_id(pos_id) else {
        return;
    };
    let _ = el.set_style_property("--positioner-width", &format!("{}px", size.width));
    let _ = el.set_style_property("--positioner-height", &format!("{}px", size.height));
}

/// Explicitly removes imperative `--positioner-*` / `--popup-*` inline CSS variables
/// on unmount so `Portal(keep_mounted: true)` never retains stale dimensions under `#5810`.
fn clear_popup_and_positioner_size_vars_imperatively(
    positioner_id: Option<&str>,
    popup_id: Option<&str>,
) {
    let Some(doc) = oxidase::dom::Document::current() else {
        return;
    };
    if let Some(pos_id) = positioner_id
        && let Some(el) = doc.element_by_id(pos_id)
    {
        let _ = el.remove_style_property("--positioner-width");
        let _ = el.remove_style_property("--positioner-height");
        let _ = el.remove_style_property("--popup-width");
        let _ = el.remove_style_property("--popup-height");
    }
    if let Some(pop_id) = popup_id
        && let Some(el) = doc.element_by_id(pop_id)
    {
        let _ = el.remove_style_property("--positioner-width");
        let _ = el.remove_style_property("--positioner-height");
        let _ = el.remove_style_property("--popup-width");
        let _ = el.remove_style_property("--popup-height");
    }
}

/// Measures untransformed CSSOM `offset_rect()` dimensions for `Popup` / `Positioner` sizing,
/// preferring positive active content dimensions when available and falling back to popup rect.
pub fn measure_popup_or_content_offset_size(
    popup_id: &str,
    active_content_id: Option<&str>,
) -> Option<NavigationMenuPopupSize> {
    if let Some(cid) = active_content_id
        && let Some(rect) = get_element_offset_rect(cid)
    {
        let sz = NavigationMenuPopupSize::new(rect.width() as f64, rect.height() as f64);
        if sz.is_positive() {
            return Some(sz);
        }
    }
    if let Some(rect) = get_element_offset_rect(popup_id) {
        let sz = NavigationMenuPopupSize::new(rect.width() as f64, rect.height() as f64);
        if sz.is_positive() {
            return Some(sz);
        }
    }
    None
}

/// Measures untransformed CSSOM `offset_rect()` position/size for `Indicator` alignment.
pub fn measure_indicator_offset_position(
    trigger_id: &str,
    orientation: Orientation,
) -> Option<NavigationMenuIndicatorPosition> {
    let rect = get_element_offset_rect(trigger_id)?;
    Some(match orientation {
        Orientation::Vertical => NavigationMenuIndicatorPosition {
            size: rect.height() as f64,
            offset: rect.y() as f64,
        },
        Orientation::Horizontal | Orientation::Both => NavigationMenuIndicatorPosition {
            size: rect.width() as f64,
            offset: rect.x() as f64,
        },
    })
}

/// Observes `element_id` resize events and invokes `on_measure` with Dioxus scope safety.
pub fn start_offset_resize_observer(
    element_id: &str,
    mut on_measure: impl FnMut() + 'static,
) -> WatcherGuard {
    start_resize_monitor(element_id, ResizeObserverBox::BorderBox, move |_| {
        on_measure();
    })
}
