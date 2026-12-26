//! Host-neutral NavigationMenu runtime, types, change event details, hover tree orchestration,
//! and reason mapping shared by DOM (`monoxus-dom-navigation`) and custom GPU hosts.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use dioxus::prelude::*;
use ui_sdk::foundation::overlay::floating::Rect;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use ui_sdk::navigation_menu::{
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
    relationships::NavigationMenuRelationships,
    state::{
        NavigationMenuDef, NavigationMenuFocusProxyDecision, NavigationMenuHoverAction,
        NavigationMenuHoverMachine, NavigationMenuPatientClickGuard,
        NavigationMenuPopupSizingState, NavigationMenuSubDef, NavigationMenuTimerCommand,
        compute_activation_direction, compute_motion_direction, is_item_hover_enabled,
        resolve_focus_proxy_decision, should_dismiss_on_focus_outside,
        should_restore_focus_on_close,
    },
};

pub use crate::foundation::shared::{
    Direction, EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent, Orientation,
    PointerDownOutsideEvent, PreventableEvent, ScopeHandle,
};
pub use ui_sdk::foundation::overlay::floating::{
    FloatingCollisionAvoidance, FloatingCollisionAvoidanceMode, FloatingFallbackAxisSide,
    FloatingPositionMethod, PlacementAlign, PlacementSide, StickyStrategy,
};
pub use ui_sdk::foundation::overlay::portal::PortalHost;
pub use ui_sdk::navigation_menu::types::{
    NAVIGATION_MENU_CLOSE_GRACE_MS, NAVIGATION_MENU_DEFAULT_CLOSE_DELAY_MS,
    NAVIGATION_MENU_DEFAULT_DELAY_MS, NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS,
    NAVIGATION_MENU_GEOMETRY_NAMESPACE, NAVIGATION_MENU_LINK_DEFAULT_CLOSE_ON_CLICK,
    NAVIGATION_MENU_PARTS, NAVIGATION_MENU_POINTER_CLICK_GUARD_MS,
    NavigationMenuActivationDirection, NavigationMenuActivationMode, NavigationMenuConfig,
    NavigationMenuFocusProxySide, NavigationMenuGeometryVars, NavigationMenuIndicatorPosition,
    NavigationMenuIndicatorState, NavigationMenuLinkSelectDetail, NavigationMenuLinkSelectEvent,
    NavigationMenuMotion, NavigationMenuOpenChangeReason, NavigationMenuOutsideBehavior,
    NavigationMenuPart, NavigationMenuPopupSize, NavigationMenuPopupSizeMode,
    NavigationMenuTransitionStatus, NavigationMenuTriggerPosition, NavigationMenuViewportSize,
    PATIENT_CLICK_THRESHOLD_MS,
};

use crate::foundation::{
    overlay::{
        branch::{OverlayBranchContext, use_overlay_branch_provider},
        dismiss::{
            DismissBehavior, DismissCallbacks, DismissEvent, OverlayDismissConfig,
            OverlayDismissLayerHandle, use_overlay_dismiss_layer_with_host,
        },
        grace::{
            CancellableDelay, GraceCorridorHandle, GuardSlot, use_cancellable_delay_with_host,
            use_grace_corridor_with_host, use_guard_slot,
        },
        hover::{OverlayHoverTreeContext, use_overlay_hover_tree_node},
        presence::{PresenceHandle, PresenceState, TransitionStatus, use_presence_with_host},
    },
    roving_focus::RovingFocusRuntime,
    state::{ChangeOutcome, ControllableSignal},
};
use crate::host::{FocusRequest, HostGuard, HostHandle};

/// Base UI-aligned change event payload for `NavigationMenuRoot`, exposing the 9 semantic
/// [`NavigationMenuOpenChangeReason`] variants alongside [`Self::cancel`],
/// [`Self::prevent_unmount_on_close`], and [`Self::allow_propagation`].
#[derive(Clone, Debug)]
pub struct NavigationMenuChangeEventDetails {
    value: String,
    reason: NavigationMenuOpenChangeReason,
    canceled: Rc<Cell<bool>>,
    unmount_prevented: Rc<Cell<bool>>,
    propagation_allowed: Rc<Cell<bool>>,
}

impl NavigationMenuChangeEventDetails {
    #[inline]
    pub fn new(value: impl Into<String>, reason: NavigationMenuOpenChangeReason) -> Self {
        Self {
            value: value.into(),
            reason,
            canceled: Rc::new(Cell::new(false)),
            unmount_prevented: Rc::new(Cell::new(false)),
            propagation_allowed: Rc::new(Cell::new(false)),
        }
    }

    #[inline]
    pub fn value(&self) -> &str {
        &self.value
    }

    #[inline]
    pub const fn reason(&self) -> NavigationMenuOpenChangeReason {
        self.reason
    }

    #[inline]
    pub fn cancel(&self) {
        self.canceled.set(true);
    }

    #[inline]
    pub fn is_canceled(&self) -> bool {
        self.canceled.get()
    }

    #[inline]
    pub fn prevent_unmount_on_close(&self) {
        self.unmount_prevented.set(true);
    }

    #[inline]
    pub fn is_unmount_prevented(&self) -> bool {
        self.unmount_prevented.get()
    }

    #[inline]
    pub fn allow_propagation(&self) {
        self.propagation_allowed.set(true);
    }

    #[inline]
    pub fn is_propagation_allowed(&self) -> bool {
        self.propagation_allowed.get()
    }
}

impl PartialEq for NavigationMenuChangeEventDetails {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
            && self.reason == other.reason
            && self.canceled.get() == other.canceled.get()
            && self.unmount_prevented.get() == other.unmount_prevented.get()
            && self.propagation_allowed.get() == other.propagation_allowed.get()
    }
}

impl Eq for NavigationMenuChangeEventDetails {}

/// Maps a [`NavigationMenuOpenChangeReason`] to a kernel [`ChangeContext`].
pub const fn navigation_menu_reason_to_change_context(
    reason: NavigationMenuOpenChangeReason,
) -> ChangeContext {
    match reason {
        NavigationMenuOpenChangeReason::TriggerPress => {
            ChangeContext::new(ChangeReason::Toggle, ChangeSource::Mouse)
        }
        NavigationMenuOpenChangeReason::TriggerHover => {
            ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse)
        }
        NavigationMenuOpenChangeReason::OutsidePress => {
            ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse)
        }
        NavigationMenuOpenChangeReason::ListNavigation => {
            ChangeContext::new(ChangeReason::Navigation, ChangeSource::Keyboard)
        }
        NavigationMenuOpenChangeReason::FocusOut => {
            ChangeContext::new(ChangeReason::FocusOut, ChangeSource::Programmatic)
        }
        NavigationMenuOpenChangeReason::EscapeKey => {
            ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard)
        }
        NavigationMenuOpenChangeReason::LinkPress => {
            ChangeContext::new(ChangeReason::Activation, ChangeSource::Mouse)
        }
        NavigationMenuOpenChangeReason::ImperativeAction => {
            ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic)
        }
        NavigationMenuOpenChangeReason::None => {
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Programmatic)
        }
    }
}

pub const fn map_transition_status(status: TransitionStatus) -> NavigationMenuTransitionStatus {
    match status {
        TransitionStatus::Starting => NavigationMenuTransitionStatus::Starting,
        TransitionStatus::Ending => NavigationMenuTransitionStatus::Ending,
        TransitionStatus::Idle | TransitionStatus::None => NavigationMenuTransitionStatus::Idle,
    }
}

/// Captures previous and current focus targets and ancestor paths for focus-outside and
/// focus-proxy routing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FocusTrackerState {
    pub prev_focused_id: Option<String>,
    pub prev_focused_path: Vec<String>,
    pub current_focused_id: Option<String>,
    pub current_focused_path: Vec<String>,
}

impl FocusTrackerState {
    pub fn record_focus_in(&mut self, target_id: Option<String>, path_ids: Vec<String>) {
        self.prev_focused_id = self.current_focused_id.take();
        self.prev_focused_path = std::mem::take(&mut self.current_focused_path);
        self.current_focused_id = target_id;
        self.current_focused_path = path_ids;
    }

    pub fn ensure_focused(&mut self, element_id: &str, ancestor_ids: &[String]) {
        if self.current_focused_id.as_deref() == Some(element_id) {
            return;
        }
        let mut path = Vec::with_capacity(1 + ancestor_ids.len());
        path.push(element_id.to_string());
        for id in ancestor_ids {
            if id != element_id {
                path.push(id.clone());
            }
        }
        self.record_focus_in(Some(element_id.to_string()), path);
    }

    pub fn prev_within_any(&self, ids: &[String]) -> bool {
        if let Some(ref prev_id) = self.prev_focused_id
            && ids.iter().any(|id| id == prev_id)
        {
            return true;
        }
        self.prev_focused_path
            .iter()
            .any(|pid| ids.iter().any(|id| id == pid))
    }

