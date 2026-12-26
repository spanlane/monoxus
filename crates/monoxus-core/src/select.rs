//! Host-neutral shared [`SelectRuntime`], [`SelectRuntimeState`], [`SelectHostAdapter`],
//! selection/monitor/typeahead logic, and item/group contexts over [`HostHandle`],
//! [`PresenceHandle`], [`FloatingHandle`], [`OverlayDismissLayerHandle`], and
//! [`OverlayFocusScopeHandle`].

use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::keyboard_types::Key;
use dioxus::prelude::*;
use ui_sdk::foundation::overlay::floating::{
    FloatingCollisionAvoidance, FloatingPlacement, FloatingPositionMethod, FloatingReadiness,
    GeometryVars, StickyStrategy,
    serialize_css_custom_properties as sdk_serialize_css_custom_properties,
};
use ui_sdk::foundation::overlay::presence::{PresenceController, PresenceState, TransitionStatus};
use ui_sdk::foundation::typeahead::{TypeaheadBuffer, TypeaheadCandidate, TypeaheadConfig};
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};
use ui_sdk::select::{
    attrs::{
        SelectContentAttributes, SelectItemAttributes, SelectRootAttributes,
        SelectTriggerAttributes,
    },
    registry::{MountedOptionRegistry, SelectItemRegistration},
    relationships::SelectRelationships,
    state::{
        Select, SelectInitialHighlightResolution, compute_item_aligned_position,
        effective_selected_value, is_placeholder_value, is_selected_value,
        resolve_initial_highlight_candidate,
    },
};

pub use ui_sdk::select::types::*;

use crate::{
    foundation::{
        compose::MountedHandle,
        keyboard::{NavKey, is_escape_key, is_ime_composing_key, translate_nav_key},
        overlay::{
            DismissCallbacks, DismissEvent, FloatingHandle, FloatingMonitorSpec,
            FloatingScrollPolicy, OverlayDismissConfig, OverlayDismissLayerHandle,
            OverlayFocusScopeConfig, OverlayFocusScopeHandle, PresenceHandle,
            use_floating_layer_with_host, use_overlay_dismiss_layer_with_host,
            use_overlay_focus_scope_with_host, use_presence_with_keep_mounted_and_host,
        },
        shared::{
            CloseAutoFocusEvent, EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent,
            OpenAutoFocusEvent, PointerDownOutsideEvent, PreventableEvent,
        },
        state::{ChangeOutcome, ControllableSignal, DataState, sync_signal},
    },
    host::{FloatingUpdateMode, FocusRequest, HostHandle, NOOP_HOST, OverlayDismissReason},
};

/// Radix-aligned 10px pointer movement threshold guarding stationary trigger pointerup.
pub const SELECT_TRIGGER_POINTER_MOVE_THRESHOLD_PX: f64 = 10.0;

/// Base UI-aligned 1.0px scroll-edge tolerance for `can_scroll_up` / `can_scroll_down`.
pub const SELECT_SCROLL_EDGE_TOLERANCE_PX: f64 = 1.0;

pub const SELECT_RADIX_COMPATIBILITY_PREFIX: &str = "radix-select";
pub const SELECT_RADIX_ANCHOR_LABEL: &str = "trigger";

const SELECT_TYPEAHEAD_WINDOW_MS: f64 = TypeaheadConfig::SELECT.timeout_ms as f64;

pub type SelectValueChangeHandler = Rc<dyn Fn(Option<String>)>;
pub type SelectValuesChangeHandler = Rc<dyn Fn(Vec<String>)>;
pub type SelectOpenChangeHandler = Rc<dyn Fn(bool)>;
pub type SelectOpenChangeCompleteHandler = Rc<dyn Fn(bool)>;

#[derive(Clone, Copy, PartialEq)]
pub struct SelectItemContext {
    pub value: Signal<String>,
    pub selected: Signal<bool>,
    pub disabled: Signal<bool>,
}

#[derive(Clone, PartialEq)]
pub struct SelectGroupContext {
    pub group_id: String,
    pub label_id: Signal<Option<String>>,
    pub default_label_id: String,
}

/// Host-neutral scroll metrics for a select viewport container.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelectScrollMetrics {
    pub scroll_top: f64,
    pub scroll_left: f64,
    pub client_height: f64,
    pub scroll_height: f64,
    pub can_scroll_up: bool,
    pub can_scroll_down: bool,
}

impl SelectScrollMetrics {
    pub fn can_scroll_up(&self) -> bool {
        self.can_scroll_up || self.scroll_top > SELECT_SCROLL_EDGE_TOLERANCE_PX
    }

    pub fn can_scroll_down(&self) -> bool {
        self.can_scroll_down
            || (self.scroll_top + self.client_height
                < self.scroll_height - SELECT_SCROLL_EDGE_TOLERANCE_PX)
    }
}

/// Narrow substrate adapter for host-specific select operations.
pub trait SelectHostAdapter {
    /// Floating auto-update dispatch mode (`Pull` on DOM, `HostPush` on Canvas).
    fn floating_update_mode(&self) -> FloatingUpdateMode {
        FloatingUpdateMode::Pull
    }

    /// Whether `use_select_runtime_with_host` activates core `FloatingHandle` auto-updates
    /// (`true` on DOM; `false` on GPU when `SelectPositioner` pushes host registrations with
    /// synchronous `on_resolved` initial viewport scroll).
    fn manage_floating_in_lifecycle(&self) -> bool {
        true
    }

    /// Resolves the effective floating position method for the host lane.
    fn resolve_effective_position_method(
        &self,
        requested: Option<FloatingPositionMethod>,
    ) -> FloatingPositionMethod {
        requested.unwrap_or(FloatingPositionMethod::Absolute)
    }

    /// Whether the dismiss layer is registered as modal (`false` on DOM where `ModalLayerHandle`
    /// owns modal shielding; `effective_modal_layer` on GPU).
    fn dismiss_modal(&self, _effective_modal_layer: bool) -> bool {
        false
    }

    /// Focus-outside dismiss behavior (`DismissBehavior::Ignore` on DOM; `outside_behavior` on
    /// GPU).
    fn dismiss_focus_outside(&self, _outside_behavior: DismissBehavior) -> DismissBehavior {
        DismissBehavior::Ignore
    }

    /// Whether `on_escape_key_down` `prevent_default()` preserves `default_bubbles` (`false` on
    /// DOM, `true` on GPU).
    fn escape_prevented_bubbles(&self) -> bool {
        false
    }

    /// Default initial highlight target when opening via pointer (`SelectedOnly` on DOM,
    /// `SelectedOrFirst` on GPU).
    fn default_initial_highlight_target(&self) -> SelectInitialHighlightTarget {
        SelectInitialHighlightTarget::SelectedOnly
    }

    /// Whether `use_select_runtime_with_host` defers close-focus restoration to the `is_open`
    /// effect when `focus_scope.is_some()` (`false` on DOM, `true` on GPU).
    fn defer_close_focus_to_effect(&self) -> bool {
        false
    }

    /// Whether `set_highlighted_with_scroll` requires `FloatingReadiness::Ready` before scrolling
    /// (`true` on DOM, `false` on GPU).
    fn require_ready_to_scroll_highlighted_item(&self) -> bool {
        true
    }

    /// Whether the host bridge owns top-down Escape dispatch (GPU).
    fn is_host_bridge_handling_escape(&self) -> bool {
        false
    }

    /// Ensures `content_id` is registered in the host's active overlay layer stack (DOM).
    fn ensure_active_overlay_layer(&self, _content_id: &str) {}

    /// Removes `content_id` from the host's active overlay layer stack (DOM).
    fn unregister_active_overlay_layer(&self, _content_id: &str) {}

    /// Returns `true` when another overlay already consumed the current Escape press.
    fn is_overlay_escape_consumed(&self) -> bool {
        false
    }

    /// Marks the current Escape press as consumed.
    fn mark_overlay_escape_consumed(&self) {}

    /// Reads scroll metrics for `viewport_id`.
    fn get_scroll_metrics(&self, _viewport_id: &str) -> Option<SelectScrollMetrics> {
        None
    }

    /// Sets absolute scroll position for `viewport_id`.
    fn set_scroll_position(&self, _viewport_id: &str, _left: f64, _top: f64) {}

    /// Scrolls `viewport_id` by `delta_y`, returning `true` when scrolled.
    fn scroll_viewport_by(&self, viewport_id: &str, delta_y: f64) -> bool {
        if let Some(metrics) = self.get_scroll_metrics(viewport_id) {
            let max_scroll = (metrics.scroll_height - metrics.client_height).max(0.0);
            let next_y = (metrics.scroll_top + delta_y).clamp(0.0, max_scroll);
            self.set_scroll_position(viewport_id, metrics.scroll_left, next_y);
            true
        } else {
            false
        }
    }

    /// Scrolls `item_id` into view within `viewport_id` (falling back to `content_id`).
    fn scroll_item_into_view(&self, _viewport_id: &str, _content_id: &str, _item_id: &str) {}

    /// Returns the host viewport/window `(width, height)` in CSS pixels.
    fn viewport_window_size(&self) -> Option<(f64, f64)> {
        None
    }

    /// Fallback query for the first enabled option element ID inside `content_id` (DOM).
    fn query_first_enabled_option_id(&self, _content_id: &str) -> Option<String> {
        None
    }

    /// Returns `true` when `item_id` is enabled in the host tree (not `aria-disabled="true"`).
    fn is_option_enabled_in_host(&self, _item_id: &str) -> bool {
        true
    }

    /// Queries the `data-value` of the first (or last) enabled option inside `content_id` (DOM).
    fn query_option_value_in_host(&self, _content_id: &str, _last: bool) -> Option<String> {
        None
    }

    /// Fallback synchronous floating position calculation when `FloatingHandle` is absent (e.g.
    /// `SelectRuntime::new` headless tests).
    fn compute_fallback_position(&self, _spec: &FloatingMonitorSpec) -> Option<FloatingPlacement> {
        None
    }

    /// Fallback close focus restoration when `focus_scope` is absent.
    fn restore_focus_fallback(&self, host: HostHandle, target_id: &str, was_pointer: bool) {
        let req = if was_pointer {
            FocusRequest::programmatic()
        } else {
            FocusRequest::keyboard()
        };
        host.focus().focus_by_id(target_id, req);
    }

    /// Optional hook invoked when child overlay branches change (GPU focus-scope sync).
    fn sync_child_branches_hook(&self, _runtime: &SelectRuntime, _branches: &[String]) {}
}

/// Default no-op [`SelectHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopSelectHost;

impl SelectHostAdapter for NoopSelectHost {}

/// Shared static [`NoopSelectHost`] instance.
pub static NOOP_SELECT_HOST: NoopSelectHost = NoopSelectHost;

/// Zero-overhead `Copy` dismiss layer wrapper preserving `set_context_branches` and
/// `handle_keydown` for untouched DOM component files while delegating to
/// [`OverlayDismissLayerHandle`].
#[derive(Clone, Copy)]
pub struct SelectDismissHandle {
    inner: OverlayDismissLayerHandle,
    escape_behavior: Signal<DismissBehavior>,
    adapter: &'static dyn SelectHostAdapter,
}

impl PartialEq for SelectDismissHandle {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl SelectDismissHandle {
    pub fn inner(&self) -> OverlayDismissLayerHandle {
        self.inner
    }

    pub fn is_alive(&self) -> bool {
        self.inner.is_alive()
    }

    pub fn is_topmost(&self) -> bool {
        self.inner.is_topmost()
    }

    pub fn set_context_branches(&self, ids: &[String]) {
        self.inner.update_boundaries(ids);
    }

    pub fn sync_branches(&self, branches: &[String]) {
        self.inner.update_boundaries(branches);
    }

    pub fn reset_interaction(&self) {}

    pub fn stop(&self) {
        self.inner.unregister();
    }

    pub fn handle_keydown(&self, evt: &KeyboardEvent) -> bool {
        if !self.inner.is_alive() || is_ime_composing_key(evt) || !is_escape_key(&evt.key()) {
            return false;
        }
        let escape_behavior = self
            .escape_behavior
            .try_peek()
            .map(|g| *g)
            .unwrap_or(DismissBehavior::Close);
        if !escape_behavior.dismisses()
            || self.adapter.is_overlay_escape_consumed()
            || !self.inner.is_topmost()
        {
            return false;
        }

        let bubbles_escape = escape_behavior.bubbles();
        let decision = self.inner.dispatch_reason(OverlayDismissReason::Escape);
        if !decision.consumed {
            return false;
        }
        if !decision.canceled {
            evt.prevent_default();
        }
        if !bubbles_escape && !decision.allow_propagation {
            evt.stop_propagation();
            self.adapter.mark_overlay_escape_consumed();
        }
        true
    }
}

/// Shared reactive and non-reactive state bag for [`SelectRuntime`].
#[derive(Clone, Copy, PartialEq)]
pub struct SelectRuntimeState {
    pub value: Signal<Option<String>>,
    pub value_ctl: Option<ControllableSignal<Option<String>>>,
    pub default_value: Signal<Option<String>>,
    pub values: Signal<Vec<String>>,
    pub values_ctl: Option<ControllableSignal<Vec<String>>>,
    pub default_values: Signal<Vec<String>>,
    pub open: Signal<bool>,
    pub open_ctl: Option<ControllableSignal<bool>>,
    pub disabled: Signal<bool>,
    pub highlighted_value: Signal<Option<String>>,
    pub initial_highlight_pending: Signal<bool>,
    pub initial_highlight_target: CopyValue<SelectInitialHighlightTarget>,
    pub items: Signal<Vec<SelectItemData>>,
    pub registry: Signal<MountedOptionRegistry>,
    pub typeahead: Signal<TypeaheadBuffer>,
    pub last_key_timestamp_ms: Signal<f64>,
    pub position: Signal<SelectPosition>,
    pub item_aligned_position: Signal<Option<ItemAlignedPosition>>,
    pub item_aligned_max_height: Signal<Option<f64>>,
    pub last_open_was_touch: Signal<bool>,
    pub scroll_arrows_mounted_count: CopyValue<usize>,
    pub has_scroll_arrows: Signal<bool>,
    pub trigger_opened_on_pointer_down: CopyValue<bool>,
    pub trigger_pointer_down_pos: Signal<Option<(f64, f64)>>,
    pub trigger_drag_last_pos: CopyValue<Option<(f64, f64)>>,
    pub content_saw_pointer_up: CopyValue<bool>,
    pub value_id: Signal<Option<String>>,
    pub preferred_side: Signal<PlacementSide>,
    pub preferred_align: Signal<PlacementAlign>,
    pub side: Signal<PlacementSide>,
    pub align: Signal<PlacementAlign>,
    pub side_offset: Signal<f32>,
    pub align_offset: Signal<f32>,
    pub avoid_collisions: Signal<bool>,
    pub hide_when_detached: Signal<bool>,
    pub custom_anchor: Signal<Option<String>>,
    pub position_method: Signal<Option<FloatingPositionMethod>>,
    pub prevent_scroll: Signal<bool>,
    pub prevent_overflow_text_selection: Signal<bool>,
    pub force_mount: Signal<bool>,
    pub keep_mounted: Signal<bool>,
    pub collision_boundary: Signal<Option<String>>,
    pub collision_padding: Signal<f32>,
    pub arrow_padding: Signal<f32>,
    pub arrow_id: Signal<Option<String>>,
    pub arrow_dimensions: Signal<(f32, f32)>,
    pub sticky: Signal<Option<StickyStrategy>>,
    pub escape_key_down_behavior: Signal<Option<DismissBehavior>>,
    pub interact_outside_behavior: Signal<Option<DismissBehavior>>,
    pub dir: Signal<Direction>,
    pub reference_hidden: Signal<bool>,
    pub last_dismiss_was_pointer: Signal<bool>,
    pub opened_via_keyboard: Signal<bool>,
    pub pending_restore_focus: CopyValue<bool>,
    pub is_static_content: Signal<bool>,
    pub reset_epoch: Signal<u64>,
    pub trigger_id: Signal<String>,
    pub content_id: Signal<String>,
    pub viewport_id: Signal<String>,
    pub can_scroll_up: Signal<bool>,
    pub can_scroll_down: Signal<bool>,
    pub invalid: Signal<bool>,
    pub root_invalid_override: Signal<Option<bool>>,
    pub on_composite_focus_in: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub on_composite_focus_out: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub on_escape_key_down: CopyValue<Option<EventHandler<EscapeKeyDownEvent>>>,
    pub on_pointer_down_outside: CopyValue<Option<EventHandler<PointerDownOutsideEvent>>>,
    pub on_focus_outside: CopyValue<Option<EventHandler<FocusOutsideEvent>>>,
    pub on_interact_outside: CopyValue<Option<EventHandler<InteractOutsideEvent>>>,
    pub on_open_auto_focus: CopyValue<Option<EventHandler<OpenAutoFocusEvent>>>,
    pub on_close_auto_focus: CopyValue<Option<EventHandler<CloseAutoFocusEvent>>>,
    pub modal: Signal<bool>,
    pub read_only: Signal<bool>,
    pub highlight_item_on_hover: Signal<bool>,
    pub on_item_highlighted: Signal<Option<EventHandler<Option<String>>>>,
    pub trigger_label_id: Signal<Option<String>>,
    pub list_mounted: Signal<bool>,
    pub uses_positioner: Signal<bool>,
    pub positioner_id: Signal<Option<String>>,
    pub backdrop_id: Signal<Option<String>>,
    pub instant_reason: Signal<Option<SelectPopupInstantReason>>,
    pub item_aligned_active: Signal<bool>,
    pub popup_side: Signal<Option<&'static str>>,
    pub transform_origin_override: Signal<Option<String>>,
    pub collision_avoidance: Signal<Option<FloatingCollisionAvoidance>>,
    pub disable_anchor_tracking: Signal<bool>,
    pub final_focus: Signal<Option<String>>,
    pub presence: Option<PresenceHandle>,
    pub presence_fallback: Signal<PresenceController>,
    pub floating: Option<FloatingHandle>,
    pub dismiss: Option<SelectDismissHandle>,
    pub focus_scope: Option<OverlayFocusScopeHandle>,
    pub child_branches: CopyValue<Vec<String>>,
    pub active_focus_scope_id: CopyValue<Option<String>>,
    pub fallback_placement: Signal<Option<FloatingPlacement>>,
    pub fallback_readiness: Signal<FloatingReadiness>,
    pub selected_labels: Signal<BTreeMap<String, String>>,
    pub pressed_item: Signal<Option<PressedSelectItem>>,
    pub suppress_next_click: CopyValue<bool>,
}

/// Host-neutral select runtime managing selection, highlight, typeahead, presence, floating
/// placement, dismiss layering, focus scope, scroll arrows, and attribute projection.
#[derive(Clone)]
pub struct SelectRuntime {
    pub relationships: SelectRelationships,
    pub select: Signal<Select>,
    pub on_value_change: CopyValue<Option<SelectValueChangeHandler>>,
    pub on_values_change: CopyValue<Option<SelectValuesChangeHandler>>,
    pub on_open_change: CopyValue<Option<SelectOpenChangeHandler>>,
    pub on_open_change_complete: CopyValue<Option<SelectOpenChangeCompleteHandler>>,
    host: HostHandle,
    adapter: &'static dyn SelectHostAdapter,
    pub state: SelectRuntimeState,
}

impl PartialEq for SelectRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.relationships == other.relationships
            && self.select == other.select
            && self.host == other.host
            && self.state == other.state
    }
}

/// Initializes a host-neutral [`SelectRuntime`] backed by [`ControllableSignal`]s.
#[allow(clippy::too_many_arguments)]
pub fn use_select_runtime_controllable_with_host(
    select: Select,
    value_ctl: ControllableSignal<Option<String>>,
    values_ctl: ControllableSignal<Vec<String>>,
    open_ctl: ControllableSignal<bool>,
    modal: Option<bool>,
    default_modal: bool,
    on_open_change_complete: Option<EventHandler<bool>>,
    dir: Direction,
    host: HostHandle,
    adapter: &'static dyn SelectHostAdapter,
) -> SelectRuntime {
    let initial_def_val = use_hook(|| {
        if value_ctl.is_controlled() {
            value_ctl.peek()
        } else {
            select
                .default_value()
                .or_else(|| select.value())
                .map(str::to_owned)
        }
    });
    let initial_def_vals = use_hook(|| {
        if values_ctl.is_controlled() {
            values_ctl.peek()
        } else if !select.default_values().is_empty() {
            select.default_values().to_vec()
        } else {
            select.values().to_vec()
        }
    });
    let default_value_sig = use_signal(|| initial_def_val);
    let default_values_sig = use_signal(|| initial_def_vals);

    let on_complete_handler: Option<SelectOpenChangeCompleteHandler> =
        on_open_change_complete.map(|h| Rc::new(move |o: bool| h.call(o)) as _);

    use_select_runtime_inner(
        select,
        value_ctl.signal(),
        Some(value_ctl),
        default_value_sig,
        values_ctl.signal(),
        Some(values_ctl),
        default_values_sig,
        open_ctl.signal(),
        Some(open_ctl),
        modal,
        default_modal,
        None,
        None,
        None,
        on_complete_handler,
        dir,
        host,
        adapter,
    )
}

