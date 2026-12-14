use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use dioxus::prelude::*;
use futures_timer::Delay;
use oxidase::dom::FocusOptions;
use oxidase::dom::observer::{
    CaptureEventKind, CaptureEventMask, observe_capture_events_with_mask,
};
use ui_sdk::kernel::{ChangeContext, ChangeEvent};

use monoxus_dom_foundation::foundation::{
    browser::{
        PresenceMonitorEvent, ResizeObserverBox, WatcherGuard, focus_element_by_id,
        focus_element_reliable as foundation_focus_element_reliable, get_element_client_rect,
        get_element_offset_rect, get_tabbable_candidates, is_element_animating,
        query_descendant_order, query_selector_all_by_id, remove_from_tab_order,
        restore_focus_element_by_id_with_options, restore_tab_order, spawn_root_task,
        start_presence_monitor, start_resize_monitor,
    },
    overlay::{
        CancellableDelay, DismissCallbacks, DismissConfig, DismissEvent, DismissLayerHandle,
        GraceCorridorHandle, PlacementAlign, PlacementSide, PresenceCloseCycleId, PresenceHandle,
        PresenceState, Rect, TransitionStatus, WatcherSlot, use_cancellable_delay,
        use_dismissable_layer_with_details, use_grace_corridor, use_presence, use_watcher_slot,
    },
    roving_focus::RovingFocusRuntime,
    shared::{
        Direction, EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent, Orientation,
        PointerDownOutsideEvent, ScopeHandle,
    },
    state::{ChangeOutcome, ControllableSignal},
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
    relationships::NavigationMenuRelationships,
    state::{
        NavigationMenuDef, NavigationMenuFocusProxyDecision, NavigationMenuHoverAction,
        NavigationMenuHoverMachine, NavigationMenuPatientClickGuard,
        NavigationMenuPopupSizingState, NavigationMenuSubDef, NavigationMenuTimerCommand,
        compute_activation_direction, compute_motion_direction, is_item_hover_enabled,
        resolve_focus_proxy_decision, should_dismiss_on_focus_outside,
        should_restore_focus_on_close,
    },
    types::{
        NavigationMenuActivationDirection, NavigationMenuActivationMode,
        NavigationMenuChangeEventDetails, NavigationMenuFocusProxySide,
        NavigationMenuIndicatorPosition, NavigationMenuMotion, NavigationMenuOpenChangeReason,
        NavigationMenuOutsideBehavior, NavigationMenuPopupSize, NavigationMenuTransitionStatus,
        NavigationMenuViewportSize, PATIENT_CLICK_THRESHOLD_MS,
        navigation_menu_reason_to_change_context,
    },
};

pub const fn map_transition_status(status: TransitionStatus) -> NavigationMenuTransitionStatus {
    match status {
        TransitionStatus::Starting => NavigationMenuTransitionStatus::Starting,
        TransitionStatus::Ending => NavigationMenuTransitionStatus::Ending,
        TransitionStatus::Idle | TransitionStatus::None => NavigationMenuTransitionStatus::Idle,
    }
}

pub fn monotonic_now_ms_u64() -> u64 {
    oxidase::time::monotonic_now_ms().max(0.0) as u64
}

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
        focus_content_candidates(&content_id, NavigationMenuFocusProxySide::Start);
    }

    pub fn on_focus_proxy_enter(
        &self,
        rels: &NavigationMenuRelationships,
        side: NavigationMenuFocusProxySide,
    ) {
        let content_id = self.effective_content_id(rels);
        focus_content_candidates(&content_id, side);
    }

    pub fn on_root_content_close(&self, rels: &NavigationMenuRelationships) {
        let content_id = self.effective_content_id(rels);
        remove_from_tab_order(&content_id);
    }

    pub fn on_content_focus_outside(&self, rels: &NavigationMenuRelationships) {
        let content_id = self.effective_content_id(rels);
        remove_from_tab_order(&content_id);
    }
}