    pub fn current_within(&self, target_id: &str) -> bool {
        self.current_focused_id.as_deref() == Some(target_id)
            || self.current_focused_path.iter().any(|id| id == target_id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisteredTrigger {
    pub value: String,
    pub dom_id: String,
    pub open_on_hover: Option<bool>,
}

#[derive(Clone, PartialEq)]
pub struct ViewportContentData {
    pub value: String,
    pub content_id: String,
    pub trigger_id: String,
    pub focus_proxy_id: String,
    pub item_state: NavigationMenuItemContext,
    pub force_mount: bool,
    pub keep_mounted: bool,
    pub class: Option<String>,
    pub style: Option<String>,
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    pub on_focus_outside: Option<EventHandler<FocusOutsideEvent>>,
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    pub escape_keydown_behavior: NavigationMenuOutsideBehavior,
    pub interact_outside_behavior: NavigationMenuOutsideBehavior,
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[derive(Clone, PartialEq)]
pub struct IndicatorMountData {
    pub id: Option<String>,
    pub class: Option<String>,
    pub style: Option<String>,
    pub force_mount: bool,
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[derive(Clone, Default, PartialEq)]
pub struct ContentDismissConfig {
    pub value: String,
    pub content_id: String,
    pub trigger_id: String,
    pub item_state: Option<NavigationMenuItemContext>,
    pub escape_keydown_behavior: NavigationMenuOutsideBehavior,
    pub interact_outside_behavior: NavigationMenuOutsideBehavior,
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    pub on_focus_outside: Option<EventHandler<FocusOutsideEvent>>,
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
}

/// Marker context distinguishing whether a `NavigationMenuLink` is inside `NavigationMenuContent`
/// or directly inside `NavigationMenuList`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavigationMenuInContent(pub bool);

/// Marker context indicating a `NavigationMenuRoot` content dismiss handler for nested submenus.
#[derive(Clone, Copy, PartialEq)]
pub struct NavigationMenuRootDismissContext {
    pub on_dismiss: Callback<()>,
}

/// Host capability adapter implemented by DOM and GPU lanes for substrate-bound `NavigationMenu`
/// measurements, focus-capture monitoring, tab-order suppression, and CSS size-var writes.
pub trait NavigationMenuHostAdapter {
    fn element_offset_size(&self, _id: &str) -> Option<(f64, f64)> {
        None
    }

    fn measure_unconstrained_popup_size(
        &self,
        popup_id: &str,
        _positioner_id: Option<&str>,
        active_content_id: Option<&str>,
    ) -> Option<NavigationMenuPopupSize> {
        if let Some(cid) = active_content_id
            && let Some((w, h)) = self.element_offset_size(cid)
        {
            let sz = NavigationMenuPopupSize::new(w, h);
            if sz.is_positive() {
                return Some(sz);
            }
        }
        let (w, h) = self.element_offset_size(popup_id)?;
        let sz = NavigationMenuPopupSize::new(w, h);
        sz.is_positive().then_some(sz)
    }

    fn write_positioner_size_vars(
        &self,
        _positioner_id: Option<&str>,
        _size: NavigationMenuPopupSize,
    ) {
    }

    fn clear_popup_and_positioner_size_vars(
        &self,
        _positioner_id: Option<&str>,
        _popup_id: Option<&str>,
    ) {
    }

    fn is_focus_on_body_or_inside(&self, _id: &str) -> bool {
        false
    }

    fn is_navigation_menu_trigger_element(&self, _element_id: Option<&str>) -> bool {
        false
    }

    fn remove_from_tab_order(&self, _id: &str) {}

    fn focus_content_candidates(
        &self,
        _content_id: &str,
        _side: NavigationMenuFocusProxySide,
    ) -> bool {
        false
    }

    fn restore_trigger_focus(&self, host: HostHandle, trigger_id: &str, focus_visible: bool) {
        let req = if focus_visible {
            FocusRequest::keyboard().with_prevent_scroll(true)
        } else {
            FocusRequest::programmatic().with_prevent_scroll(true)
        };
        host.focus().focus_by_id(trigger_id, req);
    }

    fn schedule_size_frame(&self, _on_frame: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }

    fn start_auto_size_reset_watcher(
        &self,
        _popup_id: &str,
        _token_gen: u64,
        _on_finish: Rc<dyn Fn()>,
    ) -> Option<HostGuard> {
        None
    }

    fn start_focus_capture_monitor(
        &self,
        _tracker: Rc<RefCell<FocusTrackerState>>,
    ) -> Option<HostGuard> {
        None
    }

    fn did_focus_come_from_menu(
        &self,
        tracker: &Rc<RefCell<FocusTrackerState>>,
        menu_ids: &[String],
    ) -> bool {
        tracker
            .try_borrow()
            .is_ok_and(|ft| ft.prev_within_any(menu_ids))
    }

    fn previous_focus_for_proxy(
        &self,
        tracker: &Rc<RefCell<FocusTrackerState>>,
        content_ids: &[String],
    ) -> (Option<String>, bool) {
        tracker
            .try_borrow()
            .map(|ft| {
                (
                    ft.prev_focused_id.clone(),
                    ft.prev_within_any(content_ids),
                )
            })
            .unwrap_or((None, false))
    }

    fn normalize_orientation(&self, orientation: Orientation) -> Orientation {
        orientation
    }

    fn escape_prevented_bubbles(&self) -> bool {
        false
    }

    fn format_indicator_style(
        &self,
        _orientation: Orientation,
        _position: NavigationMenuIndicatorPosition,
        _user_style: Option<&str>,
    ) -> Option<String> {
        None
    }

    fn format_viewport_style(
        &self,
        _open: bool,
        _is_root_menu: bool,
        _size: Option<NavigationMenuViewportSize>,
        _user_style: Option<&str>,
    ) -> Option<String> {
        None
    }
}

/// No-op [`NavigationMenuHostAdapter`] for headless unit tests.
pub struct NoopNavigationMenuHostAdapter;

impl NavigationMenuHostAdapter for NoopNavigationMenuHostAdapter {}

pub static NOOP_NAVIGATION_MENU_HOST_ADAPTER: NoopNavigationMenuHostAdapter =
    NoopNavigationMenuHostAdapter;

#[derive(Clone, Copy)]
struct NavigationMenuAdapterContext {
    adapter: &'static dyn NavigationMenuHostAdapter,
}

/// Per-item runtime context shared among `Item`, `Trigger`, `Icon`, and `Content`.
#[derive(Clone, Copy, PartialEq)]
pub struct NavigationMenuItemContext {
    pub value: Signal<String>,
    pub open_on_hover: Signal<Option<bool>>,
    pub trigger_id: Signal<Option<String>>,
    pub content_id: Signal<Option<String>>,
    pub focus_proxy_id: Signal<String>,
    pub was_escape_close: Signal<bool>,
}

impl NavigationMenuItemContext {
    pub fn value_str(&self) -> String {
        self.value.read().clone()
    }

    pub fn open_on_hover_opt(&self) -> Option<bool> {
        *self.open_on_hover.read()
    }

    pub fn effective_trigger_id(&self, rels: &NavigationMenuRelationships) -> String {
        self.trigger_id
            .read()
            .clone()
            .unwrap_or_else(|| rels.trigger_id(&self.value.read()))
    }

    pub fn effective_content_id(&self, rels: &NavigationMenuRelationships) -> String {
        self.content_id
            .read()
            .clone()
            .unwrap_or_else(|| rels.content_id(&self.value.read()))
    }

    pub fn set_was_escape_close(&self, flag: bool) {
        let mut sig = self.was_escape_close;
        if sig.try_peek().is_ok_and(|cur| *cur != flag)
            && let Ok(mut w) = sig.try_write()
        {
            *w = flag;
        }
    }

    pub fn was_escape_close(&self) -> bool {
        self.was_escape_close
            .try_peek()
            .map(|v| *v)
            .unwrap_or(false)
    }

    pub fn on_entry_key_down(&self, rels: &NavigationMenuRelationships) {
        let content_id = self.effective_content_id(rels);
        if let Some(ctx) = try_consume_context::<NavigationMenuAdapterContext>() {
            let _ = ctx
                .adapter
                .focus_content_candidates(&content_id, NavigationMenuFocusProxySide::Start);
        }
    }

    pub fn on_focus_proxy_enter(
        &self,
        rels: &NavigationMenuRelationships,
        side: NavigationMenuFocusProxySide,
    ) {
        let content_id = self.effective_content_id(rels);
        if let Some(ctx) = try_consume_context::<NavigationMenuAdapterContext>() {
            let _ = ctx.adapter.focus_content_candidates(&content_id, side);
        }
    }

    pub fn on_root_content_close(&self, rels: &NavigationMenuRelationships) {
        let content_id = self.effective_content_id(rels);
        if let Some(ctx) = try_consume_context::<NavigationMenuAdapterContext>() {
            ctx.adapter.remove_from_tab_order(&content_id);
        }
    }

    pub fn on_content_focus_outside(&self, rels: &NavigationMenuRelationships) {
        let content_id = self.effective_content_id(rels);
        if let Some(ctx) = try_consume_context::<NavigationMenuAdapterContext>() {
            ctx.adapter.remove_from_tab_order(&content_id);
        }
    }
}

/// Shared host-neutral runtime for `NavigationMenuRoot` (top-level or nested) and
/// `NavigationMenuSub`.
#[derive(Clone)]
pub struct NavigationMenuContext {
    pub host: HostHandle,
    pub(crate) adapter: &'static dyn NavigationMenuHostAdapter,
    pub is_root_menu: bool,
    pub nested: bool,
    pub root_menu_id: Signal<String>,
    pub menu_dom_id: Signal<String>,
    pub relationships: NavigationMenuRelationships,
    pub value_state: ControllableSignal<String>,
    pub value: Signal<String>,
    pub previous_value: Signal<String>,
    pub tracked_value: Signal<String>,
    pub dir: Signal<Direction>,
    pub orientation: Signal<Orientation>,
    pub activation_mode: Signal<NavigationMenuActivationMode>,
    pub disable_toggle: Signal<bool>,
    pub aria_label: Signal<Option<String>>,
    pub delay: Signal<u64>,
    pub close_delay: Signal<u64>,
    pub hover_machine: Option<Signal<NavigationMenuHoverMachine>>,
    pub open_timer: CancellableDelay,
    pub close_timer: CancellableDelay,
    pub skip_delay_timer: CancellableDelay,
    pub alive: Rc<Cell<bool>>,
    pub focus_tracker: Rc<RefCell<FocusTrackerState>>,
    pub portal_id: Signal<Option<String>>,
    pub positioner_id: Signal<Option<String>>,
    pub popup_id: Signal<Option<String>>,
    pub viewport_id: Signal<Option<String>>,
    pub active_trigger_id: Signal<Option<String>>,
    pub prev_trigger_id: CopyValue<Option<String>>,
    pub active_content_id: Signal<Option<String>>,
    pub activation_direction: Signal<Option<NavigationMenuActivationDirection>>,
    pub viewport_inert: Signal<bool>,
    pub prevent_unmount_on_close: Signal<bool>,
    pub close_reason: CopyValue<Option<NavigationMenuOpenChangeReason>>,
    pub on_open_change_complete: CopyValue<Option<EventHandler<bool>>>,
    pub on_value_change_event: CopyValue<Option<EventHandler<NavigationMenuChangeEventDetails>>>,
    pub popup_presence: Option<PresenceHandle>,
    pub was_popup_exiting: CopyValue<bool>,
    pub sizing_state: Signal<NavigationMenuPopupSizingState>,
    pub size_frame_gen: CopyValue<u64>,
    pub size_frame_guard: GuardSlot,
    pub last_sized_key: CopyValue<Option<(String, String)>>,
    pub last_observed_popup_size: CopyValue<Option<NavigationMenuPopupSize>>,
    pub pending_open_trigger: CopyValue<Option<String>>,
    pub auto_size_reset_watcher: GuardSlot,
    pub grace_corridor: GraceCorridorHandle,
    pub patient_click: Signal<NavigationMenuPatientClickGuard>,
    pub patient_click_delay: CancellableDelay,
    pub click_promoted_open: CopyValue<bool>,
    pub before_outside_id: Signal<Option<String>>,
    pub after_outside_id: Signal<Option<String>>,
    pub before_inside_id: Signal<Option<String>>,
    pub after_inside_id: Signal<Option<String>>,
    pub viewport_contents: Signal<Vec<(String, ViewportContentData)>>,
    pub indicator_config: Signal<Option<IndicatorMountData>>,
    pub track_id: Signal<Option<String>>,
    pub triggers: Signal<Vec<RegisteredTrigger>>,
    pub contents: Signal<Vec<(String, String)>>,
    pub active_content_config: CopyValue<Option<ContentDismissConfig>>,
    pub branches: Signal<Vec<String>>,
    pub branch_ctx: Option<OverlayBranchContext>,
    pub roving: RovingFocusRuntime,
    pub dismiss_layer: Option<OverlayDismissLayerHandle>,
    pub focus_capture_monitor: Option<GuardSlot>,
    pub parent_root_dismiss: Option<Callback<()>>,
    pub parent_root_close_cascade: Option<Callback<NavigationMenuOpenChangeReason>>,
    pub parent_notify_content_resize: Option<Callback<()>>,
    pub parent_snapshot_popup_size: Option<Callback<()>>,
    pub pending_parent_resize_notify: CopyValue<bool>,
    pub hover_tree: Option<OverlayHoverTreeContext>,
}

impl PartialEq for NavigationMenuContext {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.alive, &other.alive)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn use_navigation_menu_root_runtime_with_host(
    parent_ctx: Option<&NavigationMenuContext>,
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
    host: HostHandle,
    adapter: &'static dyn NavigationMenuHostAdapter,
) -> NavigationMenuContext {
    use_context_provider(|| NavigationMenuAdapterContext { adapter });

    let nested = parent_ctx.is_some();
    let normalized_orientation = adapter.normalize_orientation(orientation);
    let value_signal = value_state.signal();
    let relationships = NavigationMenuRelationships::new(scope.clone());
    let initial_val = value_signal();
    let def = NavigationMenuDef::new(scope)
        .with_is_root_menu(!nested)
        .with_value(initial_val.clone())
        .with_orientation(normalized_orientation)
        .with_dir(dir)
        .with_activation_mode(activation_mode)
        .with_delay_duration_ms(delay_duration)
        .with_close_delay_ms(close_delay)
        .with_skip_delay_duration_ms(skip_delay_duration)
        .with_aria_label(aria_label.clone());

    let mut initial_machine =
        NavigationMenuHoverMachine::new(delay_duration, skip_delay_duration, close_delay);
    if !initial_val.is_empty() {
        let _ = initial_machine.dispatch(NavigationMenuHoverAction::ValueCommitted {
            next_value: initial_val.clone(),
        });
    }

    let roving = RovingFocusRuntime::new_with_host(
        def.list_roving_config(),
        None,
        relationships.list_id(),
        host,
    );
    let alive = use_hook(|| Rc::new(Cell::new(true)));
    let focus_tracker = use_hook(|| {
        parent_ctx
            .map(|p| Rc::clone(&p.focus_tracker))
            .unwrap_or_else(|| Rc::new(RefCell::new(FocusTrackerState::default())))
    });
    let root_menu_id = use_signal(|| {
        parent_ctx
            .map(|p| p.root_menu_id.peek().clone())
            .unwrap_or_else(|| dom_id.clone())
    });
    let menu_dom_id = use_signal(|| dom_id.clone());
    let previous_value = use_signal(String::new);
    let tracked_value = use_signal(|| initial_val);
    let dir_sig = use_signal(|| def.dir());
    let orientation_sig = use_signal(|| def.orientation());
    let activation_mode_sig = use_signal(|| def.activation_mode());
    let disable_toggle = use_signal(|| false);
    let aria_label_sig = use_signal(|| aria_label);
    let delay_sig = use_signal(|| delay_duration);
    let close_delay_sig = use_signal(|| close_delay);
    let hover_machine = Some(use_signal(|| initial_machine));
    let open_timer = use_cancellable_delay_with_host(host);
    let close_timer = use_cancellable_delay_with_host(host);
    let skip_delay_timer = use_cancellable_delay_with_host(host);
    let portal_id = use_signal(|| None::<String>);
    let positioner_id = use_signal(|| None::<String>);
    let popup_id = use_signal(|| None::<String>);
    let viewport_id = use_signal(|| None::<String>);
    let active_trigger_id = use_signal(|| None::<String>);
    let prev_trigger_id = use_hook(|| CopyValue::new(Option::<String>::None));
    let active_content_id = use_signal(|| None::<String>);
    let activation_direction = use_signal(|| None::<NavigationMenuActivationDirection>);
    let viewport_inert = use_signal(|| false);
    let prevent_unmount_on_close = use_signal(|| false);
    let close_reason = use_hook(|| CopyValue::new(Option::<NavigationMenuOpenChangeReason>::None));
    let mut on_open_change_complete_slot = use_hook(|| CopyValue::new(on_open_change_complete));
    let mut on_value_change_event_slot = use_hook(|| CopyValue::new(on_value_change_event));
    on_open_change_complete_slot.set(on_open_change_complete);
    on_value_change_event_slot.set(on_value_change_event);

    let sizing_state = use_signal(NavigationMenuPopupSizingState::new);
    let was_popup_exiting = use_hook(|| CopyValue::new(false));
    let size_frame_gen = use_hook(|| CopyValue::new(0_u64));
    let size_frame_guard = use_guard_slot();
    let last_sized_key = use_hook(|| CopyValue::new(Option::<(String, String)>::None));
    let last_observed_popup_size =
        use_hook(|| CopyValue::new(Option::<NavigationMenuPopupSize>::None));
    let pending_open_trigger = use_hook(|| CopyValue::new(Option::<String>::None));
    let auto_size_reset_watcher = use_guard_slot();
    let grace_corridor = use_grace_corridor_with_host(host);
    let patient_click = use_signal(NavigationMenuPatientClickGuard::new);
    let patient_click_delay = use_cancellable_delay_with_host(host);
    let click_promoted_open = use_hook(|| CopyValue::new(false));
    let before_outside_id = use_signal(|| None::<String>);
    let after_outside_id = use_signal(|| None::<String>);
    let before_inside_id = use_signal(|| None::<String>);
    let after_inside_id = use_signal(|| None::<String>);

    let viewport_contents = use_signal(Vec::new);
    let indicator_config = use_signal(|| None);
    let track_id = use_signal(|| None);
    let triggers = use_signal(Vec::<RegisteredTrigger>::new);
    let contents = use_signal(Vec::<(String, String)>::new);
    let active_content_config = use_hook(|| CopyValue::new(Option::<ContentDismissConfig>::None));
    let branches = use_signal(Vec::<String>::new);
    let root_branch = use_overlay_branch_provider();
    let focus_capture_monitor = use_guard_slot();
    let hover_tree = use_overlay_hover_tree_node(dom_id.clone());

    let parent_root_close_cascade = parent_ctx.map(|parent| {
        let p = parent.clone();
        Callback::new(move |reason: NavigationMenuOpenChangeReason| {
            let _ = p.set_value_with_reason(String::new(), reason);
        })
    });
    let parent_root_dismiss = parent_ctx.map(|parent| {
        let p = parent.clone();
        Callback::new(move |()| {
            p.dismiss_root_with_reason(NavigationMenuOpenChangeReason::LinkPress);
        })
    });
    let parent_notify_content_resize = parent_ctx.map(|parent| {
        let p = parent.clone();
        Callback::new(move |()| {
            if !p.is_alive() || !p.is_open() {
                return;
            }
            let _ = p.begin_popup_size_transition(None);
        })
    });
    let parent_snapshot_popup_size = parent_ctx.map(|parent| {
        let p = parent.clone();
        Callback::new(move |()| {
            p.snapshot_popup_size_for_nested_switch();
        })
    });
    let pending_parent_resize_notify = use_hook(|| CopyValue::new(false));

    // Top-level root owns the capture-phase FocusIn observer once on mount.
    {
        let tracker_for_capture = Rc::clone(&focus_tracker);
        use_hook(move || {
            if !nested
                && let Some(guard) = adapter.start_focus_capture_monitor(tracker_for_capture)
            {
                focus_capture_monitor.replace(guard);
            }
        });
    }

    let mut base_ctx = NavigationMenuContext {
        host,
        adapter,
        is_root_menu: !nested,
        nested,
        root_menu_id,
        menu_dom_id,
        relationships: relationships.clone(),
        value_state,
        value: value_signal,
        previous_value,
        tracked_value,
        dir: dir_sig,
        orientation: orientation_sig,
        activation_mode: activation_mode_sig,
        disable_toggle,
        aria_label: aria_label_sig,
        delay: delay_sig,
        close_delay: close_delay_sig,
        hover_machine,
        open_timer,
        close_timer,
        skip_delay_timer,
        alive: Rc::clone(&alive),
        focus_tracker: Rc::clone(&focus_tracker),
        portal_id,
        positioner_id,
        popup_id,
        viewport_id,
        active_trigger_id,
        prev_trigger_id,
        active_content_id,
        activation_direction,
        viewport_inert,
        prevent_unmount_on_close,
        close_reason,
        on_open_change_complete: on_open_change_complete_slot,
        on_value_change_event: on_value_change_event_slot,
        popup_presence: None,
        was_popup_exiting,
        sizing_state,
        size_frame_gen,
        size_frame_guard,
        last_sized_key,
        last_observed_popup_size,
        pending_open_trigger,
        auto_size_reset_watcher,
        grace_corridor,
        patient_click,
        patient_click_delay,
        click_promoted_open,
        before_outside_id,
        after_outside_id,
        before_inside_id,
        after_inside_id,
        viewport_contents,
        indicator_config,
        track_id,
        triggers,
        contents,
        active_content_config,
        branches,
        branch_ctx: Some(root_branch.clone()),
        roving,
        dismiss_layer: None,
        focus_capture_monitor: (!nested).then_some(focus_capture_monitor),
        parent_root_dismiss,
        parent_root_close_cascade,
        parent_notify_content_resize,
        parent_snapshot_popup_size,
        pending_parent_resize_notify,
        hover_tree: Some(hover_tree.clone()),
    };

    // Wire Wave 8F PopupTree hover callbacks onto OverlayHoverTreeContext using Dioxus `Callback`
    // so parent timers scheduled during child-close cascade bind to the parent's `ScopeId`, never
    // to a child scope that may unmount before the parent timer fires.
    {
        let ctx_cascade = base_ctx.clone();
        let ctx_enter = base_ctx.clone();
        let hover_tree_for_hook = hover_tree.clone();
        use_hook(move || {
            let on_cascade_cb = Callback::new(move |()| {
                if ctx_cascade.is_alive() {
                    ctx_cascade.on_content_leave(ctx_cascade.active_item_open_on_hover_opt());
                }
            });
            let on_enter_cb = Callback::new(move |()| {
                if ctx_enter.is_alive() {
                    ctx_enter.cancel_hover_close_timer();
                }
            });
            hover_tree_for_hook.set_callbacks(
                Some(Rc::new(move || on_cascade_cb.call(()))),
                Some(Rc::new(move || on_enter_cb.call(()))),
            );
        });
    }

    let is_open = !value_signal.read().is_empty();
    let prevent_unmount = *prevent_unmount_on_close.read();
    let presence_target_id = popup_id
        .read()
        .clone()
        .or_else(|| viewport_id.read().clone())
        .or_else(|| positioner_id.read().clone())
        .unwrap_or_else(|| relationships.popup_id().to_owned());

    let ctx_for_presence = base_ctx.clone();
    let on_popup_presence_complete = use_hook(move || {
        EventHandler::new(move |open: bool| {
            if !ctx_for_presence.is_alive() {
                return;
            }
            if !open {
                let reason = ctx_for_presence
                    .close_reason
                    .try_read()
                    .ok()
                    .and_then(|r| *r)
                    .unwrap_or(NavigationMenuOpenChangeReason::None);
                let mut reason_slot = ctx_for_presence.close_reason;
                let _ = reason_slot.try_write().map(|mut w| *w = None);

                if should_restore_focus_on_close(reason)
                    && let Some(tid) = ctx_for_presence
                        .prev_trigger_id
                        .try_read()
                        .ok()
                        .and_then(|g| g.clone())
                {
                    let popup_or_vp = ctx_for_presence
                        .popup_id
                        .try_peek()
                        .ok()
                        .and_then(|g| g.clone())
                        .or_else(|| {
                            ctx_for_presence
                                .viewport_id
                                .try_peek()
                                .ok()
                                .and_then(|g| g.clone())
                        });
                    if let Some(ref p_id) = popup_or_vp
                        && ctx_for_presence.adapter.is_focus_on_body_or_inside(p_id)
                    {
                        let focus_visible = matches!(
                            reason,
                            NavigationMenuOpenChangeReason::EscapeKey
                                | NavigationMenuOpenChangeReason::ListNavigation
                        );
                        ctx_for_presence.adapter.restore_trigger_focus(
                            ctx_for_presence.host,
                            &tid,
                            focus_visible,
                        );
                        let mut prev_trig = ctx_for_presence.prev_trigger_id;
                        let _ = prev_trig.try_write().map(|mut w| *w = None);
                    }
                }

                update_signal_if_changed(ctx_for_presence.activation_direction, None);
                update_signal_if_changed(ctx_for_presence.active_trigger_id, None);
                update_signal_if_changed(ctx_for_presence.prevent_unmount_on_close, false);
                ctx_for_presence.cancel_size_frame();
                ctx_for_presence.auto_size_reset_watcher.clear();
                let mut key_slot = ctx_for_presence.last_sized_key;
                let _ = key_slot.try_write().map(|mut w| *w = None);
                let mut obs_slot = ctx_for_presence.last_observed_popup_size;
                let _ = obs_slot.try_write().map(|mut w| *w = None);
                let mut pending_slot = ctx_for_presence.pending_open_trigger;
                let _ = pending_slot.try_write().map(|mut w| *w = None);
                let mut sizing = ctx_for_presence.sizing_state;
                if let Ok(mut s) = sizing.try_write() {
                    s.on_unmount();
                }
                let pos_id = ctx_for_presence
                    .positioner_id
                    .try_peek()
                    .ok()
                    .and_then(|g| g.clone());
                let pop_id = ctx_for_presence
                    .popup_id
                    .try_peek()
                    .ok()
                    .and_then(|g| g.clone());
                ctx_for_presence
                    .adapter
                    .clear_popup_and_positioner_size_vars(pos_id.as_deref(), pop_id.as_deref());
                let mut exiting_slot = ctx_for_presence.was_popup_exiting;
                let _ = exiting_slot.try_write().map(|mut w| *w = false);
                ctx_for_presence.grace_corridor.clear();
                ctx_for_presence.patient_click_delay.cancel();
                let mut pc = ctx_for_presence.patient_click;
                if let Ok(mut g) = pc.try_write() {
                    g.on_close();
                }
                let mut promoted = ctx_for_presence.click_promoted_open;
                let _ = promoted.try_write().map(|mut w| *w = false);
            }

            if let Some(cb) = ctx_for_presence
                .on_open_change_complete
                .try_read()
                .ok()
                .and_then(|s| *s)
            {
                cb.call(open);
            }
        })
    });

    let popup_presence = use_presence_with_host(
        host,
        is_open || prevent_unmount,
        &presence_target_id,
        true,
        Some(on_popup_presence_complete),
    );
    base_ctx.popup_presence = Some(popup_presence);

    let mut boundary_ids: Vec<String> = Vec::new();
    for t in triggers.read().iter() {
        if !t.dom_id.is_empty() && !boundary_ids.contains(&t.dom_id) {
            boundary_ids.push(t.dom_id.clone());
        }
    }
    for opt_id in [
        positioner_id.read().clone(),
        popup_id.read().clone(),
        viewport_id.read().clone(),
    ] {
        if let Some(id) = opt_id
            && !id.is_empty()
            && !boundary_ids.contains(&id)
        {
            boundary_ids.push(id);
        }
    }
    for (_, cid) in contents.read().iter() {
        if !cid.is_empty() && !boundary_ids.contains(cid) {
            boundary_ids.push(cid.clone());
        }
    }
    for b in branches.read().iter() {
        if !b.is_empty() && !boundary_ids.contains(b) {
            boundary_ids.push(b.clone());
        }
    }
    for b in root_branch.active_branches() {
        if !b.is_empty() && !boundary_ids.contains(&b) {
            boundary_ids.push(b);
        }
    }

    let dismiss_config = OverlayDismissConfig::new(dom_id.clone())
        .with_overlay_id(Some(dom_id))
        .with_boundaries(boundary_ids)
        .with_modal(false)
        .with_disable_outside_pointer_events(false)
        .with_escape_behavior(DismissBehavior::Close)
        .with_pointer_down_outside_behavior(DismissBehavior::Close)
        .with_focus_outside_behavior(DismissBehavior::Close)
        .with_escape_prevented_bubbles(adapter.escape_prevented_bubbles());

    let ctx_for_callbacks = base_ctx.clone();
    let dismiss_callbacks = use_hook(move || {
        let ctx_esc = ctx_for_callbacks.clone();
        let on_escape_key_down = EventHandler::new(move |evt: EscapeKeyDownEvent| {
            if !ctx_esc.is_alive()
                || ctx_esc
                    .value
                    .try_peek()
                    .map(|v| v.is_empty())
                    .unwrap_or(true)
            {
                evt.prevent_default();
                return;
            }
            let cfg = ctx_esc
                .active_content_config
                .try_read()
                .ok()
                .and_then(|c| c.clone())
                .unwrap_or_default();
            if let Some(handler) = cfg.on_escape_key_down {
                handler.call(evt.clone());
            }
            if !cfg.escape_keydown_behavior.should_close() {
                evt.prevent_default();
            }
        });

        let ctx_ptr = ctx_for_callbacks.clone();
        let on_pointer_down_outside = EventHandler::new(move |evt: PointerDownOutsideEvent| {
            if !ctx_ptr.is_alive()
                || ctx_ptr
                    .value
                    .try_peek()
                    .map(|v| v.is_empty())
                    .unwrap_or(true)
            {
                evt.prevent_default();
                return;
            }
            if ctx_ptr
                .adapter
                .is_navigation_menu_trigger_element(evt.detail().as_deref())
            {
                evt.prevent_default();
                return;
            }
            let cfg = ctx_ptr
                .active_content_config
                .try_read()
                .ok()
                .and_then(|c| c.clone())
                .unwrap_or_default();
            if let Some(handler) = cfg.on_pointer_down_outside {
                handler.call(evt.clone());
            }
            if let Some(handler) = cfg.on_interact_outside {
                handler.call(evt.clone());
            }
            if !cfg.interact_outside_behavior.should_close() {
                evt.prevent_default();
            }
        });

        let ctx_focus = ctx_for_callbacks.clone();
        let on_focus_outside = EventHandler::new(move |evt: FocusOutsideEvent| {
            if !ctx_focus.is_alive()
                || ctx_focus
                    .value
                    .try_peek()
                    .map(|v| v.is_empty())
                    .unwrap_or(true)
            {
                evt.prevent_default();
                return;
            }
            let cfg = ctx_focus
                .active_content_config
                .try_read()
                .ok()
                .and_then(|c| c.clone())
                .unwrap_or_default();

            let menu_ids = ctx_focus.collect_menu_boundary_ids();
            let focus_came_from_menu = ctx_focus
                .adapter
                .did_focus_come_from_menu(&ctx_focus.focus_tracker, &menu_ids);

            if !cfg.content_id.is_empty() {
                ctx_focus.adapter.remove_from_tab_order(&cfg.content_id);
            }

            if !should_dismiss_on_focus_outside(false, focus_came_from_menu) {
                evt.prevent_default();
                return;
            }

            if let Some(handler) = cfg.on_focus_outside {
                handler.call(evt.clone());
            }
            if let Some(handler) = cfg.on_interact_outside {
                handler.call(evt.clone());
            }
            if !cfg.interact_outside_behavior.should_close() {
                evt.prevent_default();
            }
        });

        DismissCallbacks {
            on_escape_key_down: Some(on_escape_key_down),
            on_pointer_down_outside: Some(on_pointer_down_outside),
            on_focus_outside: Some(on_focus_outside),
            on_interact_outside: None,
            on_dismiss: None,
        }
    });

    let ctx_dismiss = base_ctx.clone();
    let on_dismiss_details = use_hook(|| {
        EventHandler::new(
            move |(event, change_evt): (DismissEvent, ChangeEvent<bool>)| {
                if !ctx_dismiss.is_alive()
                    || ctx_dismiss
                        .value
                        .try_peek()
                        .map(|v| v.is_empty())
                        .unwrap_or(true)
                {
                    return;
                }
                let cfg = ctx_dismiss
                    .active_content_config
                    .try_read()
                    .ok()
                    .and_then(|c| c.clone())
                    .unwrap_or_default();
                let reason = match event {
                    DismissEvent::Escape => NavigationMenuOpenChangeReason::EscapeKey,
                    DismissEvent::PointerDownOutside => {
                        NavigationMenuOpenChangeReason::OutsidePress
                    }
                    DismissEvent::FocusOutside => NavigationMenuOpenChangeReason::FocusOut,
                };
                let str_evt = ChangeEvent::new(String::new(), change_evt.to_context());
                let target_trigger = if !cfg.trigger_id.is_empty() {
                    Some(cfg.trigger_id.clone())
                } else {
                    ctx_dismiss
                        .prev_trigger_id
                        .try_read()
                        .ok()
                        .and_then(|g| g.clone())
                };
                let was_on_trigger = matches!(event, DismissEvent::Escape)
                    && target_trigger.as_deref().is_some_and(|tid| {
                        ctx_dismiss
                            .focus_tracker
                            .try_borrow()
                            .is_ok_and(|ft| ft.current_within(tid))
                            || ctx_dismiss.host.focus().is_focus_within(tid)
                    });
                let was_inside_content = matches!(event, DismissEvent::Escape)
                    && ((!cfg.content_id.is_empty()
                        && (ctx_dismiss
                            .focus_tracker
                            .try_borrow()
                            .is_ok_and(|ft| ft.current_within(&cfg.content_id))
                            || ctx_dismiss.host.focus().is_focus_within(&cfg.content_id)))
                        || ctx_dismiss
                            .popup_id
                            .try_peek()
                            .ok()
                            .and_then(|g| g.clone())
                            .is_some_and(|pid| ctx_dismiss.host.focus().is_focus_within(&pid)));
                let outcome =
                    ctx_dismiss.set_value_with_reason_and_event(String::new(), reason, &str_evt);
                if str_evt.is_canceled() {
                    change_evt.cancel();
                }
                if str_evt.is_propagation_allowed() {
                    change_evt.allow_propagation();
                }
                if !outcome.is_accepted() {
                    return;
                }
                match event {
                    DismissEvent::Escape => {
                        if let Some(ref item_state) = cfg.item_state {
                            item_state.set_was_escape_close(true);
                        }
                        if !cfg.content_id.is_empty() {
                            ctx_dismiss.adapter.remove_from_tab_order(&cfg.content_id);
                        }
                        if (was_inside_content || was_on_trigger)
                            && should_restore_focus_on_close(reason)
                            && let Some(tid) = target_trigger
                        {
                            ctx_dismiss.adapter.restore_trigger_focus(
                                ctx_dismiss.host,
                                &tid,
                                true,
                            );
                        }
                    }
                    DismissEvent::PointerDownOutside => {
                        if !cfg.content_id.is_empty() {
                            ctx_dismiss.adapter.remove_from_tab_order(&cfg.content_id);
                        }
                    }
                    DismissEvent::FocusOutside => {}
                }
            },
        )
    });

    let is_inline_nested = nested && positioner_id.read().is_none() && portal_id.read().is_none();
    let dismiss_layer = use_overlay_dismiss_layer_with_host(
        host,
        is_open && !is_inline_nested,
        dismiss_config,
        dismiss_callbacks,
        Some(on_dismiss_details),
    );
    base_ctx.dismiss_layer = Some(dismiss_layer);

    if is_open && !is_inline_nested {
        let ctx_branch = base_ctx.clone();
        root_branch.set_on_change(Some(Rc::new(move |extra: &[String]| {
            ctx_branch.sync_dismiss_layer_boundaries_with_extra(extra);
        })));
    } else {
        root_branch.set_on_change(None);
    }

    // When a nested inline root switches active value (`prev != next`, both non-empty),
    // notify the enclosing root once after the new nested content commits so the outer
    // Popup/Positioner smoothly morphs dimensions without a `ResizeObserver` feedback loop.
    let active_value = base_ctx.current_value();
    let ctx_for_nested_resize = base_ctx.clone();
    use_effect(use_reactive(&active_value, move |val| {
        if val.is_empty() {
            return;
        }
        let should_notify = ctx_for_nested_resize
            .pending_parent_resize_notify
            .try_read()
            .is_ok_and(|flag| *flag);
        if should_notify {
            let mut flag_slot = ctx_for_nested_resize.pending_parent_resize_notify;
            let _ = flag_slot.try_write().map(|mut w| *w = false);
            if ctx_for_nested_resize.is_inline_nested_peek()
                && let Some(ref notify) = ctx_for_nested_resize.parent_notify_content_resize
            {
                notify.call(());
            }
        }
    }));

    let cleanup_ctx = base_ctx.clone();
    let cleanup_alive = Rc::clone(&alive);
    let cleanup_branch = root_branch;
    use_drop(move || {
        cleanup_alive.set(false);
        cleanup_branch.set_on_change(None);
        cleanup_ctx.cancel_size_frame();
        cleanup_ctx.auto_size_reset_watcher.clear();
        cleanup_ctx.grace_corridor.clear();
        cleanup_ctx.patient_click_delay.cancel();
        cleanup_ctx.open_timer.cancel();
        cleanup_ctx.close_timer.cancel();
        cleanup_ctx.skip_delay_timer.cancel();
        if let Some(mut hm) = cleanup_ctx.hover_machine
            && let Ok(mut m) = hm.try_write()
        {
            let _ = m.cancel_all_timers();
        }
        if let Some(slot) = cleanup_ctx.focus_capture_monitor {
            slot.clear();
        }
    });

    base_ctx
}

#[allow(clippy::too_many_arguments)]
pub fn use_navigation_menu_sub_runtime_with_host(
    parent: &NavigationMenuContext,
    scope: ScopeHandle,
    dom_id: String,
    value_state: ControllableSignal<String>,
    orientation: Orientation,
    activation_mode: Option<NavigationMenuActivationMode>,
    disable_toggle: bool,
    parent_root_dismiss: Option<Callback<()>>,
    host: HostHandle,
    adapter: &'static dyn NavigationMenuHostAdapter,
) -> NavigationMenuContext {
    use_context_provider(|| NavigationMenuAdapterContext { adapter });

    let normalized_orientation = adapter.normalize_orientation(orientation);
    let value_signal = value_state.signal();
    let relationships = NavigationMenuRelationships::new(scope.clone());
    let inherited_dir = (parent.dir)();
    let inherited_mode = (parent.activation_mode)();
    let def = NavigationMenuSubDef::new(scope, inherited_dir, inherited_mode)
        .with_orientation(normalized_orientation)
        .with_activation_mode(activation_mode)
        .with_disable_toggle(disable_toggle)
        .with_value(value_signal())
        .into_def();

    let roving = RovingFocusRuntime::new_with_host(
        def.list_roving_config(),
        None,
        relationships.list_id(),
        host,
    );
    let alive = use_hook(|| Rc::new(Cell::new(true)));
    let initial_val = value_signal();

    let parent_clone = parent.clone();
    let parent_root_close_cascade = Some(Callback::new(
        move |reason: NavigationMenuOpenChangeReason| {
            parent_clone.dismiss_root_with_reason(reason);
        },
    ));

    let ctx = NavigationMenuContext {
        host,
        adapter,
        is_root_menu: false,
        nested: true,
        root_menu_id: parent.root_menu_id,
        menu_dom_id: use_signal(|| dom_id),
        relationships,
        value_state,
        value: value_signal,
        previous_value: use_signal(String::new),
        tracked_value: use_signal(|| initial_val),
        dir: use_signal(|| def.dir()),
        orientation: use_signal(|| def.orientation()),
        activation_mode: use_signal(|| def.activation_mode()),
        disable_toggle: use_signal(|| def.disable_toggle()),
        aria_label: use_signal(|| None),
        delay: parent.delay,
        close_delay: parent.close_delay,
        hover_machine: None,
        open_timer: use_cancellable_delay_with_host(host),
        close_timer: use_cancellable_delay_with_host(host),
        skip_delay_timer: use_cancellable_delay_with_host(host),
        alive: Rc::clone(&alive),
        focus_tracker: Rc::clone(&parent.focus_tracker),
        portal_id: use_signal(|| None),
        positioner_id: use_signal(|| None),
        popup_id: use_signal(|| None),
        viewport_id: use_signal(|| None),
        active_trigger_id: use_signal(|| None),
        prev_trigger_id: use_hook(|| CopyValue::new(None)),
        active_content_id: use_signal(|| None),
        activation_direction: use_signal(|| None),
        viewport_inert: use_signal(|| false),
        prevent_unmount_on_close: use_signal(|| false),
        close_reason: use_hook(|| CopyValue::new(None)),
        on_open_change_complete: use_hook(|| CopyValue::new(None)),
        on_value_change_event: use_hook(|| CopyValue::new(None)),
        popup_presence: None,
        was_popup_exiting: use_hook(|| CopyValue::new(false)),
        sizing_state: use_signal(NavigationMenuPopupSizingState::new),
        size_frame_gen: use_hook(|| CopyValue::new(0_u64)),
        size_frame_guard: use_guard_slot(),
        last_sized_key: use_hook(|| CopyValue::new(None)),
        last_observed_popup_size: use_hook(|| CopyValue::new(None)),
        pending_open_trigger: use_hook(|| CopyValue::new(None)),
        auto_size_reset_watcher: use_guard_slot(),
        grace_corridor: use_grace_corridor_with_host(host),
        patient_click: use_signal(NavigationMenuPatientClickGuard::new),
        patient_click_delay: use_cancellable_delay_with_host(host),
        click_promoted_open: use_hook(|| CopyValue::new(false)),
        before_outside_id: use_signal(|| None),
        after_outside_id: use_signal(|| None),
        before_inside_id: use_signal(|| None),
        after_inside_id: use_signal(|| None),
        viewport_contents: use_signal(Vec::new),
        indicator_config: use_signal(|| None),
        track_id: use_signal(|| None),
        triggers: use_signal(Vec::new),
        contents: use_signal(Vec::new),
        active_content_config: use_hook(|| CopyValue::new(None)),
        branches: use_signal(Vec::new),
        branch_ctx: parent.branch_ctx.clone(),
        roving,
        dismiss_layer: None,
        focus_capture_monitor: None,
        parent_root_dismiss,
        parent_root_close_cascade,
        parent_notify_content_resize: None,
        parent_snapshot_popup_size: None,
        pending_parent_resize_notify: use_hook(|| CopyValue::new(false)),
        hover_tree: None,
    };

    let cleanup_alive = Rc::clone(&alive);
    use_drop(move || {
        cleanup_alive.set(false);
    });

    ctx
}

impl NavigationMenuContext {
    pub fn is_alive(&self) -> bool {
        self.alive.get() && self.value.try_peek().is_ok()
    }

    pub fn current_value(&self) -> String {
        self.value.read().clone()
    }

    pub fn is_open(&self) -> bool {
        !self.value.read().is_empty()
    }

    pub fn is_popup_mounted(&self) -> bool {
        self.is_open()
            || *self.prevent_unmount_on_close.read()
            || self
                .popup_presence
                .is_some_and(|presence| presence.should_render())
    }

    pub fn popup_transition_status(&self) -> NavigationMenuTransitionStatus {
        let Some(p) = self.popup_presence else {
            return NavigationMenuTransitionStatus::Idle;
        };
        let status = map_transition_status(p.transition_status());
        if !self.is_open() && *self.prevent_unmount_on_close.read() {
            NavigationMenuTransitionStatus::Ending
        } else {
            status
        }
    }

    pub fn force_unmount(&self) {
        update_signal_if_changed(self.prevent_unmount_on_close, false);
        if let Some(p) = self.popup_presence {
            let _ = p.finish_active_exit();
        }
    }

    pub fn previous_value_str(&self) -> String {
        self.previous_value.read().clone()
    }

    pub fn current_dir(&self) -> Direction {
        *self.dir.read()
    }

    pub fn current_orientation(&self) -> Orientation {
        *self.orientation.read()
    }

    pub fn current_activation_mode(&self) -> NavigationMenuActivationMode {
        *self.activation_mode.read()
    }

    pub fn current_activation_direction(&self) -> Option<NavigationMenuActivationDirection> {
        if !self.is_open() {
            return None;
        }
        *self.activation_direction.read()
    }

    pub fn set_activation_direction(&self, dir: Option<NavigationMenuActivationDirection>) {
        update_signal_if_changed(self.activation_direction, dir);
    }

    pub fn has_viewport(&self) -> bool {
        self.viewport_id.read().is_some() || self.portal_id.read().is_some()
    }

    pub fn has_positioner(&self) -> bool {
        self.positioner_id.read().is_some()
    }

    pub fn has_portal(&self) -> bool {
        self.portal_id.read().is_some()
    }

    pub fn is_inline_nested(&self) -> bool {
        self.nested && !self.has_positioner() && !self.has_portal()
    }

    pub fn has_positioner_peek(&self) -> bool {
        self.positioner_id.try_peek().is_ok_and(|g| g.is_some())
    }

    pub fn has_portal_peek(&self) -> bool {
        self.portal_id.try_peek().is_ok_and(|g| g.is_some())
    }

    pub fn is_inline_nested_peek(&self) -> bool {
        self.nested && !self.has_positioner_peek() && !self.has_portal_peek()
    }

    pub fn viewport_id_peek(&self) -> Option<String> {
        self.viewport_id.try_peek().ok().and_then(|v| v.clone())
    }

    pub fn snapshot_popup_size_for_nested_switch(&self) {
        if !self.is_alive() || !self.is_open() {
            return;
        }
        let live_size = self
            .popup_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .and_then(|pid| self.adapter.element_offset_size(&pid))
            .map(|(w, h)| NavigationMenuPopupSize::new(w, h))
            .filter(|s| s.is_positive())
            .or_else(|| {
                self.last_observed_popup_size
                    .try_read()
                    .ok()
                    .and_then(|s| *s)
                    .filter(|s| s.is_positive())
            });
        if let Some(cur) = live_size {
            let mut obs_slot = self.last_observed_popup_size;
            let _ = obs_slot.try_write().map(|mut w| *w = Some(cur));
            let mut sizing = self.sizing_state;
            if let Ok(mut s) = sizing.try_write() {
                let pos_target = s.positioner_size().unwrap_or(cur);
                let _ = s.begin_open_or_switch(Some(cur), pos_target, false);
            }
        }
    }

    pub fn current_positioner_id(&self) -> Option<String> {
        self.positioner_id.read().clone()
    }

    pub fn current_popup_id(&self) -> Option<String> {
        self.popup_id.read().clone()
    }

    pub fn current_viewport_id(&self) -> Option<String> {
        self.viewport_id.read().clone()
    }

    pub fn current_active_trigger_id(&self) -> Option<String> {
        let current = self.current_value();
        if !current.is_empty()
            && let Some(tid) = self.trigger_id_for(&current)
        {
            return Some(tid);
        }
        self.active_trigger_id.read().clone()
    }

    pub fn root_dom_id(&self) -> String {
        self.root_menu_id.read().clone()
    }

    pub fn menu_id(&self) -> String {
        self.menu_dom_id.read().clone()
    }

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

    #[allow(clippy::too_many_arguments)]
    pub fn sync_root_props(
        &self,
        dom_id: &str,
        delay_duration: u64,
        close_delay: u64,
        skip_delay_duration: u64,
        dir: Direction,
        orientation: Orientation,
        activation_mode: NavigationMenuActivationMode,
        aria_label: Option<String>,
        on_value_change_event: Option<EventHandler<NavigationMenuChangeEventDetails>>,
        on_open_change_complete: Option<EventHandler<bool>>,
    ) {
        let normalized_orientation = self.adapter.normalize_orientation(orientation);
        if !self.nested {
            update_signal_if_changed(self.root_menu_id, dom_id.to_string());
        }
        update_signal_if_changed(self.menu_dom_id, dom_id.to_string());
        update_signal_if_changed(self.dir, dir);
        update_signal_if_changed(self.orientation, normalized_orientation);
        update_signal_if_changed(self.activation_mode, activation_mode);
        update_signal_if_changed(self.aria_label, aria_label);
        update_signal_if_changed(self.delay, delay_duration);
        update_signal_if_changed(self.close_delay, close_delay);

        let mut evt_slot = self.on_value_change_event;
        let _ = evt_slot.try_write().map(|mut w| *w = on_value_change_event);
        let mut complete_slot = self.on_open_change_complete;
        let _ = complete_slot
            .try_write()
            .map(|mut w| *w = on_open_change_complete);

        if let Some(mut hm) = self.hover_machine
            && let Ok(mut m) = hm.try_write()
        {
            m.update_durations(delay_duration, skip_delay_duration);
        }

        let current_val = self.value.try_peek().map(|v| v.clone()).unwrap_or_default();
        self.sync_external_value(current_val);
        let currently_exiting = self.popup_presence.is_some_and(|p| {
            p.state() == PresenceState::Suspended || p.transition_status().is_ending()
        });
        let mut exiting_slot = self.was_popup_exiting;
        let _ = exiting_slot.try_write().map(|mut w| *w = currently_exiting);
        self.roving.set_direction(dir);
        self.roving.set_orientation(normalized_orientation);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sync_sub_props(
        &self,
        dom_id: &str,
        dir: Direction,
        orientation: Orientation,
        activation_mode: NavigationMenuActivationMode,
        disable_toggle: bool,
    ) {
        let normalized_orientation = self.adapter.normalize_orientation(orientation);
        update_signal_if_changed(self.menu_dom_id, dom_id.to_string());
        update_signal_if_changed(self.dir, dir);
        update_signal_if_changed(self.orientation, normalized_orientation);
        update_signal_if_changed(self.activation_mode, activation_mode);
        update_signal_if_changed(self.disable_toggle, disable_toggle);

        let current_val = self.value.try_peek().map(|v| v.clone()).unwrap_or_default();
        self.sync_external_value(current_val);
        let currently_exiting = self.popup_presence.is_some_and(|p| {
            p.state() == PresenceState::Suspended || p.transition_status().is_ending()
        });
        let mut exiting_slot = self.was_popup_exiting;
        let _ = exiting_slot.try_write().map(|mut w| *w = currently_exiting);
        self.roving.set_direction(dir);
        self.roving.set_orientation(normalized_orientation);
    }

    fn handle_value_transition(&self, previous: String, next_value: String) {
        let mut prev_sig = self.previous_value;
        if let Ok(mut prev) = prev_sig.try_write() {
            *prev = previous.clone();
        }
        let mut tracked_sig = self.tracked_value;
        if let Ok(mut tr) = tracked_sig.try_write() {
            *tr = next_value.clone();
        }
        update_signal_if_changed(self.viewport_inert, false);

        let next_cid = if !next_value.is_empty() {
            self.content_id_for_peek(&next_value)
        } else {
            None
        };
        if next_cid.is_some() || next_value.is_empty() {
            update_signal_if_changed(self.active_content_id, next_cid);
        }

        if !previous.is_empty() && next_value.is_empty() {
            self.freeze_size_for_controlled_close();
            let mut key_slot = self.last_sized_key;
            let _ = key_slot.try_write().map(|mut w| *w = None);
            let mut pending_slot = self.pending_open_trigger;
            let _ = pending_slot.try_write().map(|mut w| *w = None);
            update_signal_if_changed(self.activation_direction, None);
            self.grace_corridor.clear();
            self.patient_click_delay.cancel();
            let mut pc = self.patient_click;
            if let Ok(mut g) = pc.try_write() {
                g.on_close();
            }
            let mut promoted = self.click_promoted_open;
            let _ = promoted.try_write().map(|mut w| *w = false);
            let is_hover_close = self
                .close_reason
                .try_read()
                .ok()
                .and_then(|r| *r)
                == Some(NavigationMenuOpenChangeReason::TriggerHover);
            if let Some(ref tree) = self.hover_tree {
                tree.notify_self_close(is_hover_close);
            }
        } else if !next_value.is_empty() {
            let mut pending_slot = self.pending_open_trigger;
            let _ = pending_slot.try_write().map(|mut w| *w = None);
            if previous.is_empty() {
                let counts_as_floating = !self.is_inline_nested_peek();
                if let Some(ref tree) = self.hover_tree {
                    tree.notify_self_open(counts_as_floating);
                    if counts_as_floating {
                        tree.notify_pointer_enter_self();
                    }
                }
                let was_exiting = self
                    .was_popup_exiting
                    .try_read()
                    .is_ok_and(|v| *v)
                    || self.popup_presence.is_some_and(|p| {
                        p.state() == PresenceState::Suspended || p.transition_status().is_ending()
                    });
                let mut sizing = self.sizing_state;
                if let Ok(mut s) = sizing.try_write() {
                    if was_exiting {
                        let cur = s.positioner_size().or_else(|| s.last_measured_size());
                        let fallback = cur.unwrap_or_default();
                        let _ = s.begin_open_or_switch(cur, fallback, true);
                    } else {
                        s.clear_reopened_from_exit();
                    }
                }
            } else {
                self.cancel_size_frame();
                self.auto_size_reset_watcher.clear();
                let live_size = self
                    .popup_id
                    .try_peek()
                    .ok()
                    .and_then(|g| g.clone())
                    .and_then(|pid| self.adapter.element_offset_size(&pid))
                    .map(|(w, h)| NavigationMenuPopupSize::new(w, h))
                    .filter(|s| s.is_positive())
                    .or_else(|| {
                        self.last_observed_popup_size
                            .try_read()
                            .ok()
                            .and_then(|s| *s)
                            .filter(|s| s.is_positive())
                    });
                let mut sizing = self.sizing_state;
                if let Ok(mut s) = sizing.try_write()
                    && let Some(cur) = live_size.or_else(|| s.last_measured_size())
                {
                    let pos_target = s.positioner_size().unwrap_or(cur);
                    let _ = s.begin_open_or_switch(Some(cur), pos_target, false);
                }
                if self.is_inline_nested_peek() && previous != next_value {
                    if let Some(ref snapshot) = self.parent_snapshot_popup_size {
                        snapshot.call(());
                    }
                    let mut flag_slot = self.pending_parent_resize_notify;
                    let _ = flag_slot.try_write().map(|mut w| *w = true);
                }
            }
            if let Some(tid) = self.trigger_id_for_peek(&next_value) {
                update_signal_if_changed(self.active_trigger_id, Some(tid.clone()));
                let mut prev_t = self.prev_trigger_id;
                let _ = prev_t.try_write().map(|mut w| *w = Some(tid));
            }
        }

        if let Some(mut hm) = self.hover_machine {
            let cmds = if let Ok(mut m) = hm.try_write() {
                m.dispatch(NavigationMenuHoverAction::ValueCommitted { next_value })
                    .commands
            } else {
                Vec::new()
            };
            self.run_timer_commands(cmds);
        }
    }

    fn sync_external_value(&self, current_val: String) {
        let tracked = self
            .tracked_value
            .try_peek()
            .map(|v| v.clone())
            .unwrap_or_default();
        if tracked == current_val {
            return;
        }
        self.handle_value_transition(tracked, current_val);
    }

    pub fn set_value(&self, next_value: String) {
        let _ = self.set_value_with_reason(next_value, NavigationMenuOpenChangeReason::None);
    }

    pub fn set_value_with_reason(
        &self,
        next_value: String,
        reason: NavigationMenuOpenChangeReason,
    ) -> ChangeOutcome {
        let ctx = navigation_menu_reason_to_change_context(reason);
        let event = ChangeEvent::new(next_value.clone(), ctx);
        self.set_value_with_reason_and_event(next_value, reason, &event)
    }

    pub fn set_value_with_context(
        &self,
        next_value: String,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let event = ChangeEvent::new(next_value.clone(), ctx);
        self.set_value_with_reason_and_event(
            next_value,
            NavigationMenuOpenChangeReason::ImperativeAction,
            &event,
        )
    }

    pub fn set_value_with_reason_and_event(
        &self,
        next_value: String,
        reason: NavigationMenuOpenChangeReason,
        event: &ChangeEvent<String>,
    ) -> ChangeOutcome {
        if !self.is_alive() {
            return ChangeOutcome::Unchanged;
        }
        let current = self.value.try_peek().map(|v| v.clone()).unwrap_or_default();
        if current == next_value {
            return ChangeOutcome::Unchanged;
        }

        if next_value.is_empty() {
            let mut slot = self.close_reason;
            let _ = slot.try_write().map(|mut w| *w = Some(reason));
        }

        let details = NavigationMenuChangeEventDetails::new(next_value.clone(), reason);
        if let Some(cb) = self
            .on_value_change_event
            .try_read()
            .ok()
            .and_then(|slot| *slot)
        {
            cb.call(details.clone());
        }
        if details.is_propagation_allowed() {
            event.allow_propagation();
        }
        if details.is_canceled() {
            event.cancel();
            return ChangeOutcome::Canceled(event.to_context());
        }

        let unmount_prevented = details.is_unmount_prevented();
        let outcome = self.value_state.set_with_event(next_value.clone(), event);
        if outcome.is_accepted() && next_value.is_empty() && !current.is_empty() {
            update_signal_if_changed(self.prevent_unmount_on_close, unmount_prevented);
        }
        if outcome.is_committed() {
            self.handle_value_transition(current, next_value.clone());
        }
        if self.nested
            && next_value.is_empty()
            && reason == NavigationMenuOpenChangeReason::LinkPress
            && outcome.is_accepted()
        {
            if let Some(ref cascade) = self.parent_root_close_cascade {
                cascade.call(reason);
            } else if let Some(ref parent_cb) = self.parent_root_dismiss {
                parent_cb.call(());
            }
        }
        outcome
    }

    pub fn update_activation_direction_for_trigger(&self, next_trigger_id: &str) {
        let prev_tid = self
            .prev_trigger_id
            .try_read()
            .ok()
            .and_then(|g| g.clone())
            .or_else(|| {
                self.active_trigger_id
                    .try_peek()
                    .ok()
                    .and_then(|g| g.clone())
            });
        let Some(prev_tid) = prev_tid else {
            return;
        };
        if prev_tid == next_trigger_id {
            return;
        }
        let pointer_host = self.host.overlay_pointer();
        let Some(prev_r) = pointer_host.element_rect(&prev_tid) else {
            return;
        };
        let Some(next_r) = pointer_host.element_rect(next_trigger_id) else {
            return;
        };
        let orientation = self
            .orientation
            .try_peek()
            .map(|o| *o)
            .unwrap_or(Orientation::Horizontal);
        let prev_rect = Rect::new(
            prev_r.x as f32,
            prev_r.y as f32,
            prev_r.width as f32,
            prev_r.height as f32,
        );
        let next_rect = Rect::new(
            next_r.x as f32,
            next_r.y as f32,
            next_r.width as f32,
            next_r.height as f32,
        );
        if let Some(dir) = compute_activation_direction(orientation, prev_rect, next_rect) {
            self.set_activation_direction(Some(dir));
        }
    }

    pub fn arm_patient_click_on_hover_open(&self) {
        let now = self.host.clock().now_ms().unwrap_or(0);
        let mut pc = self.patient_click;
        if let Ok(mut g) = pc.try_write() {
            g.on_hover_open(now);
        }
        let alive = Rc::clone(&self.alive);
        self.patient_click_delay
            .schedule(PATIENT_CLICK_THRESHOLD_MS, move || {
                if !alive.get() {
                    return;
                }
                let mut pc_slot = pc;
                if let Ok(mut g) = pc_slot.try_write() {
                    g.on_threshold_elapsed();
                }
            });
    }

    pub fn should_close_on_trigger_click(&self, is_active_item: bool) -> bool {
        let now = self.host.clock().now_ms().unwrap_or(0);
        self.patient_click
            .try_peek()
            .map(|g| g.should_close_on_trigger_click(is_active_item, now))
            .unwrap_or(is_active_item)
    }

    pub fn is_click_promoted_open(&self) -> bool {
        self.click_promoted_open.try_read().is_ok_and(|g| *g)
    }

    pub fn is_click_promoted(&self) -> bool {
        self.is_click_promoted_open()
    }

    pub fn clear_click_promoted(&self) {
        let mut slot = self.click_promoted_open;
        let _ = slot.try_write().map(|mut w| *w = false);
    }

    pub fn promote_hover_open_to_click(&self) {
        let mut promoted = self.click_promoted_open;
        let _ = promoted.try_write().map(|mut w| *w = true);
        self.grace_corridor.clear();
        self.patient_click_delay.cancel();
        let mut pc = self.patient_click;
        if let Ok(mut g) = pc.try_write() {
            g.on_threshold_elapsed();
        }
        let mut pending_slot = self.pending_open_trigger;
        let _ = pending_slot.try_write().map(|mut w| *w = None);
        self.cancel_all_hover_timers();
    }

    pub fn promote_to_click_open(&self) {
        self.promote_hover_open_to_click();
    }

    fn cancel_all_hover_timers(&self) {
        if let Some(mut hm) = self.hover_machine
            && let Ok(mut m) = hm.try_write()
        {
            let _ = m.cancel_all_timers();
        }
        self.open_timer.cancel();
        self.close_timer.cancel();
        self.skip_delay_timer.cancel();
    }

    pub fn cancel_size_frame(&self) {
        let mut gen_slot = self.size_frame_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        self.size_frame_guard.clear();
    }

    pub fn freeze_size_for_controlled_close(&self) {
        self.cancel_size_frame();
        self.auto_size_reset_watcher.clear();
        let mut sizing = self.sizing_state;
        if let Ok(mut s) = sizing.try_write() {
            let _ = s.freeze_for_controlled_close();
        }
    }

    /// Returns `true` when an open-delay timer is currently armed for `item_value`.
    pub fn is_open_timer_pending_for(&self, item_value: &str) -> bool {
        self.pending_open_trigger
            .try_read()
            .is_ok_and(|cur| cur.as_deref() == Some(item_value))
    }

    /// Returns the registered content DOM ID for `value` without reactive subscription.
    pub fn content_id_for_peek(&self, value: &str) -> Option<String> {
        self.contents
            .try_peek()
            .ok()
            .and_then(|list| {
                list.iter()
                    .find(|(v, _)| v == value)
                    .map(|(_, cid)| cid.clone())
            })
            .or_else(|| {
                self.viewport_contents
                    .try_peek()
                    .ok()
                    .and_then(|list| {
                        list.iter()
                            .find(|(v, _)| v == value)
                            .map(|(_, data)| data.content_id.clone())
                    })
            })
    }

    /// Single-owner sizing gate shared by `NavigationMenuPopup` and `NavigationMenuViewport`
    /// (`RC-4.3`).
    pub fn try_begin_popup_size_transition_for_key(&self, value: &str, content_id: &str) -> bool {
        if value.is_empty() || content_id.is_empty() {
            return false;
        }
        if !self.value.try_peek().is_ok_and(|v| v.as_str() == value) {
            return false;
        }
        if self.content_id_for_peek(value).as_deref() != Some(content_id) {
            return false;
        }
        let key = (value.to_string(), content_id.to_string());
        if self
            .last_sized_key
            .try_read()
            .is_ok_and(|cur| cur.as_ref() == Some(&key))
        {
            return false;
        }
        if !self.begin_popup_size_transition(None) {
            return false;
        }
        let mut key_slot = self.last_sized_key;
        let _ = key_slot.try_write().map(|mut w| *w = Some(key));
        true
    }

    /// Two-frame unconstrained sizing transition for `NavigationMenuPopup` &
    /// `NavigationMenuPositioner` (with synchronous fallback when `schedule_size_frame` returns
    /// `None`).
    pub fn begin_popup_size_transition(
        &self,
        current_size_override: Option<NavigationMenuPopupSize>,
    ) -> bool {
        let popup_id = self.popup_id.try_peek().ok().and_then(|g| g.clone());
        let Some(popup_id) = popup_id else {
            return false;
        };
        let positioner_id = self.positioner_id.try_peek().ok().and_then(|g| g.clone());
        let active_cid = self
            .active_content_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone());

        self.cancel_size_frame();
        self.auto_size_reset_watcher.clear();

        let (has_previous_size, fixed_snapshot, last_measured, was_exiting) = self
            .sizing_state
            .try_peek()
            .map(|s| {
                (
                    s.positioner_size().is_some() || s.last_measured_size().is_some(),
                    s.popup_size().fixed().filter(|sz| sz.is_positive()),
                    s.last_measured_size(),
                    s.reopened_from_exit(),
                )
            })
            .unwrap_or((false, None, None, false));

        let prev_size = current_size_override.or_else(|| {
            if has_previous_size {
                fixed_snapshot
                    .or_else(|| {
                        self.last_observed_popup_size
                            .try_read()
                            .ok()
                            .and_then(|s| *s)
                            .filter(|s| s.is_positive())
                    })
                    .or_else(|| {
                        self.adapter
                            .element_offset_size(&popup_id)
                            .map(|(w, h)| NavigationMenuPopupSize::new(w, h))
                            .filter(|s| s.is_positive())
                    })
                    .or(last_measured)
            } else {
                None
            }
        });

        let measured = self
            .adapter
            .measure_unconstrained_popup_size(
                &popup_id,
                positioner_id.as_deref(),
                active_cid.as_deref(),
            )
            .or(prev_size)
            .unwrap_or_default();

        if !measured.is_positive() {
            return false;
        }

        let token_gen = {
            let mut sizing = self.sizing_state;
            let Ok(mut s) = sizing.try_write() else {
                return false;
            };
            s.begin_open_or_switch(prev_size, measured, was_exiting)
        };

        self.adapter
            .write_positioner_size_vars(positioner_id.as_deref(), measured);

        let mut frame_gen_slot = self.size_frame_gen;
        let expected_frame_gen = frame_gen_slot
            .try_write()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);

        let ctx = self.clone();
        let pop_id_for_frame = popup_id.clone();
        let runtime = dioxus::core::Runtime::try_current();
        let commit_and_schedule_auto: Rc<dyn Fn()> = Rc::new(move || {
            let _rt_guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            if !ctx.is_alive() {
                return;
            }
            if ctx
                .size_frame_gen
                .try_read()
                .is_ok_and(|g| *g != expected_frame_gen)
            {
                return;
            }
            let committed = {
                let mut sizing = ctx.sizing_state;
                sizing
                    .try_write()
                    .is_ok_and(|mut s| s.commit_target_size(measured, token_gen))
            };
            if !committed {
                return;
            }

            let ctx_next = ctx.clone();
            let pid_next = pop_id_for_frame.clone();
            let runtime_next = dioxus::core::Runtime::try_current();
            let arm_monitor: Rc<dyn Fn()> = Rc::new(move || {
                let _rt_guard = runtime_next
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                if !ctx_next.is_alive() {
                    return;
                }
                if ctx_next
                    .size_frame_gen
                    .try_read()
                    .is_ok_and(|g| *g != expected_frame_gen)
                {
                    return;
                }
                let ctx_auto = ctx_next.clone();
                let pid_auto = pid_next.clone();
                ctx_next.auto_size_reset_watcher.arm_with(move |watch_gen| {
                    let ctx_finish = ctx_auto.clone();
                    ctx_auto.adapter.start_auto_size_reset_watcher(
                        &pid_auto,
                        token_gen,
                        Rc::new(move || {
                            if !ctx_finish.is_alive()
                                || ctx_finish.auto_size_reset_watcher.generation() != watch_gen
                            {
                                return;
                            }
                            let mut sizing = ctx_finish.sizing_state;
                            if let Ok(mut s) = sizing.try_write() {
                                let _ = s.finish_size_transition_to_auto(token_gen);
                            }
                            ctx_finish.auto_size_reset_watcher.clear();
                        }),
                    )
                });
            });

            if let Some(guard) = ctx.adapter.schedule_size_frame(arm_monitor) {
                ctx.size_frame_guard.replace(guard);
            } else {
                let mut sizing = ctx.sizing_state;
                if let Ok(mut s) = sizing.try_write() {
                    let _ = s.finish_size_transition_to_auto(token_gen);
                }
            }
        });

        if let Some(guard) = self.adapter.schedule_size_frame(commit_and_schedule_auto) {
            self.size_frame_guard.replace(guard);
        } else {
            // Synchronous fallback when frame scheduler is unavailable (e.g. GPU or headless tests).
            let mut sizing = self.sizing_state;
            if let Ok(mut s) = sizing.try_write() {
                let _ = s.commit_target_size(measured, token_gen);
            }
        }
        true
    }

    pub fn sync_popup_size_immediately(&self) {
        let popup_id = self.popup_id.try_peek().ok().and_then(|g| g.clone());
        let Some(popup_id) = popup_id else {
            return;
        };
        let positioner_id = self.positioner_id.try_peek().ok().and_then(|g| g.clone());
        let active_cid = self
            .active_content_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone());
        let Some(measured) = self.adapter.measure_unconstrained_popup_size(
            &popup_id,
            positioner_id.as_deref(),
            active_cid.as_deref(),
        ) else {
            return;
        };
        if !measured.is_positive() {
            return;
        }
        self.cancel_size_frame();
        self.auto_size_reset_watcher.clear();
        let mut sizing = self.sizing_state;
        if let Ok(mut s) = sizing.try_write() {
            let reopened = s.reopened_from_exit();
            let gen_id = s.begin_open_or_switch(Some(measured), measured, reopened);
            let _ = s.commit_target_size(measured, gen_id);
            let _ = s.finish_size_transition_to_auto(gen_id);
        }
        self.adapter
            .write_positioner_size_vars(positioner_id.as_deref(), measured);
    }

    pub fn has_open_hover_child(&self) -> bool {
        self.hover_tree
            .as_ref()
            .is_some_and(OverlayHoverTreeContext::has_open_hover_child)
    }

    pub fn mark_pending_child_hover_close(&self) {
        if let Some(ref tree) = self.hover_tree {
            tree.mark_pending_child_close();
        }
    }

    fn cancel_hover_close_timer(&self) {
        self.grace_corridor.clear();
        if let Some(mut hm) = self.hover_machine
            && let Ok(mut m) = hm.try_write()
        {
            let cmds = m
                .dispatch(NavigationMenuHoverAction::ContentEnter {
                    activation_mode: NavigationMenuActivationMode::Automatic,
                })
                .commands;
            drop(m);
            self.run_timer_commands(cmds);
        }
    }

    pub fn on_trigger_enter(&self, item_value: &str, item_open_on_hover: Option<bool>) {
        self.grace_corridor.clear();
        if let Some(ref tree) = self.hover_tree {
            tree.notify_pointer_enter_self();
        }
        let mode = self
            .activation_mode
            .try_peek()
            .map(|m| *m)
            .unwrap_or_default();
        if self.hover_machine.is_some() {
            self.dispatch_hover(NavigationMenuHoverAction::TriggerEnter {
                item_value: item_value.to_string(),
                activation_mode: mode,
                item_open_on_hover,
            });
        } else if is_item_hover_enabled(mode, item_open_on_hover) {
            if let Some(tid) = self.trigger_id_for_peek(item_value) {
                self.update_activation_direction_for_trigger(&tid);
            }
            let _ = self.set_value_with_reason(
                item_value.to_string(),
                NavigationMenuOpenChangeReason::TriggerHover,
            );
        }
    }

    pub fn on_trigger_leave(&self, item_open_on_hover: Option<bool>) {
        if self.hover_machine.is_none() {
            return;
        }
        if self.has_open_hover_child() {
            self.mark_pending_child_hover_close();
            return;
        }
        if self.is_click_promoted_open() {
            self.cancel_all_hover_timers();
            let mut pending_slot = self.pending_open_trigger;
            let _ = pending_slot.try_write().map(|mut w| *w = None);
            return;
        }
        if self.is_inline_nested_peek() && !self.value.try_peek().is_ok_and(|v| v.is_empty()) {
            self.cancel_all_hover_timers();
            let mut pending_slot = self.pending_open_trigger;
            let _ = pending_slot.try_write().map(|mut w| *w = None);
            return;
        }
        let mode = self
            .activation_mode
            .try_peek()
            .map(|m| *m)
            .unwrap_or_default();
        self.dispatch_hover(NavigationMenuHoverAction::TriggerLeave {
            activation_mode: mode,
            item_open_on_hover,
        });
    }

    pub fn on_content_enter(&self) {
        self.grace_corridor.clear();
        if let Some(ref tree) = self.hover_tree {
            tree.notify_pointer_enter_self();
        }
        if self.hover_machine.is_none() {
            return;
        }
        let mode = self
            .activation_mode
            .try_peek()
            .map(|m| *m)
            .unwrap_or_default();
        self.dispatch_hover(NavigationMenuHoverAction::ContentEnter {
            activation_mode: mode,
        });
    }

    pub fn on_content_leave(&self, item_open_on_hover: Option<bool>) {
        if self.hover_machine.is_none() {
            return;
        }
        if self.has_open_hover_child() {
            self.mark_pending_child_hover_close();
            return;
        }
        if self.is_click_promoted_open() {
            self.cancel_all_hover_timers();
            return;
        }
        if self.is_inline_nested_peek() && !self.value.try_peek().is_ok_and(|v| v.is_empty()) {
            return;
        }
        let mode = self
            .activation_mode
            .try_peek()
            .map(|m| *m)
            .unwrap_or_default();
        self.dispatch_hover(NavigationMenuHoverAction::ContentLeave {
            activation_mode: mode,
            item_open_on_hover,
        });
    }

    pub fn on_item_select(&self, item_value: &str) {
        self.on_item_select_with_reason(item_value, NavigationMenuOpenChangeReason::TriggerPress);
    }

    pub fn on_item_select_with_reason(
        &self,
        item_value: &str,
        reason: NavigationMenuOpenChangeReason,
    ) {
        self.grace_corridor.clear();
        let mut pending_slot = self.pending_open_trigger;
        let _ = pending_slot.try_write().map(|mut w| *w = None);
        self.cancel_all_hover_timers();
        if item_value.is_empty() {
            let _ = self.set_value_with_reason(String::new(), reason);
            return;
        }
        let current = self.value.try_peek().map(|v| v.clone()).unwrap_or_default();
        let disable_toggle = self.disable_toggle.try_peek().map(|d| *d).unwrap_or(false)
            || self.is_inline_nested_peek();
        let next = if !disable_toggle {
            if current == item_value {
                String::new()
            } else {
                item_value.to_string()
            }
        } else {
            item_value.to_string()
        };
        if !next.is_empty()
            && next != current
            && let Some(tid) = self.trigger_id_for_peek(&next)
        {
            self.update_activation_direction_for_trigger(&tid);
        }
        let _ = self.set_value_with_reason(next, reason);
    }

    pub fn on_item_dismiss(&self) {
        self.on_item_dismiss_with_reason(NavigationMenuOpenChangeReason::None);
    }

    pub fn on_item_dismiss_with_reason(&self, reason: NavigationMenuOpenChangeReason) {
        self.grace_corridor.clear();
        let mut pending_slot = self.pending_open_trigger;
        let _ = pending_slot.try_write().map(|mut w| *w = None);
        self.cancel_all_hover_timers();
        let _ = self.set_value_with_reason(String::new(), reason);
    }

    pub fn dismiss_root(&self) {
        self.dismiss_root_with_reason(NavigationMenuOpenChangeReason::LinkPress);
    }

    pub fn dismiss_root_with_reason(&self, reason: NavigationMenuOpenChangeReason) {
        if !self.nested {
            self.on_item_dismiss_with_reason(reason);
        } else if let Some(ref cascade) = self.parent_root_close_cascade {
            self.on_item_dismiss_with_reason(reason);
            if reason != NavigationMenuOpenChangeReason::LinkPress {
                cascade.call(reason);
            }
        } else if let Some(ref parent_cb) = self.parent_root_dismiss {
            parent_cb.call(());
        } else {
            self.on_item_dismiss_with_reason(reason);
        }
    }

    pub fn active_item_open_on_hover(&self) -> bool {
        let current = self.value.try_peek().map(|v| v.clone()).unwrap_or_default();
        if current.is_empty() {
            return false;
        }
        let mode = self
            .activation_mode
            .try_peek()
            .map(|m| *m)
            .unwrap_or_default();
        let item_override = self.triggers.try_peek().ok().and_then(|list| {
            list.iter()
                .find(|t| t.value == current)
                .and_then(|t| t.open_on_hover)
        });
        is_item_hover_enabled(mode, item_override)
    }

    pub fn active_item_open_on_hover_opt(&self) -> Option<bool> {
        let current = self.value.try_peek().map(|v| v.clone()).unwrap_or_default();
        if current.is_empty() {
            return None;
        }
        self.triggers.try_peek().ok().and_then(|list| {
            list.iter()
                .find(|t| t.value == current)
                .and_then(|t| t.open_on_hover)
        })
    }

    fn dispatch_hover(&self, action: NavigationMenuHoverAction) {
        let Some(mut hm) = self.hover_machine else {
            return;
        };
        if matches!(
            action,
            NavigationMenuHoverAction::OpenTimerFired { .. }
                | NavigationMenuHoverAction::TriggerLeave { .. }
        ) {
            let mut pending_slot = self.pending_open_trigger;
            let _ = pending_slot.try_write().map(|mut w| *w = None);
        }
        let transition = {
            let Ok(mut machine) = hm.try_write() else {
                return;
            };
            machine.dispatch(action)
        };
        self.run_timer_commands(transition.commands);
        if let Some(next_value) = transition.next_value {
            if !next_value.is_empty() {
                if let Some(tid) = self.trigger_id_for_peek(&next_value) {
                    self.update_activation_direction_for_trigger(&tid);
                }
                self.arm_patient_click_on_hover_open();
            }
            let _ = self.set_value_with_reason(
                next_value,
                NavigationMenuOpenChangeReason::TriggerHover,
            );
        }
    }

    fn run_timer_commands(&self, commands: Vec<NavigationMenuTimerCommand>) {
        let live_close_delay = self.close_delay.try_peek().map(|d| *d).unwrap_or(50);
        for cmd in commands {
            match cmd {
                NavigationMenuTimerCommand::StartOpenTimer {
                    item_value,
                    delay_ms,
                    generation,
                } => {
                    let mut pending_slot = self.pending_open_trigger;
                    let _ = pending_slot
                        .try_write()
                        .map(|mut w| *w = Some(item_value.clone()));
                    let ctx = self.clone();
                    self.open_timer.schedule(delay_ms, move || {
                        if !ctx.is_alive() {
                            return;
                        }
                        ctx.dispatch_hover(NavigationMenuHoverAction::OpenTimerFired {
                            item_value,
                            generation,
                        });
                    });
                }
                NavigationMenuTimerCommand::StartCloseTimer {
                    delay_ms: _,
                    generation,
                } => {
                    let ctx = self.clone();
                    self.close_timer.schedule(live_close_delay, move || {
                        if !ctx.is_alive() {
                            return;
                        }
                        ctx.dispatch_hover(NavigationMenuHoverAction::CloseTimerFired {
                            generation,
                        });
                    });
                }
                NavigationMenuTimerCommand::StartSkipDelayTimer {
                    delay_ms,
                    generation,
                } => {
                    let ctx = self.clone();
                    self.skip_delay_timer.schedule(delay_ms, move || {
                        if !ctx.is_alive() {
                            return;
                        }
                        ctx.dispatch_hover(NavigationMenuHoverAction::SkipDelayTimerFired {
                            generation,
                        });
                    });
                }
                NavigationMenuTimerCommand::CancelOpenTimer => {
                    let mut pending_slot = self.pending_open_trigger;
                    let _ = pending_slot.try_write().map(|mut w| *w = None);
                    self.open_timer.cancel();
                }
                NavigationMenuTimerCommand::CancelCloseTimer => {
                    self.close_timer.cancel();
                }
                NavigationMenuTimerCommand::CancelSkipDelayTimer => {
                    self.skip_delay_timer.cancel();
                }
            }
        }
    }

    pub fn collect_menu_boundary_ids(&self) -> Vec<String> {
        let mut menu_ids = Vec::new();
        if let Ok(root_id) = self.root_menu_id.try_peek()
            && !root_id.is_empty()
        {
            menu_ids.push(root_id.clone());
        }
        if let Ok(g) = self.menu_dom_id.try_peek()
            && !g.is_empty()
            && !menu_ids.contains(&*g)
        {
            menu_ids.push(g.clone());
        }
        if let Ok(g) = self.positioner_id.try_peek()
            && let Some(ref id) = *g
            && !id.is_empty()
            && !menu_ids.contains(id)
        {
            menu_ids.push(id.clone());
        }
        if let Ok(g) = self.popup_id.try_peek()
            && let Some(ref id) = *g
            && !id.is_empty()
            && !menu_ids.contains(id)
        {
            menu_ids.push(id.clone());
        }
        if let Ok(g) = self.viewport_id.try_peek()
            && let Some(ref id) = *g
            && !id.is_empty()
            && !menu_ids.contains(id)
        {
            menu_ids.push(id.clone());
        }
        if let Ok(t_list) = self.triggers.try_peek() {
            for t in t_list.iter() {
                if !t.dom_id.is_empty() && !menu_ids.contains(&t.dom_id) {
                    menu_ids.push(t.dom_id.clone());
                }
            }
        }
        if let Ok(c_list) = self.contents.try_peek() {
            for (_, cid) in c_list.iter() {
                if !cid.is_empty() && !menu_ids.contains(cid) {
                    menu_ids.push(cid.clone());
                }
            }
        }
        if let Ok(b_list) = self.branches.try_peek() {
            for b in b_list.iter() {
                if !b.is_empty() && !menu_ids.contains(b) {
                    menu_ids.push(b.clone());
                }
            }
        }
        if let Some(ref branch_ctx) = self.branch_ctx {
            for b in branch_ctx.active_branches() {
                if !b.is_empty() && !menu_ids.contains(&b) {
                    menu_ids.push(b);
                }
            }
        }
        menu_ids
    }

    pub fn is_focus_inside_menu(&self) -> bool {
        let menu_ids = self.collect_menu_boundary_ids();
        menu_ids
            .iter()
            .any(|id| !id.is_empty() && self.host.focus().is_focus_within(id))
    }

    fn sync_dismiss_layer_boundaries_with_extra(&self, extra_from_branch_ctx: &[String]) {
        let Some(dl) = self.dismiss_layer else {
            return;
        };
        let mut merged = self
            .branches
            .try_peek()
            .map(|b| b.clone())
            .unwrap_or_default();
        for b in extra_from_branch_ctx {
            if !b.is_empty() && !merged.contains(b) {
                merged.push(b.clone());
            }
        }
        dl.update_boundaries(&merged);
    }

    fn sync_dismiss_layer_boundaries(&self) {
        let branch_extra = self
            .branch_ctx
            .as_ref()
            .map(OverlayBranchContext::active_branches)
            .unwrap_or_default();
        self.sync_dismiss_layer_boundaries_with_extra(&branch_extra);
    }

    pub fn register_positioner(&self, id: String) {
        update_signal_if_changed(self.positioner_id, Some(id.clone()));
        self.register_branch(id);
        if !self.value.try_peek().is_ok_and(|v| v.is_empty())
            && let Some(ref tree) = self.hover_tree
        {
            tree.notify_self_open(true);
            tree.notify_pointer_enter_self();
        }
    }

    pub fn unregister_positioner(&self, id: &str) {
        let matches = self
            .positioner_id
            .try_peek()
            .is_ok_and(|cur| cur.as_deref() == Some(id));
        if matches {
            let mut sig = self.positioner_id;
            if let Ok(mut w) = sig.try_write() {
                *w = None;
            }
        }
        self.unregister_branch(id);
    }

    pub fn register_popup(&self, id: String) {
        update_signal_if_changed(self.popup_id, Some(id.clone()));
        self.register_branch(id);
    }

    pub fn unregister_popup(&self, id: &str) {
        let matches = self
            .popup_id
            .try_peek()
            .is_ok_and(|cur| cur.as_deref() == Some(id));
        if matches {
            let mut sig = self.popup_id;
            if let Ok(mut w) = sig.try_write() {
                *w = None;
            }
            let mut key_slot = self.last_sized_key;
            let _ = key_slot.try_write().map(|mut w| *w = None);
            let mut obs_slot = self.last_observed_popup_size;
            let _ = obs_slot.try_write().map(|mut w| *w = None);
            let mut pending_slot = self.pending_open_trigger;
            let _ = pending_slot.try_write().map(|mut w| *w = None);
            let mut sizing = self.sizing_state;
            if let Ok(mut s) = sizing.try_write() {
                s.on_unmount();
            }
        }
        self.unregister_branch(id);
    }

    pub fn register_portal(&self, portal_id: String) {
        let already = self
            .portal_id
            .try_peek()
            .is_ok_and(|cur| cur.as_deref() == Some(portal_id.as_str()));
        if !already {
            let mut sig = self.portal_id;
            if let Ok(mut w) = sig.try_write() {
                *w = Some(portal_id);
            }
        }
        if !self.value.try_peek().is_ok_and(|v| v.is_empty())
            && let Some(ref tree) = self.hover_tree
        {
            tree.notify_self_open(true);
            tree.notify_pointer_enter_self();
        }
    }

    pub fn unregister_portal(&self, portal_id: &str) {
        let matches = self
            .portal_id
            .try_peek()
            .is_ok_and(|cur| cur.as_deref() == Some(portal_id));
        if matches {
            let mut sig = self.portal_id;
            if let Ok(mut w) = sig.try_write() {
                *w = None;
            }
        }
    }

    pub fn register_viewport(&self, viewport_id: String) {
        let already = self
            .viewport_id
            .try_peek()
            .is_ok_and(|cur| cur.as_deref() == Some(viewport_id.as_str()));
        if !already {
            let mut sig = self.viewport_id;
            if let Ok(mut w) = sig.try_write() {
                *w = Some(viewport_id);
            }
        }
    }

    pub fn unregister_viewport(&self, viewport_id: &str) {
        let matches = self
            .viewport_id
            .try_peek()
            .is_ok_and(|cur| cur.as_deref() == Some(viewport_id));
        if matches {
            let mut sig = self.viewport_id;
            if let Ok(mut w) = sig.try_write() {
                *w = None;
            }
        }
    }

    pub fn set_active_content_id(&self, content_id: Option<String>) {
        update_signal_if_changed(self.active_content_id, content_id);
    }

    pub fn set_viewport_inert(&self, inert: bool) {
        update_signal_if_changed(self.viewport_inert, inert);
    }

    pub fn register_track_id(&self, track_id: String) {
        let already = self
            .track_id
            .try_peek()
            .is_ok_and(|cur| cur.as_deref() == Some(track_id.as_str()));
        if !already {
            let mut sig = self.track_id;
            if let Ok(mut w) = sig.try_write() {
                *w = Some(track_id);
            }
        }
    }

    pub fn unregister_track_id(&self, track_id: &str) {
        let matches = self
            .track_id
            .try_peek()
            .is_ok_and(|cur| cur.as_deref() == Some(track_id));
        if matches {
            let mut sig = self.track_id;
            if let Ok(mut w) = sig.try_write() {
                *w = None;
            }
        }
    }

    pub fn register_viewport_content(&self, entry: ViewportContentData) {
        let unchanged = self
            .viewport_contents
            .try_peek()
            .is_ok_and(|list| list.iter().any(|(v, e)| v == &entry.value && e == &entry));
        if unchanged {
            return;
        }
        let mut sig = self.viewport_contents;
        if let Ok(mut list) = sig.try_write() {
            if let Some(existing) = list.iter_mut().find(|(v, _)| v == &entry.value) {
                existing.1 = entry;
            } else {
                list.push((entry.value.clone(), entry));
            }
        }
    }

    pub fn unregister_viewport_content(&self, value: &str) {
        let exists = self
            .viewport_contents
            .try_peek()
            .is_ok_and(|list| list.iter().any(|(v, _)| v == value));
        if !exists {
            return;
        }
        let mut sig = self.viewport_contents;
        if let Ok(mut list) = sig.try_write() {
            list.retain(|(v, _)| v != value);
        }
    }

    pub fn register_indicator(&self, data: IndicatorMountData) {
        let unchanged = self
            .indicator_config
            .try_peek()
            .is_ok_and(|cur| cur.as_ref() == Some(&data));
        if unchanged {
            return;
        }
        let mut sig = self.indicator_config;
        if let Ok(mut w) = sig.try_write() {
            *w = Some(data);
        }
    }

    pub fn unregister_indicator(&self) {
        let has_data = self
            .indicator_config
            .try_peek()
            .is_ok_and(|cur| cur.is_some());
        if !has_data {
            return;
        }
        let mut sig = self.indicator_config;
        if let Ok(mut w) = sig.try_write() {
            *w = None;
        }
    }

    pub fn register_trigger(&self, value: &str, dom_id: &str, open_on_hover: Option<bool>) {
        let next = RegisteredTrigger {
            value: value.to_string(),
            dom_id: dom_id.to_string(),
            open_on_hover,
        };
        let unchanged = self
            .triggers
            .try_peek()
            .is_ok_and(|list| list.iter().any(|t| t == &next));
        if !unchanged {
            let mut sig = self.triggers;
            if let Ok(mut list) = sig.try_write() {
                if let Some(existing) = list.iter_mut().find(|t| t.value == value) {
                    *existing = next;
                } else {
                    list.push(next);
                }
            }
        }
        if self.value.try_peek().is_ok_and(|v| v.as_str() == value) {
            update_signal_if_changed(self.active_trigger_id, Some(dom_id.to_string()));
            let mut prev_t = self.prev_trigger_id;
            let _ = prev_t.try_write().map(|mut w| *w = Some(dom_id.to_string()));
        }
    }

    pub fn unregister_trigger(&self, value: &str) {
        let exists = self
            .triggers
            .try_peek()
            .is_ok_and(|list| list.iter().any(|t| t.value == value));
        if !exists {
            return;
        }
        let mut sig = self.triggers;
        if let Ok(mut list) = sig.try_write() {
            list.retain(|t| t.value != value);
        }
    }

    pub fn register_content_id(&self, value: &str, content_id: &str) {
        let unchanged = self
            .contents
            .try_peek()
            .is_ok_and(|list| list.iter().any(|(v, id)| v == value && id == content_id));
        if unchanged {
            return;
        }
        let mut sig = self.contents;
        if let Ok(mut list) = sig.try_write() {
            if let Some(existing) = list.iter_mut().find(|(v, _)| v == value) {
                existing.1 = content_id.to_string();
            } else {
                list.push((value.to_string(), content_id.to_string()));
            }
        }
    }

    pub fn unregister_content_id(&self, value: &str) {
        let exists = self
            .contents
            .try_peek()
            .is_ok_and(|list| list.iter().any(|(v, _)| v == value));
        if !exists {
            return;
        }
        let mut sig = self.contents;
        if let Ok(mut list) = sig.try_write() {
            list.retain(|(v, _)| v != value);
        }
    }

    pub fn set_active_content_config(&self, config: Option<ContentDismissConfig>) {
        let mut slot = self.active_content_config;
        if let Ok(mut w) = slot.try_write() {
            *w = config;
        }
    }

    pub fn register_branch(&self, branch: String) {
        let already = self
            .branches
            .try_peek()
            .is_ok_and(|list| list.iter().any(|b| b == &branch));
        if !already {
            let mut sig = self.branches;
            if let Ok(mut w) = sig.try_write() {
                w.push(branch);
            }
        }
        self.sync_dismiss_layer_boundaries();
    }

    pub fn unregister_branch(&self, branch: &str) {
        let exists = self
            .branches
            .try_peek()
            .is_ok_and(|list| list.iter().any(|b| b == branch));
        if exists {
            let mut sig = self.branches;
            if let Ok(mut w) = sig.try_write() {
                w.retain(|b| b != branch);
            }
        }
        self.sync_dismiss_layer_boundaries();
    }

    pub fn trigger_id_for(&self, value: &str) -> Option<String> {
        self.triggers
            .read()
            .iter()
            .find(|t| t.value == value)
            .map(|t| t.dom_id.clone())
    }

    pub fn trigger_id_for_peek(&self, value: &str) -> Option<String> {
        self.triggers
            .try_peek()
            .ok()
            .and_then(|list| list.iter().find(|t| t.value == value).map(|t| t.dom_id.clone()))
    }

    pub fn ordered_trigger_values(&self) -> Vec<String> {
        let list = self.triggers.read().clone();
        if list.len() <= 1 {
            return list.into_iter().map(|t| t.value).collect();
        }
        let root_id = self.roving.root_dom_id.peek().clone();
        if !root_id.is_empty() {
            let id_refs: Vec<&str> = list.iter().map(|t| t.dom_id.as_str()).collect();
            if let Some(ordered_ids) = self.host.focus().query_descendant_order(&root_id, &id_refs)
                && !ordered_ids.is_empty()
            {
                let mut ordered_values = Vec::with_capacity(list.len());
                for dom_id in ordered_ids {
                    if let Some(entry) = list.iter().find(|t| t.dom_id == dom_id) {
                        ordered_values.push(entry.value.clone());
                    }
                }
                for entry in &list {
                    if !ordered_values.contains(&entry.value) {
                        ordered_values.push(entry.value.clone());
                    }
                }
                return ordered_values;
            }
        }
        list.into_iter().map(|t| t.value).collect()
    }

    pub fn motion_for_item(
        &self,
        item_value: &str,
        prev_motion: Option<NavigationMenuMotion>,
    ) -> Option<NavigationMenuMotion> {
        let ordered = self.ordered_trigger_values();
        compute_motion_direction(
            &ordered,
            self.current_dir(),
            &self.current_value(),
            &self.previous_value_str(),
            item_value,
            prev_motion,
        )
    }

    pub fn record_element_focus(&self, element_id: &str) {
        let root_id = self.root_dom_id();
        if let Ok(mut ft) = self.focus_tracker.try_borrow_mut() {
            ft.ensure_focused(element_id, &[root_id]);
        }
    }

    pub fn handle_focus_proxy_focus(
        &self,
        item: &NavigationMenuItemContext,
        trigger_id: &str,
        content_id: &str,
    ) {
        let mut content_ids = vec![content_id.to_string()];
        if let Ok(g) = self.popup_id.try_peek()
            && let Some(ref pid) = *g
        {
            content_ids.push(pid.clone());
        }
        if let Ok(g) = self.viewport_id.try_peek()
            && let Some(ref vid) = *g
        {
            content_ids.push(vid.clone());
        }
        let (last_id, from_content) = self
            .adapter
            .previous_focus_for_proxy(&self.focus_tracker, &content_ids);

        match resolve_focus_proxy_decision(last_id.as_deref(), trigger_id, from_content) {
            NavigationMenuFocusProxyDecision::Enter(side) => {
                let target_content_id = item.effective_content_id(&self.relationships);
                let _ = self
                    .adapter
                    .focus_content_candidates(&target_content_id, side);
            }
            NavigationMenuFocusProxyDecision::Ignore => {}
        }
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
        let mut attrs = self
            .def()
            .indicator_attributes(is_visible, position, id_override, user_style);
        if let Some(style) =
            self.adapter
                .format_indicator_style(self.current_orientation(), position, user_style)
        {
            attrs.style = style;
        }
        attrs
    }

    pub fn viewport_attributes(
        &self,
        open: bool,
        size: Option<NavigationMenuViewportSize>,
        id_override: Option<String>,
        user_style: Option<&str>,
    ) -> NavigationMenuViewportAttributes {
        let mut attrs = self
            .def()
            .viewport_attributes(open, size, id_override, user_style);
        if let Some(style) =
            self.adapter
                .format_viewport_style(open, self.is_root_menu, size, user_style)
        {
            attrs.style = style;
        }
        attrs
    }
}

/// Formats `[(name, value)]` CSS custom properties as an inline CSS string.
pub fn format_css_vars(vars: &[(&str, String)]) -> String {
    let mut out = String::new();
    for (name, val) in vars {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(name);
        out.push_str(": ");
        out.push_str(val);
        out.push(';');
    }
    out
}

pub fn update_signal_if_changed<T: PartialEq + 'static>(mut sig: Signal<T>, next: T) {
    if sig.try_peek().is_ok_and(|cur| *cur != next)
        && let Ok(mut w) = sig.try_write()
    {
        *w = next;
    }
}

pub fn advance_guard_token(mut sig: Signal<u64>) -> u64 {
    let next = sig.try_peek().map(|v| v.saturating_add(1)).unwrap_or(1);
    if let Ok(mut w) = sig.try_write() {
        *w = next;
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::state::{ControllableConfig, use_controllable_signal_config};
    use crate::host::{ClockHost, NOOP_HOST, next_host_lane_id};

    #[test]
    fn navigation_menu_change_event_details_flags_and_reason_mapping() {
        let details = NavigationMenuChangeEventDetails::new(
            "docs",
            NavigationMenuOpenChangeReason::EscapeKey,
        );
        assert_eq!(details.value(), "docs");
        assert_eq!(details.reason(), NavigationMenuOpenChangeReason::EscapeKey);
        assert!(!details.is_canceled());
        assert!(!details.is_unmount_prevented());
        assert!(!details.is_propagation_allowed());

        let cloned = details.clone();
        cloned.cancel();
        cloned.prevent_unmount_on_close();
        cloned.allow_propagation();
        assert!(details.is_canceled());
        assert!(details.is_unmount_prevented());
        assert!(details.is_propagation_allowed());
        assert_eq!(details, cloned);

        let ctx = navigation_menu_reason_to_change_context(NavigationMenuOpenChangeReason::EscapeKey);
        assert_eq!(ctx.reason, ChangeReason::EscapeKey);
        assert_eq!(ctx.source, ChangeSource::Keyboard);
    }

    #[test]
    fn wave8f_hover_tree_nested_veto_cascade_and_inline_nested_peek() {
        struct PendingTimer {
            armed: Rc<Cell<bool>>,
            on_fire: Rc<dyn Fn()>,
        }
        struct Guard(Rc<Cell<bool>>);
        impl Drop for Guard {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }
        thread_local! {
            static TIMERS: RefCell<Vec<PendingTimer>> = const { RefCell::new(Vec::new()) };
        }
        struct TestClock;
        impl ClockHost for TestClock {
            fn now_ms(&self) -> Option<u64> {
                Some(1000)
            }
            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 12, 21)
            }
            fn set_timeout(&self, _delay_ms: u64, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                let armed = Rc::new(Cell::new(true));
                TIMERS.with(|q| {
                    q.borrow_mut().push(PendingTimer {
                        armed: Rc::clone(&armed),
                        on_fire,
                    });
                });
                Some(HostGuard::new(Guard(armed)))
            }
        }
        static CLOCK: TestClock = TestClock;
        let host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            &CLOCK,
            NOOP_HOST.announce(),
        );
        TIMERS.with(|q| q.borrow_mut().clear());

        #[derive(Clone)]
        struct Slot(Rc<RefCell<Option<NavigationMenuContext>>>);
        impl PartialEq for Slot {
            fn eq(&self, other: &Self) -> bool {
                Rc::ptr_eq(&self.0, &other.0)
            }
        }

        let parent_slot = Slot(Rc::new(RefCell::new(None)));
        let floating_slot = Slot(Rc::new(RefCell::new(None)));
        let inline_slot = Slot(Rc::new(RefCell::new(None)));

        #[component]
        fn Harness(
            host: HostHandle,
            parent_slot: Slot,
            floating_slot: Slot,
            inline_slot: Slot,
        ) -> Element {
            let parent_val =
                use_controllable_signal_config(ControllableConfig::new(None, String::new()));
            let parent = use_navigation_menu_root_runtime_with_host(
                None,
                ScopeHandle::root("nm-parent"),
                "nm-parent".to_owned(),
                parent_val,
                0,
                50,
                0,
                Direction::Ltr,
                Orientation::Horizontal,
                NavigationMenuActivationMode::Automatic,
                None,
                None,
                None,
                host,
                &NOOP_NAVIGATION_MENU_HOST_ADAPTER,
            );
            *parent_slot.0.borrow_mut() = Some(parent.clone());

            rsx! {
                NestedChild {
                    host,
                    parent: parent.clone(),
                    id: "nm-floating".to_owned(),
                    register_positioner: true,
                    slot: floating_slot,
                }
                NestedChild {
                    host,
                    parent,
                    id: "nm-inline".to_owned(),
                    register_positioner: false,
                    slot: inline_slot,
                }
            }
        }

        #[component]
        fn NestedChild(
            host: HostHandle,
            parent: NavigationMenuContext,
            id: String,
            register_positioner: bool,
            slot: Slot,
        ) -> Element {
            let val = use_controllable_signal_config(ControllableConfig::new(None, String::new()));
            let child = use_navigation_menu_root_runtime_with_host(
                Some(&parent),
                ScopeHandle::root(id.clone()),
                id.clone(),
                val,
                0,
                50,
                0,
                Direction::Ltr,
                Orientation::Horizontal,
                NavigationMenuActivationMode::Automatic,
                None,
                None,
                None,
                host,
                &NOOP_NAVIGATION_MENU_HOST_ADAPTER,
            );
            if register_positioner {
                child.register_positioner(format!("{id}-pos"));
            }
            *slot.0.borrow_mut() = Some(child);
            rsx! {}
        }

        let p_c = parent_slot.clone();
        let f_c = floating_slot.clone();
        let i_c = inline_slot.clone();
        let mut dom = VirtualDom::new_with_props(
            move |()| {
                rsx! {
                    Harness {
                        host,
                        parent_slot: p_c.clone(),
                        floating_slot: f_c.clone(),
                        inline_slot: i_c.clone(),
                    }
                }
            },
            (),
        );
        dom.rebuild_in_place();

        let parent = parent_slot.0.borrow().clone().expect("parent");
        let floating = floating_slot.0.borrow().clone().expect("floating");
        let inline = inline_slot.0.borrow().clone().expect("inline");

        assert!(inline.is_inline_nested_peek());
        assert!(!floating.is_inline_nested_peek());

        // Open parent, then open inline nested child -> must NOT count as a floating hover child.
        parent.on_trigger_enter("products", Some(true));
        assert_eq!(parent.value.peek().as_str(), "products");
        inline.on_trigger_enter("sub-a", Some(true));
        assert_eq!(inline.value.peek().as_str(), "sub-a");
        assert!(
            !parent.has_open_hover_child(),
            "inline nested menu must not veto parent hover close"
        );

        // Open floating nested child -> MUST register as open hover child and veto parent close.
        floating.on_trigger_enter("float-a", Some(true));
        assert_eq!(floating.value.peek().as_str(), "float-a");
        assert!(parent.has_open_hover_child());

        // Pointer leaves parent content while floating child is open -> vetoed & marked pending.
        parent.on_content_leave(Some(true));
        assert!(!parent.close_timer.is_pending());
        assert!(
            parent
                .hover_tree
                .as_ref()
                .is_some_and(OverlayHoverTreeContext::is_pending_child_close)
        );

        // Pointer enters floating child -> preserves parent's pending_child_close so closing the
        // floating child cascades to the parent without an artificial second parent leave.
        floating.on_content_enter();
        assert!(
            parent
                .hover_tree
                .as_ref()
                .is_some_and(OverlayHoverTreeContext::is_pending_child_close)
        );

        // Floating child leaves and closes via hover -> cascades close timer onto parent.
        floating.on_content_leave(Some(true));
        assert!(floating.close_timer.is_pending());

        // Fire floating child's close timer -> floating closes via TriggerHover -> cascades to parent.
        let pending: Vec<_> = TIMERS.with(|q| {
            q.borrow()
                .iter()
                .filter(|t| t.armed.get())
                .map(|t| Rc::clone(&t.on_fire))
                .collect()
        });
        for cb in pending {
            cb();
        }
        assert!(floating.value.peek().is_empty());
        assert!(!parent.has_open_hover_child());
        assert!(
            parent.close_timer.is_pending(),
            "hover close of floating child must cascade close timer to parent"
        );
    }
}