/// Initializes a host-neutral [`SelectRuntime`] with optional value/values/open callbacks.
#[allow(clippy::too_many_arguments)]
pub fn use_select_runtime_full_with_host<F1, F2, F3, F4>(
    select: Select,
    on_value_change: Option<F1>,
    on_values_change: Option<F2>,
    on_open_change: Option<F3>,
    on_open_change_complete: Option<F4>,
    default_modal: bool,
    dir: Direction,
    sync_open_in_effect: bool,
    host: HostHandle,
    adapter: &'static dyn SelectHostAdapter,
) -> SelectRuntime
where
    F1: Fn(Option<String>) + 'static,
    F2: Fn(Vec<String>) + 'static,
    F3: Fn(bool) + 'static,
    F4: Fn(bool) + 'static,
{
    let synced_val_change: Option<SelectValueChangeHandler> =
        on_value_change.map(|f| Rc::new(f) as SelectValueChangeHandler);
    let synced_vals_change: Option<SelectValuesChangeHandler> =
        on_values_change.map(|f| Rc::new(f) as SelectValuesChangeHandler);
    let synced_open_change: Option<SelectOpenChangeHandler> =
        on_open_change.map(|f| Rc::new(f) as SelectOpenChangeHandler);
    let synced_open_change_complete: Option<SelectOpenChangeCompleteHandler> =
        on_open_change_complete.map(|f| Rc::new(f) as SelectOpenChangeCompleteHandler);

    let initial_val = select.value().map(str::to_owned);
    let initial_def_val = use_hook(|| {
        if select.is_value_controlled() {
            select.value().map(str::to_owned)
        } else {
            select
                .default_value()
                .or_else(|| select.value())
                .map(str::to_owned)
        }
    });
    let initial_vals = select.values().to_vec();
    let initial_def_vals = use_hook(|| {
        if select.is_values_controlled() {
            select.values().to_vec()
        } else if !select.default_values().is_empty() {
            select.default_values().to_vec()
        } else {
            select.values().to_vec()
        }
    });
    let initial_open = select.is_open();

    let mut value_sig = use_signal(|| initial_val);
    let default_value_sig = use_signal(|| initial_def_val);
    let mut values_sig = use_signal(|| initial_vals);
    let default_values_sig = use_signal(|| initial_def_vals);
    let mut open_sig = use_signal(|| initial_open);

    // Synchronous render-time value/values sync (Pattern C controlled mode).
    let mut prev_prop_val = use_hook(|| CopyValue::new(select.value().map(str::to_owned)));
    let mut prev_prop_vals = use_hook(|| CopyValue::new(select.values().to_vec()));

    let next_val = select.value().map(str::to_owned);
    let next_vals = select.values().to_vec();
    if select.is_value_controlled() {
        prev_prop_val.set(next_val.clone());
        sync_signal(&mut value_sig, next_val.clone());
        if select.is_values_controlled() {
            prev_prop_vals.set(next_vals.clone());
            sync_signal(&mut values_sig, next_vals);
        } else {
            let derived_vals = next_val.map(|v| vec![v]).unwrap_or_default();
            prev_prop_vals.set(derived_vals.clone());
            sync_signal(&mut values_sig, derived_vals);
        }
    } else if select.is_values_controlled() {
        prev_prop_vals.set(next_vals.clone());
        sync_signal(&mut values_sig, next_vals.clone());
        let first_val = next_vals.first().cloned();
        prev_prop_val.set(first_val.clone());
        sync_signal(&mut value_sig, first_val);
    } else {
        if prev_prop_val
            .try_read()
            .map(|cur| *cur != next_val)
            .unwrap_or(true)
        {
            prev_prop_val.set(next_val.clone());
            sync_signal(&mut value_sig, next_val);
        }
        if prev_prop_vals
            .try_read()
            .map(|cur| *cur != next_vals)
            .unwrap_or(true)
        {
            prev_prop_vals.set(next_vals.clone());
            sync_signal(&mut values_sig, next_vals);
        }
    }

    let mut prev_prop_open = use_hook(|| CopyValue::new(select.is_open()));
    let prop_open = select.is_open();
    if !sync_open_in_effect
        && prev_prop_open
            .try_read()
            .map(|cur| *cur != prop_open)
            .unwrap_or(true)
    {
        prev_prop_open.set(prop_open);
        sync_signal(&mut open_sig, prop_open);
    }
    use_effect(use_reactive((&prop_open,), move |(next_open,)| {
        if sync_open_in_effect
            && prev_prop_open
                .try_read()
                .map(|cur| *cur != next_open)
                .unwrap_or(true)
        {
            prev_prop_open.set(next_open);
            sync_signal(&mut open_sig, next_open);
        }
    }));

    use_select_runtime_inner(
        select,
        value_sig,
        None,
        default_value_sig,
        values_sig,
        None,
        default_values_sig,
        open_sig,
        None,
        None,
        default_modal,
        synced_val_change,
        synced_vals_change,
        synced_open_change,
        synced_open_change_complete,
        dir,
        host,
        adapter,
    )
}

#[allow(clippy::too_many_arguments)]
fn use_select_runtime_inner(
    select: Select,
    value_sig: Signal<Option<String>>,
    value_ctl: Option<ControllableSignal<Option<String>>>,
    default_value_sig: Signal<Option<String>>,
    values_sig: Signal<Vec<String>>,
    values_ctl: Option<ControllableSignal<Vec<String>>>,
    default_values_sig: Signal<Vec<String>>,
    open_sig: Signal<bool>,
    open_ctl: Option<ControllableSignal<bool>>,
    modal: Option<bool>,
    default_modal: bool,
    synced_val_change: Option<SelectValueChangeHandler>,
    synced_vals_change: Option<SelectValuesChangeHandler>,
    synced_open_change: Option<SelectOpenChangeHandler>,
    synced_open_change_complete: Option<SelectOpenChangeCompleteHandler>,
    dir: Direction,
    host: HostHandle,
    adapter: &'static dyn SelectHostAdapter,
) -> SelectRuntime {
    let initial_registry = select.registry();
    let mut initial_labels = BTreeMap::new();
    for item in select.items() {
        initial_labels.insert(item.value.clone(), item.text.clone());
    }

    let relationships = select.relationships().clone();
    let mut select_sig = use_signal(|| select.clone());
    sync_signal(&mut select_sig, select.clone());

    let mut disabled_sig = use_signal(|| select.is_disabled());
    sync_signal(&mut disabled_sig, select.is_disabled());
    let highlighted_value_sig = use_signal(|| None);
    let initial_highlight_pending_sig = use_signal(|| false);
    let default_hl_target = adapter.default_initial_highlight_target();
    let initial_highlight_target_slot = use_hook(|| CopyValue::new(default_hl_target));
    let items_sig = use_signal(|| select.items().to_vec());
    let mut registry_sig = use_signal(|| initial_registry);
    let typeahead_sig = use_signal(|| TypeaheadBuffer::new(TypeaheadConfig::SELECT));
    let last_key_timestamp_ms_sig = use_signal(|| 0.0);
    let position_sig = use_signal(|| SelectPosition::Popper);
    let item_aligned_position_sig = use_signal(|| None::<ItemAlignedPosition>);
    let item_aligned_max_height_sig = use_signal(|| None::<f64>);
    let last_open_was_touch_sig = use_signal(|| false);
    let scroll_arrows_mounted_count_slot = use_hook(|| CopyValue::new(0_usize));
    let has_scroll_arrows_sig = use_signal(|| false);
    let trigger_opened_on_pointer_down_slot = use_hook(|| CopyValue::new(false));
    let trigger_pointer_down_pos_sig = use_signal(|| None::<(f64, f64)>);
    let trigger_drag_last_pos_slot = use_hook(|| CopyValue::new(None::<(f64, f64)>));
    let content_saw_pointer_up_slot = use_hook(|| CopyValue::new(false));
    let value_id_sig = use_signal(|| None::<String>);
    let preferred_side_sig = use_signal(|| PlacementSide::Bottom);
    let preferred_align_sig = use_signal(|| PlacementAlign::Start);
    let side_sig = use_signal(|| PlacementSide::Bottom);
    let align_sig = use_signal(|| PlacementAlign::Start);
    let side_offset_sig = use_signal(|| 4.0);
    let align_offset_sig = use_signal(|| 0.0);
    let avoid_collisions_sig = use_signal(|| true);
    let hide_when_detached_sig = use_signal(|| false);
    let custom_anchor_sig = use_signal(|| None::<String>);
    let position_method_sig = use_signal(|| None::<FloatingPositionMethod>);
    let prevent_scroll_sig = use_signal(|| false);
    let prevent_overflow_text_selection_sig = use_signal(|| false);
    let force_mount_sig = use_signal(|| false);
    let keep_mounted_sig = use_signal(|| false);
    let collision_boundary_sig = use_signal(|| None::<String>);
    let collision_padding_sig = use_signal(|| 0.0);
    let arrow_padding_sig = use_signal(|| 0.0);
    let arrow_id_sig = use_signal(|| None::<String>);
    let arrow_dimensions_sig = use_signal(|| (10.0_f32, 5.0_f32));
    let sticky_sig = use_signal(|| None::<StickyStrategy>);
    let escape_behavior_sig = use_signal(|| None::<DismissBehavior>);
    let interact_outside_behavior_sig = use_signal(|| None::<DismissBehavior>);
    let mut dir_sig = use_signal(|| dir);
    sync_signal(&mut dir_sig, dir);
    let reference_hidden_sig = use_signal(|| false);
    let last_dismiss_was_pointer_sig = use_signal(|| false);
    let opened_via_keyboard_sig = use_signal(|| true);
    let pending_restore_focus_slot = use_hook(|| CopyValue::new(true));
    let is_static_content_sig = use_signal(|| false);
    let reset_epoch_sig = use_signal(|| 0_u64);

    let next_default_trigger_id = select.relationships().trigger_id().to_owned();
    let next_default_content_id = select.relationships().content_id().to_owned();
    let next_default_viewport_id = select.relationships().viewport_id();
    let mut prev_default_trigger_id = use_hook(|| CopyValue::new(next_default_trigger_id.clone()));
    let mut prev_default_content_id = use_hook(|| CopyValue::new(next_default_content_id.clone()));
    let mut prev_default_viewport_id =
        use_hook(|| CopyValue::new(next_default_viewport_id.clone()));
    let mut trigger_id_sig = use_signal(|| next_default_trigger_id.clone());
    let mut content_id_sig = use_signal(|| next_default_content_id.clone());
    let mut viewport_id_sig = use_signal(|| next_default_viewport_id.clone());
    if prev_default_trigger_id
        .try_read()
        .is_ok_and(|prev| *prev != next_default_trigger_id)
    {
        let prev = prev_default_trigger_id.read().clone();
        prev_default_trigger_id.set(next_default_trigger_id.clone());
        if trigger_id_sig.try_peek().is_ok_and(|cur| *cur == prev) {
            sync_signal(&mut trigger_id_sig, next_default_trigger_id);
        }
    }
    if prev_default_content_id
        .try_read()
        .is_ok_and(|prev| *prev != next_default_content_id)
    {
        let prev = prev_default_content_id.read().clone();
        prev_default_content_id.set(next_default_content_id.clone());
        if content_id_sig.try_peek().is_ok_and(|cur| *cur == prev) {
            sync_signal(&mut content_id_sig, next_default_content_id);
        }
    }
    if prev_default_viewport_id
        .try_read()
        .is_ok_and(|prev| *prev != next_default_viewport_id)
    {
        let prev = prev_default_viewport_id.read().clone();
        prev_default_viewport_id.set(next_default_viewport_id.clone());
        if viewport_id_sig.try_peek().is_ok_and(|cur| *cur == prev) {
            sync_signal(&mut viewport_id_sig, next_default_viewport_id);
        }
    }

    let can_scroll_up_sig = use_signal(|| false);
    let can_scroll_down_sig = use_signal(|| false);
    let invalid_sig = use_signal(|| false);
    let root_invalid_override_sig = use_signal(|| None::<bool>);
    let fallback_placement_sig = use_signal(|| None::<FloatingPlacement>);
    let fallback_readiness_sig = use_signal(FloatingReadiness::default);
    let selected_labels_sig = use_signal(|| initial_labels);
    let pressed_item_sig = use_signal(|| None);
    let presence_fallback_sig = use_signal(|| {
        PresenceController::new(select.presence().desired_present())
            .with_retained_mount(select.presence().retain_mount())
    });

    let on_composite_focus_in_slot = use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));
    let on_composite_focus_out_slot = use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));
    let on_escape_key_down_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<EscapeKeyDownEvent>>));
    let on_pointer_down_outside_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<PointerDownOutsideEvent>>));
    let on_focus_outside_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<FocusOutsideEvent>>));
    let on_interact_outside_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<InteractOutsideEvent>>));
    let on_open_auto_focus_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<OpenAutoFocusEvent>>));
    let on_close_auto_focus_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<CloseAutoFocusEvent>>));
    let mut modal_sig = use_signal(|| modal.unwrap_or(default_modal));
    if let Some(m) = modal {
        sync_signal(&mut modal_sig, m);
    }
    let read_only_sig = use_signal(|| false);
    let highlight_item_on_hover_sig = use_signal(|| true);
    let on_item_highlighted_sig = use_signal(|| None::<EventHandler<Option<String>>>);
    let trigger_label_id_sig = use_signal(|| None::<String>);
    let list_mounted_sig = use_signal(|| false);
    let uses_positioner_sig = use_signal(|| false);
    let positioner_id_sig = use_signal(|| None::<String>);
    let backdrop_id_sig = use_signal(|| None::<String>);
    let instant_reason_sig = use_signal(|| None::<SelectPopupInstantReason>);
    let item_aligned_active_sig = use_signal(|| false);
    let popup_side_sig = use_signal(|| None::<&'static str>);
    let transform_origin_override_sig = use_signal(|| None::<String>);
    let collision_avoidance_sig = use_signal(|| None::<FloatingCollisionAvoidance>);
    let disable_anchor_tracking_sig = use_signal(|| false);
    let final_focus_sig = use_signal(|| None::<String>);
    let child_branches_slot = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let active_focus_scope_id_slot = use_hook(|| CopyValue::new(None::<String>));
    let suppress_next_click_slot = use_hook(|| CopyValue::new(false));

    let mut on_val_change_slot = use_hook(|| CopyValue::new(synced_val_change.clone()));
    on_val_change_slot.set(synced_val_change);
    let mut on_vals_change_slot = use_hook(|| CopyValue::new(synced_vals_change.clone()));
    on_vals_change_slot.set(synced_vals_change);
    let mut on_open_change_slot = use_hook(|| CopyValue::new(synced_open_change.clone()));
    on_open_change_slot.set(synced_open_change);
    let mut on_complete_cb_slot = use_hook(|| CopyValue::new(synced_open_change_complete.clone()));
    on_complete_cb_slot.set(synced_open_change_complete);

    if !select.items().is_empty() && registry_sig.peek().is_empty() {
        registry_sig.set(select.registry());
    }

    let mut rt_slot: CopyValue<Option<SelectRuntime>> = use_hook(|| CopyValue::new(None));

    let content_id = content_id_sig.read().clone();
    let default_content_id = select.relationships().content_id().to_owned();
    let trigger_id = trigger_id_sig.read().clone();
    let uses_positioner = *uses_positioner_sig.read();
    let positioner_id = positioner_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| select.relationships().positioner_id());
    let wrapper_id = if uses_positioner {
        positioner_id.clone()
    } else {
        format!("{content_id}-wrapper")
    };
    let portal_id = format!("{default_content_id}-portal-root");
    let is_open = *open_sig.read();
    let keep_mounted = *keep_mounted_sig.read();

    // 1. Presence (`use_presence_with_keep_mounted_and_host`)
    let presence = use_presence_with_keep_mounted_and_host(
        host,
        is_open,
        &content_id,
        select.presence().retain_mount(),
        keep_mounted,
        Some(EventHandler::new(move |open: bool| {
            if let Some(cb) = on_complete_cb_slot.try_read().ok().and_then(|g| g.clone()) {
                cb(open);
            }
        })),
    );

    // 2. Floating layer (`use_floating_layer_with_host`)
    let should_render = presence.should_render() || *force_mount_sig.read();
    let is_static = *is_static_content_sig.read();
    let effective_anchor = custom_anchor_sig
        .read()
        .clone()
        .unwrap_or_else(|| trigger_id.clone());
    let mut floating_spec = FloatingMonitorSpec::new(effective_anchor, content_id.clone());
    floating_spec.wrapper_id = Some(wrapper_id.clone());
    floating_spec.position_method =
        adapter.resolve_effective_position_method(*position_method_sig.read());
    floating_spec.arrow_id = arrow_id_sig.read().clone();
    floating_spec.arrow_dimensions = Some(*arrow_dimensions_sig.read());
    floating_spec.boundary_id = collision_boundary_sig.read().clone();
    floating_spec.side = *preferred_side_sig.read();
    floating_spec.align = *preferred_align_sig.read();
    floating_spec.direction = *dir_sig.read();
    floating_spec.side_offset = *side_offset_sig.read();
    floating_spec.align_offset = *align_offset_sig.read();
    floating_spec.avoid_collisions = *avoid_collisions_sig.read();
    floating_spec.collision_padding = *collision_padding_sig.read();
    floating_spec.collision_avoidance = *collision_avoidance_sig.read();
    floating_spec.arrow_padding = *arrow_padding_sig.read();
    floating_spec.hide_when_detached = *hide_when_detached_sig.read();
    floating_spec.sticky = *sticky_sig.read() == Some(StickyStrategy::Always);
    floating_spec.namespace = Some("select".to_owned());
    floating_spec.emit_unprefixed_vars = true;
    floating_spec.scroll_policy = FloatingScrollPolicy::Reposition;
    floating_spec.update_mode = adapter.floating_update_mode();

    let floating_active =
        adapter.manage_floating_in_lifecycle() && is_open && should_render && !is_static;
    let floating = use_floating_layer_with_host(host, floating_active, floating_spec, None);

    let presence_state = presence.state();
    let mut aligned_for_clear = item_aligned_position_sig;
    let mut aligned_max_height_for_clear = item_aligned_max_height_sig;
    let mut aligned_active_for_clear = item_aligned_active_sig;
    let mut origin_override_for_clear = transform_origin_override_sig;
    use_effect(use_reactive(
        (&is_open, &presence_state),
        move |(open_now, p_state)| {
            if !open_now && p_state == PresenceState::Unmounted {
                floating.clear();
                if aligned_for_clear.try_peek().is_ok_and(|v| v.is_some())
                    && let Ok(mut w) = aligned_for_clear.try_write()
                {
                    *w = None;
                }
                if aligned_max_height_for_clear
                    .try_peek()
                    .is_ok_and(|v| v.is_some())
                    && let Ok(mut w) = aligned_max_height_for_clear.try_write()
                {
                    *w = None;
                }
                if aligned_active_for_clear.try_peek().is_ok_and(|v| *v)
                    && let Ok(mut w) = aligned_active_for_clear.try_write()
                {
                    *w = false;
                }
                if origin_override_for_clear
                    .try_peek()
                    .is_ok_and(|v| v.is_some())
                    && let Ok(mut w) = origin_override_for_clear.try_write()
                {
                    *w = None;
                }
            }
        },
    ));

    // 3. Focus scope (`use_overlay_focus_scope_with_host`)
    let mut focus_cfg = OverlayFocusScopeConfig::new(content_id.clone());
    let final_focus_target = final_focus_sig
        .read()
        .clone()
        .filter(|s| !s.trim().is_empty());
    focus_cfg.restore_target_id =
        final_focus_target.or_else(|| (!trigger_id.is_empty()).then_some(trigger_id.clone()));
    focus_cfg.auto_focus_on_open = false;
    focus_cfg.restore_focus_on_close = true;
    let focus_scope = use_overlay_focus_scope_with_host(
        host,
        is_open,
        focus_cfg,
        Some(EventHandler::new(move |evt: OpenAutoFocusEvent| {
            if let Some(cb) = on_open_auto_focus_slot
                .try_read()
                .ok()
                .and_then(|s| *s)
            {
                cb.call(evt);
            }
        })),
        Some(EventHandler::new(move |evt: CloseAutoFocusEvent| {
            if let Some(cb) = on_close_auto_focus_slot
                .try_read()
                .ok()
                .and_then(|s| *s)
            {
                cb.call(evt);
            }
        })),
    );

    // 4. Dismissable layer (`use_overlay_dismiss_layer_with_host`)
    let escape_behavior = escape_behavior_sig
        .read()
        .unwrap_or_else(|| select.escape_key_down_behavior());
    let outside_behavior = interact_outside_behavior_sig
        .read()
        .unwrap_or_else(|| select.interact_outside_behavior());
    let effective_modal_layer =
        (uses_positioner && (*modal_sig.read() || *item_aligned_active_sig.read()))
            || *prevent_scroll_sig.read();
    let dismiss_boundaries = if uses_positioner {
        vec![trigger_id.clone(), positioner_id, content_id.clone()]
    } else {
        vec![
            trigger_id.clone(),
            content_id.clone(),
            wrapper_id,
            portal_id,
        ]
    };
    let mut dismiss_cfg = OverlayDismissConfig::new(content_id.clone())
        .with_overlay_id(Some(content_id.clone()))
        .with_trigger_id((!trigger_id.is_empty()).then_some(trigger_id))
        .with_boundaries(dismiss_boundaries)
        .with_modal(adapter.dismiss_modal(effective_modal_layer))
        .with_disable_outside_pointer_events(false)
        .with_escape_behavior(escape_behavior)
        .with_pointer_down_outside_behavior(outside_behavior)
        .with_focus_outside_behavior(adapter.dismiss_focus_outside(outside_behavior));
    dismiss_cfg.escape_prevented_bubbles = adapter.escape_prevented_bubbles();

    let dismiss_callbacks = DismissCallbacks {
        on_escape_key_down: Some(EventHandler::new(move |evt| {
            if let Some(cb) = on_escape_key_down_slot.try_read().ok().and_then(|s| *s) {
                cb.call(evt);
            }
        })),
        on_pointer_down_outside: Some(EventHandler::new(move |evt| {
            if let Some(cb) = on_pointer_down_outside_slot
                .try_read()
                .ok()
                .and_then(|s| *s)
            {
                cb.call(evt);
            }
        })),
        on_focus_outside: Some(EventHandler::new(move |evt| {
            if let Some(cb) = on_focus_outside_slot.try_read().ok().and_then(|s| *s) {
                cb.call(evt);
            }
        })),
        on_interact_outside: Some(EventHandler::new(move |evt| {
            if let Some(cb) = on_interact_outside_slot.try_read().ok().and_then(|s| *s) {
                cb.call(evt);
            }
        })),
        on_dismiss: None,
    };
    let on_dismiss_details = Some(EventHandler::new(
        move |(evt, change_evt): (DismissEvent, ChangeEvent<bool>)| {
            let Some(rt) = rt_slot.try_read().ok().and_then(|g| g.clone()) else {
                return;
            };
            match evt {
                DismissEvent::Escape => {
                    rt.clear_pointer_dismiss();
                    let _ = rt.close_dropdown_with_event(true, &change_evt);
                }
                DismissEvent::PointerDownOutside => {
                    rt.mark_pointer_dismiss();
                    let _ = rt.close_dropdown_with_event(true, &change_evt);
                }
                DismissEvent::FocusOutside => {
                    rt.clear_pointer_dismiss();
                    let _ = rt.close_dropdown_with_event(false, &change_evt);
                }
            }
        },
    ));
    let dismiss_inner = use_overlay_dismiss_layer_with_host(
        host,
        is_open,
        dismiss_cfg,
        dismiss_callbacks,
        on_dismiss_details,
    );
    let mut escape_behavior_handle_sig = use_signal(|| escape_behavior);
    sync_signal(&mut escape_behavior_handle_sig, escape_behavior);
    let dismiss = SelectDismissHandle {
        inner: dismiss_inner,
        escape_behavior: escape_behavior_handle_sig,
        adapter,
    };

    // 5. Open/close transition side-effects & deferred close-focus restoration
    let defer_close_focus = adapter.defer_close_focus_to_effect();
    let mut prev_is_open = use_hook(|| CopyValue::new(is_open));
    use_effect(use_reactive((&is_open,), move |(open_now,)| {
        let was_open = prev_is_open.try_read().map(|g| *g).unwrap_or(open_now);
        if was_open == open_now {
            return;
        }
        prev_is_open.set(open_now);
        let Some(rt) = rt_slot.try_read().ok().and_then(|g| g.clone()) else {
            return;
        };
        if open_ctl.is_some_and(|c| c.is_controlled()) {
            if open_now {
                rt.apply_open_side_effects();
            } else {
                let restore = rt
                    .state
                    .pending_restore_focus
                    .try_read()
                    .map(|g| *g)
                    .unwrap_or(true);
                let mut pending = rt.state.pending_restore_focus;
                let _ = pending.try_write().map(|mut w| *w = true);
                rt.apply_close_side_effects(restore);
                if defer_close_focus {
                    rt.run_deferred_close_focus(restore);
                }
            }
        } else if !open_now && defer_close_focus {
            let restore = rt
                .state
                .pending_restore_focus
                .try_read()
                .map(|g| *g)
                .unwrap_or(true);
            let mut pending = rt.state.pending_restore_focus;
            let _ = pending.try_write().map(|mut w| *w = true);
            rt.run_deferred_close_focus(restore);
        }
    }));

    let state = SelectRuntimeState {
        value: value_sig,
        value_ctl,
        default_value: default_value_sig,
        values: values_sig,
        values_ctl,
        default_values: default_values_sig,
        open: open_sig,
        open_ctl,
        disabled: disabled_sig,
        highlighted_value: highlighted_value_sig,
        initial_highlight_pending: initial_highlight_pending_sig,
        initial_highlight_target: initial_highlight_target_slot,
        items: items_sig,
        registry: registry_sig,
        typeahead: typeahead_sig,
        last_key_timestamp_ms: last_key_timestamp_ms_sig,
        position: position_sig,
        item_aligned_position: item_aligned_position_sig,
        item_aligned_max_height: item_aligned_max_height_sig,
        last_open_was_touch: last_open_was_touch_sig,
        scroll_arrows_mounted_count: scroll_arrows_mounted_count_slot,
        has_scroll_arrows: has_scroll_arrows_sig,
        trigger_opened_on_pointer_down: trigger_opened_on_pointer_down_slot,
        trigger_pointer_down_pos: trigger_pointer_down_pos_sig,
        trigger_drag_last_pos: trigger_drag_last_pos_slot,
        content_saw_pointer_up: content_saw_pointer_up_slot,
        value_id: value_id_sig,
        preferred_side: preferred_side_sig,
        preferred_align: preferred_align_sig,
        side: side_sig,
        align: align_sig,
        side_offset: side_offset_sig,
        align_offset: align_offset_sig,
        avoid_collisions: avoid_collisions_sig,
        hide_when_detached: hide_when_detached_sig,
        custom_anchor: custom_anchor_sig,
        position_method: position_method_sig,
        prevent_scroll: prevent_scroll_sig,
        prevent_overflow_text_selection: prevent_overflow_text_selection_sig,
        force_mount: force_mount_sig,
        keep_mounted: keep_mounted_sig,
        collision_boundary: collision_boundary_sig,
        collision_padding: collision_padding_sig,
        arrow_padding: arrow_padding_sig,
        arrow_id: arrow_id_sig,
        arrow_dimensions: arrow_dimensions_sig,
        sticky: sticky_sig,
        escape_key_down_behavior: escape_behavior_sig,
        interact_outside_behavior: interact_outside_behavior_sig,
        dir: dir_sig,
        reference_hidden: reference_hidden_sig,
        last_dismiss_was_pointer: last_dismiss_was_pointer_sig,
        opened_via_keyboard: opened_via_keyboard_sig,
        pending_restore_focus: pending_restore_focus_slot,
        is_static_content: is_static_content_sig,
        reset_epoch: reset_epoch_sig,
        trigger_id: trigger_id_sig,
        content_id: content_id_sig,
        viewport_id: viewport_id_sig,
        can_scroll_up: can_scroll_up_sig,
        can_scroll_down: can_scroll_down_sig,
        invalid: invalid_sig,
        root_invalid_override: root_invalid_override_sig,
        on_composite_focus_in: on_composite_focus_in_slot,
        on_composite_focus_out: on_composite_focus_out_slot,
        on_escape_key_down: on_escape_key_down_slot,
        on_pointer_down_outside: on_pointer_down_outside_slot,
        on_focus_outside: on_focus_outside_slot,
        on_interact_outside: on_interact_outside_slot,
        on_open_auto_focus: on_open_auto_focus_slot,
        on_close_auto_focus: on_close_auto_focus_slot,
        modal: modal_sig,
        read_only: read_only_sig,
        highlight_item_on_hover: highlight_item_on_hover_sig,
        on_item_highlighted: on_item_highlighted_sig,
        trigger_label_id: trigger_label_id_sig,
        list_mounted: list_mounted_sig,
        uses_positioner: uses_positioner_sig,
        positioner_id: positioner_id_sig,
        backdrop_id: backdrop_id_sig,
        instant_reason: instant_reason_sig,
        item_aligned_active: item_aligned_active_sig,
        popup_side: popup_side_sig,
        transform_origin_override: transform_origin_override_sig,
        collision_avoidance: collision_avoidance_sig,
        disable_anchor_tracking: disable_anchor_tracking_sig,
        final_focus: final_focus_sig,
        presence: Some(presence),
        presence_fallback: presence_fallback_sig,
        floating: Some(floating),
        dismiss: Some(dismiss),
        focus_scope: Some(focus_scope),
        child_branches: child_branches_slot,
        active_focus_scope_id: active_focus_scope_id_slot,
        fallback_placement: fallback_placement_sig,
        fallback_readiness: fallback_readiness_sig,
        selected_labels: selected_labels_sig,
        pressed_item: pressed_item_sig,
        suppress_next_click: suppress_next_click_slot,
    };

    let runtime = SelectRuntime {
        relationships,
        select: select_sig,
        on_value_change: on_val_change_slot,
        on_values_change: on_vals_change_slot,
        on_open_change: on_open_change_slot,
        on_open_change_complete: on_complete_cb_slot,
        host,
        adapter,
        state,
    };
    rt_slot.set(Some(runtime.clone()));

    runtime
}