/// Shared runtime for `NavigationMenuRoot` (top-level or nested) and `NavigationMenuSub`.
#[derive(Clone)]
pub struct NavigationMenuContext {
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
    pub size_frame_guard: CopyValue<Option<oxidase::frame::FrameRequestGuard>>,
    pub last_sized_key: CopyValue<Option<(String, String)>>,
    pub last_observed_popup_size: CopyValue<Option<NavigationMenuPopupSize>>,
    pub pending_open_trigger: CopyValue<Option<String>>,
    pub(crate) auto_size_reset_watcher: WatcherSlot,
    pub grace_corridor: GraceCorridorHandle,
    pub patient_click: Signal<NavigationMenuPatientClickGuard>,
    pub patient_click_delay: CancellableDelay,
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
    pub roving: RovingFocusRuntime,
    pub dismiss_layer: Option<DismissLayerHandle>,
    pub(crate) focus_capture_monitor: Option<WatcherSlot>,
    pub parent_root_dismiss: Option<Callback<()>>,
    pub parent_root_close_cascade: Option<Callback<NavigationMenuOpenChangeReason>>,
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
    let nested = parent_ctx.is_some();
    let value_signal = value_state.signal();
    let relationships = NavigationMenuRelationships::new(scope.clone());
    let initial_val = value_signal();
    let def = NavigationMenuDef::new(scope)
        .with_is_root_menu(!nested)
        .with_value(initial_val.clone())
        .with_orientation(orientation)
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
        monoxus_dom_foundation::foundation::host::dom_host(),
    );
    let alive = use_hook(|| Rc::new(Cell::new(true)));
    let focus_tracker = use_hook(|| {
        parent_ctx
            .as_ref()
            .map(|p| Rc::clone(&p.focus_tracker))
            .unwrap_or_else(|| Rc::new(RefCell::new(FocusTrackerState::default())))
    });
    let root_menu_id = use_signal(|| {
        parent_ctx
            .as_ref()
            .map(|p| p.root_menu_id.peek().clone())
            .unwrap_or_else(|| dom_id.clone())
    });
    let menu_dom_id = use_signal(|| dom_id.clone());
    let previous_value = use_signal(String::new);
    let tracked_value = use_signal(|| initial_val.clone());
    let dir_sig = use_signal(|| def.dir());
    let orientation_sig = use_signal(|| def.orientation());
    let activation_mode_sig = use_signal(|| def.activation_mode());
    let disable_toggle = use_signal(|| false);
    let aria_label_sig = use_signal(|| aria_label);
    let delay_sig = use_signal(|| delay_duration);
    let close_delay_sig = use_signal(|| close_delay);
    let hover_machine = Some(use_signal(|| initial_machine));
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
    let size_frame_guard =
        use_hook(|| CopyValue::new(Option::<oxidase::frame::FrameRequestGuard>::None));
    let last_sized_key = use_hook(|| CopyValue::new(Option::<(String, String)>::None));
    let last_observed_popup_size =
        use_hook(|| CopyValue::new(Option::<NavigationMenuPopupSize>::None));
    let pending_open_trigger = use_hook(|| CopyValue::new(Option::<String>::None));
    let auto_size_reset_watcher = use_watcher_slot();
    let grace_corridor = use_grace_corridor();
    let patient_click = use_signal(NavigationMenuPatientClickGuard::new);
    let patient_click_delay = use_cancellable_delay();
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
    let focus_capture_monitor = use_watcher_slot();

    let parent_root_close_cascade = parent_ctx.as_ref().map(|parent| {
        let p = parent.clone();
        Callback::new(move |reason: NavigationMenuOpenChangeReason| {
            p.set_value_with_reason(String::new(), reason);
        })
    });
    let parent_root_dismiss = parent_ctx.as_ref().map(|parent| {
        let p = parent.clone();
        Callback::new(move |()| {
            p.dismiss_root_with_reason(NavigationMenuOpenChangeReason::LinkPress);
        })
    });

    // Top-level root owns the capture-phase FocusIn observer once on mount.
    {
        let tracker_for_capture = Rc::clone(&focus_tracker);
        use_hook(move || {
            if !nested {
                let watcher =
                    observe_capture_events_with_mask(CaptureEventMask::FOCUS_IN, move |event| {
                        if matches!(event.kind, CaptureEventKind::FocusIn)
                            && let Ok(mut ft) = tracker_for_capture.try_borrow_mut()
                        {
                            ft.record_focus_in(event.target_id, event.path_ids);
                        }
                    })
                    .unwrap_or_else(|_| WatcherGuard::noop());
                focus_capture_monitor.replace(watcher);
            }
        });
    }

    let mut base_ctx = NavigationMenuContext {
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
        roving,
        dismiss_layer: None,
        focus_capture_monitor: (!nested).then_some(focus_capture_monitor),
        parent_root_dismiss,
        parent_root_close_cascade,
    };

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
                        && is_focus_on_body_or_inside(p_id)
                    {
                        restore_focus_element_by_id_with_options(
                            &tid,
                            FocusOptions::with_focus_visible(true, Some(true)),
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
                let mut exiting_slot = ctx_for_presence.was_popup_exiting;
                let _ = exiting_slot.try_write().map(|mut w| *w = false);
                ctx_for_presence.grace_corridor.clear();
                ctx_for_presence.patient_click_delay.cancel();
                let mut pc = ctx_for_presence.patient_click;
                if let Ok(mut g) = pc.try_write() {
                    g.on_close();
                }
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

    let popup_presence = use_presence(
        is_open || prevent_unmount,
        &presence_target_id,
        true,
        Some(on_popup_presence_complete),
    );
    base_ctx.popup_presence = Some(popup_presence);

    let mut boundary_ids: Vec<String> = Vec::new();
    for t in triggers.read().iter() {
        if !boundary_ids.contains(&t.dom_id) {
            boundary_ids.push(t.dom_id.clone());
        }
    }
    if let Some(ref pos_id) = *positioner_id.read()
        && !boundary_ids.contains(pos_id)
    {
        boundary_ids.push(pos_id.clone());
    }
    if let Some(ref pop_id) = *popup_id.read()
        && !boundary_ids.contains(pop_id)
    {
        boundary_ids.push(pop_id.clone());
    }
    if let Some(ref vp_id) = *viewport_id.read()
        && !boundary_ids.contains(vp_id)
    {
        boundary_ids.push(vp_id.clone());
    }
    for (_, cid) in contents.read().iter() {
        if !boundary_ids.contains(cid) {
            boundary_ids.push(cid.clone());
        }
    }
    for b in branches.read().iter() {
        if !boundary_ids.contains(b) {
            boundary_ids.push(b.clone());
        }
    }

    let dismiss_config = DismissConfig {
        layer_id: dom_id,
        boundaries: boundary_ids,
        modal: false,
        disable_outside_pointer_events: false,
        listen_escape: true,
        listen_pointer_down_outside: true,
        listen_focus_outside: true,
    };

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
            // Ignore clicks on navigation menu triggers (`NavigationMenuList.tsx:58-65`).
            if is_navigation_menu_trigger_element(evt.detail().as_deref()) {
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
                .focus_tracker
                .try_borrow()
                .is_ok_and(|ft| ft.prev_within_any(&menu_ids));

            if !cfg.content_id.is_empty() {
                remove_from_tab_order(&cfg.content_id);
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
                let was_inside_content = matches!(event, DismissEvent::Escape)
                    && ((!cfg.content_id.is_empty()
                        && (ctx_dismiss
                            .focus_tracker
                            .try_borrow()
                            .is_ok_and(|ft| ft.current_within(&cfg.content_id))
                            || is_active_element_inside(&cfg.content_id)))
                        || ctx_dismiss
                            .popup_id
                            .try_peek()
                            .ok()
                            .and_then(|g| g.clone())
                            .is_some_and(|pid| is_active_element_inside(&pid)));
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
                            remove_from_tab_order(&cfg.content_id);
                        }
                        if was_inside_content && should_restore_focus_on_close(reason) {
                            let target_trigger = if !cfg.trigger_id.is_empty() {
                                Some(cfg.trigger_id.clone())
                            } else {
                                ctx_dismiss
                                    .prev_trigger_id
                                    .try_read()
                                    .ok()
                                    .and_then(|g| g.clone())
                            };
                            if let Some(tid) = target_trigger {
                                restore_focus_element_by_id_with_options(
                                    &tid,
                                    FocusOptions::with_focus_visible(true, Some(true)),
                                );
                            }
                        }
                    }
                    DismissEvent::PointerDownOutside => {
                        if !cfg.content_id.is_empty() {
                            remove_from_tab_order(&cfg.content_id);
                        }
                    }
                    DismissEvent::FocusOutside => {}
                }
            },
        )
    });

    let dismiss_layer = use_dismissable_layer_with_details(
        is_open,
        dismiss_config,
        dismiss_callbacks,
        Some(on_dismiss_details),
    );
    base_ctx.dismiss_layer = Some(dismiss_layer);

    let cleanup_ctx = base_ctx.clone();
    let cleanup_alive = Rc::clone(&alive);
    use_drop(move || {
        cleanup_alive.set(false);
        cleanup_ctx.cancel_size_frame();
        cleanup_ctx.auto_size_reset_watcher.clear();
        cleanup_ctx.grace_corridor.clear();
        cleanup_ctx.patient_click_delay.cancel();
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
    let value_signal = value_state.signal();
    let relationships = NavigationMenuRelationships::new(scope.clone());
    let inherited_dir = (parent.dir)();
    let inherited_mode = (parent.activation_mode)();
    let def = NavigationMenuSubDef::new(scope, inherited_dir, inherited_mode)
        .with_orientation(orientation)
        .with_activation_mode(activation_mode)
        .with_disable_toggle(disable_toggle)
        .with_value(value_signal())
        .into_def();

    let roving = RovingFocusRuntime::new_with_host(
        def.list_roving_config(),
        None,
        relationships.list_id(),
        monoxus_dom_foundation::foundation::host::dom_host(),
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
        size_frame_guard: use_hook(|| CopyValue::new(None)),
        last_sized_key: use_hook(|| CopyValue::new(None)),
        last_observed_popup_size: use_hook(|| CopyValue::new(None)),
        pending_open_trigger: use_hook(|| CopyValue::new(None)),
        auto_size_reset_watcher: use_watcher_slot(),
        grace_corridor: use_grace_corridor(),
        patient_click: use_signal(NavigationMenuPatientClickGuard::new),
        patient_click_delay: use_cancellable_delay(),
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
        roving,
        dismiss_layer: None,
        focus_capture_monitor: None,
        parent_root_dismiss,
        parent_root_close_cascade,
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
        if !self.nested {
            update_signal_if_changed(self.root_menu_id, dom_id.to_string());
        }
        update_signal_if_changed(self.menu_dom_id, dom_id.to_string());
        update_signal_if_changed(self.dir, dir);
        update_signal_if_changed(self.orientation, orientation);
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
        self.roving.set_orientation(orientation);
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
        update_signal_if_changed(self.menu_dom_id, dom_id.to_string());
        update_signal_if_changed(self.dir, dir);
        update_signal_if_changed(self.orientation, orientation);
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
        self.roving.set_orientation(orientation);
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

        if !previous.is_empty() && next_value.is_empty() {
            // Closing: freeze last valid positioner size into popup size so closing transitions
            // animate from a stable box (`FM-NM-5`).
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
        } else if !next_value.is_empty() {
            let mut pending_slot = self.pending_open_trigger;
            let _ = pending_slot.try_write().map(|mut w| *w = None);
            if previous.is_empty() {
                // Re-opening: detect whether popup was mid-exit (`FM-NM-6`).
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
                // Switching between open items: capture the popup's live DOM `offset_rect` before
                // Dioxus swaps the new content into the DOM so settled or mid-flight transitions
                // lock `--popup-*` to the actual live size without a 1-frame jump.
                self.cancel_size_frame();
                self.auto_size_reset_watcher.clear();
                let live_size = self
                    .popup_id
                    .try_peek()
                    .ok()
                    .and_then(|g| g.clone())
                    .and_then(|pid| get_element_offset_rect(&pid))
                    .map(|r| NavigationMenuPopupSize::new(r.width() as f64, r.height() as f64))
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

    pub(crate) fn set_value_with_context(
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

    pub(crate) fn set_value_with_reason_and_event(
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
        let Some(prev_r) = get_element_client_rect(&prev_tid) else {
            return;
        };
        let Some(next_r) = get_element_client_rect(next_trigger_id) else {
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
        let now = monotonic_now_ms_u64();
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
        let now = monotonic_now_ms_u64();
        self.patient_click
            .try_peek()
            .map(|g| g.should_close_on_trigger_click(is_active_item, now))
            .unwrap_or(is_active_item)
    }

    pub fn cancel_size_frame(&self) {
        let mut gen_slot = self.size_frame_gen;
        let _ = gen_slot.try_write().map(|mut g| *g = g.wrapping_add(1));
        let mut guard_slot = self.size_frame_guard;
        let _ = guard_slot.try_write().map(|mut g| g.take());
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
    /// (`RC-4.3`): ensures each `(active_value, registered_content_id)` pair runs at most one
    /// unconstrained measure -> Frame 1 -> Frame 2 -> `Auto` cycle.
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
    /// `NavigationMenuPositioner`, mirroring Base UI's `NavigationMenuTrigger`
    /// (`clearFixedSizes` -> `getCssDimensions(popup)` -> two-frame `--popup-*` commit)
    /// and guarded by the shared `auto_size_reset_gen` cancellation token (`FM-NM-4`).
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

        // Prefer the pre-swap `popup_size().fixed()` snapshot recorded by
        // `handle_value_transition` on open->open switches so we animate from the
        // pre-swap box rather than the already-swapped DOM box.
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
                        get_element_offset_rect(&popup_id)
                            .map(|r| {
                                NavigationMenuPopupSize::new(r.width() as f64, r.height() as f64)
                            })
                            .filter(|s| s.is_positive())
                    })
                    .or(last_measured)
            } else {
                None
            }
        });

        let measured = measure_unconstrained_popup_size(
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

        write_positioner_size_vars_imperatively(positioner_id.as_deref(), measured);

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
        let commit_and_schedule_auto = move || {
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

            // Wait one animation frame after committing target size so Dioxus paints the new
            // `--popup-width`/`--popup-height` and CSS transitions start before `start_presence_monitor`
            // inspects `is_element_animating`. Guarded by `size_frame_gen` + `auto_size_reset_watcher`
            // so rapid trigger switches cancel cleanly (`FM-NM-4`).
            let ctx_next = ctx.clone();
            let pid_next = pop_id_for_frame.clone();
            let runtime_next = dioxus::core::Runtime::try_current();
            let mut guard_next = ctx.size_frame_guard;
            let arm_monitor = move || {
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
                    let cycle_id = PresenceCloseCycleId::from_raw(token_gen.max(1));
                    let pid_check = pid_auto.clone();
                    start_presence_monitor(&pid_auto, cycle_id, move |evt| {
                        if !ctx_auto.is_alive()
                            || ctx_auto.auto_size_reset_watcher.generation() != watch_gen
                        {
                            return;
                        }
                        match evt {
                            PresenceMonitorEvent::AnimationEnd { .. }
                            | PresenceMonitorEvent::AnimationCancel { .. }
                            | PresenceMonitorEvent::TransitionEnd { .. }
                            | PresenceMonitorEvent::TransitionCancel { .. } => {
                                if !is_element_animating(&pid_check) {
                                    let mut sizing = ctx_auto.sizing_state;
                                    if let Ok(mut s) = sizing.try_write() {
                                        let _ = s.finish_size_transition_to_auto(token_gen);
                                    }
                                    ctx_auto.auto_size_reset_watcher.clear();
                                }
                            }
                            PresenceMonitorEvent::Fallback { .. } => {
                                let mut sizing = ctx_auto.sizing_state;
                                if let Ok(mut s) = sizing.try_write() {
                                    let _ = s.finish_size_transition_to_auto(token_gen);
                                }
                                ctx_auto.auto_size_reset_watcher.clear();
                            }
                            PresenceMonitorEvent::Stopped { .. } => {}
                        }
                    })
                });
            };
            match oxidase::frame::request_next_frame(move |_| {
                let _rt_guard = runtime_next
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                arm_monitor();
            }) {
                Ok(guard) => {
                    if let Ok(mut w) = guard_next.try_write() {
                        *w = Some(guard);
                    }
                }
                Err(_) => {
                    let mut sizing = ctx.sizing_state;
                    if let Ok(mut s) = sizing.try_write() {
                        let _ = s.finish_size_transition_to_auto(token_gen);
                    }
                }
            }
        };

        let mut guard_slot = self.size_frame_guard;
        match oxidase::frame::request_next_frame(move |_| {
            let _rt_guard = runtime
                .as_ref()
                .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
            commit_and_schedule_auto();
        }) {
            Ok(guard) => {
                if let Ok(mut w) = guard_slot.try_write() {
                    *w = Some(guard);
                }
            }
            Err(_) => {
                // Synchronous fallback when frame scheduler is unavailable.
                let mut sizing = self.sizing_state;
                if let Ok(mut s) = sizing.try_write() {
                    let _ = s.commit_target_size(measured, token_gen);
                }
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
        let Some(measured) = measure_unconstrained_popup_size(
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
        write_positioner_size_vars_imperatively(positioner_id.as_deref(), measured);
    }

    pub fn on_trigger_enter(&self, item_value: &str, item_open_on_hover: Option<bool>) {
        self.grace_corridor.clear();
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
        if let Some(mut hm) = self.hover_machine
            && let Ok(mut m) = hm.try_write()
        {
            let _ = m.cancel_all_timers();
        }
        if item_value.is_empty() {
            let _ = self.set_value_with_reason(String::new(), reason);
            return;
        }
        let current = self.value.try_peek().map(|v| v.clone()).unwrap_or_default();
        let disable_toggle = self.disable_toggle.try_peek().map(|d| *d).unwrap_or(false);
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
        if let Some(mut hm) = self.hover_machine
            && let Ok(mut m) = hm.try_write()
        {
            let _ = m.cancel_all_timers();
        }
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
                    spawn_root_task(async move {
                        Delay::new(Duration::from_millis(delay_ms)).await;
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
                    spawn_root_task(async move {
                        Delay::new(Duration::from_millis(live_close_delay)).await;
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
                    spawn_root_task(async move {
                        Delay::new(Duration::from_millis(delay_ms)).await;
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
                }
                NavigationMenuTimerCommand::CancelCloseTimer
                | NavigationMenuTimerCommand::CancelSkipDelayTimer => {}
            }
        }
    }

    pub fn collect_menu_boundary_ids(&self) -> Vec<String> {
        let mut menu_ids = vec![
            self.root_menu_id
                .try_peek()
                .map(|s| s.clone())
                .unwrap_or_default(),
        ];
        if let Ok(g) = self.menu_dom_id.try_peek()
            && !g.is_empty()
            && !menu_ids.contains(&*g)
        {
            menu_ids.push(g.clone());
        }
        if let Ok(g) = self.positioner_id.try_peek()
            && let Some(ref id) = *g
            && !menu_ids.contains(id)
        {
            menu_ids.push(id.clone());
        }
        if let Ok(g) = self.popup_id.try_peek()
            && let Some(ref id) = *g
            && !menu_ids.contains(id)
        {
            menu_ids.push(id.clone());
        }
        if let Ok(g) = self.viewport_id.try_peek()
            && let Some(ref id) = *g
            && !menu_ids.contains(id)
        {
            menu_ids.push(id.clone());
        }
        if let Ok(c_list) = self.contents.try_peek() {
            for (_, cid) in c_list.iter() {
                if !menu_ids.contains(cid) {
                    menu_ids.push(cid.clone());
                }
            }
        }
        if let Ok(b_list) = self.branches.try_peek() {
            for b in b_list.iter() {
                if !menu_ids.contains(b) {
                    menu_ids.push(b.clone());
                }
            }
        }
        menu_ids
    }

    pub fn is_focus_inside_menu(&self) -> bool {
        let menu_ids = self.collect_menu_boundary_ids();
        menu_ids
            .iter()
            .any(|id| !id.is_empty() && is_active_element_inside(id))
    }

    pub fn register_positioner(&self, id: String) {
        update_signal_if_changed(self.positioner_id, Some(id.clone()));
        self.register_branch(id);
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
        if let Some(dl) = self.dismiss_layer {
            dl.register_branch(branch.clone());
        }
        let already = self
            .branches
            .try_peek()
            .is_ok_and(|list| list.iter().any(|b| b == &branch));
        if already {
            return;
        }
        let mut sig = self.branches;
        if let Ok(mut w) = sig.try_write() {
            w.push(branch);
        }
    }

    pub fn unregister_branch(&self, branch: &str) {
        if let Some(dl) = self.dismiss_layer {
            dl.unregister_branch(branch);
        }
        let exists = self
            .branches
            .try_peek()
            .is_ok_and(|list| list.iter().any(|b| b == branch));
        if !exists {
            return;
        }
        let mut sig = self.branches;
        if let Ok(mut w) = sig.try_write() {
            w.retain(|b| b != branch);
        }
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
            if let Ok(ordered_ids) = query_descendant_order(&root_id, &id_refs)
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
        let (last_id, from_content) = self
            .focus_tracker
            .try_borrow()
            .map(|ft| {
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
                (ft.prev_focused_id.clone(), ft.prev_within_any(&content_ids))
            })
            .unwrap_or((None, false));

        match resolve_focus_proxy_decision(last_id.as_deref(), trigger_id, from_content) {
            NavigationMenuFocusProxyDecision::Enter(side) => {
                item.on_focus_proxy_enter(&self.relationships, side);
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
/// `--positioner-width`/`--positioner-height` on `positioner_id` and `--popup-width`/`--popup-height`
/// on `popup_id`, matching Base UI's `clearFixedSizes(popup, positioner); getCssDimensions(popup)`.
pub fn measure_unconstrained_popup_size(
    popup_id: &str,
    positioner_id: Option<&str>,
    active_content_id: Option<&str>,
) -> Option<NavigationMenuPopupSize> {
    if let Some(doc) = oxidase::dom::Document::current() {
        let measured = if let Some(pos_id) = positioner_id {
            doc.measure_without_style_properties(
                popup_id,
                &[
                    (pos_id, &["--positioner-width", "--positioner-height"]),
                    (popup_id, &["--popup-width", "--popup-height"]),
                ],
            )
        } else {
            doc.measure_without_style_properties(
                popup_id,
                &[(popup_id, &["--popup-width", "--popup-height"])],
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

pub(crate) fn update_signal_if_changed<T: PartialEq + 'static>(mut sig: Signal<T>, next: T) {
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