impl SelectRuntime {
    /// Creates a headless [`SelectRuntime`] outside a Dioxus component hook (for unit/whitebox
    /// tests and SSR).
    pub fn new_with_host(
        select: Select,
        default_modal: bool,
        host: HostHandle,
        adapter: &'static dyn SelectHostAdapter,
    ) -> Self {
        let initial_val = select.value().map(str::to_owned);
        let initial_def_val = select.default_value().map(str::to_owned);
        let initial_vals = select.values().to_vec();
        let initial_def_vals = select.default_values().to_vec();
        let initial_open = select.is_open();
        let initial_registry = select.registry();
        let mut initial_labels = BTreeMap::new();
        for item in select.items() {
            initial_labels.insert(item.value.clone(), item.text.clone());
        }

        let state = SelectRuntimeState {
            value: Signal::new(initial_val),
            value_ctl: None,
            default_value: Signal::new(initial_def_val),
            values: Signal::new(initial_vals),
            values_ctl: None,
            default_values: Signal::new(initial_def_vals),
            open: Signal::new(initial_open),
            open_ctl: None,
            disabled: Signal::new(select.is_disabled()),
            highlighted_value: Signal::new(None),
            initial_highlight_pending: Signal::new(false),
            initial_highlight_target: CopyValue::new(adapter.default_initial_highlight_target()),
            items: Signal::new(select.items().to_vec()),
            registry: Signal::new(initial_registry),
            typeahead: Signal::new(TypeaheadBuffer::new(TypeaheadConfig::SELECT)),
            last_key_timestamp_ms: Signal::new(0.0),
            position: Signal::new(SelectPosition::Popper),
            item_aligned_position: Signal::new(None),
            item_aligned_max_height: Signal::new(None),
            last_open_was_touch: Signal::new(false),
            scroll_arrows_mounted_count: CopyValue::new(0),
            has_scroll_arrows: Signal::new(false),
            trigger_opened_on_pointer_down: CopyValue::new(false),
            trigger_pointer_down_pos: Signal::new(None),
            trigger_drag_last_pos: CopyValue::new(None),
            content_saw_pointer_up: CopyValue::new(false),
            value_id: Signal::new(None),
            preferred_side: Signal::new(PlacementSide::Bottom),
            preferred_align: Signal::new(PlacementAlign::Start),
            side: Signal::new(PlacementSide::Bottom),
            align: Signal::new(PlacementAlign::Start),
            side_offset: Signal::new(4.0),
            align_offset: Signal::new(0.0),
            avoid_collisions: Signal::new(true),
            hide_when_detached: Signal::new(false),
            custom_anchor: Signal::new(None),
            position_method: Signal::new(None),
            prevent_scroll: Signal::new(false),
            prevent_overflow_text_selection: Signal::new(false),
            force_mount: Signal::new(false),
            keep_mounted: Signal::new(false),
            collision_boundary: Signal::new(None),
            collision_padding: Signal::new(0.0),
            arrow_padding: Signal::new(0.0),
            arrow_id: Signal::new(None),
            arrow_dimensions: Signal::new((10.0, 5.0)),
            sticky: Signal::new(None),
            escape_key_down_behavior: Signal::new(None),
            interact_outside_behavior: Signal::new(None),
            dir: Signal::new(Direction::Ltr),
            reference_hidden: Signal::new(false),
            last_dismiss_was_pointer: Signal::new(false),
            opened_via_keyboard: Signal::new(true),
            pending_restore_focus: CopyValue::new(true),
            is_static_content: Signal::new(false),
            reset_epoch: Signal::new(0),
            trigger_id: Signal::new(select.relationships().trigger_id().to_owned()),
            content_id: Signal::new(select.relationships().content_id().to_owned()),
            viewport_id: Signal::new(select.relationships().viewport_id()),
            can_scroll_up: Signal::new(false),
            can_scroll_down: Signal::new(false),
            invalid: Signal::new(false),
            root_invalid_override: Signal::new(None),
            on_composite_focus_in: CopyValue::new(None),
            on_composite_focus_out: CopyValue::new(None),
            on_escape_key_down: CopyValue::new(None),
            on_pointer_down_outside: CopyValue::new(None),
            on_focus_outside: CopyValue::new(None),
            on_interact_outside: CopyValue::new(None),
            on_open_auto_focus: CopyValue::new(None),
            on_close_auto_focus: CopyValue::new(None),
            modal: Signal::new(default_modal),
            read_only: Signal::new(false),
            highlight_item_on_hover: Signal::new(true),
            on_item_highlighted: Signal::new(None),
            trigger_label_id: Signal::new(None),
            list_mounted: Signal::new(false),
            uses_positioner: Signal::new(false),
            positioner_id: Signal::new(None),
            backdrop_id: Signal::new(None),
            instant_reason: Signal::new(None),
            item_aligned_active: Signal::new(false),
            popup_side: Signal::new(None),
            transform_origin_override: Signal::new(None),
            collision_avoidance: Signal::new(None),
            disable_anchor_tracking: Signal::new(false),
            final_focus: Signal::new(None),
            presence: None,
            presence_fallback: Signal::new(
                PresenceController::new(select.presence().desired_present())
                    .with_retained_mount(select.presence().retain_mount()),
            ),
            floating: None,
            dismiss: None,
            focus_scope: None,
            child_branches: CopyValue::new(Vec::new()),
            active_focus_scope_id: CopyValue::new(None),
            fallback_placement: Signal::new(None),
            fallback_readiness: Signal::new(FloatingReadiness::default()),
            selected_labels: Signal::new(initial_labels),
            pressed_item: Signal::new(None),
            suppress_next_click: CopyValue::new(false),
        };

        let relationships = select.relationships().clone();
        Self {
            relationships,
            select: Signal::new(select),
            on_value_change: CopyValue::new(None),
            on_values_change: CopyValue::new(None),
            on_open_change: CopyValue::new(None),
            on_open_change_complete: CopyValue::new(None),
            host,
            adapter,
            state,
        }
    }

    pub fn new(select: Select) -> Self {
        Self::new_with_host(select, true, NOOP_HOST, &NOOP_SELECT_HOST)
    }

    pub fn host(&self) -> HostHandle {
        self.host
    }

    pub fn select(&self) -> Select {
        self.select.read().clone()
    }

    pub fn relationships(&self) -> &SelectRelationships {
        &self.relationships
    }

    pub fn default_trigger_id(&self) -> String {
        self.select.read().relationships().trigger_id().to_owned()
    }

    pub fn default_content_id(&self) -> String {
        self.select.read().relationships().content_id().to_owned()
    }

    pub fn default_viewport_id(&self) -> String {
        self.select.read().relationships().viewport_id()
    }

    pub fn current_trigger_id(&self) -> String {
        self.state.trigger_id.read().clone()
    }

    pub fn set_trigger_id(&self, id: String) {
        let normalized = if id.trim().is_empty() {
            self.default_trigger_id()
        } else {
            id
        };
        let mut sig = self.state.trigger_id;
        sync_signal(&mut sig, normalized);
    }

    pub fn current_content_id(&self) -> String {
        self.state.content_id.read().clone()
    }

    pub fn set_content_id(&self, id: String) {
        let normalized = if id.trim().is_empty() {
            self.default_content_id()
        } else {
            id
        };
        if let Some(fs) = self.state.focus_scope {
            fs.rename_container_id(&normalized);
        }
        let mut sig = self.state.content_id;
        sync_signal(&mut sig, normalized);
    }

    pub fn current_viewport_id(&self) -> String {
        self.state.viewport_id.read().clone()
    }

    pub fn viewport_dom_id(&self) -> String {
        self.current_viewport_id()
    }

    pub fn set_viewport_id(&self, id: String) {
        let normalized = if id.trim().is_empty() {
            self.default_viewport_id()
        } else {
            id
        };
        let mut sig = self.state.viewport_id;
        sync_signal(&mut sig, normalized);
    }

    pub fn register_viewport(&self, id: impl Into<String>) {
        self.set_viewport_id(id.into());
    }

    pub fn unregister_viewport(&self, id: &str) {
        let fallback = self.default_viewport_id();
        if self
            .state
            .viewport_id
            .try_peek()
            .is_ok_and(|cur| cur.as_str() == id)
        {
            self.set_viewport_id(fallback);
        }
    }

    pub fn value_id(&self) -> Option<String> {
        self.state.value_id.read().clone()
    }

    pub fn set_value_id(&self, id: Option<String>) {
        let mut sig = self.state.value_id;
        sync_signal(&mut sig, id);
    }

    pub fn position(&self) -> SelectPosition {
        *self.state.position.read()
    }

    pub fn set_position(&self, position: SelectPosition) {
        let mut sig = self.state.position;
        sync_signal(&mut sig, position);
        if position.is_popper() {
            self.set_item_aligned_position(None);
        }
    }

    pub fn item_aligned_position(&self) -> Option<ItemAlignedPosition> {
        *self.state.item_aligned_position.read()
    }

    pub fn item_aligned_max_height(&self) -> Option<f64> {
        *self.state.item_aligned_max_height.read()
    }

    pub fn set_item_aligned_position(&self, pos: Option<ItemAlignedPosition>) {
        if pos.is_none() {
            let mut max_h_sig = self.state.item_aligned_max_height;
            if max_h_sig.try_peek().is_ok_and(|v| v.is_some())
                && let Ok(mut w) = max_h_sig.try_write()
            {
                *w = None;
            }
        }
        let mut sig = self.state.item_aligned_position;
        let should_write = match (sig.try_peek().ok().and_then(|g| *g), pos) {
            (None, None) => false,
            (Some(prev), Some(next)) => {
                prev.fell_back_to_popper != next.fell_back_to_popper
                    || (prev.top - next.top).abs() > 0.5
                    || (prev.left - next.left).abs() > 0.5
                    || (prev.min_width - next.min_width).abs() > 0.5
                    || (prev.height - next.height).abs() > 0.5
                    || (prev.scroll_top - next.scroll_top).abs() > 0.5
                    || (prev.transform_origin_y_percent - next.transform_origin_y_percent).abs()
                        > 0.1
            }
            _ => true,
        };
        if should_write && let Ok(mut w) = sig.try_write() {
            *w = pos;
        }
        let is_active = pos.is_some_and(|p| !p.fell_back_to_popper);
        let mut active_sig = self.state.item_aligned_active;
        sync_signal(&mut active_sig, is_active);
        let next_origin = pos
            .filter(|p| !p.fell_back_to_popper)
            .map(|p| format!("50% {}%", p.transform_origin_y_percent));
        let mut origin_sig = self.state.transform_origin_override;
        sync_signal(&mut origin_sig, next_origin);
    }

    pub fn is_modal(&self) -> bool {
        *self.state.modal.read()
    }

    pub fn set_modal(&self, modal: bool) {
        let mut sig = self.state.modal;
        sync_signal(&mut sig, modal);
    }

    pub fn effective_modal_layer(&self) -> bool {
        (self.uses_positioner() && (self.is_modal() || self.item_aligned_active()))
            || self.prevent_scroll()
    }

    pub fn effective_modal_layer_untracked(&self) -> bool {
        let uses_pos = self.state.uses_positioner.try_peek().is_ok_and(|v| *v);
        let modal = self.state.modal.try_peek().is_ok_and(|v| *v);
        let aligned = self.state.item_aligned_active.try_peek().is_ok_and(|v| *v);
        let prevent_scroll = self.state.prevent_scroll.try_peek().is_ok_and(|v| *v);
        (uses_pos && (modal || aligned)) || prevent_scroll
    }

    pub fn is_read_only(&self) -> bool {
        *self.state.read_only.read()
    }

    pub fn set_read_only(&self, read_only: bool) {
        let mut sig = self.state.read_only;
        sync_signal(&mut sig, read_only);
    }

    pub fn highlight_item_on_hover(&self) -> bool {
        *self.state.highlight_item_on_hover.read()
    }

    pub fn set_highlight_item_on_hover(&self, enabled: bool) {
        let mut sig = self.state.highlight_item_on_hover;
        sync_signal(&mut sig, enabled);
    }

    pub fn set_on_item_highlighted(&self, cb: Option<EventHandler<Option<String>>>) {
        let mut sig = self.state.on_item_highlighted;
        sync_signal(&mut sig, cb);
    }

    pub fn trigger_label_id(&self) -> Option<String> {
        self.state.trigger_label_id.read().clone()
    }

    pub fn register_trigger_label(&self, id: String) {
        let mut sig = self.state.trigger_label_id;
        sync_signal(&mut sig, Some(id));
    }

    pub fn unregister_trigger_label(&self, id: &str) {
        let mut sig = self.state.trigger_label_id;
        if sig.try_peek().is_ok_and(|cur| cur.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn is_list_mounted(&self) -> bool {
        *self.state.list_mounted.read()
    }

    pub fn register_list(&self) {
        let mut sig = self.state.list_mounted;
        sync_signal(&mut sig, true);
    }

    pub fn unregister_list(&self) {
        let mut sig = self.state.list_mounted;
        if sig.try_peek().is_ok_and(|cur| *cur)
            && let Ok(mut w) = sig.try_write()
        {
            *w = false;
        }
    }

    pub fn uses_positioner(&self) -> bool {
        *self.state.uses_positioner.read()
    }

    pub fn set_uses_positioner(&self, uses: bool) {
        let mut sig = self.state.uses_positioner;
        sync_signal(&mut sig, uses);
    }

    pub fn positioner_id(&self) -> Option<String> {
        self.state.positioner_id.read().clone()
    }

    pub fn set_positioner_id(&self, id: Option<String>) {
        let mut sig = self.state.positioner_id;
        sync_signal(&mut sig, id);
    }

    pub fn backdrop_id(&self) -> Option<String> {
        self.state.backdrop_id.read().clone()
    }

    pub fn set_backdrop_id(&self, id: Option<String>) {
        let mut sig = self.state.backdrop_id;
        sync_signal(&mut sig, id);
    }

    pub fn instant_reason(&self) -> Option<SelectPopupInstantReason> {
        *self.state.instant_reason.read()
    }

    pub fn set_instant_reason(&self, reason: Option<SelectPopupInstantReason>) {
        let mut sig = self.state.instant_reason;
        sync_signal(&mut sig, reason);
    }

    pub fn item_aligned_active(&self) -> bool {
        *self.state.item_aligned_active.read()
    }

    pub fn set_item_aligned_active(&self, active: bool) {
        let mut sig = self.state.item_aligned_active;
        sync_signal(&mut sig, active);
    }

    pub fn popup_side(&self) -> Option<&'static str> {
        *self.state.popup_side.read()
    }

    pub fn set_popup_side(&self, side: Option<&'static str>) {
        let mut sig = self.state.popup_side;
        sync_signal(&mut sig, side);
    }

    pub fn transform_origin_override(&self) -> Option<String> {
        self.state.transform_origin_override.read().clone()
    }

    pub fn set_transform_origin_override(&self, origin: Option<String>) {
        let mut sig = self.state.transform_origin_override;
        sync_signal(&mut sig, origin);
    }

    pub fn collision_avoidance(&self) -> Option<FloatingCollisionAvoidance> {
        *self.state.collision_avoidance.read()
    }

    pub fn set_collision_avoidance(&self, avoidance: Option<FloatingCollisionAvoidance>) {
        let mut sig = self.state.collision_avoidance;
        sync_signal(&mut sig, avoidance);
    }

    pub fn disable_anchor_tracking(&self) -> bool {
        *self.state.disable_anchor_tracking.read()
    }

    pub fn set_disable_anchor_tracking(&self, disable: bool) {
        let mut sig = self.state.disable_anchor_tracking;
        sync_signal(&mut sig, disable);
    }

    pub fn final_focus(&self) -> Option<String> {
        self.state.final_focus.read().clone()
    }

    pub fn set_final_focus(&self, target: Option<String>) {
        let mut sig = self.state.final_focus;
        sync_signal(&mut sig, target);
    }

    pub fn set_on_focus_outside(&self, cb: Option<EventHandler<FocusOutsideEvent>>) {
        let mut slot = self.state.on_focus_outside;
        slot.set(cb);
    }

    pub fn set_on_interact_outside(&self, cb: Option<EventHandler<InteractOutsideEvent>>) {
        let mut slot = self.state.on_interact_outside;
        slot.set(cb);
    }

    pub fn set_on_open_auto_focus(&self, cb: Option<EventHandler<OpenAutoFocusEvent>>) {
        let mut slot = self.state.on_open_auto_focus;
        slot.set(cb);
    }

    pub fn set_last_open_was_touch(&self, is_touch: bool) {
        let mut sig = self.state.last_open_was_touch;
        sync_signal(&mut sig, is_touch);
    }

    pub fn last_open_was_touch(&self) -> bool {
        *self.state.last_open_was_touch.read()
    }

    pub fn last_open_was_touch_untracked(&self) -> bool {
        self.state
            .last_open_was_touch
            .try_peek()
            .map(|v| *v)
            .unwrap_or(false)
    }

    pub fn register_scroll_arrow(&self) {
        let mut count = self.state.scroll_arrows_mounted_count;
        let next = count.try_read().map(|c| c.saturating_add(1)).unwrap_or(1);
        let _ = count.try_write().map(|mut c| *c = next);
        let mut has_sig = self.state.has_scroll_arrows;
        sync_signal(&mut has_sig, next > 0);
    }

    pub fn unregister_scroll_arrow(&self) {
        let mut count = self.state.scroll_arrows_mounted_count;
        let next = count.try_read().map(|c| c.saturating_sub(1)).unwrap_or(0);
        let _ = count.try_write().map(|mut c| *c = next);
        let mut has_sig = self.state.has_scroll_arrows;
        if has_sig.try_peek().is_ok_and(|cur| *cur != (next > 0))
            && let Ok(mut w) = has_sig.try_write()
        {
            *w = next > 0;
        }
    }

    pub fn has_scroll_arrows(&self) -> bool {
        *self.state.has_scroll_arrows.read()
    }

    pub fn should_hide_native_scrollbar(&self) -> bool {
        self.has_scroll_arrows() && !self.last_open_was_touch()
    }

    pub fn set_trigger_opened_on_pointer_down(&self, handled: bool) {
        let mut slot = self.state.trigger_opened_on_pointer_down;
        if let Ok(mut w) = slot.try_write() {
            *w = handled;
        }
    }

    pub fn take_trigger_opened_on_pointer_down(&self) -> bool {
        let mut slot = self.state.trigger_opened_on_pointer_down;
        slot.try_write()
            .map(|mut w| {
                let prev = *w;
                *w = false;
                prev
            })
            .unwrap_or(false)
    }

    pub fn set_trigger_pointer_down_pos(&self, pos: Option<(f64, f64)>) {
        let mut sig = self.state.trigger_pointer_down_pos;
        sync_signal(&mut sig, pos);
        let mut last = self.state.trigger_drag_last_pos;
        if let Ok(mut w) = last.try_write() {
            *w = pos;
        }
        let mut saw = self.state.content_saw_pointer_up;
        if let Ok(mut w) = saw.try_write() {
            *w = false;
        }
    }

    pub fn clear_trigger_pointer_down_pos(&self) {
        let mut sig = self.state.trigger_pointer_down_pos;
        if sig.try_peek().is_ok_and(|cur| cur.is_some())
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
        let mut last = self.state.trigger_drag_last_pos;
        if let Ok(mut w) = last.try_write() {
            *w = None;
        }
    }

    pub fn trigger_pointer_down_pos(&self) -> Option<(f64, f64)> {
        *self.state.trigger_pointer_down_pos.read()
    }

    pub fn trigger_pointer_down_pos_untracked(&self) -> Option<(f64, f64)> {
        self.state
            .trigger_pointer_down_pos
            .try_peek()
            .ok()
            .and_then(|g| *g)
    }

    pub fn record_trigger_drag_pos(&self, x: f64, y: f64) {
        if self.trigger_pointer_down_pos_untracked().is_none() {
            return;
        }
        let mut last = self.state.trigger_drag_last_pos;
        if let Ok(mut w) = last.try_write() {
            *w = Some((x, y));
        }
    }

    pub fn trigger_drag_exceeds_threshold(&self, x: f64, y: f64) -> bool {
        let Some((down_x, down_y)) = self.trigger_pointer_down_pos_untracked() else {
            return false;
        };
        let dx = (x.round() - down_x.round()).abs();
        let dy = (y.round() - down_y.round()).abs();
        dx > SELECT_TRIGGER_POINTER_MOVE_THRESHOLD_PX
            || dy > SELECT_TRIGGER_POINTER_MOVE_THRESHOLD_PX
    }

    pub fn last_trigger_drag_exceeds_threshold(&self) -> bool {
        let Some((x, y)) = self
            .state
            .trigger_drag_last_pos
            .try_read()
            .ok()
            .and_then(|g| *g)
        else {
            return false;
        };
        self.trigger_drag_exceeds_threshold(x, y)
    }

    pub fn mark_content_saw_pointer_up(&self) {
        let mut saw = self.state.content_saw_pointer_up;
        if let Ok(mut w) = saw.try_write() {
            *w = true;
        }
    }

    pub fn take_content_saw_pointer_up(&self) -> bool {
        let mut saw = self.state.content_saw_pointer_up;
        saw.try_write()
            .map(|mut w| {
                let prev = *w;
                *w = false;
                prev
            })
            .unwrap_or(false)
    }

    pub fn set_initial_highlight_target(&self, target: SelectInitialHighlightTarget) {
        let mut slot = self.state.initial_highlight_target;
        if let Ok(mut w) = slot.try_write() {
            *w = target;
        }
    }

    pub fn initial_highlight_target(&self) -> SelectInitialHighlightTarget {
        self.state
            .initial_highlight_target
            .try_read()
            .map(|v| *v)
            .unwrap_or_else(|_| self.adapter.default_initial_highlight_target())
    }

    fn item_aligned_target_item_id(&self, content_id: &str) -> Option<String> {
        let mode = self.select.read().mode();
        let val_opt = self.value();
        let vals = self.values();
        if let Some(val) = effective_selected_value(mode, val_opt.as_deref(), &vals) {
            let id = self.item_dom_id(&val);
            if self
                .host
                .overlay_pointer()
                .element_rect(&id)
                .is_some_and(|r| r.height > 0.0)
            {
                return Some(id);
            }
        }
        {
            let reg = self.state.registry.read();
            for item in reg.active_items() {
                if !item.disabled
                    && self
                        .host
                        .overlay_pointer()
                        .element_rect(&item.id)
                        .is_some_and(|r| r.height > 0.0)
                {
                    return Some(item.id.clone());
                }
            }
            for item in reg.active_items() {
                if self
                    .host
                    .overlay_pointer()
                    .element_rect(&item.id)
                    .is_some_and(|r| r.height > 0.0)
                {
                    return Some(item.id.clone());
                }
            }
        }
        {
            let items = self.state.items.read();
            for item in items.iter().filter(|i| !i.disabled) {
                let id = self.relationships().item_id(&item.value);
                if self
                    .host
                    .overlay_pointer()
                    .element_rect(&id)
                    .is_some_and(|r| r.height > 0.0)
                {
                    return Some(id);
                }
            }
        }
        self.adapter.query_first_enabled_option_id(content_id)
    }

    /// Measures trigger, value, content, viewport, and selected (or first) item rects and computes
    /// Radix-style [`SelectPosition::ItemAligned`] placement with clean Popper fallback.
    pub fn compute_and_apply_item_aligned_position(
        &self,
        content_id: &str,
    ) -> ItemAlignedPosition {
        let fallback = ItemAlignedPosition {
            top: 0.0,
            left: 0.0,
            min_width: 0.0,
            height: 0.0,
            scroll_top: 0.0,
            transform_origin_y_percent: 50.0,
            fell_back_to_popper: true,
        };
        if self.last_open_was_touch_untracked() {
            self.set_item_aligned_position(Some(fallback));
            return fallback;
        }

        let anchor_id = self
            .custom_anchor()
            .unwrap_or_else(|| self.current_trigger_id());
        let Some(trigger_rect) = self.host.overlay_pointer().element_rect(&anchor_id) else {
            self.set_item_aligned_position(Some(fallback));
            return fallback;
        };
        let Some(raw_content_rect) = self.host.overlay_pointer().element_rect(content_id) else {
            self.set_item_aligned_position(Some(fallback));
            return fallback;
        };
        let (scale_x, scale_y) = self
            .host
            .overlay_animating()
            .element_offset_size(content_id)
            .map(|offset| {
                let offset_w = f64::from(offset.width());
                let offset_h = f64::from(offset.height());
                let sx = if offset_w.is_finite()
                    && offset_w > 1e-4
                    && raw_content_rect.width.is_finite()
                    && raw_content_rect.width > 1e-4
                {
                    raw_content_rect.width / offset_w
                } else {
                    1.0
                };
                let sy = if offset_h.is_finite()
                    && offset_h > 1e-4
                    && raw_content_rect.height.is_finite()
                    && raw_content_rect.height > 1e-4
                {
                    raw_content_rect.height / offset_h
                } else {
                    1.0
                };
                (sx, sy)
            })
            .unwrap_or((1.0, 1.0));
        let unscale_descendant = |r: ui_sdk::foundation::overlay::grace::Rect2D| {
            ui_sdk::foundation::overlay::grace::Rect2D::new(
                raw_content_rect.x + (r.x - raw_content_rect.x) / scale_x,
                raw_content_rect.y + (r.y - raw_content_rect.y) / scale_y,
                r.width / scale_x,
                r.height / scale_y,
            )
        };
        let content_rect = ui_sdk::foundation::overlay::grace::Rect2D::new(
            raw_content_rect.x,
            raw_content_rect.y,
            raw_content_rect.width / scale_x,
            raw_content_rect.height / scale_y,
        );

        let target_item_id = self.item_aligned_target_item_id(content_id);
        let selected_item_rect = target_item_id
            .as_deref()
            .and_then(|id| self.host.overlay_pointer().element_rect(id))
            .map(unscale_descendant);

        let raw_value_rect = self
            .value_id()
            .as_deref()
            .and_then(|id| self.host.overlay_pointer().element_rect(id))
            .filter(|r| r.width > 0.0 && r.height > 0.0);
        let raw_item_text_rect = target_item_id
            .as_deref()
            .map(|id| format!("{id}-text"))
            .and_then(|tid| self.host.overlay_pointer().element_rect(&tid))
            .filter(|r| r.width > 0.0 && r.height > 0.0)
            .map(unscale_descendant);
        let (value_rect, selected_item_text_rect) = match (raw_value_rect, raw_item_text_rect) {
            (Some(vr), Some(itr)) => (Some(vr), Some(itr)),
            _ => (None, None),
        };

        let vp_id = self.current_viewport_id();
        let viewport_rect = self
            .host
            .overlay_pointer()
            .element_rect(&vp_id)
            .filter(|r| r.width > 0.0 && r.height > 0.0)
            .map(unscale_descendant);
        let scroll_metrics = self.adapter.get_scroll_metrics(&vp_id);
        let scroll_top_now = scroll_metrics.as_ref().map(|m| m.scroll_top).unwrap_or(0.0);
        let viewport_scroll_height = scroll_metrics
            .as_ref()
            .map(|m| m.scroll_height)
            .filter(|h| *h > 0.0)
            .or_else(|| viewport_rect.map(|vp| vp.height))
            .unwrap_or(content_rect.height);

        let chrome_top = viewport_rect
            .map(|vp| (vp.top() - content_rect.top()).max(0.0))
            .unwrap_or(0.0);
        let chrome_bottom = viewport_rect
            .map(|vp| (content_rect.bottom() - vp.bottom()).max(0.0))
            .unwrap_or(0.0);
        let selected_item_offset_top = match (selected_item_rect, viewport_rect) {
            (Some(item), Some(vp)) => (item.top() - vp.top() + scroll_top_now).max(0.0),
            (Some(item), None) => (item.top() - content_rect.top()).max(0.0),
            _ => 0.0,
        };

        let (window_width, window_height) = self
            .adapter
            .viewport_window_size()
            .unwrap_or((1024.0, 768.0));
        let full_content_height = chrome_top + viewport_scroll_height + chrome_bottom;
        let available_height = window_height - SELECT_ITEM_ALIGNED_CONTENT_MARGIN * 2.0;
        let is_measuring_pass = self
            .state
            .item_aligned_position
            .try_peek()
            .map(|g| g.is_none())
            .unwrap_or(true);
        let max_height = if is_measuring_pass {
            let measured_cap = (content_rect.height.is_finite()
                && content_rect.height > 0.0
                && content_rect.height + 1.0 < full_content_height
                && content_rect.height + 1.0 < available_height)
                .then_some(content_rect.height);
            let mut max_h_sig = self.state.item_aligned_max_height;
            if let Ok(mut w) = max_h_sig.try_write() {
                *w = measured_cap;
            }
            measured_cap
        } else {
            self.state
                .item_aligned_max_height
                .try_peek()
                .ok()
                .and_then(|g| *g)
        };
        let direction = *self.state.dir.read();
        let aligned = compute_item_aligned_position(&ItemAlignedPositionInput {
            trigger_rect,
            value_rect,
            content_rect,
            selected_item_rect,
            selected_item_text_rect,
            viewport_scroll_height,
            selected_item_offset_top,
            content_border_top: chrome_top,
            content_padding_top: 0.0,
            content_padding_bottom: 0.0,
            content_border_bottom: chrome_bottom,
            window_width,
            window_height,
            content_margin: SELECT_ITEM_ALIGNED_CONTENT_MARGIN,
            max_height,
            direction,
        });

        self.set_item_aligned_position(Some(aligned));
        if !aligned.fell_back_to_popper && aligned.scroll_top > 0.5 {
            self.adapter
                .set_scroll_position(&vp_id, 0.0, aligned.scroll_top);
            self.sync_viewport_scroll_state();
        }
        aligned
    }

    pub fn can_scroll_up(&self) -> bool {
        *self.state.can_scroll_up.read()
    }

    pub fn can_scroll_down(&self) -> bool {
        *self.state.can_scroll_down.read()
    }

    pub fn apply_select_scroll_metrics(&self, metrics: Option<SelectScrollMetrics>) {
        let (up, down) = metrics
            .map(|m| (m.can_scroll_up(), m.can_scroll_down()))
            .unwrap_or((false, false));
        let mut up_sig = self.state.can_scroll_up;
        let mut down_sig = self.state.can_scroll_down;
        sync_signal(&mut up_sig, up);
        sync_signal(&mut down_sig, down);
    }

    pub fn sync_viewport_scroll_state(&self) {
        let vp_id = self
            .state
            .viewport_id
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        if vp_id.is_empty() {
            return;
        }
        let metrics = self.adapter.get_scroll_metrics(&vp_id);
        self.apply_select_scroll_metrics(metrics);
    }

    pub fn scroll_viewport_by(&self, delta_y: f64) {
        let vp_id = self
            .state
            .viewport_id
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default();
        if vp_id.is_empty() {
            return;
        }
        if self.adapter.scroll_viewport_by(&vp_id, delta_y) {
            self.sync_viewport_scroll_state();
        }
    }

    pub fn is_invalid(&self) -> bool {
        *self.state.invalid.read()
    }

    pub fn set_invalid(&self, invalid: bool) {
        let mut sig = self.state.invalid;
        sync_signal(&mut sig, invalid);
    }

    pub fn root_invalid_override(&self) -> Option<bool> {
        *self.state.root_invalid_override.read()
    }

    pub fn set_root_invalid_override(&self, invalid: Option<bool>) {
        let mut sig = self.state.root_invalid_override;
        sync_signal(&mut sig, invalid);
    }

    pub fn set_composite_focus_handlers(
        &self,
        on_focus_in: Option<EventHandler<FocusEvent>>,
        on_focus_out: Option<EventHandler<FocusEvent>>,
    ) {
        let mut in_slot = self.state.on_composite_focus_in;
        in_slot.set(on_focus_in);
        let mut out_slot = self.state.on_composite_focus_out;
        out_slot.set(on_focus_out);
    }

    pub fn notify_composite_focus_in(&self, evt: FocusEvent) {
        if let Some(cb) = self
            .state
            .on_composite_focus_in
            .try_read()
            .ok()
            .and_then(|s| *s)
        {
            cb.call(evt);
        }
    }

    pub fn notify_composite_focus_out(&self, evt: FocusEvent) {
        if let Some(cb) = self
            .state
            .on_composite_focus_out
            .try_read()
            .ok()
            .and_then(|s| *s)
        {
            cb.call(evt);
        }
    }

    pub fn should_render_portal(&self) -> bool {
        self.should_render_content()
    }

    pub fn should_render_content(&self) -> bool {
        if let Some(p) = self.state.presence {
            p.should_render()
        } else {
            self.state.presence_fallback.read().should_render()
        }
    }

    pub fn presence_state(&self) -> PresenceState {
        if let Some(p) = self.state.presence {
            p.state()
        } else {
            self.state.presence_fallback.read().state()
        }
    }

    pub fn transition_status(&self) -> TransitionStatus {
        self.state
            .presence
            .map(|p| p.transition_status())
            .unwrap_or_default()
    }

    pub fn is_hidden(&self) -> bool {
        self.state.presence.is_some_and(|p| p.is_hidden())
    }

    pub fn data_starting_style(&self) -> Option<&'static str> {
        self.state.presence.and_then(|p| p.data_starting_style())
    }

    pub fn data_ending_style(&self) -> Option<&'static str> {
        self.state.presence.and_then(|p| p.data_ending_style())
    }

    pub fn keep_mounted(&self) -> bool {
        *self.state.keep_mounted.read()
    }

    pub fn set_keep_mounted(&self, keep: bool) {
        let mut sig = self.state.keep_mounted;
        sync_signal(&mut sig, keep);
    }

    pub fn escape_key_down_behavior(&self) -> Option<DismissBehavior> {
        *self.state.escape_key_down_behavior.read()
    }

    pub fn set_escape_key_down_behavior(&self, behavior: Option<DismissBehavior>) {
        let mut sig = self.state.escape_key_down_behavior;
        sync_signal(&mut sig, behavior);
    }

    pub fn interact_outside_behavior(&self) -> Option<DismissBehavior> {
        *self.state.interact_outside_behavior.read()
    }

    pub fn set_interact_outside_behavior(&self, behavior: Option<DismissBehavior>) {
        let mut sig = self.state.interact_outside_behavior;
        sync_signal(&mut sig, behavior);
    }

    pub fn has_dismiss_layer(&self) -> bool {
        self.state.dismiss.is_some_and(|d| d.is_alive())
    }

    pub fn sync_child_branches(&self, branches: &[String]) {
        let mut slot = self.state.child_branches;
        if slot.try_read().is_ok_and(|cur| cur.as_slice() != branches) {
            let _ = slot.try_write().map(|mut w| *w = branches.to_vec());
        }
        if let Some(dismiss) = self.state.dismiss {
            dismiss.set_context_branches(branches);
        }
        self.adapter.sync_child_branches_hook(self, branches);
    }

    pub fn reset_epoch(&self) -> u64 {
        *self.state.reset_epoch.read()
    }

    pub fn set_reset_epoch(&self, epoch: u64) {
        let mut sig = self.state.reset_epoch;
        sync_signal(&mut sig, epoch);
    }

    pub fn value(&self) -> Option<String> {
        self.state.value.read().clone()
    }

    pub fn values(&self) -> Vec<String> {
        self.state.values.read().clone()
    }

    pub fn default_value(&self) -> Option<String> {
        self.state.default_value.read().clone()
    }

    pub fn default_values(&self) -> Vec<String> {
        self.state.default_values.read().clone()
    }

    pub fn is_selected(&self, val: &str) -> bool {
        let mode = self.select.read().mode();
        let current_val = self.value();
        let current_vals = self.state.values.read();
        is_selected_value(mode, current_val.as_deref(), &current_vals, val)
    }

    pub fn is_open(&self) -> bool {
        *self.state.open.read()
    }

    pub fn is_disabled(&self) -> bool {
        *self.state.disabled.read()
    }

    pub fn highlighted_value(&self) -> Option<String> {
        self.state.highlighted_value.read().clone()
    }

    pub fn highlighted_value_untracked(&self) -> Option<String> {
        self.state.highlighted_value.peek().clone()
    }

    pub fn set_highlighted(&self, val: Option<String>) {
        self.set_highlighted_with_scroll(val, true);
    }

    pub fn set_highlighted_with_scroll(&self, val: Option<String>, should_scroll: bool) {
        let mut hl_sig = self.state.highlighted_value;
        if *hl_sig.peek() != val {
            hl_sig.set(val.clone());
            if let Ok(cb_guard) = self.state.on_item_highlighted.try_peek()
                && let Some(cb) = *cb_guard
            {
                cb.call(val.clone());
            }
            if let Some(ref v) = val
                && should_scroll
                && self.is_open()
                && (!self.adapter.require_ready_to_scroll_highlighted_item()
                    || self.content_readiness() == FloatingReadiness::Ready)
            {
                let item_id = self.item_dom_id(v);
                let vp_id = self.current_viewport_id();
                let cid = self.current_content_id();
                self.adapter.scroll_item_into_view(&vp_id, &cid, &item_id);
            }
        }
    }

    pub fn clear_initial_highlight_pending(&self) {
        let mut pending_sig = self.state.initial_highlight_pending;
        if *pending_sig.peek() {
            pending_sig.set(false);
        }
    }

    fn effective_selected_value_untracked(&self) -> Option<String> {
        let mode = self.select.peek().mode();
        let value = self.state.value.peek();
        let values = self.state.values.peek();
        effective_selected_value(mode, value.as_deref(), &values)
    }

    fn resolve_initial_highlight_untracked(&self) -> SelectInitialHighlightResolution {
        let mode = self.select.peek().mode();
        let raw_val = self.state.value.peek().clone();
        let vals = self.state.values.peek().clone();
        let target = self.initial_highlight_target();
        let reg = self.state.registry.peek();

        if !reg.ordered_item_ids.is_empty() {
            let enabled: Vec<&str> = reg
                .active_items()
                .filter(|item| !item.disabled)
                .map(|item| item.value.as_str())
                .collect();
            return resolve_initial_highlight_candidate(
                mode,
                raw_val.as_deref(),
                &vals,
                target,
                &enabled,
            );
        }
        drop(reg);

        let items = self.state.items.peek();
        let enabled: Vec<&str> = items
            .iter()
            .filter(|item| !item.disabled)
            .map(|item| item.value.as_str())
            .collect();
        resolve_initial_highlight_candidate(mode, raw_val.as_deref(), &vals, target, &enabled)
    }

    fn resolve_pending_initial_highlight(&self) {
        if !*self.state.open.peek()
            || !*self.state.initial_highlight_pending.peek()
            || self.state.registry.peek().ordered_item_ids.is_empty()
        {
            return;
        }

        let resolution = self.resolve_initial_highlight_untracked();
        self.set_highlighted(resolution.highlighted);
        if resolution.should_clear_pending {
            self.clear_initial_highlight_pending();
        }
    }

    pub fn resolve_initial_highlight(&self) -> Option<String> {
        self.resolve_initial_highlight_untracked().highlighted
    }

    pub fn item_dom_id(&self, value: &str) -> String {
        self.state
            .registry
            .read()
            .get_by_value(value)
            .map(|item| item.id.clone())
            .unwrap_or_else(|| self.relationships().item_id(value))
    }

    pub fn preferred_side(&self) -> PlacementSide {
        *self.state.preferred_side.read()
    }

    pub fn side(&self) -> PlacementSide {
        self.placement()
            .map(|p| p.side())
            .unwrap_or_else(|| *self.state.side.read())
    }

    pub fn set_side(&self, side: PlacementSide) {
        let mut pref_sig = self.state.preferred_side;
        if sync_signal(&mut pref_sig, side) {
            let mut side_sig = self.state.side;
            sync_signal(&mut side_sig, side);
        }
    }

    pub fn preferred_align(&self) -> PlacementAlign {
        *self.state.preferred_align.read()
    }

    pub fn align(&self) -> PlacementAlign {
        self.placement()
            .map(|p| p.align())
            .unwrap_or_else(|| *self.state.align.read())
    }

    pub fn set_align(&self, align: PlacementAlign) {
        let mut pref_sig = self.state.preferred_align;
        if sync_signal(&mut pref_sig, align) {
            let mut align_sig = self.state.align;
            sync_signal(&mut align_sig, align);
        }
    }

    pub fn side_offset(&self) -> f32 {
        *self.state.side_offset.read()
    }

    pub fn set_side_offset(&self, offset: f32) {
        let mut sig = self.state.side_offset;
        sync_signal(&mut sig, offset);
    }

    pub fn align_offset(&self) -> f32 {
        *self.state.align_offset.read()
    }

    pub fn set_align_offset(&self, offset: f32) {
        let mut sig = self.state.align_offset;
        sync_signal(&mut sig, offset);
    }

    pub fn avoid_collisions(&self) -> bool {
        *self.state.avoid_collisions.read()
    }

    pub fn set_avoid_collisions(&self, avoid: bool) {
        let mut sig = self.state.avoid_collisions;
        sync_signal(&mut sig, avoid);
    }

    pub fn hide_when_detached(&self) -> bool {
        *self.state.hide_when_detached.read()
    }

    pub fn set_hide_when_detached(&self, hide: bool) {
        let mut sig = self.state.hide_when_detached;
        sync_signal(&mut sig, hide);
    }

    pub fn collision_boundary(&self) -> Option<String> {
        self.state.collision_boundary.read().clone()
    }

    pub fn set_collision_boundary(&self, boundary: Option<String>) {
        let mut sig = self.state.collision_boundary;
        sync_signal(&mut sig, boundary);
    }

    pub fn collision_padding(&self) -> f32 {
        *self.state.collision_padding.read()
    }

    pub fn set_collision_padding(&self, padding: f32) {
        let mut sig = self.state.collision_padding;
        sync_signal(&mut sig, padding);
    }

    pub fn arrow_padding(&self) -> f32 {
        *self.state.arrow_padding.read()
    }

    pub fn set_arrow_padding(&self, padding: f32) {
        let mut sig = self.state.arrow_padding;
        sync_signal(&mut sig, padding);
    }

    pub fn arrow_id(&self) -> Option<String> {
        if let Some(f) = self.state.floating
            && let Some(id) = f.arrow_id()
        {
            return Some(id);
        }
        self.state.arrow_id.read().clone()
    }

    pub fn arrow_dom_id(&self) -> Option<String> {
        self.arrow_id()
    }

    pub fn register_arrow_id(&self, id: impl Into<String>) {
        let id = id.into();
        let mut sig = self.state.arrow_id;
        sync_signal(&mut sig, Some(id.clone()));
        if let Some(f) = self.state.floating {
            f.register_arrow_id(&id);
        }
    }

    pub fn unregister_arrow_id(&self, id: &str) {
        let mut sig = self.state.arrow_id;
        if sig.try_peek().is_ok_and(|cur| cur.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
        if let Some(f) = self.state.floating {
            f.unregister_arrow_id(id);
        }
    }

    pub fn arrow_dimensions(&self) -> (f32, f32) {
        *self.state.arrow_dimensions.read()
    }

    pub fn set_arrow_dimensions(&self, width: f32, height: f32) {
        let mut dimensions = self.state.arrow_dimensions;
        sync_signal(&mut dimensions, (width, height));
    }

    pub fn capture_trigger_mount(&self, handle: MountedHandle) {
        if let Some(f) = self.state.floating {
            f.capture_anchor(handle);
        }
    }

    pub fn capture_content_mount(&self, handle: MountedHandle) {
        if let Some(f) = self.state.floating {
            f.capture_content(handle);
        }
    }

    pub fn sticky(&self) -> Option<StickyStrategy> {
        *self.state.sticky.read()
    }

    pub fn set_sticky(&self, sticky: Option<StickyStrategy>) {
        let mut sig = self.state.sticky;
        sync_signal(&mut sig, sticky);
    }

    pub fn is_reference_hidden(&self) -> bool {
        self.placement()
            .map(|p| p.reference_hidden())
            .unwrap_or_else(|| *self.state.reference_hidden.read())
    }

    pub fn set_reference_hidden(&self, hidden: bool) {
        let mut sig = self.state.reference_hidden;
        sync_signal(&mut sig, hidden);
    }

    pub fn set_on_escape_key_down(&self, cb: Option<EventHandler<EscapeKeyDownEvent>>) {
        let mut slot = self.state.on_escape_key_down;
        slot.set(cb);
    }

    pub fn custom_anchor(&self) -> Option<String> {
        self.state.custom_anchor.read().clone()
    }

    pub fn set_custom_anchor(&self, anchor: Option<String>) {
        let mut sig = self.state.custom_anchor;
        sync_signal(&mut sig, anchor);
    }

    pub fn position_method(&self) -> Option<FloatingPositionMethod> {
        *self.state.position_method.read()
    }

    pub fn effective_position_method(&self) -> FloatingPositionMethod {
        self.adapter
            .resolve_effective_position_method(*self.state.position_method.read())
    }

    pub fn set_position_method(&self, position_method: Option<FloatingPositionMethod>) {
        let mut sig = self.state.position_method;
        sync_signal(&mut sig, position_method);
    }

    pub fn mark_trigger_open(&self) {
        if let Some(fs) = self.state.focus_scope {
            fs.mark_trigger_open();
        }
    }

    pub fn prevent_scroll(&self) -> bool {
        *self.state.prevent_scroll.read()
    }

    pub fn set_prevent_scroll(&self, prevent: bool) {
        let mut sig = self.state.prevent_scroll;
        sync_signal(&mut sig, prevent);
    }

    pub fn prevent_overflow_text_selection(&self) -> bool {
        *self.state.prevent_overflow_text_selection.read()
    }

    pub fn set_prevent_overflow_text_selection(&self, prevent: bool) {
        let mut sig = self.state.prevent_overflow_text_selection;
        sync_signal(&mut sig, prevent);
    }

    pub fn force_mount(&self) -> bool {
        *self.state.force_mount.read()
    }

    pub fn set_force_mount(&self, force: bool) {
        let mut sig = self.state.force_mount;
        sync_signal(&mut sig, force);
    }

    pub fn set_is_static_content(&self, is_static: bool) {
        let mut sig = self.state.is_static_content;
        sync_signal(&mut sig, is_static);
    }

    pub fn set_on_pointer_down_outside(&self, cb: Option<EventHandler<PointerDownOutsideEvent>>) {
        let mut slot = self.state.on_pointer_down_outside;
        slot.set(cb);
    }

    pub fn set_on_close_auto_focus(&self, cb: Option<EventHandler<CloseAutoFocusEvent>>) {
        let mut slot = self.state.on_close_auto_focus;
        slot.set(cb);
    }

    pub fn trigger_pointer_down_outside(&self) -> bool {
        let evt: PointerDownOutsideEvent = PreventableEvent::new(None);
        if let Some(cb) = self
            .state
            .on_pointer_down_outside
            .try_read()
            .ok()
            .and_then(|s| *s)
        {
            cb.call(evt.clone());
        }
        !evt.is_default_prevented()
    }

    pub fn mark_pointer_dismiss(&self) {
        let mut sig = self.state.last_dismiss_was_pointer;
        sig.set(true);
    }

    pub fn clear_pointer_dismiss(&self) {
        let mut sig = self.state.last_dismiss_was_pointer;
        sig.set(false);
    }

    pub fn mark_opened_via_pointer(&self) {
        let mut sig = self.state.opened_via_keyboard;
        sig.set(false);
    }

    pub fn mark_opened_via_keyboard(&self) {
        let mut sig = self.state.opened_via_keyboard;
        sig.set(true);
    }

    pub fn opened_via_keyboard(&self) -> bool {
        *self.state.opened_via_keyboard.peek()
    }

    pub fn last_dismiss_was_pointer(&self) -> bool {
        *self.state.last_dismiss_was_pointer.peek()
    }

    pub fn trigger_close_auto_focus(&self) {
        let was_pointer = *self.state.last_dismiss_was_pointer.peek();
        let mut sig = self.state.last_dismiss_was_pointer;
        sig.set(false);
        if let Some(fs) = self.state.focus_scope {
            fs.apply_close_focus(was_pointer);
            return;
        }
        let evt: CloseAutoFocusEvent = PreventableEvent::empty();
        if let Some(cb) = self
            .state
            .on_close_auto_focus
            .try_read()
            .ok()
            .and_then(|s| *s)
        {
            cb.call(evt.clone());
        }
        if evt.is_default_prevented() {
            return;
        }
        let target_id = self
            .final_focus()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| self.current_trigger_id());
        self.adapter
            .restore_focus_fallback(self.host, &target_id, was_pointer);
    }

    fn run_deferred_close_focus(&self, restore_focus: bool) {
        if restore_focus {
            self.trigger_close_auto_focus();
        } else {
            let mut sig = self.state.last_dismiss_was_pointer;
            sig.set(false);
            if let Some(cb) = self
                .state
                .on_close_auto_focus
                .try_read()
                .ok()
                .and_then(|s| *s)
            {
                let evt: CloseAutoFocusEvent = PreventableEvent::empty();
                cb.call(evt);
            }
        }
    }

    fn apply_open_side_effects(&self) {
        self.clear_pointer_dismiss();
        let content_id = self.current_content_id();
        self.adapter.ensure_active_overlay_layer(&content_id);

        if let Some(p) = self.state.presence {
            p.sync(true, &content_id);
        } else {
            let mut fallback = self.state.presence_fallback;
            fallback.write().sync(true);
        }

        let mut ta_sig = self.state.typeahead;
        ta_sig.write().reset();
        let mut time_sig = self.state.last_key_timestamp_ms;
        time_sig.set(0.0);

        let init_highlight = self.resolve_initial_highlight();
        self.set_highlighted(init_highlight);
        let mut pending_sig = self.state.initial_highlight_pending;
        pending_sig.set(self.state.registry.read().ordered_item_ids.is_empty());

        self.start_dismiss_monitor();
    }

    fn apply_close_side_effects(&self, restore_focus: bool) {
        let content_id = self.current_content_id();
        self.adapter.unregister_active_overlay_layer(&content_id);

        if let Some(p) = self.state.presence {
            p.sync(false, &content_id);
        } else {
            let mut fallback = self.state.presence_fallback;
            let update = fallback.write().sync(false);
            if let Some(cycle) = update.started_close_cycle() {
                fallback.write().complete_close_cycle(cycle);
            }
        }

        self.set_highlighted(None);
        self.stop_dismiss_monitor();

        let mut ta_sig = self.state.typeahead;
        ta_sig.write().reset();
        let mut time_sig = self.state.last_key_timestamp_ms;
        time_sig.set(0.0);

        if self.presence_state() == PresenceState::Unmounted {
            self.stop_position_monitor();
        }
        let mut fb_rd = self.state.fallback_readiness;
        sync_signal(&mut fb_rd, FloatingReadiness::Measuring);

        self.clear_pressed_item();
        self.set_suppress_next_click(false);
        self.set_trigger_opened_on_pointer_down(false);
        self.clear_trigger_pointer_down_pos();
        let _ = self.take_content_saw_pointer_up();
        self.set_last_open_was_touch(false);
        self.set_initial_highlight_target(self.adapter.default_initial_highlight_target());

        if self.adapter.defer_close_focus_to_effect() {
            if self.state.focus_scope.is_none() {
                self.run_deferred_close_focus(restore_focus);
            }
        } else if restore_focus {
            self.trigger_close_auto_focus();
        } else if let Some(cb) = self
            .state
            .on_close_auto_focus
            .try_read()
            .ok()
            .and_then(|s| *s)
        {
            cb.call(PreventableEvent::empty());
        }
    }

    pub fn open_dropdown(&self) {
        self.set_initial_highlight_target(self.adapter.default_initial_highlight_target());
        let _ = self.open_dropdown_with_context(ChangeContext::new(
            ChangeReason::Activation,
            ChangeSource::Mouse,
        ));
    }

    pub fn open_dropdown_keyboard(&self, prefer_last: bool) {
        if !self.is_disabled() && !self.is_open() {
            self.mark_trigger_open();
        }
        self.mark_opened_via_keyboard();
        self.set_last_open_was_touch(false);
        self.set_initial_highlight_target(if prefer_last {
            SelectInitialHighlightTarget::SelectedOrLast
        } else {
            SelectInitialHighlightTarget::SelectedOrFirst
        });
        let _ = self.open_dropdown_with_context(ChangeContext::new(
            ChangeReason::Activation,
            ChangeSource::Keyboard,
        ));
    }

    pub fn open_dropdown_with_context(&self, ctx: ChangeContext) -> ChangeOutcome {
        if self.is_disabled() || self.is_open() {
            return ChangeOutcome::Unchanged;
        }
        if ctx.source == ChangeSource::Keyboard
            && self.initial_highlight_target() == SelectInitialHighlightTarget::SelectedOnly
        {
            self.set_initial_highlight_target(SelectInitialHighlightTarget::SelectedOrFirst);
        }

        if let Some(open_ctl) = self.state.open_ctl {
            let outcome = open_ctl.set_with_context(true, ctx);
            if outcome.is_committed() {
                self.apply_open_side_effects();
            }
            return outcome;
        }

        let mut open_sig = self.state.open;
        open_sig.set(true);
        self.apply_open_side_effects();

        if let Some(cb) = self.on_open_change.try_read().ok().and_then(|g| g.clone()) {
            cb(true);
        }
        if self.state.presence.is_none()
            && let Some(cb) = self
                .on_open_change_complete
                .try_read()
                .ok()
                .and_then(|g| g.clone())
        {
            cb(true);
        }
        ChangeOutcome::Committed(ctx)
    }

    pub fn registry(&self) -> MountedOptionRegistry {
        self.state.registry.read().clone()
    }

    pub fn register_item(&self, item: SelectItemRegistration) {
        let val = item.value.clone();
        let disabled = item.disabled;

        let label_changed = self
            .state
            .selected_labels
            .peek()
            .get(&item.value)
            .map(String::as_str)
            != Some(item.label.as_str());
        if label_changed {
            let mut labels_sig = self.state.selected_labels;
            if let Ok(mut labels) = labels_sig.try_write() {
                labels.insert(item.value.clone(), item.label.clone());
            }
        }

        let reg_changed = self.state.registry.peek().items_by_id.get(&item.id) != Some(&item);
        if reg_changed {
            let mut reg_sig = self.state.registry;
            let (active, has_order): (Vec<SelectItemData>, bool) = {
                let mut reg = reg_sig.write();
                reg.register(item);
                let active = reg
                    .active_items()
                    .map(|i| SelectItemData {
                        value: i.value.clone(),
                        text: i.label.clone(),
                        disabled: i.disabled,
                    })
                    .collect();
                (active, !reg.ordered_item_ids.is_empty())
            };

            if has_order || !active.is_empty() {
                let mut items_sig = self.state.items;
                if *items_sig.peek() != active {
                    items_sig.set(active);
                }
            }
        }

        if *self.state.open.peek() {
            if *self.state.initial_highlight_pending.peek() {
                let content_id = self.state.content_id.peek().clone();
                self.sync_dom_order(&content_id);
                self.resolve_pending_initial_highlight();
            } else if reg_changed && !disabled && self.highlighted_value_untracked().is_none() {
                let target = self.initial_highlight_target();
                let current_val = self.effective_selected_value_untracked();
                if current_val.as_deref() == Some(&val)
                    || (current_val.is_none()
                        && target != SelectInitialHighlightTarget::SelectedOnly
                        && self.state.registry.peek().active_items().next().is_some())
                {
                    self.set_highlighted(Some(val));
                }
            }
        }
    }

    pub fn register_item_data(&self, val: &str, text: &str, disabled: bool) {
        let id = self.relationships().item_id(val);
        self.register_item_data_with_id(id, val, text, disabled);
    }

    pub fn register_item_data_with_id(
        &self,
        id: impl Into<String>,
        val: &str,
        text: &str,
        disabled: bool,
    ) {
        let mut labels_sig = self.state.selected_labels;
        if let Ok(mut labels) = labels_sig.try_write() {
            labels.insert(val.to_string(), text.to_string());
        }
        self.register_item(SelectItemRegistration::new(id, val, text, disabled));
    }

    pub fn unregister_item(&self, id: &str) {
        let mut reg_sig = self.state.registry;
        let Ok(mut r) = reg_sig.try_write() else {
            return;
        };
        let removed = {
            let item = r.items_by_id.get(id).cloned();
            r.unregister(id);
            item
        };

        if let Some(item) = removed {
            let active: Vec<SelectItemData> = r
                .active_items()
                .map(|i| SelectItemData {
                    value: i.value.clone(),
                    text: i.label.clone(),
                    disabled: i.disabled,
                })
                .collect();
            let next_cand = if self.highlighted_value_untracked().as_deref() == Some(&item.value) {
                r.active_items()
                    .find(|i| !i.disabled)
                    .map(|i| i.value.clone())
            } else {
                None
            };
            drop(r);

            let mut items_sig = self.state.items;
            if let Ok(mut items) = items_sig.try_write() {
                *items = active;
            }

            if next_cand.is_some() {
                self.set_highlighted(next_cand);
            }
        }
    }

    pub fn set_ordered_items(&self, ordered_ids: Vec<String>) {
        let mut reg_sig = self.state.registry;
        let active: Vec<SelectItemData> = {
            let mut reg = reg_sig.write();
            reg.set_tree_order(ordered_ids);
            reg.active_items()
                .map(|i| SelectItemData {
                    value: i.value.clone(),
                    text: i.label.clone(),
                    disabled: i.disabled,
                })
                .collect()
        };
        let mut items_sig = self.state.items;
        items_sig.set(active);

        self.resolve_pending_initial_highlight();
    }

    pub fn sync_dom_order(&self, content_id: &str) {
        let mut candidate_keys: Vec<String> = self
            .state
            .registry
            .peek()
            .items_by_id
            .keys()
            .cloned()
            .collect();
        let mode = self.select.peek().mode();
        let raw_val = self.state.value.peek().clone();
        let vals = self.state.values.peek().clone();
        let effective_val = effective_selected_value(mode, raw_val.as_deref(), &vals);
        let lookup_val = if mode == SelectMode::Single && raw_val.as_deref() == Some("") {
            Some(String::new())
        } else {
            effective_val.clone()
        };
        let current_id = lookup_val.as_deref().map(|value| self.item_dom_id(value));
        if let Some(ref id) = current_id
            && !candidate_keys.contains(id)
        {
            candidate_keys.push(id.clone());
        }
        let candidate_refs: Vec<&str> = candidate_keys.iter().map(|s| s.as_str()).collect();

        if let Some(new_order) = self
            .host
            .focus()
            .query_descendant_order(content_id, &candidate_refs)
        {
            let target = self.initial_highlight_target();
            let selected_is_in_dom_order =
                current_id.as_ref().is_some_and(|id| new_order.contains(id));
            let selected_is_enabled = current_id
                .as_ref()
                .is_some_and(|id| self.adapter.is_option_enabled_in_host(id));
            let enabled_selected_value = if selected_is_in_dom_order && selected_is_enabled {
                lookup_val.clone()
            } else {
                None
            };
            let dom_fallback_value = if enabled_selected_value.is_none() && effective_val.is_none()
            {
                match target {
                    SelectInitialHighlightTarget::SelectedOnly => None,
                    SelectInitialHighlightTarget::SelectedOrFirst => {
                        self.adapter.query_option_value_in_host(content_id, false)
                    }
                    SelectInitialHighlightTarget::SelectedOrLast => {
                        self.adapter.query_option_value_in_host(content_id, true)
                    }
                }
            } else {
                None
            };
            if *self.state.open.peek() && *self.state.initial_highlight_pending.peek() {
                if let Some(value) = enabled_selected_value.or(dom_fallback_value) {
                    self.set_highlighted(Some(value));
                    self.clear_initial_highlight_pending();
                } else if target == SelectInitialHighlightTarget::SelectedOnly
                    && effective_val.is_none()
                {
                    self.clear_initial_highlight_pending();
                }
            }

            let registered_order: Vec<String> = {
                let reg = self.state.registry.peek();
                new_order
                    .into_iter()
                    .filter(|id| reg.items_by_id.contains_key(id))
                    .collect()
            };
            if self.state.registry.peek().ordered_item_ids != registered_order {
                self.set_ordered_items(registered_order);
            }
        }
    }

    pub fn close_dropdown(&self) {
        self.close_dropdown_with_options(true);
    }

    pub fn close_dropdown_without_restore(&self) {
        self.close_dropdown_with_options(false);
    }

    pub fn close_dropdown_with_options(&self, restore_focus: bool) {
        let _ = self.close_dropdown_with_context(
            restore_focus,
            ChangeContext::new(ChangeReason::Activation, ChangeSource::Mouse),
        );
    }

    pub fn close_dropdown_with_context(
        &self,
        restore_focus: bool,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let event = ChangeEvent::new(false, ctx);
        self.close_dropdown_with_event(restore_focus, &event)
    }

    pub fn close_dropdown_with_event(
        &self,
        restore_focus: bool,
        event: &ChangeEvent<bool>,
    ) -> ChangeOutcome {
        if !self.is_open() {
            return ChangeOutcome::Unchanged;
        }

        let mut pending = self.state.pending_restore_focus;
        let _ = pending.try_write().map(|mut w| *w = restore_focus);

        if let Some(open_ctl) = self.state.open_ctl {
            let outcome = open_ctl.set_with_event(false, event);
            if outcome.is_committed() {
                self.clear_initial_highlight_pending();
                self.apply_close_side_effects(restore_focus);
            }
            return outcome;
        }

        self.clear_initial_highlight_pending();
        let mut open_sig = self.state.open;
        open_sig.set(false);
        self.apply_close_side_effects(restore_focus);

        if let Some(cb) = self.on_open_change.try_read().ok().and_then(|g| g.clone()) {
            cb(false);
        }
        if self.state.presence.is_none()
            && let Some(cb) = self
                .on_open_change_complete
                .try_read()
                .ok()
                .and_then(|g| g.clone())
        {
            cb(false);
        }
        ChangeOutcome::Committed(event.to_context())
    }

    pub fn toggle_open(&self) {
        if self.is_disabled() {
            return;
        }
        if self.is_open() {
            self.close_dropdown();
        } else {
            self.open_dropdown();
        }
    }

    pub fn root_attributes(&self) -> SelectRootAttributes {
        SelectRootAttributes {
            id: self.relationships().root_id().to_owned(),
            data_state: if self.is_open() {
                DataState::Open
            } else {
                DataState::Closed
            },
            disabled: self.is_disabled(),
            invalid: self.is_invalid(),
        }
    }

    pub fn trigger_attributes(&self) -> SelectTriggerAttributes {
        let select_def = self.select.read();
        let mode = select_def.mode();
        let is_required = select_def.is_required();
        drop(select_def);
        let current_val = self.value();
        let current_vals = self.values();
        let is_placeholder = is_placeholder_value(mode, current_val.as_deref(), &current_vals);
        let is_open = self.is_open();
        let should_emit = is_open || self.should_render_content();
        let is_invalid = self.is_invalid();
        let content_id = self.current_content_id();
        let trigger_label_id = self.trigger_label_id();
        let popup_side = self.popup_side();

        SelectTriggerAttributes {
            id: self.current_trigger_id(),
            role: "combobox",
            aria_haspopup: "listbox",
            aria_expanded: if is_open { "true" } else { "false" },
            aria_controls: if should_emit {
                Some(content_id.clone())
            } else {
                None
            },
            content_id,
            aria_disabled: if self.is_disabled() {
                Some("true")
            } else {
                None
            },
            aria_required: if is_required { Some("true") } else { None },
            aria_invalid: is_invalid.then_some("true"),
            aria_describedby: None,
            aria_labelledby: trigger_label_id,
            data_state: if is_open {
                DataState::Open
            } else {
                DataState::Closed
            },
            data_placeholder: is_placeholder,
            disabled: self.is_disabled(),
            required: is_required,
            invalid: is_invalid,
            data_invalid: ui_sdk::foundation::shared::data_invalid_attr(is_invalid),
            popup_side,
            tabindex: if self.is_disabled() { -1 } else { 0 },
        }
    }

    pub fn record_pressed_item(&self, value: &str, client_x: f64, client_y: f64) {
        let mut sig = self.state.pressed_item;
        if let Ok(mut w) = sig.try_write() {
            *w = Some(PressedSelectItem {
                value: value.to_owned(),
                client_x,
                client_y,
            });
        }
    }

    pub fn take_pressed_item(&self) -> Option<PressedSelectItem> {
        let mut sig = self.state.pressed_item;
        if let Ok(mut w) = sig.try_write() {
            w.take()
        } else {
            None
        }
    }

    pub fn clear_pressed_item(&self) {
        let mut sig = self.state.pressed_item;
        if let Ok(mut w) = sig.try_write() {
            *w = None;
        }
    }

    pub fn set_suppress_next_click(&self, suppress: bool) {
        let mut slot = self.state.suppress_next_click;
        if let Ok(mut w) = slot.try_write() {
            *w = suppress;
        }
    }

    pub fn take_suppress_next_click(&self) -> bool {
        let mut slot = self.state.suppress_next_click;
        slot.try_write()
            .map(|mut w| {
                let prev = *w;
                *w = false;
                prev
            })
            .unwrap_or(false)
    }

    pub fn content_attributes(&self, activedescendant: Option<String>) -> SelectContentAttributes {
        self.content_attributes_with_side_and_align(activedescendant, self.side(), self.align())
    }

    pub fn content_attributes_with_side_and_align(
        &self,
        activedescendant: Option<String>,
        side: PlacementSide,
        align: PlacementAlign,
    ) -> SelectContentAttributes {
        SelectContentAttributes {
            id: self.current_content_id(),
            role: "listbox",
            tabindex: -1,
            aria_activedescendant: activedescendant,
            data_state: if self.is_open() {
                DataState::Open
            } else {
                DataState::Closed
            },
            data_side: side,
            data_align: align,
            reference_hidden: self.is_reference_hidden(),
        }
    }

    pub fn item_attributes(
        &self,
        item_val: &str,
        is_highlighted: bool,
        disabled: bool,
    ) -> SelectItemAttributes {
        let is_selected = self.is_selected(item_val);
        let eff_disabled = self.is_disabled() || disabled;

        SelectItemAttributes {
            id: self.item_dom_id(item_val),
            role: "option",
            aria_selected: if is_selected { "true" } else { "false" },
            aria_disabled: if eff_disabled { Some("true") } else { None },
            data_state: if is_selected { "checked" } else { "unchecked" },
            is_highlighted,
            disabled: eff_disabled,
            value: item_val.to_owned(),
            label: item_val.to_owned(),
        }
    }

    /// Commits a host-pushed [`FloatingPlacement`] into [`FloatingHandle`] (or fallback signals
    /// when headless).
    pub fn apply_floating_placement(&self, computed: FloatingPlacement) -> bool {
        let geom = computed.geometry();
        let has_positive_size = geom.content_width() > 0.0 && geom.content_height() > 0.0;

        if let Some(f) = self.state.floating {
            let ready = f.apply_placement(computed.clone());
            if has_positive_size {
                let mut side_sig = self.state.side;
                sync_signal(&mut side_sig, computed.side());
                let mut align_sig = self.state.align;
                sync_signal(&mut align_sig, computed.align());
                self.set_reference_hidden(computed.reference_hidden());
            }
            return ready;
        }

        if !has_positive_size {
            if self
                .state
                .fallback_readiness
                .try_peek()
                .is_ok_and(|r| *r == FloatingReadiness::Ready)
            {
                return true;
            }
            let mut readiness_sig = self.state.fallback_readiness;
            sync_signal(&mut readiness_sig, FloatingReadiness::Measuring);
            return false;
        }

        let mut side_sig = self.state.side;
        sync_signal(&mut side_sig, computed.side());
        let mut align_sig = self.state.align;
        sync_signal(&mut align_sig, computed.align());
        self.set_reference_hidden(computed.reference_hidden());

        let mut readiness_sig = self.state.fallback_readiness;
        sync_signal(&mut readiness_sig, FloatingReadiness::Ready);
        let mut placement_sig = self.state.fallback_placement;
        sync_signal(&mut placement_sig, Some(computed));
        true
    }

    pub fn placement(&self) -> Option<FloatingPlacement> {
        self.state
            .floating
            .and_then(|f| f.placement())
            .or_else(|| self.state.fallback_placement.read().clone())
    }

    pub fn content_readiness(&self) -> FloatingReadiness {
        if *self.state.is_static_content.read() {
            return *self.state.fallback_readiness.read();
        }
        self.state
            .floating
            .map(|f| f.readiness())
            .unwrap_or_else(|| *self.state.fallback_readiness.read())
    }

    pub fn content_z_index(&self) -> Option<String> {
        self.state.floating.and_then(|f| f.content_z_index())
    }

    pub fn sync_content_z_index(&self) {
        if let Some(f) = self.state.floating {
            f.sync_z_index();
        }
    }

    pub fn clear_content_z_index(&self) {
        if let Some(f) = self.state.floating {
            f.clear_z_index();
        }
    }

    pub fn content_positioning_state(&self) -> &'static str {
        self.content_readiness().positioning_state()
    }

    pub fn content_css_variables(&self) -> Vec<(String, String)> {
        let mut vars = self
            .placement()
            .map(|placement| select_content_css_variables(placement.geometry()))
            .unwrap_or_default();
        if let Some(origin) = self.transform_origin_override() {
            if let Some((_, val)) = vars.iter_mut().find(|(k, _)| k == "--transform-origin") {
                *val = origin;
            } else {
                vars.push(("--transform-origin".to_string(), origin));
            }
        }
        vars
    }

    pub fn content_css_custom_properties(&self) -> String {
        sdk_serialize_css_custom_properties(&self.content_css_variables())
    }

    // -------------------------------------------------------------------------
    // Monitors (`monitors.rs` SSoT)
    // -------------------------------------------------------------------------

    pub fn start_dismiss_monitor(&self) {
        if let Some(d) = self.state.dismiss {
            d.reset_interaction();
        }
    }

    pub fn stop_dismiss_monitor(&self) {
        if let Some(d) = self.state.dismiss {
            d.stop();
        }
    }

    pub fn start_position_monitor(&self) {
        if self.adapter.manage_floating_in_lifecycle()
            && let Some(f) = self.state.floating
        {
            f.refresh();
        } else {
            let _ = self.recalculate_floating_position_sync();
        }
    }

    pub fn stop_position_monitor(&self) {
        if let Some(f) = self.state.floating {
            f.clear();
        }
        let mut placement_sig = self.state.fallback_placement;
        let _ = placement_sig.try_write().map(|mut w| *w = None);
        let mut readiness_sig = self.state.fallback_readiness;
        sync_signal(&mut readiness_sig, FloatingReadiness::Measuring);
    }

    pub fn recalculate_floating_position_sync(&self) -> bool {
        if self.adapter.manage_floating_in_lifecycle()
            && let Some(f) = self.state.floating
        {
            return f.recalculate_sync();
        }

        let trigger_id = self.current_trigger_id();
        let content_id = self.current_content_id();
        let wrapper_id = if self.uses_positioner() {
            self.positioner_id()
                .unwrap_or_else(|| self.relationships().positioner_id())
        } else {
            format!("{content_id}-wrapper")
        };
        let boundary_id = self.collision_boundary();
        let custom_anchor_id = self.custom_anchor();
        let anchor_id = custom_anchor_id.unwrap_or(trigger_id);
        let arrow_id = self.arrow_id();

        let mut spec = FloatingMonitorSpec::new(anchor_id, content_id);
        spec.wrapper_id = Some(wrapper_id);
        spec.arrow_id = arrow_id;
        spec.arrow_dimensions = Some(self.arrow_dimensions());
        spec.boundary_id = boundary_id;
        spec.side = self.preferred_side();
        spec.align = self.preferred_align();
        spec.direction = *self.state.dir.peek();
        spec.side_offset = self.side_offset();
        spec.align_offset = self.align_offset();
        spec.avoid_collisions = self.avoid_collisions();
        spec.collision_padding = self.collision_padding();
        spec.collision_avoidance = self.collision_avoidance();
        spec.arrow_padding = self.arrow_padding();
        spec.hide_when_detached = self.hide_when_detached();
        spec.sticky = self.sticky() == Some(StickyStrategy::Always);
        spec.namespace = Some("select".to_owned());
        spec.position_method = self.effective_position_method();
        spec.emit_unprefixed_vars = true;

        if let Some(computed) = self.adapter.compute_fallback_position(&spec) {
            self.apply_floating_placement(computed)
        } else {
            false
        }
    }

    pub async fn recalculate_floating_position(&self) {
        if self.adapter.manage_floating_in_lifecycle()
            && let Some(f) = self.state.floating
        {
            f.recalculate_with_async_fallback().await;
        } else {
            let _ = self.recalculate_floating_position_sync();
        }
    }

    pub fn handle_form_reset(&self) {
        let mode = self.select.read().mode();
        let ctx = ChangeContext::new(ChangeReason::Reset, ChangeSource::Programmatic);

        match mode {
            SelectMode::Single => {
                let default_val = self.default_value();
                if self.value() == default_val {
                    return;
                }
                let _ = self.propose_single_value_with_context(default_val, ctx);
            }
            SelectMode::Multiple => {
                let default_vals = self.default_values();
                if self.values() == default_vals {
                    return;
                }
                let _ = self.propose_multiple_values_with_context(default_vals, ctx);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Selection (`selection.rs` SSoT)
    // -------------------------------------------------------------------------

    pub fn propose_single_value(&self, next_val: Option<String>) -> ChangeOutcome {
        self.propose_single_value_with_context(
            next_val,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
        )
    }

    pub fn propose_single_value_with_context(
        &self,
        next_val: Option<String>,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let next_vals = next_val
            .as_ref()
            .map(|v| vec![v.clone()])
            .unwrap_or_default();

        if let Some(val_ctl) = self.state.value_ctl {
            let is_val_controlled = val_ctl.is_controlled();
            let outcome = val_ctl.set_with_context(next_val.clone(), ctx);
            if outcome.is_accepted()
                && let Some(vals_ctl) = self.state.values_ctl
            {
                if is_val_controlled && !vals_ctl.is_controlled() {
                    if let Some(cb) = self
                        .on_values_change
                        .try_read()
                        .ok()
                        .and_then(|g| g.clone())
                    {
                        cb(next_vals);
                    }
                } else {
                    let _ = vals_ctl.set_with_context(next_vals, ctx);
                }
            }
            return outcome;
        }

        let value_controlled = self.select.read().is_value_controlled();
        if !value_controlled {
            let mut val_sig = self.state.value;
            val_sig.set(next_val.clone());
            let mut vals_sig = self.state.values;
            vals_sig.set(next_vals.clone());
        }
        if let Some(cb) = self.on_value_change.try_read().ok().and_then(|g| g.clone()) {
            cb(next_val);
        }
        if let Some(cb) = self
            .on_values_change
            .try_read()
            .ok()
            .and_then(|g| g.clone())
        {
            cb(next_vals);
        }
        if value_controlled {
            ChangeOutcome::ControlledPending(ctx)
        } else {
            ChangeOutcome::Committed(ctx)
        }
    }

    pub fn propose_multiple_values(&self, next_vals: Vec<String>) -> ChangeOutcome {
        self.propose_multiple_values_with_context(
            next_vals,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
        )
    }

    pub fn propose_multiple_values_with_context(
        &self,
        next_vals: Vec<String>,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let next_first = next_vals.first().cloned();

        if let Some(vals_ctl) = self.state.values_ctl {
            let is_vals_controlled = vals_ctl.is_controlled();
            let outcome = vals_ctl.set_with_context(next_vals.clone(), ctx);
            if outcome.is_accepted()
                && let Some(val_ctl) = self.state.value_ctl
            {
                if is_vals_controlled && !val_ctl.is_controlled() {
                    if let Some(cb) = self.on_value_change.try_read().ok().and_then(|g| g.clone()) {
                        cb(next_first);
                    }
                } else {
                    let _ = val_ctl.set_with_context(next_first, ctx);
                }
            }
            return outcome;
        }

        let values_controlled = self.select.read().is_values_controlled();
        if !values_controlled {
            let mut vals_sig = self.state.values;
            vals_sig.set(next_vals.clone());
            let mut val_sig = self.state.value;
            val_sig.set(next_first.clone());
        }
        if let Some(cb) = self
            .on_values_change
            .try_read()
            .ok()
            .and_then(|g| g.clone())
        {
            cb(next_vals);
        }
        if let Some(cb) = self.on_value_change.try_read().ok().and_then(|g| g.clone()) {
            cb(next_first);
        }
        if values_controlled {
            ChangeOutcome::ControlledPending(ctx)
        } else {
            ChangeOutcome::Committed(ctx)
        }
    }

    pub fn select_item(&self, val: &str) {
        let _ = self.select_item_with_context(
            val,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
        );
    }

    pub fn select_item_with_context(&self, val: &str, ctx: ChangeContext) -> ChangeOutcome {
        if self.is_disabled() || self.is_read_only() {
            return ChangeOutcome::Unchanged;
        }

        let (mode, allow_deselect) = {
            let select = self.select.read();
            (select.mode(), select.allows_deselect())
        };

        // AC-6 / BI-P3.5-004: Clear-item placeholder reset (value = "")
        if val.is_empty() {
            let outcome = match mode {
                SelectMode::Single => {
                    if self.value().is_some() {
                        self.propose_single_value_with_context(None, ctx)
                    } else {
                        ChangeOutcome::Unchanged
                    }
                }
                SelectMode::Multiple => {
                    if !self.values().is_empty() {
                        self.propose_multiple_values_with_context(Vec::new(), ctx)
                    } else {
                        ChangeOutcome::Unchanged
                    }
                }
            };

            if !outcome.is_canceled() {
                let _ = self.close_dropdown_with_context(true, ctx);
            }
            return outcome;
        }

        if let Some(lbl) = self.item_label(val) {
            let mut labels_sig = self.state.selected_labels;
            if let Ok(mut labels) = labels_sig.try_write() {
                labels.insert(val.to_string(), lbl);
            }
        }

        match mode {
            SelectMode::Single => {
                let current_val = self.value();
                let is_current = current_val.as_deref() == Some(val);
                let next_val = if allow_deselect && is_current {
                    None
                } else {
                    Some(val.to_owned())
                };

                let outcome = if next_val != current_val {
                    self.propose_single_value_with_context(next_val, ctx)
                } else {
                    ChangeOutcome::Unchanged
                };

                if !outcome.is_canceled() {
                    let _ = self.close_dropdown_with_context(true, ctx);
                }
                outcome
            }
            SelectMode::Multiple => {
                let current_vals = self.values();
                let mut next_vals = current_vals.clone();
                if let Some(pos) = next_vals.iter().position(|v| v == val) {
                    next_vals.remove(pos);
                } else {
                    next_vals.push(val.to_owned());
                }

                if next_vals != current_vals {
                    self.propose_multiple_values_with_context(next_vals, ctx)
                } else {
                    ChangeOutcome::Unchanged
                }
            }
        }
    }

    pub fn toggle_item(&self, val: &str) {
        self.select_item(val);
    }

    // -------------------------------------------------------------------------
    // Labels & Highlight Navigation (`viewport.rs` SSoT)
    // -------------------------------------------------------------------------

    pub fn item_label(&self, val: &str) -> Option<String> {
        if let Ok(labels) = self.state.selected_labels.try_read()
            && let Some(lbl) = labels.get(val)
        {
            return Some(lbl.clone());
        }
        let reg = self.state.registry.read();
        if let Some(item) = reg.active_items().find(|i| i.value == val) {
            return Some(item.label.clone());
        }
        self.state
            .items
            .read()
            .iter()
            .find(|i| i.value == val)
            .map(|i| i.text.clone())
    }

    pub fn highlight_next(&self) {
        self.clear_initial_highlight_pending();
        let reg = self.state.registry.read();
        let enabled: Vec<String> = if !reg.ordered_item_ids.is_empty() {
            reg.active_items()
                .filter(|i| !i.disabled)
                .map(|i| i.value.clone())
                .collect()
        } else {
            self.state
                .items
                .read()
                .iter()
                .filter(|i| !i.disabled)
                .map(|i| i.value.clone())
                .collect()
        };
        if enabled.is_empty() {
            return;
        }

        let loop_selection = self.select.read().loop_selection();
        let current = self.highlighted_value();
        let curr_idx = current
            .as_ref()
            .and_then(|v| enabled.iter().position(|i| i == v));

        let next_idx = match curr_idx {
            Some(idx) => {
                if idx + 1 < enabled.len() {
                    idx + 1
                } else if loop_selection {
                    0
                } else {
                    idx
                }
            }
            None => 0,
        };

        self.set_highlighted(Some(enabled[next_idx].clone()));
    }

    pub fn highlight_prev(&self) {
        self.clear_initial_highlight_pending();
        let reg = self.state.registry.read();
        let enabled: Vec<String> = if !reg.ordered_item_ids.is_empty() {
            reg.active_items()
                .filter(|i| !i.disabled)
                .map(|i| i.value.clone())
                .collect()
        } else {
            self.state
                .items
                .read()
                .iter()
                .filter(|i| !i.disabled)
                .map(|i| i.value.clone())
                .collect()
        };
        if enabled.is_empty() {
            return;
        }

        let loop_selection = self.select.read().loop_selection();
        let current = self.highlighted_value();
        let curr_idx = current
            .as_ref()
            .and_then(|v| enabled.iter().position(|i| i == v));

        let prev_idx = match curr_idx {
            Some(0) => {
                if loop_selection {
                    enabled.len() - 1
                } else {
                    0
                }
            }
            Some(idx) => idx - 1,
            None => enabled.len() - 1,
        };

        self.set_highlighted(Some(enabled[prev_idx].clone()));
    }

    pub fn highlight_first(&self) {
        self.clear_initial_highlight_pending();
        let reg = self.state.registry.read();
        if let Some(first) = reg.active_items().find(|i| !i.disabled) {
            self.set_highlighted(Some(first.value.clone()));
            return;
        }
        let items = self.state.items.read();
        if let Some(first) = items.iter().find(|i| !i.disabled) {
            self.set_highlighted(Some(first.value.clone()));
        }
    }

    pub fn highlight_last(&self) {
        self.clear_initial_highlight_pending();
        let reg = self.state.registry.read();
        let active: Vec<_> = reg.active_items().filter(|i| !i.disabled).collect();
        if let Some(last) = active.last() {
            self.set_highlighted(Some(last.value.clone()));
            return;
        }
        let items = self.state.items.read();
        if let Some(last) = items.iter().rev().find(|i| !i.disabled) {
            self.set_highlighted(Some(last.value.clone()));
        }
    }

    pub fn handle_content_keydown(&self, event: &KeyboardEvent, now_ms: f64) {
        if !self.is_open() || is_ime_composing_key(event) {
            return;
        }
        let key = event.key();
        match translate_nav_key(&key) {
            Some(NavKey::ArrowDown) => {
                event.prevent_default();
                self.highlight_next();
            }
            Some(NavKey::ArrowUp) => {
                event.prevent_default();
                self.highlight_prev();
            }
            Some(NavKey::Home) => {
                event.prevent_default();
                self.highlight_first();
            }
            Some(NavKey::End) => {
                event.prevent_default();
                self.highlight_last();
            }
            Some(NavKey::Enter) => {
                event.prevent_default();
                if let Some(cand) = self.highlighted_value() {
                    let _ = self.select_item_with_context(
                        &cand,
                        ChangeContext::new(ChangeReason::Selection, ChangeSource::Keyboard),
                    );
                }
            }
            Some(NavKey::Space) => {
                event.prevent_default();
                if self.has_active_typeahead(now_ms) {
                    self.handle_typeahead(' ', now_ms);
                } else if let Some(cand) = self.highlighted_value() {
                    let _ = self.select_item_with_context(
                        &cand,
                        ChangeContext::new(ChangeReason::Selection, ChangeSource::Keyboard),
                    );
                }
            }
            Some(NavKey::Escape) => {
                if self.adapter.is_host_bridge_handling_escape() && self.has_dismiss_layer() {
                    return;
                }
                event.prevent_default();
                let _ = self.close_dropdown_with_context(
                    true,
                    ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard),
                );
            }
            Some(NavKey::Tab) => {
                let _ = self.close_dropdown_with_context(
                    false,
                    ChangeContext::new(ChangeReason::FocusOut, ChangeSource::Keyboard),
                );
            }
            _ => {
                if let Key::Character(ref s) = key {
                    let mut chars = s.chars();
                    if let (Some(ch), None) = (chars.next(), chars.next())
                        && (ch.is_alphanumeric() || ch.is_whitespace())
                    {
                        self.handle_typeahead(ch, now_ms);
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Typeahead (`typeahead.rs` SSoT)
    // -------------------------------------------------------------------------

    pub fn typeahead_buffer(&self) -> String {
        self.state.typeahead.read().search().to_owned()
    }

    pub fn has_active_typeahead(&self, now_ms: f64) -> bool {
        let buf = self.state.typeahead.read();
        let last_time = *self.state.last_key_timestamp_ms.read();
        !buf.search().is_empty() && (now_ms - last_time) <= SELECT_TYPEAHEAD_WINDOW_MS
    }

    fn push_select_typeahead_char(
        &self,
        ch: char,
        now_ms: f64,
        include_select_def: bool,
    ) -> Option<String> {
        let last_time = *self.state.last_key_timestamp_ms.read();
        let mut ta_sig = self.state.typeahead;

        let effective_ms_u64 = {
            let mut buf = ta_sig.write();
            if now_ms - last_time > SELECT_TYPEAHEAD_WINDOW_MS {
                buf.reset();
            }
            // Preserve exact inclusive 500.0ms boundary against `TypeaheadBuffer`'s `< 500` check.
            if !buf.search().is_empty()
                && (now_ms - last_time) <= SELECT_TYPEAHEAD_WINDOW_MS
                && let Some(prev_u64) = buf.last_typed_ms()
            {
                let raw = now_ms.max(0.0) as u64;
                if raw.saturating_sub(prev_u64) >= TypeaheadConfig::SELECT.timeout_ms {
                    prev_u64.saturating_add(TypeaheadConfig::SELECT.timeout_ms - 1)
                } else {
                    raw
                }
            } else {
                now_ms.max(0.0) as u64
            }
        };

        let mut time_sig = self.state.last_key_timestamp_ms;
        time_sig.set(now_ms);

        let reg = self.state.registry.read();
        let reg_items: Vec<(String, String, bool)> = reg
            .active_items()
            .map(|i| (i.value.clone(), i.label.clone(), i.disabled))
            .collect();
        drop(reg);

        let items_snapshot = self.state.items.read().clone();
        let def_items = self.select.read().items().to_vec();

        let query = {
            let mut buf = ta_sig.write();
            let q = buf.push_query_char(ch, effective_ms_u64)?;
            q.to_owned()
        };

        if !reg_items.is_empty() {
            let candidates: Vec<TypeaheadCandidate<'_>> = reg_items
                .iter()
                .map(|(v, l, d)| TypeaheadCandidate::with_value(v, l, v, *d))
                .collect();
            if let Some(matched) = ui_sdk::foundation::typeahead::match_next_typeahead_item(
                &candidates,
                &query,
                None,
                TypeaheadConfig::SELECT.cycle_repeated_char,
            ) {
                return Some(matched);
            }
        }

        if !items_snapshot.is_empty() {
            let candidates: Vec<TypeaheadCandidate<'_>> = items_snapshot
                .iter()
                .map(|i| TypeaheadCandidate::with_value(&i.value, &i.text, &i.value, i.disabled))
                .collect();
            if let Some(matched) = ui_sdk::foundation::typeahead::match_next_typeahead_item(
                &candidates,
                &query,
                None,
                TypeaheadConfig::SELECT.cycle_repeated_char,
            ) {
                return Some(matched);
            }
        }

        if include_select_def && !def_items.is_empty() {
            let candidates: Vec<TypeaheadCandidate<'_>> = def_items
                .iter()
                .map(|i| TypeaheadCandidate::with_value(&i.value, &i.text, &i.value, i.disabled))
                .collect();
            return ui_sdk::foundation::typeahead::match_next_typeahead_item(
                &candidates,
                &query,
                None,
                TypeaheadConfig::SELECT.cycle_repeated_char,
            );
        }

        None
    }

    pub fn handle_typeahead(&self, ch: char, now_ms: f64) {
        self.clear_initial_highlight_pending();
        if let Some(matched) = self.push_select_typeahead_char(ch, now_ms, false) {
            self.set_highlighted(Some(matched));
        }
    }

    pub fn handle_closed_typeahead(&self, ch: char, now_ms: f64) {
        if let Some(val) = self.push_select_typeahead_char(ch, now_ms, true) {
            let _ = self.select_item_with_context(
                &val,
                ChangeContext::new(ChangeReason::Selection, ChangeSource::Keyboard),
            );
        }
    }

    pub fn handle_trigger_keydown(&self, event: &KeyboardEvent) {
        if self.is_disabled() || self.is_open() || is_ime_composing_key(event) {
            return;
        }
        let now_ms = self.host.clock().now_ms().unwrap_or(0) as f64;
        let key = event.key();

        match translate_nav_key(&key) {
            Some(NavKey::ArrowDown | NavKey::Space | NavKey::Enter) => {
                event.prevent_default();
                self.open_dropdown_keyboard(false);
            }
            Some(NavKey::ArrowUp) => {
                event.prevent_default();
                self.open_dropdown_keyboard(true);
            }
            _ => {
                if let Key::Character(ref s) = key {
                    let mut chars = s.chars();
                    if let (Some(ch), None) = (chars.next(), chars.next())
                        && (ch.is_alphanumeric() || ch.is_whitespace())
                    {
                        event.prevent_default();
                        self.handle_closed_typeahead(ch, now_ms);
                    }
                }
            }
        }
    }
}

pub fn select_content_css_variables(geometry: &GeometryVars) -> Vec<(String, String)> {
    let mut vars: Vec<(String, String)> = geometry
        .css_iter()
        .chain(geometry.unprefixed_css_iter())
        .chain(geometry.compatibility_alias_iter(
            SELECT_RADIX_COMPATIBILITY_PREFIX,
            SELECT_RADIX_ANCHOR_LABEL,
        ))
        .collect();

    let avail_w = geometry
        .css_get("--monoxus-select-available-width")
        .unwrap_or_else(|| format!("{}px", geometry.available_width()));
    let avail_h = geometry
        .css_get("--monoxus-select-available-height")
        .unwrap_or_else(|| format!("{}px", geometry.available_height()));

    // Standardized --monoxus-select-* content variables
    vars.push((
        "--monoxus-select-content-transform-origin".to_string(),
        geometry.transform_origin_css_value(),
    ));
    vars.push((
        "--monoxus-select-content-available-width".to_string(),
        avail_w,
    ));
    vars.push((
        "--monoxus-select-content-available-height".to_string(),
        avail_h,
    ));

    // Legacy --bits-select-* compatibility aliases
    vars.push((
        "--bits-select-anchor-width".to_string(),
        format!("{}px", geometry.anchor_width()),
    ));
    vars.push((
        "--bits-select-anchor-height".to_string(),
        format!("{}px", geometry.anchor_height()),
    ));
    vars.push((
        "--bits-select-content-available-width".to_string(),
        format!("{}px", geometry.available_width()),
    ));
    vars.push((
        "--bits-select-content-available-height".to_string(),
        format!("{}px", geometry.available_height()),
    ));
    vars.push((
        "--bits-select-content-transform-origin".to_string(),
        geometry.transform_origin_css_value(),
    ));

    vars
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui_sdk::foundation::shared::ScopeHandle;

    fn run_in_vdom(f: impl FnOnce()) {
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, f);
    }

    #[test]
    fn select_runtime_single_and_multiple_selection_contracts() {
        run_in_vdom(|| {
            let scope = ScopeHandle::root("core-select-test").child("single");
            let select = Select::new(scope).with_items(vec![
                SelectItemData::new("apple", "Apple", false),
                SelectItemData::new("banana", "Banana", false),
                SelectItemData::new("cherry", "Cherry", true),
            ]);
            let rt = SelectRuntime::new(select);

            assert!(rt.value().is_none());
            assert!(!rt.is_open());

            rt.open_dropdown_keyboard(false);
            assert!(rt.is_open());
            assert_eq!(rt.highlighted_value().as_deref(), Some("apple"));

            rt.highlight_next();
            assert_eq!(rt.highlighted_value().as_deref(), Some("banana"));

            rt.select_item("banana");
            assert_eq!(rt.value().as_deref(), Some("banana"));
            assert!(!rt.is_open());

            // Clear-item resets to None
            rt.open_dropdown();
            rt.select_item("");
            assert!(rt.value().is_none());
            assert!(!rt.is_open());

            // Multiple mode toggles without closing
            let multi_scope = ScopeHandle::root("core-select-test").child("multi");
            let multi = Select::new(multi_scope)
                .with_mode(SelectMode::Multiple)
                .with_items(vec![
                    SelectItemData::new("a", "Alpha", false),
                    SelectItemData::new("b", "Beta", false),
                ]);
            let mrt = SelectRuntime::new(multi);
            mrt.open_dropdown();
            mrt.select_item("a");
            mrt.select_item("b");
            assert_eq!(mrt.values(), vec!["a".to_string(), "b".to_string()]);
            assert!(mrt.is_open());
            mrt.toggle_item("a");
            assert_eq!(mrt.values(), vec!["b".to_string()]);
        });
    }

    #[test]
    fn select_runtime_typeahead_and_drag_threshold_contracts() {
        run_in_vdom(|| {
            let scope = ScopeHandle::root("core-select-test").child("typeahead");
            let select = Select::new(scope).with_items(vec![
                SelectItemData::new("apricot", "Apricot", false),
                SelectItemData::new("banana", "Banana", false),
                SelectItemData::new("blueberry", "Blueberry", false),
            ]);
            let rt = SelectRuntime::new(select);

            rt.handle_closed_typeahead('b', 100.0);
            assert_eq!(rt.value().as_deref(), Some("banana"));
            assert!(rt.has_active_typeahead(500.0));
            assert!(!rt.has_active_typeahead(700.0));

            rt.handle_closed_typeahead('b', 700.0);
            rt.handle_closed_typeahead('l', 750.0);
            assert_eq!(rt.value().as_deref(), Some("blueberry"));

            // Trigger drag threshold tracking
            rt.set_trigger_pointer_down_pos(Some((100.0, 100.0)));
            rt.record_trigger_drag_pos(105.0, 104.0);
            assert!(!rt.last_trigger_drag_exceeds_threshold());
            rt.record_trigger_drag_pos(115.0, 100.0);
            assert!(rt.last_trigger_drag_exceeds_threshold());
            rt.clear_trigger_pointer_down_pos();
            assert!(!rt.last_trigger_drag_exceeds_threshold());
        });
    }

    #[test]
    fn select_scroll_metrics_and_css_variables_contracts() {
        let metrics = SelectScrollMetrics {
            scroll_top: 10.0,
            scroll_left: 0.0,
            client_height: 100.0,
            scroll_height: 240.0,
            can_scroll_up: false,
            can_scroll_down: false,
        };
        assert!(metrics.can_scroll_up());
        assert!(metrics.can_scroll_down());

        let geom = GeometryVars::new(
            "select", 12.0, 34.0, 16.0, 0.0, 200.0, 150.0, 120.0, 36.0, 180.0, 140.0,
        )
        .with_css_prefix("monoxus");
        let vars = select_content_css_variables(&geom);
        assert!(
            vars.iter()
                .any(|(k, v)| k == "--monoxus-select-content-available-width" && v == "200px")
        );
        assert!(
            vars.iter()
                .any(|(k, v)| k == "--radix-select-trigger-width" && v == "120px")
        );
        assert!(
            vars.iter()
                .any(|(k, v)| k == "--bits-select-anchor-height" && v == "36px")
        );
        assert!(vars.iter().any(|(k, v)| k == "--anchor-width" && v == "120px"));
    }

    #[test]
    fn select_item_aligned_max_height_captures_reuses_and_resets_across_keep_mounted_reopen() {
        use std::cell::RefCell;
        use std::collections::HashMap;
        use ui_sdk::foundation::overlay::grace::{Point2D, Rect2D};
        use crate::host::{HostGuard, NOOP_HOST, OverlayPointerHost, OverlayPointerKind};

        #[derive(Default)]
        struct MockGeom {
            rects: HashMap<String, Rect2D>,
            scroll_metrics: Option<SelectScrollMetrics>,
            window_size: (f64, f64),
        }

        thread_local! {
            static MOCK_GEOM: RefCell<MockGeom> = RefCell::new(MockGeom::default());
        }

        struct MockSelectHost;

        impl OverlayPointerHost for MockSelectHost {
            fn subscribe_pointer_move(
                &self,
                _on_move: Rc<dyn Fn(Point2D, OverlayPointerKind)>,
            ) -> Option<HostGuard> {
                None
            }

            fn element_rect(&self, id: &str) -> Option<Rect2D> {
                MOCK_GEOM.with(|g| g.borrow().rects.get(id).copied())
            }
        }

        impl SelectHostAdapter for MockSelectHost {
            fn get_scroll_metrics(&self, _viewport_id: &str) -> Option<SelectScrollMetrics> {
                MOCK_GEOM.with(|g| g.borrow().scroll_metrics)
            }

            fn viewport_window_size(&self) -> Option<(f64, f64)> {
                Some(MOCK_GEOM.with(|g| g.borrow().window_size))
            }
        }

        static MOCK_HOST: MockSelectHost = MockSelectHost;

        let captured: Rc<RefCell<Option<SelectRuntime>>> = Rc::new(RefCell::new(None));
        let captured_probe = Rc::clone(&captured);

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let scope = ScopeHandle::root("core-select-max-h");
                let select = Select::new(scope)
                    .with_default_value(Some("item-5".to_string()))
                    .with_open(true)
                    .with_items(vec![
                        SelectItemData::new("item-1", "Item 1", false),
                        SelectItemData::new("item-5", "Item 5", false),
                        SelectItemData::new("item-10", "Item 10", false),
                    ]);
                let host = NOOP_HOST.with_overlay_pointer(&MOCK_HOST);
                let rt = use_select_runtime_full_with_host(
                    select,
                    None::<fn(Option<String>)>,
                    None::<fn(Vec<String>)>,
                    None::<fn(bool)>,
                    None::<fn(bool)>,
                    false,
                    Direction::Ltr,
                    false,
                    host,
                    &MOCK_HOST,
                );
                rt.set_keep_mounted(true);
                *captured_probe.borrow_mut() = Some(rt);
                rsx! { div {} }
            },
            (),
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let rt = captured.borrow().clone().expect("runtime captured");
        let tid = rt.current_trigger_id();
        let cid = rt.current_content_id();
        let vpid = rt.current_viewport_id();
        let item_id = rt.relationships().item_id("item-5");

        let set_geom = |trigger_y: f64, content_h: f64, scroll_h: f64, item_offset: f64| {
            MOCK_GEOM.with(|g| {
                let mut g = g.borrow_mut();
                g.rects.clear();
                g.rects
                    .insert(tid.clone(), Rect2D::new(100.0, trigger_y, 180.0, 36.0));
                g.rects
                    .insert(cid.clone(), Rect2D::new(100.0, 0.0, 180.0, content_h));
                g.rects
                    .insert(vpid.clone(), Rect2D::new(100.0, 0.0, 180.0, content_h));
                g.rects
                    .insert(item_id.clone(), Rect2D::new(100.0, item_offset, 180.0, 36.0));
                g.scroll_metrics = Some(SelectScrollMetrics {
                    scroll_top: 0.0,
                    scroll_left: 0.0,
                    client_height: content_h,
                    scroll_height: scroll_h,
                    can_scroll_up: false,
                    can_scroll_down: scroll_h > content_h,
                });
                g.window_size = (1024.0, 800.0);
            });
        };

        // 1. Initial measuring pass with author max-height 220px (< full 500px and < available 780px).
        set_geom(340.0, 220.0, 500.0, 220.0);
        let pos1 = dom.in_scope(ScopeId::APP, || {
            rt.compute_and_apply_item_aligned_position(&cid)
        });
        assert!(!pos1.fell_back_to_popper);
        assert_eq!(pos1.height, 220.0);
        assert_eq!(
            *rt.state.item_aligned_max_height.peek(),
            Some(220.0),
            "initial measuring pass must capture author max-height cap"
        );
        // Trigger midpoint = 340 + 18 = 358; selected item center = pos1.top + (220 + 18) - pos1.scroll_top.
        let aligned_item_mid = pos1.top + 220.0 + 18.0 - pos1.scroll_top;
        assert!(
            (aligned_item_mid - 358.0).abs() <= 0.5,
            "constrained item-aligned popup must align item midpoint ({aligned_item_mid}) with trigger midpoint (358.0)"
        );
        assert!(
            pos1.top > 100.0,
            "constrained popup must stay centered around trigger instead of detaching upward, got top={}",
            pos1.top
        );

        // 2. Subsequent trigger_moved recomputation (`item_aligned_position.is_some()`) reuses cached 220px cap.
        set_geom(400.0, 500.0, 500.0, 220.0);
        let pos2 = dom.in_scope(ScopeId::APP, || {
            rt.compute_and_apply_item_aligned_position(&cid)
        });
        assert_eq!(pos2.height, 220.0);
        assert_eq!(
            *rt.state.item_aligned_max_height.peek(),
            Some(220.0),
            "recomputation while open must reuse cached item_aligned_max_height"
        );

        // 3. Close while keep_mounted: true -> close/unmount effect clears both position and max_height.
        dom.in_scope(ScopeId::APP, || rt.close_dropdown());
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(
            rt.state.item_aligned_position.peek().is_none(),
            "closing with keep_mounted: true must clear item_aligned_position"
        );
        assert!(
            rt.state.item_aligned_max_height.peek().is_none(),
            "closing with keep_mounted: true must clear item_aligned_max_height"
        );

        // 4. Reopen with unconstrained content (180px == scrollHeight 180px) -> writes None cleanly.
        dom.in_scope(ScopeId::APP, || rt.open_dropdown());
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        set_geom(340.0, 180.0, 180.0, 72.0);
        let pos3 = dom.in_scope(ScopeId::APP, || {
            rt.compute_and_apply_item_aligned_position(&cid)
        });
        assert_eq!(pos3.height, 180.0);
        assert_eq!(
            *rt.state.item_aligned_max_height.peek(),
            None,
            "reopen measuring pass must unconditionally write None when unconstrained"
        );

        // 5. Explicit set_item_aligned_position(None) also clears item_aligned_max_height.
        dom.in_scope(ScopeId::APP, || {
            rt.set_item_aligned_position(None);
            set_geom(340.0, 220.0, 500.0, 220.0);
            let _ = rt.compute_and_apply_item_aligned_position(&cid);
            assert_eq!(*rt.state.item_aligned_max_height.peek(), Some(220.0));
            rt.set_item_aligned_position(None);
            assert_eq!(*rt.state.item_aligned_max_height.peek(), None);
        });
    }

    #[test]
    fn select_scroll_edge_tolerance_and_scroll_arrow_refcount() {
        use std::cell::RefCell;

        let near_top = SelectScrollMetrics {
            scroll_top: 0.8,
            scroll_left: 0.0,
            client_height: 100.0,
            scroll_height: 300.0,
            can_scroll_up: false,
            can_scroll_down: false,
        };
        assert!(
            !near_top.can_scroll_up(),
            "scroll_top=0.8 (<= 1.0px tolerance) must report can_scroll_up=false"
        );
        assert!(near_top.can_scroll_down());

        let past_top = SelectScrollMetrics {
            scroll_top: 1.2,
            ..near_top
        };
        assert!(
            past_top.can_scroll_up(),
            "scroll_top=1.2 (> 1.0px tolerance) must report can_scroll_up=true"
        );

        let near_bottom = SelectScrollMetrics {
            scroll_top: 199.2,
            scroll_left: 0.0,
            client_height: 100.0,
            scroll_height: 300.0,
            can_scroll_up: false,
            can_scroll_down: false,
        };
        assert!(near_bottom.can_scroll_up());
        assert!(
            !near_bottom.can_scroll_down(),
            "0.8px remaining at bottom (<= 1.0px tolerance) must report can_scroll_down=false"
        );

        let rt_out: Rc<RefCell<Option<SelectRuntime>>> = Rc::new(RefCell::new(None));
        let rt_capture = Rc::clone(&rt_out);
        let mut dom = VirtualDom::new_with_props(
            move |slot: Rc<RefCell<Option<SelectRuntime>>>| {
                let scope = ScopeHandle::root("arrow-refcount-test");
                let select = Select::new(scope);
                let rt = SelectRuntime::new(select);
                *slot.borrow_mut() = Some(rt);
                rsx! {}
            },
            rt_capture,
        );
        dom.rebuild_in_place();

        let rt = rt_out.borrow().clone().expect("runtime captured");
        dom.in_scope(ScopeId::APP, || {
            assert!(!rt.has_scroll_arrows());
            assert!(!rt.should_hide_native_scrollbar());

            rt.register_scroll_arrow();
            rt.register_scroll_arrow();
            assert!(rt.has_scroll_arrows());
            assert!(rt.should_hide_native_scrollbar());

            rt.set_last_open_was_touch(true);
            assert!(rt.last_open_was_touch());
            assert!(!rt.should_hide_native_scrollbar());

            rt.set_last_open_was_touch(false);
            assert!(rt.should_hide_native_scrollbar());

            rt.unregister_scroll_arrow();
            assert!(rt.has_scroll_arrows());
            rt.unregister_scroll_arrow();
            assert!(!rt.has_scroll_arrows());
            assert!(!rt.should_hide_native_scrollbar());
        });
    }

    #[test]
    fn select_item_aligned_unscales_transformed_content_via_offset_size() {
        use std::cell::RefCell;
        use std::collections::HashMap;
        use ui_sdk::foundation::overlay::Size as FloatingSize;
        use ui_sdk::foundation::overlay::grace::{Point2D, Rect2D};
        use crate::host::{
            HostGuard, NOOP_HOST, OverlayAnimatingHost, OverlayPointerHost, OverlayPointerKind,
        };

        #[derive(Default)]
        struct ScaledMockGeom {
            rects: HashMap<String, Rect2D>,
            offset_sizes: HashMap<String, FloatingSize>,
            scroll_metrics: Option<SelectScrollMetrics>,
            window_size: (f64, f64),
        }

        thread_local! {
            static SCALED_MOCK_GEOM: RefCell<ScaledMockGeom> = RefCell::new(ScaledMockGeom::default());
        }

        struct ScaledMockHost;

        impl OverlayPointerHost for ScaledMockHost {
            fn subscribe_pointer_move(
                &self,
                _on_move: Rc<dyn Fn(Point2D, OverlayPointerKind)>,
            ) -> Option<HostGuard> {
                None
            }

            fn element_rect(&self, id: &str) -> Option<Rect2D> {
                SCALED_MOCK_GEOM.with(|g| g.borrow().rects.get(id).copied())
            }
        }

        impl OverlayAnimatingHost for ScaledMockHost {
            fn element_offset_size(&self, id: &str) -> Option<FloatingSize> {
                SCALED_MOCK_GEOM.with(|g| g.borrow().offset_sizes.get(id).copied())
            }
        }

        impl SelectHostAdapter for ScaledMockHost {
            fn get_scroll_metrics(&self, _viewport_id: &str) -> Option<SelectScrollMetrics> {
                SCALED_MOCK_GEOM.with(|g| g.borrow().scroll_metrics)
            }

            fn viewport_window_size(&self) -> Option<(f64, f64)> {
                Some(SCALED_MOCK_GEOM.with(|g| g.borrow().window_size))
            }
        }

        static SCALED_HOST: ScaledMockHost = ScaledMockHost;

        let captured: Rc<RefCell<Option<SelectRuntime>>> = Rc::new(RefCell::new(None));
        let captured_probe = Rc::clone(&captured);

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let scope = ScopeHandle::root("core-select-scaled");
                let select = Select::new(scope)
                    .with_default_value(Some("item-3".to_string()))
                    .with_open(true)
                    .with_items(vec![
                        SelectItemData::new("item-1", "Item 1", false),
                        SelectItemData::new("item-3", "Item 3", false),
                        SelectItemData::new("item-5", "Item 5", false),
                    ]);
                let host = NOOP_HOST
                    .with_overlay_pointer(&SCALED_HOST)
                    .with_overlay_animating(&SCALED_HOST);
                let rt = use_select_runtime_full_with_host(
                    select,
                    None::<fn(Option<String>)>,
                    None::<fn(Vec<String>)>,
                    None::<fn(bool)>,
                    None::<fn(bool)>,
                    false,
                    Direction::Ltr,
                    false,
                    host,
                    &SCALED_HOST,
                );
                *captured_probe.borrow_mut() = Some(rt);
                rsx! { div {} }
            },
            (),
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let rt = captured.borrow().clone().expect("runtime captured");
        let tid = rt.current_trigger_id();
        let cid = rt.current_content_id();
        let vpid = rt.current_viewport_id();
        let item_id = rt.relationships().item_id("item-3");

        // Content offsetHeight is 245.0px, while CSS transform scale(0.98) makes
        // getBoundingClientRect() report 240.1px (4.9px smaller than scrollHeight 245.0px).
        let scale: f64 = 0.98;
        let offset_w: f64 = 180.0;
        let offset_h: f64 = 245.0;
        let scaled_w = offset_w * scale;
        let scaled_h = offset_h * scale;
        assert!((scaled_h - 240.1).abs() < 1e-6);

        SCALED_MOCK_GEOM.with(|g| {
            let mut g = g.borrow_mut();
            g.rects.clear();
            g.offset_sizes.clear();
            g.rects
                .insert(tid.clone(), Rect2D::new(100.0, 300.0, 180.0, 36.0));
            g.rects
                .insert(cid.clone(), Rect2D::new(100.0, 20.0, scaled_w, scaled_h));
            g.rects
                .insert(vpid.clone(), Rect2D::new(100.0, 20.0, scaled_w, scaled_h));
            g.rects.insert(
                item_id.clone(),
                Rect2D::new(100.0, 20.0 + 72.0 * scale, scaled_w, 36.0 * scale),
            );
            g.offset_sizes.insert(
                cid.clone(),
                FloatingSize::new(offset_w as f32, offset_h as f32),
            );
            g.scroll_metrics = Some(SelectScrollMetrics {
                scroll_top: 0.0,
                scroll_left: 0.0,
                client_height: offset_h,
                scroll_height: offset_h,
                can_scroll_up: false,
                can_scroll_down: false,
            });
            g.window_size = (1024.0, 800.0);
        });

        let pos = dom.in_scope(ScopeId::APP, || {
            rt.compute_and_apply_item_aligned_position(&cid)
        });
        assert!(!pos.fell_back_to_popper);
        assert_eq!(
            *rt.state.item_aligned_max_height.peek(),
            None,
            "transform scale(0.98) must be unscaled via element_offset_size so item_aligned_max_height stays None"
        );
        assert!(
            (pos.height - 245.0).abs() <= 1e-6,
            "aligned height must equal unscaled 245.0px, got {}",
            pos.height
        );
    }
}
