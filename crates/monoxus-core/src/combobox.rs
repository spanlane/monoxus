//! Host-neutral shared [`ComboboxRuntime`], [`ComboboxRuntimeState`], [`ComboboxHostAdapter`],
//! filtering/highlighting/keyboard/selection/chip orchestration over [`HostHandle`],
//! [`PresenceHandle`], [`FloatingHandle`], [`OverlayDismissLayerHandle`], and
//! [`CancellableDelay`].

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, Modifiers, NamedKey};
use dioxus::prelude::*;
use ui_sdk::combobox::{
    attrs::{
        ComboboxContentAttrs, ComboboxEmptyAttrs, ComboboxInputAttrs, ComboboxItemAttrs,
        ComboboxTriggerAttrs, ComboboxViewportAttrs,
    },
    data_slice::{
        filter_item_data, filtered_index_in_data, first_enabled_in_data,
        is_highlight_valid_in_data, is_value_disabled_in_data, label_for_in_data,
        last_enabled_in_data, resolve_filter_highlight_in_data, resolve_input_keydown_in_data,
    },
    registry::ComboboxOptionRegistry,
    relationships::ComboboxRelationships,
    state::{
        ComboboxQueryFreeze, ComboboxState, apply_multiple_toggle, apply_single_toggle,
        resolve_filter_highlight, resolve_input_keydown_in_items, should_bypass_filtering,
    },
};
use ui_sdk::foundation::overlay::floating::{
    FloatingCollisionAvoidance, FloatingPlacement, FloatingPositionMethod, FloatingReadiness,
    GeometryVars, StickyStrategy,
    serialize_css_custom_properties as sdk_serialize_css_custom_properties,
};
use ui_sdk::foundation::overlay::presence::{PresenceState, TransitionStatus};
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

pub use ui_sdk::combobox::types::*;

use crate::{
    foundation::{
        compose::MountedHandle,
        keyboard::{is_escape_key, is_ime_composing_key},
        overlay::{
            CancellableDelay, DismissCallbacks, DismissEvent, FloatingHandle, FloatingMonitorSpec,
            FloatingScrollPolicy, OverlayDismissConfig, OverlayDismissLayerHandle, PresenceHandle,
            use_cancellable_delay_with_host, use_floating_layer_with_host,
            use_overlay_dismiss_layer_with_host, use_presence_with_keep_mounted_and_host,
        },
        shared::{
            CloseAutoFocusEvent, EscapeKeyDownEvent, FocusOutsideEvent, OpenAutoFocusEvent,
            PointerDownOutsideEvent,
        },
        state::{ChangeOutcome, ControllableSignal, sync_signal},
    },
    host::{FloatingUpdateMode, FocusRequest, HostHandle, OverlayDismissReason},
};

pub use crate::foundation::shared::InteractOutsideEvent as ComboboxInteractOutsideEvent;

pub type ComboboxOpenChangeHandler = Rc<dyn Fn(bool)>;
pub type ComboboxValueChangeHandler = Rc<dyn Fn(Option<String>)>;
pub type ComboboxValuesChangeHandler = Rc<dyn Fn(Vec<String>)>;
pub type ComboboxInputValueChangeHandler = Rc<dyn Fn(String)>;

/// Host-neutral context carrying [`ComboboxRuntime`].
#[derive(Clone, PartialEq)]
pub struct ComboboxContext {
    pub runtime: ComboboxRuntime,
}

/// Consumes [`ComboboxContext`] from the enclosing `ComboboxRoot`.
pub fn use_combobox_context() -> ComboboxContext {
    use_context::<ComboboxContext>()
}

/// Returns the currently filtered items for the enclosing `Combobox`, respecting `should_filter`,
/// `filter_mode`, `effective_filter_query`, and `limit`.
pub fn use_filtered_items() -> Vec<ComboboxItemData> {
    let ctx = use_combobox_context();
    ctx.runtime.filtered_items()
}

/// Returns a shared [`Rc`] to the memoized filtered items for the enclosing `Combobox`,
/// avoiding cloning the full `Vec` on every render (especially for virtualized lists).
pub fn use_filtered_items_rc() -> Rc<Vec<ComboboxItemData>> {
    let ctx = use_combobox_context();
    ctx.runtime.filtered_items_rc()
}

/// Returns the case-insensitive string filter helper (`contains`, `starts_with`, `ends_with`).
pub fn use_filter() -> ComboboxFilter {
    ComboboxFilter::new()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboboxPendingHighlight {
    First,
    Last,
    Selected,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ComboboxOpenScrollState {
    #[default]
    Idle,
    InFlight(String, ComboboxScrollAlignment),
    Completed(String, ComboboxScrollAlignment),
}

/// Host-neutral scroll metrics for a combobox viewport container.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComboboxScrollMetrics {
    pub scroll_top: f64,
    pub scroll_left: f64,
    pub client_height: f64,
    pub scroll_height: f64,
    pub can_scroll_up: bool,
    pub can_scroll_down: bool,
}

impl ComboboxScrollMetrics {
    pub fn can_scroll_up(&self) -> bool {
        self.can_scroll_up || self.scroll_top > 0.5
    }

    pub fn can_scroll_down(&self) -> bool {
        self.can_scroll_down || (self.scroll_top + self.client_height < self.scroll_height - 0.5)
    }
}

/// Narrow substrate adapter for host-specific combobox operations.
pub trait ComboboxHostAdapter {
    /// Floating auto-update dispatch mode (`Pull` on DOM, `HostPush` on Canvas).
    fn floating_update_mode(&self) -> FloatingUpdateMode {
        FloatingUpdateMode::Pull
    }

    /// Resolves the effective floating position method for the host lane.
    fn resolve_effective_position_method(
        &self,
        requested: Option<FloatingPositionMethod>,
    ) -> FloatingPositionMethod {
        requested.unwrap_or(FloatingPositionMethod::Absolute)
    }

    /// Whether `FloatingHandle` stays active while `PresenceState::Suspended` (GPU exit
    /// animation).
    fn keep_floating_while_suspended(&self) -> bool {
        false
    }

    /// Whether `on_escape_key_down` `prevent_default()` preserves `default_bubbles` (`false` on
    /// DOM, `true` on GPU).
    fn escape_prevented_bubbles(&self) -> bool {
        false
    }

    /// Whether the host bridge currently reports active IME composition (GPU).
    fn is_ime_composing(&self) -> bool {
        false
    }

    /// Whether the host bridge owns top-down Escape dispatch (GPU).
    fn is_host_bridge_handling_escape(&self) -> bool {
        false
    }

    /// Returns `true` when another overlay already consumed the current Escape press (DOM).
    fn is_overlay_escape_consumed(&self) -> bool {
        false
    }

    /// Marks the current Escape press as consumed (DOM).
    fn mark_overlay_escape_consumed(&self) {}

    /// Registers or unregisters `id` in the host's active overlay layer stack (DOM).
    fn sync_active_overlay_layer(&self, _id: &str, _active: bool) {}

    /// Resets any host dismiss-interaction tracking for `layer_id` (DOM).
    fn reset_dismiss_interaction(&self, _layer_id: &str) {}

    /// Reads scroll metrics for `id`.
    fn get_scroll_metrics(&self, _id: &str) -> Option<ComboboxScrollMetrics> {
        None
    }

    /// Scrolls `id` by `(dx, dy)`, returning `true` when scrolled.
    fn scroll_by(&self, _id: &str, _dx: f64, _dy: f64) -> bool {
        false
    }

    /// Scrolls `id` to absolute `(x, y)` coordinates, returning `true` when scrolled.
    fn scroll_to(&self, _id: &str, _x: f64, _y: f64) -> bool {
        false
    }

    /// Imperatively updates the host input element's displayed text value.
    fn set_input_value(&self, _id: &str, _value: &str) {}

    /// Imperatively updates the host input element's caret/selection range.
    fn set_input_selection_range(&self, _id: &str, _start: usize, _end: usize) {}

    /// Computes the caret offset at the end of `value` (`encode_utf16().count()` on DOM,
    /// `chars().count()` on Canvas).
    fn selection_end_offset(&self, value: &str) -> usize {
        value.encode_utf16().count()
    }

    /// Scrolls `item_id` into view inside `list_id` / `viewport_id` / `fallback_content_id`.
    fn scroll_item_in_viewport(
        &self,
        _list_id: Option<&str>,
        _viewport_id: &str,
        _fallback_content_id: &str,
        _item_id: &str,
        _alignment: ComboboxScrollAlignment,
    ) {
    }

    /// Synchronously attempts to scroll `item_id` into view inside `list_id` / `viewport_id` /
    /// `fallback_content_id`, returning `true` when layout geometry was available and `false`
    /// when container/item rects were missing or had `height <= 0.0`.
    fn try_scroll_item_in_viewport(
        &self,
        list_id: Option<&str>,
        viewport_id: &str,
        fallback_content_id: &str,
        item_id: &str,
        alignment: ComboboxScrollAlignment,
    ) -> bool {
        self.scroll_item_in_viewport(
            list_id,
            viewport_id,
            fallback_content_id,
            item_id,
            alignment,
        );
        true
    }

    /// Focuses the combobox input element.
    fn focus_input_element(&self, host: HostHandle, input_id: &str) {
        host.focus()
            .focus_by_id(input_id, FocusRequest::programmatic());
    }

    /// Focuses a combobox chip element.
    fn focus_chip_element(&self, host: HostHandle, chip_id: &str) {
        host.focus().focus_by_id(chip_id, FocusRequest::keyboard());
    }

    /// Queries descendant element order within `content_id`.
    fn query_descendant_order(
        &self,
        host: HostHandle,
        content_id: &str,
        ids: &[&str],
    ) -> Option<Vec<String>> {
        host.focus().query_descendant_order(content_id, ids)
    }

    /// Optional hook invoked during render when the dismiss layer is open (DOM overlay spec sync).
    fn sync_open_overlay_spec(
        &self,
        _content_id: &str,
        _modal: bool,
        _escape_behavior: DismissBehavior,
        _outside_behavior: DismissBehavior,
    ) {
    }
}

/// Default no-op [`ComboboxHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopComboboxHost;

impl ComboboxHostAdapter for NoopComboboxHost {}

/// Shared static [`NoopComboboxHost`] instance.
pub static NOOP_COMBOBOX_HOST: NoopComboboxHost = NoopComboboxHost;

/// Zero-overhead `Copy` dismiss handle wrapping [`OverlayDismissLayerHandle`] while preserving
/// `set_context_branches`, `sync_branches`, `register_branch`, `unregister_branch`,
/// `rename_layer_id`, `reset_interaction`, `stop`, and `handle_keydown` for untouched host
/// components.
#[derive(Clone, Copy)]
pub struct ComboboxDismissHandle {
    inner: OverlayDismissLayerHandle,
    layer_id: Signal<String>,
    escape_behavior: Signal<Option<DismissBehavior>>,
    extra_branches: CopyValue<Vec<String>>,
    context_branches: CopyValue<Vec<String>>,
    adapter: &'static dyn ComboboxHostAdapter,
}

impl PartialEq for ComboboxDismissHandle {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl ComboboxDismissHandle {
    pub fn inner(&self) -> OverlayDismissLayerHandle {
        self.inner
    }

    pub fn is_alive(&self) -> bool {
        self.inner.is_alive()
    }

    pub fn is_topmost(&self) -> bool {
        self.inner.is_topmost()
    }

    fn flush_merged_branches(&self) {
        let mut merged = Vec::new();
        if let Ok(ctx) = self.context_branches.try_read() {
            for id in ctx.iter() {
                if !id.is_empty() && !merged.contains(id) {
                    merged.push(id.clone());
                }
            }
        }
        if let Ok(extra) = self.extra_branches.try_read() {
            for id in extra.iter() {
                if !id.is_empty() && !merged.contains(id) {
                    merged.push(id.clone());
                }
            }
        }
        self.inner.update_boundaries(&merged);
    }

    pub fn set_context_branches(&self, ids: &[String]) {
        let mut slot = self.context_branches;
        if slot.try_read().is_ok_and(|cur| cur.as_slice() != ids) {
            let _ = slot.try_write().map(|mut w| *w = ids.to_vec());
        }
        self.flush_merged_branches();
    }

    pub fn sync_branches(&self, branches: &[String]) {
        self.set_context_branches(branches);
    }

    pub fn register_branch(&self, id: String) {
        if id.is_empty() {
            return;
        }
        let mut slot = self.extra_branches;
        let already = slot
            .try_read()
            .is_ok_and(|cur| cur.iter().any(|existing| existing == &id));
        if !already
            && let Ok(mut w) = slot.try_write()
            && !w.iter().any(|existing| existing == &id)
        {
            w.push(id);
        }
        self.flush_merged_branches();
    }

    pub fn unregister_branch(&self, id: &str) {
        if id.is_empty() {
            return;
        }
        let mut slot = self.extra_branches;
        if let Ok(mut w) = slot.try_write() {
            w.retain(|existing| existing != id);
        }
        self.flush_merged_branches();
    }

    pub fn rename_layer_id(&self, new_id: &str) {
        self.inner.rename(new_id);
    }

    pub fn reset_interaction(&self) {
        if let Ok(id) = self.layer_id.try_peek()
            && !id.is_empty()
        {
            self.adapter.reset_dismiss_interaction(&id);
        }
    }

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
            .ok()
            .and_then(|g| *g)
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

/// Initialization parameters passed by host `ComboboxRoot` components into
/// [`use_combobox_runtime_with_host`].
#[derive(Clone)]
pub struct ComboboxRuntimeInit {
    pub relationships: ComboboxRelationships,
    pub mode: ComboboxMode,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub invalid: bool,
    pub root_invalid_override: Option<bool>,
    pub aria_describedby: Option<String>,
    pub name: Option<String>,
    pub form: Option<String>,
    pub direction: Direction,
    pub loop_focus: bool,
    pub modal: bool,
    pub inline: bool,
    pub grid: bool,
    pub limit: Option<usize>,
    pub virtualized: bool,
    pub auto_complete: Option<String>,
    pub scroll_alignment: ComboboxScrollAlignment,
    pub allow_deselect: bool,
    pub should_filter: bool,
    pub filter_mode: ComboboxFilterMode,
    pub auto_highlight: ComboboxAutoHighlight,
    pub highlight_item_on_hover: bool,
    pub open_on_input_click: bool,
    pub items: Vec<ComboboxItemData>,
    pub controlled_value: Option<Option<String>>,
    pub controlled_input_value: Option<String>,
    pub initial_open: bool,
    pub baseline_value: Option<String>,
    pub baseline_values: Vec<String>,
    pub baseline_input_value: String,
    pub open_ctl: ControllableSignal<bool>,
    pub value_ctl: ControllableSignal<Option<String>>,
    pub values_ctl: ControllableSignal<Vec<String>>,
    pub input_value_ctl: ControllableSignal<String>,
    pub on_open_change_complete: Option<EventHandler<bool>>,
    pub on_item_highlighted: Option<EventHandler<(Option<String>, ComboboxHighlightDetails)>>,
}

/// Shared reactive and non-reactive state bag for [`ComboboxRuntime`].
#[derive(Clone, Copy)]
pub struct ComboboxRuntimeState {
    // Reactive ComboboxRoot config signals
    pub mode: Signal<ComboboxMode>,
    pub disabled: Signal<bool>,
    pub read_only: Signal<bool>,
    pub required: Signal<bool>,
    pub invalid: Signal<bool>,
    pub root_invalid_override: Signal<Option<bool>>,
    pub root_aria_describedby: Signal<Option<String>>,
    pub loop_focus: Signal<bool>,
    pub modal: Signal<bool>,
    pub inline: Signal<bool>,
    pub grid: Signal<bool>,
    pub limit: Signal<Option<usize>>,
    pub virtualized: Signal<bool>,
    pub auto_complete: Signal<Option<String>>,
    pub direction: Signal<Direction>,
    pub scroll_alignment: Signal<ComboboxScrollAlignment>,
    pub allow_deselect: Signal<bool>,
    pub clear_on_deselect: Signal<bool>,
    pub should_filter: Signal<bool>,
    pub filter_mode: Signal<ComboboxFilterMode>,
    pub auto_highlight: Signal<ComboboxAutoHighlight>,
    pub highlight_item_on_hover: Signal<bool>,
    pub open_on_input_click: Signal<bool>,
    pub query_freeze: Signal<ComboboxQueryFreeze>,
    pub name: Signal<Option<String>>,
    pub form: Signal<Option<String>>,

    // Non-reactive ComboboxRoot callbacks (`Dioxus #5894`)
    pub on_open_change_complete: CopyValue<Option<EventHandler<bool>>>,
    #[allow(clippy::type_complexity)]
    pub on_item_highlighted:
        CopyValue<Option<EventHandler<(Option<String>, ComboboxHighlightDetails)>>>,
    pub on_composite_focus_in: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub on_composite_focus_out: CopyValue<Option<EventHandler<FocusEvent>>>,
    pub on_region_dismiss: CopyValue<Option<EventHandler<()>>>,

    // Value / open / highlight state
    pub open: Signal<bool>,
    pub open_ctl: ControllableSignal<bool>,
    pub value: Signal<Option<String>>,
    pub value_ctl: ControllableSignal<Option<String>>,
    pub values: Signal<Vec<String>>,
    pub values_ctl: ControllableSignal<Vec<String>>,
    pub input_value: Signal<String>,
    pub input_value_ctl: ControllableSignal<String>,
    pub highlighted_value: Signal<Option<String>>,
    pub pending_open_highlight: Signal<Option<ComboboxPendingHighlight>>,
    pub pending_open_clear_timer: CancellableDelay,
    pub pending_open_scroll: Signal<Option<(String, ComboboxScrollAlignment)>>,
    pub pending_open_scroll_timer: CancellableDelay,
    pub open_scroll_state: CopyValue<ComboboxOpenScrollState>,
    pub open_handled_in_event: CopyValue<bool>,
    pub pending_input_reconcile: Signal<u64>,
    pub registry: Signal<ComboboxOptionRegistry>,
    pub registry_version: Signal<u64>,
    pub seeded_items: Signal<Vec<ComboboxItemData>>,
    pub filtered_items_memo: Memo<Rc<Vec<ComboboxItemData>>>,
    pub item_indices: Signal<Vec<(String, usize)>>,
    pub chip_ids: Signal<Vec<(String, String)>>,
    pub pressed_item: Signal<Option<PressedComboboxItem>>,
    pub suppress_next_click: CopyValue<bool>,
    pub is_composing: Signal<bool>,
    pub user_has_scrolled: Signal<bool>,
    pub content_mounted: Signal<bool>,
    pub is_static_content: Signal<bool>,
    pub uses_positioner: Signal<bool>,
    pub instant_reason: Signal<Option<ComboboxPopupInstantReason>>,
    pub default_value_initial: Signal<Option<String>>,
    pub default_values_initial: Signal<Vec<String>>,
    pub default_input_value_initial: Signal<String>,
    pub reset_epoch: Signal<u64>,

    pub input_id: Signal<String>,
    pub input_group_id: Signal<Option<String>>,
    pub label_id: Signal<Option<String>>,
    pub chips_id: Signal<Option<String>>,
    pub trigger_id: Signal<String>,
    pub backdrop_id: Signal<Option<String>>,
    pub positioner_id: Signal<Option<String>>,
    pub list_id: Signal<Option<String>>,
    pub content_id: Signal<String>,
    pub viewport_id: Signal<String>,
    pub arrow_id: Signal<Option<String>>,
    pub clear_id: Signal<Option<String>>,
    pub extra_boundaries: Signal<Vec<String>>,
    pub arrow_dimensions: Signal<(f32, f32)>,
    pub input_in_content: Signal<bool>,
    pub input_mounted_outside: Signal<bool>,
    pub trigger_mounted: Signal<bool>,

    pub preferred_side: Signal<PlacementSide>,
    pub preferred_align: Signal<PlacementAlign>,
    pub side_offset: Signal<f32>,
    pub align_offset: Signal<f32>,
    pub avoid_collisions: Signal<bool>,
    pub collision_boundary: Signal<Option<String>>,
    pub collision_avoidance: Signal<Option<FloatingCollisionAvoidance>>,
    pub collision_padding: Signal<f32>,
    pub arrow_padding: Signal<f32>,
    pub hide_when_detached: Signal<bool>,
    pub sticky: Signal<Option<StickyStrategy>>,
    pub custom_anchor: Signal<Option<String>>,
    pub position_method: Signal<Option<FloatingPositionMethod>>,
    pub disable_anchor_tracking: Signal<bool>,
    pub force_mount: Signal<bool>,
    pub keep_mounted: Signal<bool>,
    pub initial_focus: Signal<Option<String>>,
    pub final_focus: Signal<Option<String>>,
    pub escape_key_down_behavior: Signal<Option<DismissBehavior>>,
    pub interact_outside_behavior: Signal<Option<DismissBehavior>>,

    pub can_scroll_up: Signal<bool>,
    pub can_scroll_down: Signal<bool>,

    pub on_interact_outside: CopyValue<Option<EventHandler<ComboboxInteractOutsideEvent>>>,
    pub on_pointer_down_outside: CopyValue<Option<EventHandler<PointerDownOutsideEvent>>>,
    pub on_focus_outside: CopyValue<Option<EventHandler<FocusOutsideEvent>>>,
    pub on_escape_key_down: CopyValue<Option<EventHandler<EscapeKeyDownEvent>>>,
    pub on_open_auto_focus: CopyValue<Option<EventHandler<OpenAutoFocusEvent>>>,
    pub on_close_auto_focus: CopyValue<Option<EventHandler<CloseAutoFocusEvent>>>,

    pub presence: PresenceHandle,
    pub floating: FloatingHandle,
    pub dismiss: ComboboxDismissHandle,
    pub child_branches: CopyValue<Vec<String>>,
}

/// Host-neutral combobox runtime managing filtering, highlighting, keyboard navigation,
/// selection, chips, presence, floating placement, dismiss layering, and attribute projection.
#[derive(Clone)]
pub struct ComboboxRuntime {
    pub relationships: ComboboxRelationships,
    host: HostHandle,
    adapter: &'static dyn ComboboxHostAdapter,
    pub state: ComboboxRuntimeState,
}

impl PartialEq for ComboboxRuntime {
    fn eq(&self, other: &Self) -> bool {
        self.relationships == other.relationships && self.host == other.host
    }
}

/// Initializes a host-neutral [`ComboboxRuntime`] over `host` and `adapter`.
pub fn use_combobox_runtime_with_host(
    init: ComboboxRuntimeInit,
    host: HostHandle,
    adapter: &'static dyn ComboboxHostAdapter,
) -> ComboboxRuntime {
    let relationships = init.relationships;
    let open_ctl = init.open_ctl;
    let open_sig = open_ctl.signal();
    let value_ctl = init.value_ctl;
    let value_sig = value_ctl.signal();
    let values_ctl = init.values_ctl;
    let values_sig = values_ctl.signal();
    let input_value_ctl = init.input_value_ctl;
    let input_value_sig = input_value_ctl.signal();

    let mut mode_sig = use_signal(|| init.mode);
    sync_signal(&mut mode_sig, init.mode);
    let mut disabled_sig = use_signal(|| init.disabled);
    sync_signal(&mut disabled_sig, init.disabled);
    let mut read_only_sig = use_signal(|| init.read_only);
    sync_signal(&mut read_only_sig, init.read_only);
    let mut required_sig = use_signal(|| init.required);
    sync_signal(&mut required_sig, init.required);
    let mut invalid_sig = use_signal(|| init.invalid);
    sync_signal(&mut invalid_sig, init.invalid);
    let mut root_invalid_override_sig = use_signal(|| init.root_invalid_override);
    sync_signal(&mut root_invalid_override_sig, init.root_invalid_override);
    let mut root_aria_describedby_sig = use_signal(|| init.aria_describedby.clone());
    sync_signal(&mut root_aria_describedby_sig, init.aria_describedby);
    let mut loop_focus_sig = use_signal(|| init.loop_focus);
    sync_signal(&mut loop_focus_sig, init.loop_focus);
    let mut modal_sig = use_signal(|| init.modal);
    sync_signal(&mut modal_sig, init.modal);
    let mut inline_sig = use_signal(|| init.inline);
    sync_signal(&mut inline_sig, init.inline);
    let mut grid_sig = use_signal(|| init.grid);
    sync_signal(&mut grid_sig, init.grid);
    let mut limit_sig = use_signal(|| init.limit);
    sync_signal(&mut limit_sig, init.limit);
    let mut virtualized_sig = use_signal(|| init.virtualized);
    sync_signal(&mut virtualized_sig, init.virtualized);
    let mut auto_complete_sig = use_signal(|| init.auto_complete.clone());
    sync_signal(&mut auto_complete_sig, init.auto_complete);
    let mut direction_sig = use_signal(|| init.direction);
    sync_signal(&mut direction_sig, init.direction);
    let mut scroll_alignment_sig = use_signal(|| init.scroll_alignment);
    sync_signal(&mut scroll_alignment_sig, init.scroll_alignment);
    let mut allow_deselect_sig = use_signal(|| init.allow_deselect);
    sync_signal(&mut allow_deselect_sig, init.allow_deselect);
    let clear_on_deselect_sig = use_signal(|| false);
    let mut should_filter_sig = use_signal(|| init.should_filter);
    sync_signal(&mut should_filter_sig, init.should_filter);
    let mut filter_mode_sig = use_signal(|| init.filter_mode);
    sync_signal(&mut filter_mode_sig, init.filter_mode);
    let mut auto_highlight_sig = use_signal(|| init.auto_highlight);
    sync_signal(&mut auto_highlight_sig, init.auto_highlight);
    let mut highlight_item_on_hover_sig = use_signal(|| init.highlight_item_on_hover);
    sync_signal(&mut highlight_item_on_hover_sig, init.highlight_item_on_hover);
    let mut open_on_input_click_sig = use_signal(|| init.open_on_input_click);
    sync_signal(&mut open_on_input_click_sig, init.open_on_input_click);
    let mut query_freeze_sig = use_signal(ComboboxQueryFreeze::new);
    let mut name_sig = use_signal(|| init.name.clone());
    sync_signal(&mut name_sig, init.name);
    let mut form_sig = use_signal(|| init.form.clone());
    sync_signal(&mut form_sig, init.form);
    let seeded_items_sig = use_signal(|| init.items.clone());

    let mut on_open_change_complete_slot =
        use_hook(|| CopyValue::new(init.on_open_change_complete));
    on_open_change_complete_slot.set(init.on_open_change_complete);
    let mut on_item_highlighted_slot = use_hook(|| CopyValue::new(init.on_item_highlighted));
    on_item_highlighted_slot.set(init.on_item_highlighted);
    let on_composite_focus_in_slot = use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));
    let on_composite_focus_out_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<FocusEvent>>));
    let on_region_dismiss_slot = use_hook(|| CopyValue::new(None::<EventHandler<()>>));
    let on_interact_outside_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<ComboboxInteractOutsideEvent>>));
    let on_pointer_down_outside_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<PointerDownOutsideEvent>>));
    let on_focus_outside_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<FocusOutsideEvent>>));
    let on_escape_key_down_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<EscapeKeyDownEvent>>));
    let on_open_auto_focus_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<OpenAutoFocusEvent>>));
    let on_close_auto_focus_slot =
        use_hook(|| CopyValue::new(None::<EventHandler<CloseAutoFocusEvent>>));

    let mut highlighted_value = use_signal(|| None::<String>);
    let mut pending_open_highlight = use_signal(|| {
        if init.initial_open {
            if init.auto_highlight == ComboboxAutoHighlight::Always {
                Some(ComboboxPendingHighlight::First)
            } else {
                let has_initial_selection = match init.mode {
                    ComboboxMode::Single => {
                        value_sig.try_peek().ok().and_then(|g| g.clone()).is_some()
                    }
                    ComboboxMode::Multiple => {
                        values_sig.try_peek().ok().is_some_and(|g| !g.is_empty())
                    }
                };
                if has_initial_selection {
                    Some(ComboboxPendingHighlight::Selected)
                } else {
                    None
                }
            }
        } else {
            None
        }
    });
    let pending_open_clear_timer = use_cancellable_delay_with_host(host);
    let mut pending_open_scroll = use_signal(|| None::<(String, ComboboxScrollAlignment)>);
    let pending_open_scroll_timer = use_cancellable_delay_with_host(host);
    let mut open_scroll_state = use_hook(|| CopyValue::new(ComboboxOpenScrollState::Idle));
    let mut open_handled_in_event = use_hook(|| CopyValue::new(false));
    let mut pending_input_reconcile = use_signal(|| 0_u64);
    let registry = use_signal(|| {
        let mut reg = ComboboxOptionRegistry::new();
        reg.seed_items(&init.items);
        reg
    });

    // Track controlled `props.input_value` edits while open so built-in filtering and
    // `ComboboxAutoHighlight` reconcile even when input changes are driven externally.
    let mut prev_controlled_input =
        use_hook(|| CopyValue::new(input_value_sig.try_peek().map(|g| g.clone()).unwrap_or_default()));
    if let Some(ref ext_input) = init.controlled_input_value {
        let changed = prev_controlled_input
            .try_read()
            .is_ok_and(|prev| prev.as_str() != ext_input.as_str());
        if changed {
            prev_controlled_input.set(ext_input.clone());
            if open_sig.try_peek().is_ok_and(|o| *o) {
                if query_freeze_sig
                    .try_peek()
                    .is_ok_and(|f| f.is_frozen() || !f.query_changed_after_open())
                    && let Ok(mut w) = query_freeze_sig.try_write()
                {
                    w.record_input_change();
                }
                let _ = pending_input_reconcile
                    .try_write()
                    .map(|mut w| *w = w.wrapping_add(1));
            }
        }
    }

    // Sync uncontrolled `input_value` when controlled `props.value` updates on re-render,
    // falling back to the declarative item `registry` when `props.items` does not contain `v`.
    let mut prev_controlled_val =
        use_hook(|| CopyValue::new(init.controlled_value.clone().flatten()));
    let mut synced_controlled_input: Option<String> = None;
    if let Some(ref ext_val) = init.controlled_value {
        let changed = prev_controlled_val
            .try_read()
            .is_ok_and(|prev| prev.as_ref() != ext_val.as_ref());
        if changed {
            prev_controlled_val.set(ext_val.clone());
            if !input_value_ctl.is_controlled() {
                if let Some(v) = ext_val {
                    let resolved_label = init
                        .items
                        .iter()
                        .find(|i| &i.value == v)
                        .map(|i| i.label.clone())
                        .or_else(|| {
                            registry
                                .try_peek()
                                .ok()
                                .and_then(|r| r.label_for(v).map(str::to_owned))
                        });
                    if let Some(label) = resolved_label {
                        input_value_ctl.set(label.clone());
                        synced_controlled_input = Some(label);
                    }
                } else {
                    input_value_ctl.set(String::new());
                    synced_controlled_input = Some(String::new());
                }
            }
        }
    }

    let registry_version = use_signal(|| 0_u64);
    let filtered_items_memo: Memo<Rc<Vec<ComboboxItemData>>> = use_memo(move || {
        let should_filter = *should_filter_sig.read();
        let filter_mode = *filter_mode_sig.read();
        let limit = *limit_sig.read();
        let seeded = seeded_items_sig.read();
        let has_seeded = !seeded.is_empty();

        let query = if !should_filter || filter_mode.is_none() {
            String::new()
        } else {
            let is_open = *open_sig.read();
            let input_val = input_value_sig.read();
            let freeze = query_freeze_sig.read();
            let raw = freeze.effective_query(is_open, &input_val);
            if raw.is_empty() {
                String::new()
            } else {
                let mode = *mode_sig.read();
                let selected_label = if mode.is_single() {
                    value_sig.read().as_deref().and_then(|v| {
                        if has_seeded {
                            label_for_in_data(&seeded, v).map(str::to_owned)
                        } else {
                            let _ = *registry_version.read();
                            registry.read().label_for(v).map(str::to_owned)
                        }
                    })
                } else {
                    None
                };
                if should_bypass_filtering(
                    mode,
                    freeze.query_changed_after_open(),
                    raw,
                    selected_label.as_deref(),
                ) {
                    String::new()
                } else {
                    raw.to_owned()
                }
            }
        };

        if has_seeded {
            return Rc::new(
                filter_item_data(&seeded, &query, should_filter, filter_mode, limit)
                    .into_iter()
                    .cloned()
                    .collect(),
            );
        }
        drop(seeded);
        let _ = *registry_version.read();
        Rc::new(
            registry
                .read()
                .filtered_items_limited(&query, should_filter, filter_mode, limit)
                .into_iter()
                .map(|item| {
                    ComboboxItemData::new(item.value.clone(), item.label.clone(), item.disabled)
                })
                .collect(),
        )
    });
    let item_indices_sig = use_signal(Vec::<(String, usize)>::new);
    let chip_ids_sig = use_signal(Vec::<(String, String)>::new);
    let pressed_item = use_signal(|| None);
    let suppress_next_click = use_hook(|| CopyValue::new(false));
    let is_composing = use_signal(|| false);
    let mut user_has_scrolled = use_signal(|| false);
    let content_mounted = use_signal(|| false);
    let is_static_content = use_signal(|| false);
    let uses_positioner_sig = use_signal(|| false);
    let instant_reason_sig = use_signal(|| None::<ComboboxPopupInstantReason>);
    let default_value_initial = use_signal(|| init.baseline_value);
    let default_values_initial = use_signal(|| init.baseline_values);
    let default_input_value_initial = use_signal(|| init.baseline_input_value);
    let reset_epoch_sig = use_signal(|| 0_u64);

    let input_id_sig = use_signal(|| relationships.input_id().to_owned());
    if let Some(synced_label) = synced_controlled_input {
        let iid = input_id_sig.peek().clone();
        adapter.set_input_value(&iid, &synced_label);
        let end = adapter.selection_end_offset(&synced_label);
        adapter.set_input_selection_range(&iid, end, end);
    }
    let input_group_id_sig = use_signal(|| None::<String>);
    let label_id_sig = use_signal(|| None::<String>);
    let chips_id_sig = use_signal(|| None::<String>);
    let trigger_id_sig = use_signal(|| relationships.trigger_id().to_owned());
    let backdrop_id_sig = use_signal(|| None::<String>);
    let positioner_id_sig = use_signal(|| None::<String>);
    let list_id_sig = use_signal(|| None::<String>);
    let content_id_sig = use_signal(|| relationships.content_id().to_owned());
    let viewport_id_sig = use_signal(|| relationships.viewport_id().to_owned());
    let arrow_id_sig = use_signal(|| None::<String>);
    let clear_id_sig = use_signal(|| None::<String>);
    let extra_boundaries_sig = use_signal(Vec::<String>::new);
    let arrow_dimensions_sig = use_signal(|| (10.0_f32, 5.0_f32));
    let input_in_content_sig = use_signal(|| false);
    let input_mounted_outside_sig = use_signal(|| false);
    let trigger_mounted_sig = use_signal(|| false);

    let preferred_side = use_signal(|| PlacementSide::Bottom);
    let preferred_align = use_signal(|| PlacementAlign::Start);
    let side_offset = use_signal(|| 4.0_f32);
    let align_offset = use_signal(|| 0.0_f32);
    let avoid_collisions = use_signal(|| true);
    let collision_boundary = use_signal(|| None::<String>);
    let collision_avoidance = use_signal(|| None::<FloatingCollisionAvoidance>);
    let collision_padding = use_signal(|| 0.0_f32);
    let arrow_padding = use_signal(|| 0.0_f32);
    let hide_when_detached = use_signal(|| false);
    let sticky = use_signal(|| None::<StickyStrategy>);
    let custom_anchor = use_signal(|| None::<String>);
    let position_method = use_signal(|| None::<FloatingPositionMethod>);
    let disable_anchor_tracking = use_signal(|| false);
    let force_mount = use_signal(|| false);
    let keep_mounted = use_signal(|| false);
    let initial_focus = use_signal(|| None::<String>);
    let final_focus = use_signal(|| None::<String>);
    let escape_key_down_behavior = use_signal(|| None::<DismissBehavior>);
    let interact_outside_behavior = use_signal(|| None::<DismissBehavior>);

    let can_scroll_up = use_signal(|| false);
    let can_scroll_down = use_signal(|| false);

    let mut rt_slot: CopyValue<Option<ComboboxRuntime>> = use_hook(|| CopyValue::new(None));
    let mut floating_slot: CopyValue<Option<FloatingHandle>> = use_hook(|| CopyValue::new(None));

    let is_open = *open_sig.read();
    let uses_positioner = *uses_positioner_sig.read();
    let content_id = content_id_sig.read().clone();
    let input_id = input_id_sig.read().clone();
    let input_group_id = input_group_id_sig.read().clone();
    let chips_id = chips_id_sig.read().clone();
    let trigger_id = trigger_id_sig.read().clone();
    let positioner_id = positioner_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| relationships.positioner_id().to_owned());
    let custom_anchor_id = custom_anchor.read().clone();
    let clear_id = clear_id_sig.read().clone();
    let extra_boundaries = extra_boundaries_sig.read().clone();
    let wrapper_id = if uses_positioner {
        positioner_id.clone()
    } else {
        format!("{content_id}-floating-wrapper")
    };
    let portal_id = format!("{content_id}-portal-root");

    let mut prev_open_for_focus = use_hook(|| CopyValue::new(is_open));
    if prev_open_for_focus
        .try_read()
        .is_ok_and(|was| *was != is_open)
    {
        let was_open = prev_open_for_focus.try_read().map(|w| *w).unwrap_or(false);
        prev_open_for_focus.set(is_open);
        if was_open && !is_open {
            if !query_freeze_sig.try_peek().is_ok_and(|f| f.is_frozen()) {
                let current_query = input_value_sig
                    .try_peek()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                if let Ok(mut w) = query_freeze_sig.try_write() {
                    w.freeze_on_close(&current_query);
                }
            }
            pending_open_clear_timer.cancel();
            pending_open_scroll_timer.cancel();
            let _ = pending_open_highlight.try_write().map(|mut w| *w = None);
            let _ = pending_open_scroll.try_write().map(|mut w| *w = None);
            open_scroll_state.set(ComboboxOpenScrollState::Idle);
            open_handled_in_event.set(false);
            sync_signal(&mut user_has_scrolled, false);
            let _ = highlighted_value.try_write().map(|mut w| *w = None);
            if let Some(cb) = on_region_dismiss_slot.try_read().ok().and_then(|s| *s) {
                cb.call(());
            }
        } else if !was_open && is_open {
            let handled_in_event = open_handled_in_event
                .try_write()
                .map(|mut w| {
                    let prev = *w;
                    *w = false;
                    prev
                })
                .unwrap_or(false);
            if !handled_in_event {
                open_scroll_state.set(ComboboxOpenScrollState::Idle);
                let query_already_changed = query_freeze_sig
                    .try_peek()
                    .is_ok_and(|f| f.query_changed_after_open());
                if !query_already_changed {
                    if query_freeze_sig.try_peek().is_ok_and(|f| f.is_frozen())
                        && let Ok(mut w) = query_freeze_sig.try_write()
                    {
                        w.release();
                    }
                    if pending_open_highlight
                        .try_peek()
                        .ok()
                        .and_then(|g| *g)
                        .is_none()
                    {
                        if *auto_highlight_sig.peek() == ComboboxAutoHighlight::Always {
                            let _ = pending_open_highlight
                                .try_write()
                                .map(|mut w| *w = Some(ComboboxPendingHighlight::First));
                        } else {
                            let has_sel = match *mode_sig.peek() {
                                ComboboxMode::Single => {
                                    value_sig.try_peek().ok().and_then(|g| g.clone()).is_some()
                                }
                                ComboboxMode::Multiple => {
                                    values_sig.try_peek().ok().is_some_and(|g| !g.is_empty())
                                }
                            };
                            if has_sel {
                                let _ = pending_open_highlight
                                    .try_write()
                                    .map(|mut w| *w = Some(ComboboxPendingHighlight::Selected));
                            }
                        }
                    }
                }
                sync_signal(&mut user_has_scrolled, false);
            }
        }
    }

    // 1. Presence (`use_presence_with_keep_mounted_and_host`):
    // Defer `floating.clear()` & `on_open_change_complete(false)` until exit completion.
    let presence = use_presence_with_keep_mounted_and_host(
        host,
        is_open,
        &content_id,
        true,
        *keep_mounted.read(),
        Some(EventHandler::new(move |open_now: bool| {
            if !open_now {
                if let Some(f) = floating_slot.try_read().ok().and_then(|g| *g) {
                    f.clear();
                }
                if let Some(rt) = rt_slot.try_read().ok().and_then(|g| g.clone()) {
                    rt.release_query_freeze();
                    if rt.mode_untracked().is_single() && !rt.state.input_value_ctl.is_controlled()
                    {
                        let input_in_content = rt
                            .state
                            .input_in_content
                            .try_peek()
                            .map(|g| *g)
                            .unwrap_or(false);
                        let target_input = if input_in_content {
                            String::new()
                        } else if let Some(val) = rt.value_untracked() {
                            rt.state
                                .registry
                                .try_peek()
                                .ok()
                                .and_then(|r| r.label_for(&val).map(str::to_owned))
                                .unwrap_or(val)
                        } else {
                            String::new()
                        };
                        if rt.input_value_untracked() != target_input {
                            let reason = if target_input.is_empty() {
                                ChangeReason::Reset
                            } else {
                                ChangeReason::Programmatic
                            };
                            let _ = rt.set_input_value_with_context(
                                target_input,
                                true,
                                ChangeContext::programmatic(reason),
                            );
                        }
                    } else if rt.mode_untracked().is_multiple()
                        && !rt.state.input_value_ctl.is_controlled()
                        && !rt.input_value_untracked().is_empty()
                    {
                        let _ = rt.set_input_value_with_context(
                            String::new(),
                            true,
                            ChangeContext::programmatic(ChangeReason::Reset),
                        );
                    }
                }
            }
            if let Some(cb) = on_open_change_complete_slot
                .try_read()
                .ok()
                .and_then(|s| *s)
            {
                cb.call(open_now);
            }
        })),
    );

    // 2. Floating layer (`use_floating_layer_with_host`, anchor priority:
    //    anchor ?? (if input_in_content { trigger_id } else { input_group_id ?? input_id ?? trigger_id })).
    let is_static = *is_static_content.read() || *inline_sig.read();
    let in_content = *input_in_content_sig.read();
    let effective_anchor = custom_anchor_id.clone().unwrap_or_else(|| {
        if in_content {
            trigger_id.clone()
        } else if let Some(ref ig_id) = input_group_id {
            ig_id.clone()
        } else if *input_mounted_outside_sig.read() || !*trigger_mounted_sig.read() {
            input_id.clone()
        } else {
            trigger_id.clone()
        }
    });
    let arrow_dom_id = arrow_id_sig.read().clone();
    let mut floating_spec =
        FloatingMonitorSpec::new_with_host(host, effective_anchor, content_id.clone());
    floating_spec.wrapper_id = Some(wrapper_id.clone());
    floating_spec.position_method =
        adapter.resolve_effective_position_method(*position_method.read());
    floating_spec.arrow_id = arrow_dom_id.clone();
    floating_spec.arrow_dimensions = arrow_dom_id.as_ref().map(|_| *arrow_dimensions_sig.read());
    floating_spec.boundary_id = collision_boundary.read().clone();
    floating_spec.side = *preferred_side.read();
    floating_spec.align = *preferred_align.read();
    floating_spec.direction = *direction_sig.read();
    floating_spec.side_offset = *side_offset.read();
    floating_spec.align_offset = *align_offset.read();
    floating_spec.avoid_collisions = *avoid_collisions.read();
    floating_spec.collision_padding = *collision_padding.read();
    floating_spec.collision_avoidance = *collision_avoidance.read();
    floating_spec.arrow_padding = *arrow_padding.read();
    floating_spec.hide_when_detached = *hide_when_detached.read();
    floating_spec.sticky = *sticky.read() == Some(StickyStrategy::Always);
    floating_spec.namespace = Some("combobox".to_owned());
    floating_spec.emit_unprefixed_vars = true;
    floating_spec.scroll_policy = FloatingScrollPolicy::Reposition;
    floating_spec.update_mode = adapter.floating_update_mode();

    let presence_state = presence.state();
    let keep_floating =
        is_open || (adapter.keep_floating_while_suspended() && presence_state == PresenceState::Suspended);
    let floating = use_floating_layer_with_host(host, keep_floating && !is_static, floating_spec, None);
    floating_slot.set(Some(floating));

    use_effect(use_reactive(
        (&is_open, &presence_state),
        move |(open_now, p_state)| {
            if !open_now && p_state == PresenceState::Unmounted {
                floating.clear();
                if let Some(rt) = rt_slot.try_read().ok().and_then(|g| g.clone()) {
                    rt.release_query_freeze();
                }
            }
        },
    ));

    // 3. Dismissable layer (`use_overlay_dismiss_layer_with_host`).
    let is_modal = *modal_sig.read();
    let composing_now = *is_composing.read();
    let escape_behavior = escape_key_down_behavior
        .read()
        .unwrap_or(DismissBehavior::Close);
    let outside_behavior = interact_outside_behavior
        .read()
        .unwrap_or(DismissBehavior::Close);

    let mut dismiss_boundaries = if uses_positioner {
        vec![
            input_id.clone(),
            trigger_id,
            positioner_id,
            content_id.clone(),
        ]
    } else {
        vec![
            input_id.clone(),
            trigger_id,
            content_id.clone(),
            wrapper_id,
            portal_id,
        ]
    };
    if let Some(ig_id) = input_group_id
        && !ig_id.is_empty()
        && !dismiss_boundaries.contains(&ig_id)
    {
        dismiss_boundaries.push(ig_id);
    }
    if let Some(ch_id) = chips_id
        && !ch_id.is_empty()
        && !dismiss_boundaries.contains(&ch_id)
    {
        dismiss_boundaries.push(ch_id);
    }
    if let Some(anchor_id) = custom_anchor_id
        && !anchor_id.is_empty()
        && !dismiss_boundaries.contains(&anchor_id)
    {
        dismiss_boundaries.push(anchor_id);
    }
    if let Some(cid) = clear_id
        && !cid.is_empty()
        && !dismiss_boundaries.contains(&cid)
    {
        dismiss_boundaries.push(cid);
    }
    for boundary_id in extra_boundaries {
        if !boundary_id.is_empty() && !dismiss_boundaries.contains(&boundary_id) {
            dismiss_boundaries.push(boundary_id);
        }
    }

    let effective_escape_behavior = if composing_now {
        DismissBehavior::Ignore
    } else {
        escape_behavior
    };
    let dismiss_cfg = OverlayDismissConfig::new(content_id.clone())
        .with_overlay_id(Some(content_id.clone()))
        .with_trigger_id(Some(input_id))
        .with_boundaries(dismiss_boundaries)
        .with_modal(is_modal)
        .with_escape_behavior(effective_escape_behavior)
        .with_pointer_down_outside_behavior(outside_behavior)
        .with_focus_outside_behavior(outside_behavior)
        .with_disable_outside_pointer_events(false)
        .with_escape_prevented_bubbles(adapter.escape_prevented_bubbles());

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
        move |(_evt, change_evt): (DismissEvent, ChangeEvent<bool>)| {
            let accepted = if let Some(rt) = rt_slot.try_read().ok().and_then(|g| g.clone()) {
                rt.set_open_with_event(false, &change_evt).is_accepted()
            } else {
                true
            };
            if accepted
                && let Some(cb) = on_region_dismiss_slot.try_read().ok().and_then(|s| *s)
            {
                cb.call(());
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
    let dismiss_extra_branches = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let dismiss_context_branches = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let dismiss = ComboboxDismissHandle {
        inner: dismiss_inner,
        layer_id: content_id_sig,
        escape_behavior: escape_key_down_behavior,
        extra_branches: dismiss_extra_branches,
        context_branches: dismiss_context_branches,
        adapter,
    };
    let child_branches = use_hook(|| CopyValue::new(Vec::<String>::new()));

    if is_open && !content_id.is_empty() {
        adapter.sync_open_overlay_spec(&content_id, is_modal, escape_behavior, outside_behavior);
    }

    let runtime = ComboboxRuntime {
        relationships,
        host,
        adapter,
        state: ComboboxRuntimeState {
            mode: mode_sig,
            disabled: disabled_sig,
            read_only: read_only_sig,
            required: required_sig,
            invalid: invalid_sig,
            root_invalid_override: root_invalid_override_sig,
            root_aria_describedby: root_aria_describedby_sig,
            loop_focus: loop_focus_sig,
            modal: modal_sig,
            inline: inline_sig,
            grid: grid_sig,
            limit: limit_sig,
            virtualized: virtualized_sig,
            auto_complete: auto_complete_sig,
            direction: direction_sig,
            scroll_alignment: scroll_alignment_sig,
            allow_deselect: allow_deselect_sig,
            clear_on_deselect: clear_on_deselect_sig,
            should_filter: should_filter_sig,
            filter_mode: filter_mode_sig,
            auto_highlight: auto_highlight_sig,
            highlight_item_on_hover: highlight_item_on_hover_sig,
            open_on_input_click: open_on_input_click_sig,
            query_freeze: query_freeze_sig,
            name: name_sig,
            form: form_sig,
            on_open_change_complete: on_open_change_complete_slot,
            on_item_highlighted: on_item_highlighted_slot,
            on_composite_focus_in: on_composite_focus_in_slot,
            on_composite_focus_out: on_composite_focus_out_slot,
            on_region_dismiss: on_region_dismiss_slot,
            open: open_sig,
            open_ctl,
            value: value_sig,
            value_ctl,
            values: values_sig,
            values_ctl,
            input_value: input_value_sig,
            input_value_ctl,
            highlighted_value,
            pending_open_highlight,
            pending_open_clear_timer,
            pending_open_scroll,
            pending_open_scroll_timer,
            open_scroll_state,
            open_handled_in_event,
            pending_input_reconcile,
            registry,
            registry_version,
            seeded_items: seeded_items_sig,
            filtered_items_memo,
            item_indices: item_indices_sig,
            chip_ids: chip_ids_sig,
            pressed_item,
            suppress_next_click,
            is_composing,
            user_has_scrolled,
            content_mounted,
            is_static_content,
            uses_positioner: uses_positioner_sig,
            instant_reason: instant_reason_sig,
            default_value_initial,
            default_values_initial,
            default_input_value_initial,
            reset_epoch: reset_epoch_sig,
            input_id: input_id_sig,
            input_group_id: input_group_id_sig,
            label_id: label_id_sig,
            chips_id: chips_id_sig,
            trigger_id: trigger_id_sig,
            backdrop_id: backdrop_id_sig,
            positioner_id: positioner_id_sig,
            list_id: list_id_sig,
            content_id: content_id_sig,
            viewport_id: viewport_id_sig,
            arrow_id: arrow_id_sig,
            clear_id: clear_id_sig,
            extra_boundaries: extra_boundaries_sig,
            arrow_dimensions: arrow_dimensions_sig,
            input_in_content: input_in_content_sig,
            input_mounted_outside: input_mounted_outside_sig,
            trigger_mounted: trigger_mounted_sig,
            preferred_side,
            preferred_align,
            side_offset,
            align_offset,
            avoid_collisions,
            collision_boundary,
            collision_avoidance,
            collision_padding,
            arrow_padding,
            hide_when_detached,
            sticky,
            custom_anchor,
            position_method,
            disable_anchor_tracking,
            force_mount,
            keep_mounted,
            initial_focus,
            final_focus,
            escape_key_down_behavior,
            interact_outside_behavior,
            can_scroll_up,
            can_scroll_down,
            on_interact_outside: on_interact_outside_slot,
            on_pointer_down_outside: on_pointer_down_outside_slot,
            on_focus_outside: on_focus_outside_slot,
            on_escape_key_down: on_escape_key_down_slot,
            on_open_auto_focus: on_open_auto_focus_slot,
            on_close_auto_focus: on_close_auto_focus_slot,
            presence,
            floating,
            dismiss,
            child_branches,
        },
    };
    rt_slot.set(Some(runtime.clone()));

    runtime.seed_items(&init.items);

    // Watch selection non-empty -> empty transitions so programmatic deselection also clears
    // `input_value` when `clear_on_deselect` is enabled.
    let has_selection = match runtime.mode() {
        ComboboxMode::Single => runtime.value().is_some(),
        ComboboxMode::Multiple => !runtime.values().is_empty(),
    };
    let mut prev_has_selection = use_signal(|| has_selection);
    {
        let rt = runtime.clone();
        use_effect(use_reactive((&has_selection,), move |(now_has_sel,)| {
            let was_has_sel = *prev_has_selection.peek();
            if was_has_sel != now_has_sel {
                prev_has_selection.set(now_has_sel);
                if was_has_sel
                    && !now_has_sel
                    && rt.clear_on_deselect()
                    && !rt.input_value_untracked().is_empty()
                {
                    rt.set_input_value(String::new(), true);
                }
            }
        }));
    }

    runtime
}

impl ComboboxRuntime {
    pub fn host(&self) -> HostHandle {
        self.host
    }

    pub fn relationships(&self) -> &ComboboxRelationships {
        &self.relationships
    }

    /// Updates composite focus/region-dismiss handlers supplied by the host `ComboboxRoot`.
    pub fn set_composite_focus_handlers(
        &self,
        on_focus_in: Option<EventHandler<FocusEvent>>,
        on_focus_out: Option<EventHandler<FocusEvent>>,
        on_region_dismiss: Option<EventHandler<()>>,
    ) {
        let mut fi = self.state.on_composite_focus_in;
        fi.set(on_focus_in);
        let mut fo = self.state.on_composite_focus_out;
        fo.set(on_focus_out);
        let mut rd = self.state.on_region_dismiss;
        rd.set(on_region_dismiss);
    }

    pub fn set_reset_epoch(&self, epoch: u64) {
        let mut sig = self.state.reset_epoch;
        sync_signal(&mut sig, epoch);
    }

    /// Computes all composite focus-region IDs for `use_composite_focus_out_tracked`.
    pub fn composite_focus_region_ids(&self) -> Vec<String> {
        let input_id = self.current_input_id();
        let trigger_id = self.current_trigger_id();
        let content_id = self.current_content_id();
        let uses_positioner = self.uses_positioner();
        let positioner_id = self
            .positioner_id()
            .unwrap_or_else(|| self.relationships.positioner_id().to_owned());
        let mut ids = vec![input_id, trigger_id, content_id];
        if uses_positioner && !positioner_id.is_empty() && !ids.contains(&positioner_id) {
            ids.push(positioner_id);
        }
        for opt_id in [
            self.input_group_id(),
            self.chips_id(),
            self.state.custom_anchor.read().clone(),
            self.state.clear_id.read().clone(),
        ]
        .into_iter()
        .flatten()
        {
            if !opt_id.is_empty() && !ids.contains(&opt_id) {
                ids.push(opt_id);
            }
        }
        for extra in self.state.extra_boundaries.read().iter() {
            if !extra.is_empty() && !ids.contains(extra) {
                ids.push(extra.clone());
            }
        }
        ids
    }

    pub fn config(&self) -> ComboboxState {
        ComboboxState::new()
            .with_mode(self.mode_untracked())
            .with_disabled(self.is_disabled_untracked())
            .with_read_only(self.is_read_only_untracked())
            .with_required(self.is_required_untracked())
            .with_loop_focus(self.loop_focus_untracked())
            .with_modal(self.is_modal_untracked())
            .with_inline(self.is_inline_untracked())
            .with_grid(self.is_grid_untracked())
            .with_limit(self.limit_untracked())
            .with_virtualized(self.is_virtualized_untracked())
            .with_scroll_alignment(self.scroll_alignment_untracked())
            .with_allow_deselect(self.allow_deselect_untracked())
            .with_clear_on_deselect(self.clear_on_deselect())
            .with_should_filter(self.should_filter_untracked())
            .with_filter_mode(self.filter_mode_untracked())
            .with_auto_highlight(self.auto_highlight_untracked())
            .with_highlight_item_on_hover(self.highlight_item_on_hover_untracked())
            .with_open_on_input_click(self.open_on_input_click_untracked())
            .with_name(self.name_untracked())
            .with_form(self.form_untracked())
            .with_portal_host(PortalHost::default())
    }

    pub fn mode(&self) -> ComboboxMode {
        *self.state.mode.read()
    }

    pub fn mode_untracked(&self) -> ComboboxMode {
        self.state
            .mode
            .try_peek()
            .map(|g| *g)
            .unwrap_or(ComboboxMode::Single)
    }

    pub fn is_disabled(&self) -> bool {
        *self.state.disabled.read()
    }

    pub fn is_disabled_untracked(&self) -> bool {
        self.state.disabled.try_peek().map(|g| *g).unwrap_or(false)
    }

    pub fn is_read_only(&self) -> bool {
        *self.state.read_only.read()
    }

    pub fn is_read_only_untracked(&self) -> bool {
        self.state
            .read_only
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn is_modal(&self) -> bool {
        *self.state.modal.read()
    }

    pub fn is_modal_untracked(&self) -> bool {
        self.state.modal.try_peek().map(|g| *g).unwrap_or(false)
    }

    pub fn is_inline(&self) -> bool {
        *self.state.inline.read()
    }

    pub fn is_inline_untracked(&self) -> bool {
        self.state.inline.try_peek().map(|g| *g).unwrap_or(false)
    }

    pub fn is_grid(&self) -> bool {
        *self.state.grid.read()
    }

    pub fn is_grid_untracked(&self) -> bool {
        self.state.grid.try_peek().map(|g| *g).unwrap_or(false)
    }

    pub fn limit(&self) -> Option<usize> {
        *self.state.limit.read()
    }

    pub fn limit_untracked(&self) -> Option<usize> {
        self.state.limit.try_peek().ok().and_then(|g| *g)
    }

    pub fn is_virtualized(&self) -> bool {
        *self.state.virtualized.read()
    }

    pub fn is_virtualized_untracked(&self) -> bool {
        self.state
            .virtualized
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn is_virtualized_seeded(&self) -> bool {
        self.is_virtualized() && !self.state.seeded_items.read().is_empty()
    }

    pub fn is_virtualized_seeded_untracked(&self) -> bool {
        self.is_virtualized_untracked()
            && self
                .state
                .seeded_items
                .try_peek()
                .is_ok_and(|s| !s.is_empty())
    }

    pub fn auto_complete(&self) -> Option<String> {
        self.state.auto_complete.read().clone()
    }

    pub fn direction_untracked(&self) -> Direction {
        self.state
            .direction
            .try_peek()
            .map(|g| *g)
            .unwrap_or(Direction::Ltr)
    }

    pub fn dir_untracked(&self) -> Direction {
        self.direction_untracked()
    }

    pub fn uses_positioner(&self) -> bool {
        *self.state.uses_positioner.read()
    }

    pub fn uses_positioner_untracked(&self) -> bool {
        self.state
            .uses_positioner
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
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

    pub fn input_group_id(&self) -> Option<String> {
        self.state.input_group_id.read().clone()
    }

    pub fn input_group_id_untracked(&self) -> Option<String> {
        self.state
            .input_group_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
    }

    pub fn set_input_group_id(&self, id: Option<String>) {
        let mut sig = self.state.input_group_id;
        sync_signal(&mut sig, id);
    }

    pub fn label_id(&self) -> Option<String> {
        self.state.label_id.read().clone()
    }

    pub fn set_label_id(&self, id: Option<String>) {
        let mut sig = self.state.label_id;
        sync_signal(&mut sig, id);
    }

    pub fn chips_id(&self) -> Option<String> {
        self.state.chips_id.read().clone()
    }

    pub fn set_chips_id(&self, id: Option<String>) {
        let mut sig = self.state.chips_id;
        sync_signal(&mut sig, id);
    }

    pub fn list_id(&self) -> Option<String> {
        self.state.list_id.read().clone()
    }

    pub fn list_id_untracked(&self) -> Option<String> {
        self.state.list_id.try_peek().ok().and_then(|g| g.clone())
    }

    pub fn set_list_id(&self, id: Option<String>) {
        let mut sig = self.state.list_id;
        sync_signal(&mut sig, id);
    }

    pub fn instant_reason(&self) -> Option<ComboboxPopupInstantReason> {
        *self.state.instant_reason.read()
    }

    pub fn set_instant_reason(&self, reason: Option<ComboboxPopupInstantReason>) {
        let mut sig = self.state.instant_reason;
        sync_signal(&mut sig, reason);
    }

    pub fn is_input_in_content(&self) -> bool {
        *self.state.input_in_content.read()
    }

    pub fn is_input_in_content_untracked(&self) -> bool {
        self.state
            .input_in_content
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn default_anchor_id_untracked(&self) -> String {
        if let Some(ig_id) = self.input_group_id_untracked().filter(|s| !s.is_empty()) {
            return ig_id;
        }
        if self.is_input_in_content_untracked() {
            return self.current_trigger_id_untracked();
        }
        if self
            .state
            .input_mounted_outside
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
            || !self
                .state
                .trigger_mounted
                .try_peek()
                .map(|g| *g)
                .unwrap_or(false)
        {
            self.current_input_id_untracked()
        } else {
            self.current_trigger_id_untracked()
        }
    }

    pub fn register_chip(&self, value: String, dom_id: String) {
        let mut sig = self.state.chip_ids;
        if let Ok(mut w) = sig.try_write() {
            if let Some(existing) = w.iter_mut().find(|(v, id)| v == &value || id == &dom_id) {
                existing.0 = value;
                existing.1 = dom_id;
            } else {
                w.push((value, dom_id));
            }
        }
    }

    pub fn unregister_chip(&self, dom_id: &str) {
        let mut sig = self.state.chip_ids;
        if let Ok(mut w) = sig.try_write() {
            w.retain(|(_, id)| id != dom_id);
        }
    }

    pub fn chip_entries_untracked(&self) -> Vec<(String, String)> {
        self.state
            .chip_ids
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn focus_chip(&self, index: usize) -> bool {
        let chips = self.chip_entries_untracked();
        if let Some((_, dom_id)) = chips.get(index) {
            self.adapter.focus_chip_element(self.host, dom_id);
            true
        } else {
            false
        }
    }

    pub fn focus_last_chip(&self) -> bool {
        let chips = self.chip_entries_untracked();
        if let Some((_, dom_id)) = chips.last() {
            self.adapter.focus_chip_element(self.host, dom_id);
            true
        } else {
            false
        }
    }

    pub fn remove_chip_value(&self, value: &str) -> bool {
        if self.is_disabled_untracked() || self.is_read_only_untracked() {
            return false;
        }
        let mut next = self.values_untracked();
        let before = next.len();
        next.retain(|v| v != value);
        if next.len() == before {
            return false;
        }
        let _ = self.set_values_with_context(
            next,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Keyboard),
        );
        true
    }

    pub fn clear_selection(&self) {
        if self.is_disabled_untracked() || self.is_read_only_untracked() {
            return;
        }
        let ctx = ChangeContext::new(ChangeReason::Reset, ChangeSource::Mouse);
        match self.mode_untracked() {
            ComboboxMode::Single => {
                if self.value_untracked().is_some() {
                    let _ = self.set_value_with_context(None, ctx);
                }
            }
            ComboboxMode::Multiple => {
                if !self.values_untracked().is_empty() {
                    let _ = self.set_values_with_context(Vec::new(), ctx);
                }
            }
        }
        if !self.input_value_untracked().is_empty() {
            let _ = self.set_input_value_with_context(String::new(), true, ctx);
        }
    }

    pub fn has_selection(&self) -> bool {
        match self.mode() {
            ComboboxMode::Single => self.value().is_some(),
            ComboboxMode::Multiple => !self.values().is_empty(),
        }
    }

    pub fn has_selection_untracked(&self) -> bool {
        match self.mode_untracked() {
            ComboboxMode::Single => self.value_untracked().is_some(),
            ComboboxMode::Multiple => !self.values_untracked().is_empty(),
        }
    }

    pub fn selected_values(&self) -> Vec<String> {
        match self.mode() {
            ComboboxMode::Single => self.value().into_iter().collect(),
            ComboboxMode::Multiple => self.values(),
        }
    }

    pub fn label_for_value(&self, value: &str) -> String {
        if let Some(lbl) = self
            .state
            .registry
            .read()
            .label_for(value)
            .map(str::to_owned)
        {
            return lbl;
        }
        if let Some(item) = self
            .state
            .seeded_items
            .read()
            .iter()
            .find(|i| i.value == value)
        {
            return item.label.clone();
        }
        value.to_owned()
    }

    pub fn register_item_index(&self, value: String, index: usize) {
        let mut sig = self.state.item_indices;
        if let Ok(mut w) = sig.try_write() {
            if let Some(existing) = w.iter_mut().find(|(v, _)| v == &value) {
                existing.1 = index;
            } else {
                w.push((value, index));
            }
        }
    }

    pub fn unregister_item_index(&self, value: &str) {
        let mut sig = self.state.item_indices;
        if let Ok(mut w) = sig.try_write() {
            w.retain(|(v, _)| v != value);
        }
    }

    pub fn filtered_items_rc(&self) -> Rc<Vec<ComboboxItemData>> {
        Rc::clone(&*self.state.filtered_items_memo.read())
    }

    pub fn filtered_items(&self) -> Vec<ComboboxItemData> {
        self.state.filtered_items_memo.read().as_ref().clone()
    }

    pub fn is_required(&self) -> bool {
        *self.state.required.read()
    }

    pub fn is_required_untracked(&self) -> bool {
        self.state.required.try_peek().map(|g| *g).unwrap_or(false)
    }

    pub fn is_invalid(&self) -> bool {
        *self.state.invalid.read()
    }

    pub fn root_invalid_override(&self) -> Option<bool> {
        *self.state.root_invalid_override.read()
    }

    pub fn root_aria_describedby(&self) -> Option<String> {
        self.state.root_aria_describedby.read().clone()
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

    pub fn notify_region_dismiss(&self) {
        if let Some(cb) = self
            .state
            .on_region_dismiss
            .try_read()
            .ok()
            .and_then(|s| *s)
        {
            cb.call(());
        }
    }

    pub fn loop_focus(&self) -> bool {
        *self.state.loop_focus.read()
    }

    pub fn loop_focus_untracked(&self) -> bool {
        self.state
            .loop_focus
            .try_peek()
            .map(|g| *g)
            .unwrap_or(true)
    }

    pub fn scroll_alignment(&self) -> ComboboxScrollAlignment {
        *self.state.scroll_alignment.read()
    }

    pub fn scroll_alignment_untracked(&self) -> ComboboxScrollAlignment {
        self.state
            .scroll_alignment
            .try_peek()
            .map(|g| *g)
            .unwrap_or(ComboboxScrollAlignment::Nearest)
    }

    pub fn allow_deselect(&self) -> bool {
        *self.state.allow_deselect.read()
    }

    pub fn allow_deselect_untracked(&self) -> bool {
        self.state
            .allow_deselect
            .try_peek()
            .map(|g| *g)
            .unwrap_or(true)
    }

    pub fn name(&self) -> Option<String> {
        self.state.name.read().clone()
    }

    pub fn name_untracked(&self) -> Option<String> {
        self.state.name.try_peek().ok().and_then(|g| g.clone())
    }

    pub fn form(&self) -> Option<String> {
        self.state.form.read().clone()
    }

    pub fn form_untracked(&self) -> Option<String> {
        self.state.form.try_peek().ok().and_then(|g| g.clone())
    }

    pub fn clear_on_deselect(&self) -> bool {
        self.state
            .clear_on_deselect
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn set_clear_on_deselect(&self, clear: bool) {
        let mut sig = self.state.clear_on_deselect;
        sync_signal(&mut sig, clear);
    }

    pub fn open_on_input_click(&self) -> bool {
        *self.state.open_on_input_click.read()
    }

    pub fn open_on_input_click_untracked(&self) -> bool {
        self.state
            .open_on_input_click
            .try_peek()
            .map(|g| *g)
            .unwrap_or(true)
    }

    pub fn handle_input_click(&self) {
        if self.is_disabled_untracked()
            || self.is_read_only_untracked()
            || !self.open_on_input_click_untracked()
        {
            return;
        }
        if !self.is_open_untracked() {
            self.open_menu();
        }
    }

    pub fn set_input_in_content(&self, in_content: bool) {
        let mut sig = self.state.input_in_content;
        sync_signal(&mut sig, in_content);
    }

    pub fn set_input_mounted_outside(&self, mounted: bool) {
        let mut sig = self.state.input_mounted_outside;
        sync_signal(&mut sig, mounted);
    }

    pub fn set_trigger_mounted(&self, mounted: bool) {
        let mut sig = self.state.trigger_mounted;
        sync_signal(&mut sig, mounted);
    }

    pub fn set_clear_id(&self, id: Option<String>) {
        let mut sig = self.state.clear_id;
        sync_signal(&mut sig, id);
    }

    pub fn register_dismiss_boundary(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut sig = self.state.extra_boundaries;
        let already = sig
            .try_peek()
            .is_ok_and(|cur| cur.iter().any(|existing| existing == &id));
        if !already
            && let Ok(mut w) = sig.try_write()
            && !w.iter().any(|existing| existing == &id)
        {
            w.push(id.clone());
        }
        self.state.dismiss.register_branch(id);
    }

    pub fn unregister_dismiss_boundary(&self, id: &str) {
        if id.is_empty() {
            return;
        }
        let mut sig = self.state.extra_boundaries;
        if let Ok(mut w) = sig.try_write() {
            w.retain(|existing| existing != id);
        }
        self.state.dismiss.unregister_branch(id);
    }

    pub fn extra_dismiss_boundaries(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(Some(clear)) = self.state.clear_id.try_peek().map(|g| g.clone())
            && !clear.is_empty()
        {
            out.push(clear);
        }
        if let Ok(extras) = self.state.extra_boundaries.try_peek() {
            for b in extras.iter() {
                if !b.is_empty() && !out.contains(b) {
                    out.push(b.clone());
                }
            }
        }
        out
    }

    pub fn sync_child_branches(&self, branches: &[String]) {
        let mut slot = self.state.child_branches;
        if slot.try_read().is_ok_and(|cur| cur.as_slice() != branches) {
            let _ = slot.try_write().map(|mut w| *w = branches.to_vec());
        }
        self.state.dismiss.set_context_branches(branches);
    }

    pub fn should_filter(&self) -> bool {
        *self.state.should_filter.read()
    }

    pub fn should_filter_untracked(&self) -> bool {
        self.state
            .should_filter
            .try_peek()
            .map(|g| *g)
            .unwrap_or(true)
    }

    pub fn filter_mode(&self) -> ComboboxFilterMode {
        *self.state.filter_mode.read()
    }

    pub fn filter_mode_untracked(&self) -> ComboboxFilterMode {
        self.state
            .filter_mode
            .try_peek()
            .map(|g| *g)
            .unwrap_or(ComboboxFilterMode::Contains)
    }

    pub fn auto_highlight(&self) -> ComboboxAutoHighlight {
        *self.state.auto_highlight.read()
    }

    pub fn auto_highlight_untracked(&self) -> ComboboxAutoHighlight {
        self.state
            .auto_highlight
            .try_peek()
            .map(|g| *g)
            .unwrap_or(ComboboxAutoHighlight::Off)
    }

    pub fn highlight_item_on_hover(&self) -> bool {
        *self.state.highlight_item_on_hover.read()
    }

    pub fn highlight_item_on_hover_untracked(&self) -> bool {
        self.state
            .highlight_item_on_hover
            .try_peek()
            .map(|g| *g)
            .unwrap_or(true)
    }

    pub fn query_freeze(&self) -> ComboboxQueryFreeze {
        self.state.query_freeze.read().clone()
    }

    pub fn record_query_input_change(&self) {
        let mut sig = self.state.query_freeze;
        let already_recorded = sig
            .try_peek()
            .is_ok_and(|f| !f.is_frozen() && f.query_changed_after_open());
        if !already_recorded && let Ok(mut w) = sig.try_write() {
            w.record_input_change();
        }
    }

    pub fn freeze_query_on_close(&self, query: &str) {
        let mut sig = self.state.query_freeze;
        if sig.try_peek().is_ok_and(|f| f.is_frozen()) {
            return;
        }
        if let Ok(mut w) = sig.try_write() {
            w.freeze_on_close(query);
        }
    }

    pub fn release_query_freeze(&self) {
        let mut sig = self.state.query_freeze;
        if sig
            .try_peek()
            .is_ok_and(|f| f.is_frozen() || f.query_changed_after_open())
            && let Ok(mut w) = sig.try_write()
        {
            w.release();
        }
    }

    pub fn effective_query(&self) -> String {
        let is_open = self.is_open();
        let input_val = self.input_value();
        let freeze = self.state.query_freeze.read();
        freeze.effective_query(is_open, &input_val).to_owned()
    }

    pub fn effective_query_untracked(&self) -> String {
        let is_open = self.is_open_untracked();
        let input_val = self.input_value_untracked();
        self.state
            .query_freeze
            .try_peek()
            .map(|f| f.effective_query(is_open, &input_val).to_owned())
            .unwrap_or_else(|_| input_val.trim().to_owned())
    }

    pub fn effective_filter_query(&self) -> String {
        let should_filter = self.should_filter();
        let filter_mode = self.filter_mode();
        if !should_filter || filter_mode.is_none() {
            return String::new();
        }
        let is_open = self.is_open();
        let input_val = self.input_value();
        let freeze = self.state.query_freeze.read();
        let raw = freeze.effective_query(is_open, &input_val);
        if raw.is_empty() {
            return String::new();
        }
        let mode = self.mode();
        let selected_label = if mode.is_single() {
            self.value().and_then(|v| {
                let seeded = self.state.seeded_items.read();
                if !seeded.is_empty() {
                    label_for_in_data(&seeded, &v).map(str::to_owned)
                } else {
                    drop(seeded);
                    self.state.registry.read().label_for(&v).map(str::to_owned)
                }
            })
        } else {
            None
        };
        if should_bypass_filtering(
            mode,
            freeze.query_changed_after_open(),
            raw,
            selected_label.as_deref(),
        ) {
            String::new()
        } else {
            raw.to_owned()
        }
    }

    pub fn effective_filter_query_untracked(&self) -> String {
        let should_filter = self.should_filter_untracked();
        let filter_mode = self.filter_mode_untracked();
        if !should_filter || filter_mode.is_none() {
            return String::new();
        }
        let is_open = self.is_open_untracked();
        let input_val = self.input_value_untracked();
        let (raw, changed_after_open) = self
            .state
            .query_freeze
            .try_peek()
            .map(|f| {
                (
                    f.effective_query(is_open, &input_val).to_owned(),
                    f.query_changed_after_open(),
                )
            })
            .unwrap_or_else(|_| (input_val.trim().to_owned(), false));
        if raw.is_empty() {
            return String::new();
        }
        let mode = self.mode_untracked();
        let selected_label = if mode.is_single() {
            self.value_untracked().and_then(|v| {
                if let Ok(seeded) = self.state.seeded_items.try_peek()
                    && !seeded.is_empty()
                {
                    return label_for_in_data(&seeded, &v).map(str::to_owned);
                }
                self.state
                    .registry
                    .try_peek()
                    .ok()
                    .and_then(|r| r.label_for(&v).map(str::to_owned))
            })
        } else {
            None
        };
        if should_bypass_filtering(mode, changed_after_open, &raw, selected_label.as_deref()) {
            String::new()
        } else {
            raw
        }
    }

    pub fn item_matches_filter(&self, value: &str, label: &str) -> bool {
        let should_filter = self.should_filter();
        let filter_mode = self.filter_mode();
        let query = if !should_filter || filter_mode.is_none() {
            String::new()
        } else {
            self.effective_filter_query()
        };
        if !matches_item_query(value, label, &query, should_filter, filter_mode) {
            return false;
        }
        if let Some(max) = self.limit() {
            if self.is_virtualized_seeded() {
                return self
                    .state
                    .filtered_items_memo
                    .read()
                    .iter()
                    .any(|item| item.value == value);
            }
            let _ = *self.state.registry_version.read();
            let reg = self.state.registry.read();
            if reg.get(value).is_some() {
                let limited =
                    reg.filtered_items_limited(&query, should_filter, filter_mode, Some(max));
                return limited.iter().any(|item| item.value == value);
            }
        }
        true
    }

    pub fn visible_item_count(&self) -> usize {
        if self.is_virtualized_seeded() {
            return self.state.filtered_items_memo.read().len();
        }
        let should_filter = self.should_filter();
        let filter_mode = self.filter_mode();
        let query = self.effective_filter_query();
        let limit = self.limit();
        let _ = *self.state.registry_version.read();
        let reg = self.state.registry.read();
        reg.visible_count_limited(&query, should_filter, filter_mode, limit)
    }

    pub fn visible_item_count_untracked(&self) -> usize {
        if self.is_virtualized_seeded_untracked() {
            if dioxus::core::ReactiveContext::current().is_none()
                && let Ok(filtered) = self.state.filtered_items_memo.try_read()
            {
                return filtered.len();
            }
            let should_filter = self.should_filter_untracked();
            let filter_mode = self.filter_mode_untracked();
            let query = self.effective_filter_query_untracked();
            let limit = self.limit_untracked();
            if let Ok(seeded) = self.state.seeded_items.try_peek() {
                return filter_item_data(&seeded, &query, should_filter, filter_mode, limit).len();
            }
        }
        let should_filter = self.should_filter_untracked();
        let filter_mode = self.filter_mode_untracked();
        let query = self.effective_filter_query_untracked();
        let limit = self.limit_untracked();
        self.state
            .registry
            .try_peek()
            .map(|r| r.visible_count_limited(&query, should_filter, filter_mode, limit))
            .unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.visible_item_count() == 0
    }

    pub fn is_empty_untracked(&self) -> bool {
        self.visible_item_count_untracked() == 0
    }

    pub fn group_is_empty(&self, group_id: &str) -> bool {
        let _ = *self.state.registry_version.read();
        let should_filter = self.should_filter();
        let filter_mode = self.filter_mode();
        let query = self.effective_filter_query();
        let reg = self.state.registry.read();
        reg.has_items_in_group(group_id)
            && !reg.has_visible_items_in_group(group_id, &query, should_filter, filter_mode)
    }

    pub fn set_composing(&self, composing: bool) {
        let mut sig = self.state.is_composing;
        sync_signal(&mut sig, composing);
    }

    pub fn is_composing_untracked(&self) -> bool {
        self.state
            .is_composing
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn is_ime_composing_for_key(&self, evt: &KeyboardEvent) -> bool {
        is_ime_composing_key(evt)
            || self.is_composing_untracked()
            || self.adapter.is_ime_composing()
    }

    pub fn set_user_has_scrolled(&self, scrolled: bool) {
        let mut sig = self.state.user_has_scrolled;
        sync_signal(&mut sig, scrolled);
        if scrolled {
            self.clear_pending_open_scroll();
        }
    }

    pub fn clear_pending_open_scroll(&self) {
        self.state.pending_open_scroll_timer.cancel();
        let mut pending = self.state.pending_open_scroll;
        if pending.try_peek().is_ok_and(|g| g.is_some()) {
            let _ = pending.try_write().map(|mut w| *w = None);
        }
        let mut scroll_state = self.state.open_scroll_state;
        let _ = scroll_state.try_write().map(|mut w| {
            if matches!(*w, ComboboxOpenScrollState::InFlight(..)) {
                *w = ComboboxOpenScrollState::Idle;
            }
        });
    }

    pub fn user_has_scrolled_untracked(&self) -> bool {
        self.state
            .user_has_scrolled
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn set_content_mounted(&self, mounted: bool) {
        let mut sig = self.state.content_mounted;
        sync_signal(&mut sig, mounted);
    }

    pub fn is_content_mounted(&self) -> bool {
        *self.state.content_mounted.read()
    }

    pub fn set_is_static_content(&self, is_static: bool) {
        let mut sig = self.state.is_static_content;
        sync_signal(&mut sig, is_static);
    }

    pub fn should_render_content(&self) -> bool {
        self.state.presence.should_render()
    }

    pub fn transition_status(&self) -> TransitionStatus {
        self.state.presence.transition_status()
    }

    pub fn data_starting_style(&self) -> Option<&'static str> {
        self.state.presence.data_starting_style()
    }

    pub fn data_ending_style(&self) -> Option<&'static str> {
        self.state.presence.data_ending_style()
    }

    pub fn is_hidden(&self) -> bool {
        self.state.presence.is_hidden()
    }

    pub fn set_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.keep_mounted;
        sync_signal(&mut sig, keep_mounted);
        self.state.presence.sync_keep_mounted(keep_mounted);
    }

    pub fn presence_state(&self) -> PresenceState {
        self.state.presence.state()
    }

    pub fn finish_active_exit(&self) -> bool {
        self.state.presence.finish_active_exit()
    }

    pub fn set_suppress_next_click(&self, suppress: bool) {
        let mut slot = self.state.suppress_next_click;
        let _ = slot.try_write().map(|mut w| *w = suppress);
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

    fn bump_registry_version(&self) {
        let mut ver = self.state.registry_version;
        let _ = ver.try_write().map(|mut w| *w = w.wrapping_add(1));
    }

    pub fn bump_pending_input_reconcile(&self) {
        let mut sig = self.state.pending_input_reconcile;
        let _ = sig.try_write().map(|mut w| *w = w.wrapping_add(1));
    }

    pub fn current_input_id(&self) -> String {
        self.state
            .input_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.relationships.input_id().to_owned())
    }

    pub fn current_input_id_untracked(&self) -> String {
        self.state
            .input_id
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.relationships.input_id().to_owned())
    }

    pub fn set_input_id(&self, id: String) {
        let mut sig = self.state.input_id;
        sync_signal(&mut sig, id);
    }

    pub fn current_trigger_id(&self) -> String {
        self.state
            .trigger_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.relationships.trigger_id().to_owned())
    }

    pub fn current_trigger_id_untracked(&self) -> String {
        self.state
            .trigger_id
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.relationships.trigger_id().to_owned())
    }

    pub fn set_trigger_id(&self, id: String) {
        let mut sig = self.state.trigger_id;
        sync_signal(&mut sig, id);
    }

    pub fn current_content_id(&self) -> String {
        self.state
            .content_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.relationships.content_id().to_owned())
    }

    pub fn current_content_id_untracked(&self) -> String {
        self.state
            .content_id
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.relationships.content_id().to_owned())
    }

    pub fn set_content_id(&self, id: String) {
        let mut sig = self.state.content_id;
        sync_signal(&mut sig, id.clone());
        self.state.dismiss.rename_layer_id(&id);
    }

    pub fn current_viewport_id(&self) -> String {
        self.state
            .viewport_id
            .try_read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.relationships.viewport_id().to_owned())
    }

    pub fn current_viewport_id_untracked(&self) -> String {
        self.state
            .viewport_id
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.relationships.viewport_id().to_owned())
    }

    pub fn set_viewport_id(&self, id: String) {
        let mut sig = self.state.viewport_id;
        sync_signal(&mut sig, id);
    }

    pub fn arrow_id(&self) -> Option<String> {
        self.state
            .floating
            .arrow_id()
            .or_else(|| self.state.arrow_id.read().clone())
    }

    pub fn register_arrow_id(&self, id: &str) {
        let mut sig = self.state.arrow_id;
        sync_signal(&mut sig, Some(id.to_owned()));
        self.state.floating.register_arrow_id(id);
    }

    pub fn unregister_arrow_id(&self, id: &str) {
        let mut sig = self.state.arrow_id;
        if sig.try_peek().is_ok_and(|cur| cur.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
        self.state.floating.unregister_arrow_id(id);
    }

    pub fn arrow_dimensions(&self) -> (f32, f32) {
        *self.state.arrow_dimensions.read()
    }

    pub fn set_arrow_dimensions(&self, width: f32, height: f32) {
        let mut sig = self.state.arrow_dimensions;
        sync_signal(&mut sig, (width, height));
    }

    pub fn capture_input_mount(&self, handle: MountedHandle) {
        let in_content = self.is_input_in_content_untracked();
        let has_custom_anchor = self
            .state
            .custom_anchor
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .is_some();
        let has_input_group = self.input_group_id_untracked().is_some();
        if !in_content && !has_custom_anchor && !has_input_group {
            self.state.floating.capture_anchor(handle);
        }
    }

    pub fn capture_input_group_mount(&self, handle: MountedHandle) {
        let in_content = self.is_input_in_content_untracked();
        let has_custom_anchor = self
            .state
            .custom_anchor
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .is_some();
        if !in_content && !has_custom_anchor {
            self.state.floating.capture_anchor(handle);
        }
    }

    pub fn capture_trigger_mount(&self, handle: MountedHandle) {
        let has_custom_anchor = self
            .state
            .custom_anchor
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .is_some();
        let has_input_group = self.input_group_id_untracked().is_some();
        let use_trigger_anchor = self.is_input_in_content_untracked()
            || (!has_input_group
                && !self
                    .state
                    .input_mounted_outside
                    .try_peek()
                    .map(|g| *g)
                    .unwrap_or(false));
        if !has_custom_anchor && use_trigger_anchor {
            self.state.floating.capture_anchor(handle);
        }
    }

    pub fn capture_content_mount(&self, handle: MountedHandle) {
        self.state.floating.capture_content(handle);
    }

    pub fn start_dismiss_monitor(&self) {
        self.state.dismiss.reset_interaction();
    }

    pub fn stop_dismiss_monitor(&self) {
        self.state.dismiss.stop();
    }

    pub fn start_position_monitor(&self) {
        self.state.floating.refresh();
    }

    pub fn stop_position_monitor(&self) {
        self.state.floating.clear();
    }

    pub fn recalculate_floating_position_sync(&self) -> bool {
        self.state.floating.recalculate_sync()
    }

    pub async fn recalculate_floating_position(&self) {
        self.state.floating.recalculate_with_async_fallback().await;
    }

    pub fn is_open(&self) -> bool {
        *self.state.open.read()
    }

    pub fn is_open_untracked(&self) -> bool {
        self.state.open.try_peek().map(|g| *g).unwrap_or(false)
    }

    pub fn set_open(&self, next: bool) {
        let _ = self.set_open_with_context(
            next,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
        );
    }

    pub fn set_open_with_context(&self, next: bool, ctx: ChangeContext) -> ChangeOutcome {
        let event = ChangeEvent::new(next, ctx);
        self.set_open_with_event(next, &event)
    }

    pub fn set_open_with_event(&self, next: bool, event: &ChangeEvent<bool>) -> ChangeOutcome {
        if self.is_disabled_untracked() && next {
            return ChangeOutcome::Unchanged;
        }
        let current = self.is_open_untracked();
        if current == next {
            return ChangeOutcome::Unchanged;
        }
        let outcome = self.state.open_ctl.set_with_event(next, event);
        if !outcome.is_committed() {
            return outcome;
        }

        let cid = self.current_content_id_untracked();
        if !next {
            let current_query = self.input_value_untracked();
            self.freeze_query_on_close(&current_query);
            self.state.pending_open_clear_timer.cancel();
            self.clear_pending_open_scroll();
            let mut scroll_state = self.state.open_scroll_state;
            let _ = scroll_state
                .try_write()
                .map(|mut w| *w = ComboboxOpenScrollState::Idle);
            let mut handled = self.state.open_handled_in_event;
            let _ = handled.try_write().map(|mut w| *w = false);
            let mut pending = self.state.pending_open_highlight;
            let _ = pending.try_write().map(|mut w| *w = None);
            self.set_user_has_scrolled(false);
            self.set_highlighted(None, false);
            self.stop_dismiss_monitor();
            self.adapter.sync_active_overlay_layer(&cid, false);
            self.state.presence.sync(false, &cid);
            if self.presence_state() == PresenceState::Unmounted {
                self.release_query_freeze();
                self.stop_position_monitor();
            }
        } else {
            let mut scroll_state = self.state.open_scroll_state;
            let _ = scroll_state
                .try_write()
                .map(|mut w| *w = ComboboxOpenScrollState::Idle);
            let mut handled = self.state.open_handled_in_event;
            let _ = handled.try_write().map(|mut w| *w = true);
            self.release_query_freeze();
            self.set_user_has_scrolled(false);
            if self
                .state
                .pending_open_highlight
                .try_peek()
                .ok()
                .and_then(|g| *g)
                .is_none()
            {
                let next_pending = if self.auto_highlight_untracked()
                    == ComboboxAutoHighlight::Always
                {
                    Some(ComboboxPendingHighlight::First)
                } else if self.has_selection_untracked() {
                    Some(ComboboxPendingHighlight::Selected)
                } else {
                    None
                };
                if let Some(mode) = next_pending {
                    let mut pending = self.state.pending_open_highlight;
                    let _ = pending.try_write().map(|mut w| *w = Some(mode));
                }
            }
            self.adapter.sync_active_overlay_layer(&cid, true);
            self.start_dismiss_monitor();
            self.state.presence.sync(true, &cid);
        }
        outcome
    }

    pub fn open_menu(&self) {
        self.set_open(true);
    }

    pub fn close_menu(&self) {
        self.set_open(false);
    }

    pub fn toggle_menu(&self) {
        self.set_open(!self.is_open_untracked());
    }

    pub fn value(&self) -> Option<String> {
        self.state.value.read().clone()
    }

    pub fn value_untracked(&self) -> Option<String> {
        self.state.value.try_peek().ok().and_then(|g| g.clone())
    }

    pub fn set_value(&self, next: Option<String>) {
        let _ = self.set_value_with_context(
            next,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
        );
    }

    pub fn set_value_with_context(
        &self,
        next: Option<String>,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        self.state.value_ctl.set_with_context(next, ctx)
    }

    pub fn values(&self) -> Vec<String> {
        self.state.values.read().clone()
    }

    pub fn values_untracked(&self) -> Vec<String> {
        self.state
            .values
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn set_values(&self, next: Vec<String>) {
        let _ = self.set_values_with_context(
            next,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
        );
    }

    pub fn set_values_with_context(&self, next: Vec<String>, ctx: ChangeContext) -> ChangeOutcome {
        self.state.values_ctl.set_with_context(next, ctx)
    }

    pub fn is_selected(&self, val: &str) -> bool {
        match self.mode() {
            ComboboxMode::Single => self.value().as_deref() == Some(val),
            ComboboxMode::Multiple => self.values().iter().any(|v| v == val),
        }
    }

    pub fn input_value(&self) -> String {
        self.state.input_value.read().clone()
    }

    pub fn input_value_untracked(&self) -> String {
        self.state
            .input_value
            .try_peek()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn set_input_value(&self, next: String, sync_dom: bool) {
        let _ = self.set_input_value_with_context(
            next,
            sync_dom,
            ChangeContext::new(ChangeReason::Input, ChangeSource::Keyboard),
        );
    }

    pub fn set_input_value_with_context(
        &self,
        next: String,
        sync_dom: bool,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        let is_controlled = self.state.input_value_ctl.is_controlled();
        let outcome = self
            .state
            .input_value_ctl
            .set_with_context(next.clone(), ctx);
        let effective = self.input_value_untracked();
        if is_controlled {
            if effective != next || sync_dom {
                let iid = self.current_input_id_untracked();
                self.adapter.set_input_value(&iid, &effective);
                let end = self.adapter.selection_end_offset(&effective);
                self.adapter.set_input_selection_range(&iid, end, end);
            }
        } else if outcome.is_committed() && sync_dom {
            let iid = self.current_input_id_untracked();
            self.adapter.set_input_value(&iid, &next);
            let end = self.adapter.selection_end_offset(&next);
            self.adapter.set_input_selection_range(&iid, end, end);
        }
        outcome
    }

    pub fn highlighted_value(&self) -> Option<String> {
        self.state.highlighted_value.read().clone()
    }

    pub fn highlighted_value_untracked(&self) -> Option<String> {
        self.state
            .highlighted_value
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
    }

    pub fn highlighted_item_id(&self) -> Option<String> {
        let hl = self.highlighted_value()?;
        let should_filter = self.should_filter();
        let filter_mode = self.filter_mode();
        let query = self.effective_filter_query();
        let reg = self.state.registry.read();
        if let Some(item) = reg.get(&hl) {
            if item.disabled
                || !matches_item_query(&item.value, &item.label, &query, should_filter, filter_mode)
            {
                return None;
            }
            return Some(item.dom_id.clone());
        }
        if reg.is_disabled(&hl) {
            return None;
        }
        Some(self.relationships.item_id(&hl))
    }

    pub fn set_highlighted(&self, next: Option<String>, should_scroll: bool) {
        self.set_highlighted_with_reason(next, should_scroll, ComboboxHighlightReason::None);
    }

    pub fn set_highlighted_with_reason(
        &self,
        next: Option<String>,
        should_scroll: bool,
        reason: ComboboxHighlightReason,
    ) {
        self.set_highlighted_with_reason_and_index(next, should_scroll, reason, None);
    }

    pub fn set_highlighted_with_reason_and_index(
        &self,
        next: Option<String>,
        should_scroll: bool,
        reason: ComboboxHighlightReason,
        index_hint: Option<usize>,
    ) {
        let use_seeded = self.is_virtualized_seeded_untracked();
        let cached_filtered: Option<Rc<Vec<ComboboxItemData>>> = if use_seeded {
            self.state
                .filtered_items_memo
                .try_read()
                .ok()
                .map(|g| Rc::clone(&*g))
        } else {
            None
        };

        let mut resolved_index: Option<usize> = None;
        let effective = next.filter(|v| {
            if let Some(ref filtered) = cached_filtered {
                if let Some(hint) = index_hint
                    && let Some(item) = filtered.get(hint)
                    && item.value == *v
                {
                    if !item.disabled {
                        resolved_index = Some(hint);
                        return true;
                    }
                    return false;
                }
                if let Some(pos) = filtered_index_in_data(filtered, v) {
                    if !filtered[pos].disabled {
                        resolved_index = Some(pos);
                        return true;
                    }
                    return false;
                }
                return false;
            }
            let should_filter = self.should_filter_untracked();
            let filter_mode = self.filter_mode_untracked();
            let query = self.effective_filter_query_untracked();
            self.state
                .registry
                .try_peek()
                .map(|r| {
                    if let Some(item) = r.get(v) {
                        !item.disabled
                            && matches_item_query(
                                &item.value,
                                &item.label,
                                &query,
                                should_filter,
                                filter_mode,
                            )
                    } else {
                        !r.is_disabled(v)
                    }
                })
                .unwrap_or(true)
        });
        let mut sig = self.state.highlighted_value;
        let changed = sig.try_peek().ok().as_deref() != Some(&effective);
        if changed {
            let _ = sig.try_write().map(|mut w| *w = effective.clone());
            if let Some(cb) = self
                .state
                .on_item_highlighted
                .try_read()
                .ok()
                .and_then(|s| *s)
            {
                let index = effective.as_deref().and_then(|val| {
                    if use_seeded {
                        return resolved_index.or_else(|| {
                            cached_filtered
                                .as_deref()
                                .and_then(|filtered| filtered_index_in_data(filtered, val))
                        });
                    }
                    index_hint
                        .or_else(|| {
                            self.state
                                .item_indices
                                .try_peek()
                                .ok()
                                .and_then(|indices| {
                                    indices
                                        .iter()
                                        .find(|(v, _)| v == val)
                                        .map(|(_, idx)| *idx)
                                })
                        })
                        .or_else(|| {
                            let should_filter = self.should_filter_untracked();
                            let filter_mode = self.filter_mode_untracked();
                            let query = self.effective_filter_query_untracked();
                            let limit = self.limit_untracked();
                            self.state.registry.try_peek().ok().and_then(|r| {
                                r.filtered_items_limited(&query, should_filter, filter_mode, limit)
                                    .iter()
                                    .position(|item| item.value == val)
                            })
                        })
                });
                cb.call((
                    effective.clone(),
                    ComboboxHighlightDetails::new(reason, index),
                ));
            }
        }
        if should_scroll && let Some(val) = effective {
            self.scroll_value_into_view(&val);
        }
    }

    pub fn scroll_value_into_view(&self, value: &str) {
        let item_id = self
            .state
            .registry
            .try_peek()
            .ok()
            .and_then(|r| r.dom_id_for(value).map(str::to_owned))
            .unwrap_or_else(|| self.relationships.item_id(value));
        let list_id = self.list_id_untracked();
        let vp_id = self.current_viewport_id_untracked();
        let content_id = self.current_content_id_untracked();
        self.adapter.scroll_item_in_viewport(
            list_id.as_deref(),
            &vp_id,
            &content_id,
            &item_id,
            self.scroll_alignment_untracked(),
        );
    }

    pub fn try_scroll_value_into_view_with_alignment(
        &self,
        value: &str,
        alignment: ComboboxScrollAlignment,
    ) -> bool {
        let item_id = self
            .state
            .registry
            .try_peek()
            .ok()
            .and_then(|r| r.dom_id_for(value).map(str::to_owned))
            .unwrap_or_else(|| self.relationships.item_id(value));
        let list_id = self.list_id_untracked();
        let vp_id = self.current_viewport_id_untracked();
        let content_id = self.current_content_id_untracked();
        self.adapter.try_scroll_item_in_viewport(
            list_id.as_deref(),
            &vp_id,
            &content_id,
            &item_id,
            alignment,
        )
    }

    fn attempt_open_scroll(
        &self,
        value: String,
        alignment: ComboboxScrollAlignment,
        remaining_retries: u8,
    ) {
        if !self.is_open_untracked() || self.user_has_scrolled_untracked() {
            let mut scroll_state = self.state.open_scroll_state;
            let _ = scroll_state.try_write().map(|mut w| {
                if matches!(*w, ComboboxOpenScrollState::InFlight(..)) {
                    *w = ComboboxOpenScrollState::Idle;
                }
            });
            return;
        }
        if self.try_scroll_value_into_view_with_alignment(&value, alignment) {
            let mut scroll_state = self.state.open_scroll_state;
            let _ = scroll_state
                .try_write()
                .map(|mut w| *w = ComboboxOpenScrollState::Completed(value, alignment));
            return;
        }
        if remaining_retries > 0 {
            let mut scroll_state = self.state.open_scroll_state;
            let _ = scroll_state.try_write().map(|mut w| {
                *w = ComboboxOpenScrollState::InFlight(value.clone(), alignment);
            });
            let rt = self.clone();
            self.state
                .pending_open_scroll_timer
                .schedule_next_frame(move || {
                    rt.attempt_open_scroll(value, alignment, remaining_retries - 1);
                });
        } else {
            let mut scroll_state = self.state.open_scroll_state;
            let _ = scroll_state
                .try_write()
                .map(|mut w| *w = ComboboxOpenScrollState::Idle);
        }
    }

    pub fn schedule_or_run_open_scroll(
        &self,
        value: String,
        alignment: ComboboxScrollAlignment,
    ) {
        if !self.is_open_untracked() || self.user_has_scrolled_untracked() {
            self.clear_pending_open_scroll();
            return;
        }
        let already_handled = self
            .state
            .open_scroll_state
            .try_read()
            .ok()
            .is_some_and(|state| match &*state {
                ComboboxOpenScrollState::Completed(v, a) => v == &value && *a == alignment,
                ComboboxOpenScrollState::InFlight(v, a) => {
                    v == &value
                        && *a == alignment
                        && self.state.pending_open_scroll_timer.is_pending()
                }
                ComboboxOpenScrollState::Idle => false,
            });
        if already_handled {
            return;
        }
        self.state.pending_open_scroll_timer.cancel();
        let mut scroll_state = self.state.open_scroll_state;
        let _ = scroll_state
            .try_write()
            .map(|mut w| *w = ComboboxOpenScrollState::Idle);
        let mut pending = self.state.pending_open_scroll;
        let _ = pending.try_write().map(|mut w| *w = Some((value, alignment)));
        self.flush_pending_open_scroll();
    }

    pub fn flush_pending_open_scroll(&self) {
        if !self.is_open_untracked() || self.user_has_scrolled_untracked() {
            self.clear_pending_open_scroll();
            return;
        }
        let ready = !self.uses_positioner_untracked()
            || (self.content_readiness() == FloatingReadiness::Ready && self.placement().is_some());
        if !ready {
            return;
        }
        let mut pending = self.state.pending_open_scroll;
        let next = pending.try_write().ok().and_then(|mut w| w.take());
        if let Some((value, alignment)) = next {
            self.attempt_open_scroll(value, alignment, 3);
        }
    }

    fn resolve_first_selected_enabled_in_data(
        &self,
        filtered: &[ComboboxItemData],
    ) -> Option<String> {
        match self.mode_untracked() {
            ComboboxMode::Single => self
                .value_untracked()
                .filter(|val| is_highlight_valid_in_data(filtered, val)),
            ComboboxMode::Multiple => {
                let selected_values = self.values_untracked();
                if selected_values.is_empty() {
                    return None;
                }
                filtered
                    .iter()
                    .find(|i| !i.disabled && selected_values.iter().any(|v| v == &i.value))
                    .map(|i| i.value.clone())
            }
        }
    }

    fn resolve_first_selected_enabled_in_items(
        &self,
        filtered: &[&ComboboxRegisteredItem],
    ) -> Option<String> {
        match self.mode_untracked() {
            ComboboxMode::Single => self
                .value_untracked()
                .filter(|val| filtered.iter().any(|i| !i.disabled && i.value == *val)),
            ComboboxMode::Multiple => {
                let selected_values = self.values_untracked();
                if selected_values.is_empty() {
                    return None;
                }
                filtered
                    .iter()
                    .find(|i| !i.disabled && selected_values.iter().any(|v| v == &i.value))
                    .map(|i| i.value.clone())
            }
        }
    }

    pub fn focus_input(&self) {
        let iid = self.current_input_id_untracked();
        self.adapter.focus_input_element(self.host, &iid);
        let end = self
            .adapter
            .selection_end_offset(&self.input_value_untracked());
        self.adapter.set_input_selection_range(&iid, end, end);
    }

    pub fn seed_items(&self, items: &[ComboboxItemData]) {
        let mut seeded_sig = self.state.seeded_items;
        let changed = seeded_sig
            .try_peek()
            .ok()
            .is_none_or(|cur| cur.as_slice() != items);
        if !changed {
            return;
        }
        let _ = seeded_sig.try_write().map(|mut w| *w = items.to_vec());
        if items.is_empty() {
            return;
        }
        let mut reg = self.state.registry;
        if let Ok(mut w) = reg.try_write() {
            w.seed_items(items);
        }
    }

    pub fn register_item(&self, value: String, label: String, dom_id: String, disabled: bool) {
        self.register_item_with_group(value, label, dom_id, disabled, None);
    }

    pub fn register_item_with_group(
        &self,
        value: String,
        label: String,
        dom_id: String,
        disabled: bool,
        group_id: Option<String>,
    ) {
        let mut reg = self.state.registry;
        if let Ok(mut w) = reg.try_write() {
            w.register_with_group(value, label, dom_id, disabled, group_id);
        }
        self.bump_registry_version();
        let is_virtualized = self.is_virtualized_untracked();
        if self.is_open_untracked() && !is_virtualized {
            let cid = self.current_content_id_untracked();
            self.sync_dom_order(&cid);
        }
        if !disabled
            && self.is_open_untracked()
            && let Ok(Some(pending)) = self.state.pending_open_highlight.try_peek().map(|g| *g)
        {
            let should_filter = self.should_filter_untracked();
            let filter_mode = self.filter_mode_untracked();
            let query = self.effective_filter_query_untracked();
            let limit = self.limit_untracked();
            let candidate = if is_virtualized
                && self
                    .state
                    .seeded_items
                    .try_peek()
                    .is_ok_and(|s| !s.is_empty())
            {
                self.state.seeded_items.try_peek().ok().and_then(|seeded| {
                    let filtered =
                        filter_item_data(&seeded, &query, should_filter, filter_mode, limit);
                    match pending {
                        ComboboxPendingHighlight::First => {
                            first_enabled_in_data(&filtered).map(|i| i.value.clone())
                        }
                        ComboboxPendingHighlight::Last => {
                            last_enabled_in_data(&filtered).map(|i| i.value.clone())
                        }
                        ComboboxPendingHighlight::Selected => None,
                    }
                })
            } else {
                self.state.registry.try_peek().ok().and_then(|r| {
                    let filtered = r.filtered_items_for(&query, should_filter, filter_mode);
                    match pending {
                        ComboboxPendingHighlight::First => filtered
                            .iter()
                            .find(|i| !i.disabled)
                            .map(|i| i.value.clone()),
                        ComboboxPendingHighlight::Last => filtered
                            .iter()
                            .rev()
                            .find(|i| !i.disabled)
                            .map(|i| i.value.clone()),
                        ComboboxPendingHighlight::Selected => None,
                    }
                })
            };
            if let Some(val) = candidate {
                self.set_highlighted(Some(val), true);
            }
        }
    }

    pub fn unregister_item(&self, dom_id: &str) {
        if self.is_virtualized_untracked() {
            let mut reg = self.state.registry;
            let removed = reg
                .try_write()
                .map(|mut w| w.unregister_by_dom_id(dom_id))
                .unwrap_or(false);
            if removed {
                self.bump_registry_version();
            }
            return;
        }
        let should_filter = self.should_filter_untracked();
        let filter_mode = self.filter_mode_untracked();
        let query = self.effective_filter_query_untracked();
        let (removed_val, old_enabled_idx) = self
            .state
            .registry
            .try_peek()
            .ok()
            .map(|r| {
                let val = r
                    .items()
                    .iter()
                    .find(|i| i.dom_id == dom_id)
                    .map(|i| i.value.clone());
                let idx = val.as_deref().and_then(|v| {
                    r.filtered_items_for(&query, should_filter, filter_mode)
                        .into_iter()
                        .filter(|i| !i.disabled)
                        .position(|i| i.value == v)
                });
                (val, idx)
            })
            .unwrap_or((None, None));

        let mut removed = false;
        let mut reg = self.state.registry;
        if let Ok(mut w) = reg.try_write() {
            removed = w.unregister_by_dom_id(dom_id);
        }
        if removed {
            self.bump_registry_version();
            if self.is_open_untracked()
                && removed_val.is_some()
                && self.highlighted_value_untracked() == removed_val
            {
                let replacement = self.state.registry.try_peek().ok().and_then(|r| {
                    let enabled: Vec<_> = r
                        .filtered_items_for(&query, should_filter, filter_mode)
                        .into_iter()
                        .filter(|i| !i.disabled)
                        .collect();
                    if enabled.is_empty() {
                        None
                    } else {
                        let idx = old_enabled_idx
                            .map(|i| i.min(enabled.len() - 1))
                            .unwrap_or(0);
                        enabled.get(idx).map(|i| i.value.clone())
                    }
                });
                self.set_highlighted(replacement, false);
            }
        }
    }

    pub fn sync_dom_order(&self, content_id: &str) {
        let should_filter = self.should_filter_untracked();
        let filter_mode = self.filter_mode_untracked();
        let query = self.effective_filter_query_untracked();
        let (all_dom_ids, visible_dom_ids): (Vec<String>, Vec<String>) = self
            .state
            .registry
            .try_peek()
            .map(|r| {
                let all = r.ordered_dom_ids().into_iter().map(str::to_owned).collect();
                let visible = r
                    .filtered_items_for(&query, should_filter, filter_mode)
                    .into_iter()
                    .map(|i| i.dom_id.clone())
                    .collect();
                (all, visible)
            })
            .unwrap_or_default();
        if visible_dom_ids.len() <= 1 {
            return;
        }
        let refs: Vec<&str> = visible_dom_ids.iter().map(String::as_str).collect();
        if let Some(ordered) = self
            .adapter
            .query_descendant_order(self.host, content_id, &refs)
            && ordered.len() == visible_dom_ids.len()
            && ordered != visible_dom_ids
        {
            let full_ordered = if ordered.len() == all_dom_ids.len() {
                ordered
            } else {
                let mut iter = ordered.into_iter();
                all_dom_ids
                    .iter()
                    .map(|id| {
                        if visible_dom_ids.contains(id) {
                            iter.next().unwrap_or_else(|| id.clone())
                        } else {
                            id.clone()
                        }
                    })
                    .collect()
            };
            let mut reg = self.state.registry;
            if let Ok(mut w) = reg.try_write() {
                w.reorder_by_dom_ids(&full_ordered);
            }
        }
    }

    pub fn flush_pending_open_and_input_reconcile(
        &self,
        seen_reconcile_ver: &mut u64,
        current_reconcile_ver: u64,
    ) {
        if !self.is_open_untracked() {
            return;
        }

        let should_filter = self.should_filter_untracked();
        let filter_mode = self.filter_mode_untracked();
        let filter_query = self.effective_filter_query_untracked();
        let use_seeded = self.is_virtualized_seeded_untracked();
        let has_registered_items = use_seeded
            || self
                .state
                .registry
                .try_peek()
                .map(|r| !r.is_empty())
                .unwrap_or(false);

        let mut handled_pending_open = false;
        if let Ok(Some(pending)) = self.state.pending_open_highlight.try_peek().map(|g| *g)
            && has_registered_items
        {
            let query_changed = self
                .state
                .query_freeze
                .try_peek()
                .is_ok_and(|f| f.query_changed_after_open());
            if pending == ComboboxPendingHighlight::Selected
                && (query_changed || current_reconcile_ver != *seen_reconcile_ver)
            {
                let mut p = self.state.pending_open_highlight;
                let _ = p.try_write().map(|mut w| *w = None);
            } else {
                handled_pending_open = true;
                let candidate = if use_seeded {
                    self.state
                        .filtered_items_memo
                        .try_read()
                        .ok()
                        .and_then(|filtered| {
                            let selected_candidate =
                                self.resolve_first_selected_enabled_in_data(&filtered);
                            match pending {
                                ComboboxPendingHighlight::Selected => selected_candidate,
                                ComboboxPendingHighlight::First => selected_candidate.or_else(|| {
                                    first_enabled_in_data(&filtered).map(|i| i.value.clone())
                                }),
                                ComboboxPendingHighlight::Last => selected_candidate.or_else(|| {
                                    last_enabled_in_data(&filtered).map(|i| i.value.clone())
                                }),
                            }
                        })
                } else {
                    self.state.registry.try_peek().ok().and_then(|r| {
                        let filtered =
                            r.filtered_items_for(&filter_query, should_filter, filter_mode);
                        let selected_candidate =
                            self.resolve_first_selected_enabled_in_items(&filtered);
                        match pending {
                            ComboboxPendingHighlight::Selected => selected_candidate,
                            ComboboxPendingHighlight::First => selected_candidate.or_else(|| {
                                filtered
                                    .iter()
                                    .find(|i| !i.disabled)
                                    .map(|i| i.value.clone())
                            }),
                            ComboboxPendingHighlight::Last => selected_candidate.or_else(|| {
                                filtered
                                    .iter()
                                    .rev()
                                    .find(|i| !i.disabled)
                                    .map(|i| i.value.clone())
                            }),
                        }
                    })
                };
                let open_align = match pending {
                    ComboboxPendingHighlight::Selected => ComboboxScrollAlignment::Nearest,
                    ComboboxPendingHighlight::First | ComboboxPendingHighlight::Last => {
                        self.scroll_alignment_untracked()
                    }
                };
                self.set_highlighted(candidate.clone(), false);
                if let Some(val) = candidate {
                    self.schedule_or_run_open_scroll(val, open_align);
                }
                let settled_ver = self
                    .state
                    .registry_version
                    .try_peek()
                    .map(|g| *g)
                    .unwrap_or(0);
                let rt = self.clone();
                self.state
                    .pending_open_clear_timer
                    .schedule_next_frame(move || {
                        let cur_ver = rt
                            .state
                            .registry_version
                            .try_peek()
                            .map(|g| *g)
                            .unwrap_or(0);
                        if cur_ver == settled_ver {
                            let mut p = rt.state.pending_open_highlight;
                            let _ = p.try_write().map(|mut w| *w = None);
                        }
                    });
                if !self.state.pending_open_clear_timer.is_pending() {
                    let mut p = self.state.pending_open_highlight;
                    let _ = p.try_write().map(|mut w| *w = None);
                }
            }
        }

        if current_reconcile_ver != *seen_reconcile_ver {
            if has_registered_items {
                *seen_reconcile_ver = current_reconcile_ver;
            }
            self.reconcile_highlight_for_input();
        } else if !handled_pending_open {
            self.reconcile_highlight_for_filter(false);
        }
    }

    pub fn reconcile_highlight_for_input(&self) {
        self.reconcile_highlight_for_filter(true);
    }

    pub fn reconcile_highlight_for_filter(&self, from_input_change: bool) {
        if !self.is_open_untracked() && !self.is_inline_untracked() {
            return;
        }
        let should_filter = self.should_filter_untracked();
        let filter_mode = self.filter_mode_untracked();
        let filter_query = self.effective_filter_query_untracked();
        let raw_query = self.effective_query_untracked();
        let limit = self.limit_untracked();
        let policy = self.auto_highlight_untracked();
        let current_hl = self.highlighted_value_untracked();
        let use_seeded = self.is_virtualized_seeded_untracked();
        let next = if use_seeded {
            self.state
                .filtered_items_memo
                .try_read()
                .ok()
                .and_then(|filtered| {
                    resolve_filter_highlight_in_data(
                        &filtered,
                        current_hl.as_deref(),
                        &raw_query,
                        from_input_change,
                        policy,
                    )
                })
        } else {
            self.state.registry.try_peek().ok().and_then(|r| {
                let filtered =
                    r.filtered_items_limited(&filter_query, should_filter, filter_mode, limit);
                resolve_filter_highlight(
                    &filtered,
                    current_hl.as_deref(),
                    &raw_query,
                    from_input_change,
                    policy,
                )
            })
        };
        let should_scroll = next.is_some() && next != current_hl;
        self.set_highlighted(next, should_scroll);
    }

    pub fn handle_input_change(&self, next_value: String) {
        if self.is_disabled_untracked() || self.is_read_only_untracked() {
            return;
        }
        let is_now_empty = next_value.is_empty();
        self.set_input_value(next_value, false);
        if is_now_empty
            && self.mode_untracked().is_single()
            && !self.is_input_in_content_untracked()
            && self.value_untracked().is_some()
        {
            let _ = self.set_value_with_context(
                None,
                ChangeContext::new(ChangeReason::Input, ChangeSource::Keyboard),
            );
        }
        if !self.is_open_untracked() && !self.is_inline_untracked() {
            self.open_menu();
        }
        self.record_query_input_change();
        if self
            .state
            .pending_open_highlight
            .try_peek()
            .ok()
            .and_then(|g| *g)
            == Some(ComboboxPendingHighlight::Selected)
        {
            let mut p = self.state.pending_open_highlight;
            let _ = p.try_write().map(|mut w| *w = None);
        }
        self.clear_pending_open_scroll();
        self.bump_pending_input_reconcile();
        self.refresh_scroll_buttons();
    }

    pub fn select_item(&self, target_value: &str) {
        let _ = self.select_item_with_context(
            target_value,
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
        );
    }

    pub fn select_item_with_context(
        &self,
        target_value: &str,
        ctx: ChangeContext,
    ) -> ChangeOutcome {
        if self.is_disabled_untracked() || self.is_read_only_untracked() {
            return ChangeOutcome::Unchanged;
        }
        let use_seeded = self.is_virtualized_untracked()
            && self
                .state
                .seeded_items
                .try_peek()
                .is_ok_and(|s| !s.is_empty());
        let (is_disabled, label) = if use_seeded {
            self.state
                .seeded_items
                .try_peek()
                .map(|seeded| {
                    let dis = is_value_disabled_in_data(&seeded, target_value);
                    let lbl = label_for_in_data(&seeded, target_value)
                        .map(str::to_owned)
                        .unwrap_or_else(|| target_value.to_owned());
                    (dis, lbl)
                })
                .unwrap_or_else(|_| (false, target_value.to_owned()))
        } else {
            self.state
                .registry
                .try_peek()
                .map(|r| {
                    let dis = r.is_disabled(target_value);
                    let lbl = r
                        .label_for(target_value)
                        .map(str::to_owned)
                        .unwrap_or_else(|| target_value.to_owned());
                    (dis, lbl)
                })
                .unwrap_or_else(|_| (false, target_value.to_owned()))
        };

        if is_disabled {
            return ChangeOutcome::Unchanged;
        }

        match self.mode_untracked() {
            ComboboxMode::Single => {
                let current = self.value_untracked();
                let pre_select_query = self.input_value_untracked();
                let is_val_controlled = self.state.value_ctl.is_controlled();
                let is_input_controlled = self.state.input_value_ctl.is_controlled();
                let outcome = apply_single_toggle(
                    current.as_deref(),
                    target_value,
                    &label,
                    self.allow_deselect_untracked(),
                    self.clear_on_deselect(),
                );
                let change_outcome = if outcome.changed {
                    self.set_value_with_context(outcome.next_value.clone(), ctx)
                } else {
                    ChangeOutcome::Unchanged
                };
                if change_outcome.is_canceled() {
                    return change_outcome;
                }
                if outcome.should_close {
                    self.freeze_query_on_close(&pre_select_query);
                }
                let should_sync_input = !outcome.changed
                    || !is_val_controlled
                    || is_input_controlled
                    || self.value_untracked() == outcome.next_value;
                if should_sync_input && let Some(next_input) = outcome.next_input_value {
                    let _ = self.set_input_value_with_context(next_input, true, ctx);
                }
                if outcome.should_close {
                    let _ = self.set_open_with_context(false, ctx);
                }
                change_outcome
            }
            ComboboxMode::Multiple => {
                let current = self.values_untracked();
                let is_vals_controlled = self.state.values_ctl.is_controlled();
                let is_input_controlled = self.state.input_value_ctl.is_controlled();
                let outcome =
                    apply_multiple_toggle(&current, target_value, &label, self.clear_on_deselect());
                let change_outcome = if outcome.changed {
                    self.set_values_with_context(outcome.next_values.clone(), ctx)
                } else {
                    ChangeOutcome::Unchanged
                };
                if change_outcome.is_canceled() {
                    return change_outcome;
                }
                let should_sync_input = !outcome.changed
                    || !is_vals_controlled
                    || is_input_controlled
                    || self.values_untracked() == outcome.next_values;
                if should_sync_input {
                    if let Some(next_input) = outcome.next_input_value {
                        let _ = self.set_input_value_with_context(next_input, true, ctx);
                    } else if !self.input_value_untracked().is_empty() && !is_input_controlled {
                        let _ = self.set_input_value_with_context(String::new(), true, ctx);
                    }
                }
                change_outcome
            }
        }
    }

    /// Handles a single Escape keydown on `ComboboxInput` or `ComboboxPopup` with IME gating
    /// (`radix#4153`) and host-bridge / single-invocation deduplication.
    pub fn handle_escape_keydown(&self, evt: &KeyboardEvent) -> bool {
        if self.is_ime_composing_for_key(evt) {
            return false;
        }
        if !self.is_open_untracked() {
            return false;
        }
        if self.adapter.is_host_bridge_handling_escape() && self.state.dismiss.is_alive() {
            return false;
        }
        let escape_behavior = self
            .state
            .escape_key_down_behavior
            .try_peek()
            .ok()
            .and_then(|g| *g)
            .unwrap_or(DismissBehavior::Close);
        if !escape_behavior.dismisses() {
            return false;
        }
        self.state.dismiss.handle_keydown(evt)
    }

    pub fn handle_input_keydown(&self, evt: &KeyboardEvent) {
        if self.is_disabled_untracked() {
            return;
        }

        if self.is_ime_composing_for_key(evt) {
            return;
        }

        let Some(nav_key) = translate_combobox_key(&evt.key(), evt.modifiers()) else {
            return;
        };

        let is_open = self.is_open_untracked();

        if nav_key == ComboboxNavKey::Escape {
            if self.adapter.is_overlay_escape_consumed() {
                evt.prevent_default();
                evt.stop_propagation();
                return;
            }
            if is_open {
                let _ = self.handle_escape_keydown(evt);
                return;
            }
        }

        if is_open && !self.is_virtualized_untracked() {
            let cid = self.current_content_id_untracked();
            self.sync_dom_order(&cid);
        }

        if matches!(
            nav_key,
            ComboboxNavKey::ArrowDown
                | ComboboxNavKey::ArrowUp
                | ComboboxNavKey::PageDown
                | ComboboxNavKey::PageUp
        ) {
            self.set_user_has_scrolled(false);
        }
        if is_open
            && matches!(
                nav_key,
                ComboboxNavKey::ArrowDown
                    | ComboboxNavKey::ArrowUp
                    | ComboboxNavKey::PageDown
                    | ComboboxNavKey::PageUp
                    | ComboboxNavKey::Home
                    | ComboboxNavKey::End
            )
        {
            self.clear_pending_open_scroll();
        }

        let highlighted = self.highlighted_value_untracked();
        let input_non_empty = !self.input_value_untracked().is_empty();
        let is_read_only = self.is_read_only_untracked();

        // ArrowLeft (or ArrowRight in RTL) at empty input hands focus to the last chip.
        let is_rtl = self.direction_untracked().is_rtl();
        let chip_entry_key = if is_rtl {
            ComboboxNavKey::ArrowRight
        } else {
            ComboboxNavKey::ArrowLeft
        };
        if nav_key == chip_entry_key
            && !input_non_empty
            && self.mode_untracked() == ComboboxMode::Multiple
            && self.focus_last_chip()
        {
            evt.prevent_default();
            return;
        }

        // Backspace on an empty input in Multiple mode pops the last selected chip/value.
        if nav_key == ComboboxNavKey::Backspace
            && !input_non_empty
            && !is_read_only
            && self.mode_untracked() == ComboboxMode::Multiple
        {
            let mut next_values = self.values_untracked();
            if next_values.pop().is_some() {
                evt.prevent_default();
                let _ = self.set_values_with_context(
                    next_values,
                    ChangeContext::new(ChangeReason::Selection, ChangeSource::Keyboard),
                );
                return;
            }
        }
        if is_read_only {
            return;
        }

        let should_filter = self.should_filter_untracked();
        let filter_mode = self.filter_mode_untracked();
        let filter_query = self.effective_filter_query_untracked();
        let limit = self.limit_untracked();
        let auto_highlight = self.auto_highlight_untracked();

        let use_seeded = self.is_virtualized_seeded_untracked();
        let outcome = if use_seeded {
            self.state
                .filtered_items_memo
                .try_read()
                .map(|filtered| {
                    let selected = self.resolve_first_selected_enabled_in_data(&filtered);
                    resolve_input_keydown_in_data(
                        &filtered,
                        is_open,
                        highlighted.as_deref(),
                        selected.as_deref(),
                        nav_key,
                        false,
                        self.loop_focus_untracked(),
                        self.is_disabled_untracked(),
                        input_non_empty,
                    )
                })
                .unwrap_or_default()
        } else {
            self.state
                .registry
                .try_peek()
                .map(|reg| {
                    let filtered =
                        reg.filtered_items_limited(&filter_query, should_filter, filter_mode, limit);
                    let selected = self.resolve_first_selected_enabled_in_items(&filtered);
                    resolve_input_keydown_in_items(
                        &filtered,
                        is_open,
                        highlighted.as_deref(),
                        selected.as_deref(),
                        nav_key,
                        false,
                        self.loop_focus_untracked(),
                        self.is_disabled_untracked(),
                        input_non_empty,
                    )
                })
                .unwrap_or_default()
        };

        if outcome.prevent_default {
            evt.prevent_default();
        }

        if outcome.trigger_clear {
            self.clear_selection();
            return;
        }

        if let Some(next_open) = outcome.next_open {
            if next_open && !is_open {
                let pending_mode = match nav_key {
                    ComboboxNavKey::ArrowUp => Some(ComboboxPendingHighlight::Last),
                    ComboboxNavKey::ArrowDown => Some(ComboboxPendingHighlight::First),
                    ComboboxNavKey::Printable | ComboboxNavKey::Backspace
                        if auto_highlight.is_enabled() =>
                    {
                        Some(ComboboxPendingHighlight::First)
                    }
                    _ => None,
                };
                if let Some(mode) = pending_mode
                    && outcome
                        .next_highlighted
                        .as_ref()
                        .and_then(|o| o.as_ref())
                        .is_none()
                {
                    let mut p = self.state.pending_open_highlight;
                    let _ = p.try_write().map(|mut w| *w = Some(mode));
                }
            }
            let _ = self.set_open_with_context(
                next_open,
                ChangeContext::new(ChangeReason::Navigation, ChangeSource::Keyboard),
            );
            if next_open
                && !is_open
                && matches!(nav_key, ComboboxNavKey::Printable | ComboboxNavKey::Backspace)
                && !auto_highlight.is_enabled()
            {
                let mut p = self.state.pending_open_highlight;
                let _ = p.try_write().map(|mut w| *w = None);
            }
        }

        // Defer printable-key highlight updates to `handle_input_change` ->
        // `reconcile_highlight_for_input` so `ComboboxAutoHighlight` evaluates against
        // the post-edit query rather than pre-edit text.
        if nav_key != ComboboxNavKey::Printable
            && let Some(next_hl) = outcome.next_highlighted
        {
            if next_hl.is_some() {
                let mut p = self.state.pending_open_highlight;
                let _ = p.try_write().map(|mut w| *w = None);
            }
            if outcome.next_open == Some(true) && !is_open {
                self.set_highlighted_with_reason(
                    next_hl.clone(),
                    false,
                    ComboboxHighlightReason::Keyboard,
                );
                if let Some(val) = next_hl {
                    self.schedule_or_run_open_scroll(val, self.scroll_alignment_untracked());
                }
            } else {
                self.clear_pending_open_scroll();
                self.set_highlighted_with_reason(next_hl, true, ComboboxHighlightReason::Keyboard);
            }
        }

        if outcome.trigger_select
            && let Some(hl) = highlighted
        {
            let _ = self.select_item_with_context(
                &hl,
                ChangeContext::new(ChangeReason::Selection, ChangeSource::Keyboard),
            );
        }
    }

    pub fn record_pressed_item(&self, value: &str, client_x: f64, client_y: f64) {
        let mut sig = self.state.pressed_item;
        let _ = sig.try_write().map(|mut w| {
            *w = Some(PressedComboboxItem {
                value: value.to_owned(),
                client_x,
                client_y,
            })
        });
    }

    pub fn take_pressed_item(&self) -> Option<PressedComboboxItem> {
        let mut sig = self.state.pressed_item;
        sig.try_write().ok().and_then(|mut w| w.take())
    }

    pub fn handle_form_reset(&self) {
        let reset_ctx = ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse);
        let is_input_controlled = self.state.input_value_ctl.is_controlled();
        let should_sync_input = match self.mode_untracked() {
            ComboboxMode::Single => {
                let is_val_controlled = self.state.value_ctl.is_controlled();
                let default_val = self
                    .state
                    .default_value_initial
                    .try_peek()
                    .ok()
                    .and_then(|g| g.clone());
                let change_outcome = self.set_value_with_context(default_val.clone(), reset_ctx);
                !change_outcome.is_canceled()
                    && (!is_val_controlled
                        || is_input_controlled
                        || self.value_untracked() == default_val)
            }
            ComboboxMode::Multiple => {
                let is_vals_controlled = self.state.values_ctl.is_controlled();
                let default_vals = self
                    .state
                    .default_values_initial
                    .try_peek()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                let change_outcome = self.set_values_with_context(default_vals.clone(), reset_ctx);
                !change_outcome.is_canceled()
                    && (!is_vals_controlled
                        || is_input_controlled
                        || self.values_untracked() == default_vals)
            }
        };
        if should_sync_input {
            let default_input = self
                .state
                .default_input_value_initial
                .try_peek()
                .map(|g| g.clone())
                .unwrap_or_default();
            self.set_input_value(default_input, true);
        }
    }

    pub fn apply_combobox_scroll_metrics(&self, metrics: Option<ComboboxScrollMetrics>) {
        let (up, down) = metrics
            .map(|m| (m.can_scroll_up(), m.can_scroll_down()))
            .unwrap_or((false, false));
        let mut up_sig = self.state.can_scroll_up;
        sync_signal(&mut up_sig, up);
        let mut down_sig = self.state.can_scroll_down;
        sync_signal(&mut down_sig, down);
    }

    pub fn refresh_scroll_buttons(&self) {
        let vp_id = self.current_viewport_id_untracked();
        if vp_id.is_empty() {
            return;
        }
        let metrics = self.adapter.get_scroll_metrics(&vp_id);
        self.apply_combobox_scroll_metrics(metrics);
    }

    pub fn scroll_viewport_by(&self, delta_y: f64) -> bool {
        let vp_id = self.current_viewport_id_untracked();
        if vp_id.is_empty() {
            return false;
        }
        let moved = self.adapter.scroll_by(&vp_id, 0.0, delta_y);
        self.refresh_scroll_buttons();
        moved
    }

    /// Imperatively scrolls `id` to `(x, y)` through the host adapter (cross-host SSoT for
    /// virtualized comboboxes).
    pub fn scroll_element_to(&self, id: &str, x: f64, y: f64) -> bool {
        if id.is_empty() {
            return false;
        }
        self.adapter.scroll_to(id, x, y)
    }

    /// Reads scroll metrics for `id` through the host adapter (cross-host SSoT for virtualized
    /// comboboxes).
    pub fn element_scroll_metrics(&self, id: &str) -> Option<ComboboxScrollMetrics> {
        if id.is_empty() {
            return None;
        }
        self.adapter.get_scroll_metrics(id)
    }

    pub fn can_scroll_up(&self) -> bool {
        *self.state.can_scroll_up.read()
    }

    pub fn can_scroll_down(&self) -> bool {
        *self.state.can_scroll_down.read()
    }

    pub fn input_attributes(&self, id: String, disabled: bool) -> ComboboxInputAttrs {
        let is_open = self.is_open();
        let force_mount = *self.state.force_mount.read();
        let mounted = is_open || force_mount || self.is_content_mounted() || self.is_inline();
        let content_id = if mounted {
            Some(self.list_id().unwrap_or_else(|| self.current_content_id()))
        } else {
            None
        };
        let highlighted_id = if is_open || self.is_inline() {
            self.highlighted_item_id()
        } else {
            None
        };
        ComboboxInputAttrs::new(
            id,
            content_id,
            is_open,
            highlighted_id,
            disabled || self.is_disabled(),
        )
        .with_read_only(self.is_read_only())
        .with_required(self.is_required())
        .with_invalid(self.is_invalid())
        .with_aria_describedby(self.root_aria_describedby())
        .with_aria_labelledby(self.label_id())
        .with_popup_side(is_open.then(|| self.side()))
        .with_list_empty(self.is_empty())
    }

    pub fn trigger_attributes(&self, id: String, disabled: bool) -> ComboboxTriggerAttrs {
        let is_open = self.is_open();
        let force_mount = *self.state.force_mount.read();
        let mounted = is_open || force_mount || self.is_content_mounted();
        let in_content = self.is_input_in_content();
        let content_id = if mounted {
            Some(if in_content {
                self.current_content_id()
            } else {
                self.list_id().unwrap_or_else(|| self.current_content_id())
            })
        } else {
            None
        };
        let mut attrs =
            ComboboxTriggerAttrs::new(id, content_id, is_open, disabled || self.is_disabled())
                .with_read_only(self.is_read_only())
                .with_required(self.is_required())
                .with_invalid(self.is_invalid())
                .with_aria_describedby(self.root_aria_describedby())
                .with_placeholder(!self.has_selection())
                .with_popup_side(is_open.then(|| self.side()))
                .with_list_empty(self.is_empty());
        if in_content {
            attrs = attrs.with_aria_haspopup("dialog");
        }
        attrs
    }

    pub fn content_attributes(
        &self,
        id: String,
        side: PlacementSide,
        align: PlacementAlign,
    ) -> ComboboxContentAttrs {
        ComboboxContentAttrs::new(id, self.mode(), self.is_open(), side, align)
            .with_empty(self.is_empty())
    }

    pub fn viewport_attributes(&self, id: String) -> ComboboxViewportAttrs {
        ComboboxViewportAttrs::new(id).with_empty(self.is_empty())
    }

    pub fn empty_attributes(&self, id: String) -> ComboboxEmptyAttrs {
        ComboboxEmptyAttrs::new(id).with_empty(self.is_empty())
    }

    pub fn item_attributes(
        &self,
        id: String,
        value: &str,
        label: &str,
        disabled: bool,
    ) -> ComboboxItemAttrs {
        let selected = self.is_selected(value);
        let highlighted = self.highlighted_value().as_deref() == Some(value);
        ComboboxItemAttrs::new(id, value, label, selected, highlighted, disabled)
    }

    pub fn placement(&self) -> Option<FloatingPlacement> {
        self.state.floating.placement()
    }

    pub fn content_readiness(&self) -> FloatingReadiness {
        self.state.floating.readiness()
    }

    pub fn content_z_index(&self) -> Option<String> {
        self.state.floating.content_z_index()
    }

    pub fn sync_content_z_index(&self) {
        self.state.floating.sync_z_index();
    }

    pub fn clear_content_z_index(&self) {
        self.state.floating.clear_z_index();
    }

    pub fn side(&self) -> PlacementSide {
        self.placement()
            .map(|p| p.side())
            .unwrap_or_else(|| self.preferred_side())
    }

    pub fn align(&self) -> PlacementAlign {
        self.placement()
            .map(|p| p.align())
            .unwrap_or_else(|| self.preferred_align())
    }

    pub fn preferred_side(&self) -> PlacementSide {
        self.state
            .preferred_side
            .try_peek()
            .map(|g| *g)
            .unwrap_or(PlacementSide::Bottom)
    }

    pub fn preferred_align(&self) -> PlacementAlign {
        self.state
            .preferred_align
            .try_peek()
            .map(|g| *g)
            .unwrap_or(PlacementAlign::Start)
    }

    pub fn side_offset(&self) -> f32 {
        self.state.side_offset.try_peek().map(|g| *g).unwrap_or(4.0)
    }

    pub fn align_offset(&self) -> f32 {
        self.state
            .align_offset
            .try_peek()
            .map(|g| *g)
            .unwrap_or(0.0)
    }

    pub fn avoid_collisions(&self) -> bool {
        self.state
            .avoid_collisions
            .try_peek()
            .map(|g| *g)
            .unwrap_or(true)
    }

    pub fn collision_boundary(&self) -> Option<String> {
        self.state
            .collision_boundary
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
    }

    pub fn collision_padding(&self) -> f32 {
        self.state
            .collision_padding
            .try_peek()
            .map(|g| *g)
            .unwrap_or(0.0)
    }

    pub fn arrow_padding(&self) -> f32 {
        self.state
            .arrow_padding
            .try_peek()
            .map(|g| *g)
            .unwrap_or(0.0)
    }

    pub fn hide_when_detached(&self) -> bool {
        self.state
            .hide_when_detached
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn sticky(&self) -> Option<StickyStrategy> {
        self.state.sticky.try_peek().ok().and_then(|g| *g)
    }

    pub fn custom_anchor(&self) -> Option<String> {
        self.state
            .custom_anchor
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
    }

    pub fn effective_position_method(&self) -> FloatingPositionMethod {
        let requested = self
            .state
            .position_method
            .try_read()
            .ok()
            .and_then(|g| *g);
        self.adapter.resolve_effective_position_method(requested)
    }

    pub fn set_position_method(&self, position_method: Option<FloatingPositionMethod>) {
        let mut sig = self.state.position_method;
        sync_signal(&mut sig, position_method);
    }

    pub fn force_mount(&self) -> bool {
        self.state
            .force_mount
            .try_peek()
            .map(|g| *g)
            .unwrap_or(false)
    }

    pub fn escape_key_down_behavior(&self) -> Option<DismissBehavior> {
        *self.state.escape_key_down_behavior.read()
    }

    pub fn interact_outside_behavior(&self) -> Option<DismissBehavior> {
        *self.state.interact_outside_behavior.read()
    }

    pub fn content_css_custom_properties(&self) -> String {
        let vars = self
            .placement()
            .map(|placement| combobox_content_css_variables(placement.geometry()))
            .unwrap_or_default();
        serialize_combobox_css_custom_properties(&vars)
    }
}

pub fn serialize_combobox_css_custom_properties(entries: &[(String, String)]) -> String {
    sdk_serialize_css_custom_properties(entries)
}

pub fn combobox_content_css_variables(geometry: &GeometryVars) -> Vec<(String, String)> {
    let mut vars: Vec<(String, String)> = geometry
        .css_iter()
        .chain(geometry.unprefixed_css_iter())
        .collect();
    vars.push((
        "--monoxus-combobox-anchor-width".to_string(),
        format!("{}px", geometry.anchor_width()),
    ));
    vars.push((
        "--monoxus-combobox-anchor-height".to_string(),
        format!("{}px", geometry.anchor_height()),
    ));
    vars.push((
        "--monoxus-combobox-content-transform-origin".to_string(),
        geometry.transform_origin_css_value(),
    ));
    vars.push((
        "--monoxus-combobox-content-available-width".to_string(),
        format!("{}px", geometry.available_width()),
    ));
    vars.push((
        "--monoxus-combobox-content-available-height".to_string(),
        format!("{}px", geometry.available_height()),
    ));
    vars.push((
        "--bits-combobox-anchor-width".to_string(),
        format!("{}px", geometry.anchor_width()),
    ));
    vars.push((
        "--bits-combobox-anchor-height".to_string(),
        format!("{}px", geometry.anchor_height()),
    ));
    vars.push((
        "--bits-combobox-content-available-width".to_string(),
        format!("{}px", geometry.available_width()),
    ));
    vars.push((
        "--bits-combobox-content-available-height".to_string(),
        format!("{}px", geometry.available_height()),
    ));
    vars
}

pub fn translate_combobox_key(key: &Key, modifiers: Modifiers) -> Option<ComboboxNavKey> {
    let has_alt = modifiers.contains(Modifiers::ALT);
    let has_ctrl_or_meta =
        modifiers.contains(Modifiers::CONTROL) || modifiers.contains(Modifiers::META);

    match key {
        Key::Named(NamedKey::ArrowDown) => Some(ComboboxNavKey::ArrowDown),
        Key::Named(NamedKey::ArrowUp) if has_alt => Some(ComboboxNavKey::AltArrowUp),
        Key::Named(NamedKey::ArrowUp) => Some(ComboboxNavKey::ArrowUp),
        Key::Named(NamedKey::ArrowLeft) => Some(ComboboxNavKey::ArrowLeft),
        Key::Named(NamedKey::ArrowRight) => Some(ComboboxNavKey::ArrowRight),
        Key::Named(NamedKey::PageDown) => Some(ComboboxNavKey::PageDown),
        Key::Named(NamedKey::PageUp) => Some(ComboboxNavKey::PageUp),
        Key::Named(NamedKey::Enter) => Some(ComboboxNavKey::Enter),
        Key::Named(NamedKey::Tab) => Some(ComboboxNavKey::Tab),
        Key::Named(NamedKey::Escape) => Some(ComboboxNavKey::Escape),
        Key::Named(NamedKey::Home) => Some(ComboboxNavKey::Home),
        Key::Named(NamedKey::End) => Some(ComboboxNavKey::End),
        Key::Named(NamedKey::Backspace) => Some(ComboboxNavKey::Backspace),
        Key::Named(NamedKey::Delete) => Some(ComboboxNavKey::Delete),
        Key::Character(s) if !has_ctrl_or_meta && !has_alt && s == " " => {
            Some(ComboboxNavKey::Space)
        }
        Key::Character(s) if !has_ctrl_or_meta && !has_alt && !s.is_empty() => {
            Some(ComboboxNavKey::Printable)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::shared::ScopeHandle;
    use crate::foundation::state::{ControllableConfig, use_controllable_signal_config};
    use crate::host::NOOP_HOST;

    fn make_test_init(items: Vec<ComboboxItemData>, mode: ComboboxMode) -> ComboboxRuntimeInit {
        let scope = ScopeHandle::root("cbx-core-test");
        let relationships = ComboboxRelationships::new(scope);
        let open_ctl = use_controllable_signal_config(ControllableConfig::new(None, false));
        let value_ctl = use_controllable_signal_config(ControllableConfig::new(None, None));
        let values_ctl = use_controllable_signal_config(ControllableConfig::new(None, Vec::new()));
        let input_value_ctl =
            use_controllable_signal_config(ControllableConfig::new(None, String::new()));

        ComboboxRuntimeInit {
            relationships,
            mode,
            disabled: false,
            read_only: false,
            required: false,
            invalid: false,
            root_invalid_override: None,
            aria_describedby: None,
            name: None,
            form: None,
            direction: Direction::Ltr,
            loop_focus: true,
            modal: false,
            inline: false,
            grid: false,
            limit: None,
            virtualized: false,
            auto_complete: None,
            scroll_alignment: ComboboxScrollAlignment::Nearest,
            allow_deselect: false,
            should_filter: true,
            filter_mode: ComboboxFilterMode::Contains,
            auto_highlight: ComboboxAutoHighlight::Always,
            highlight_item_on_hover: true,
            open_on_input_click: true,
            items,
            controlled_value: None,
            controlled_input_value: None,
            initial_open: false,
            baseline_value: None,
            baseline_values: Vec::new(),
            baseline_input_value: String::new(),
            open_ctl,
            value_ctl,
            values_ctl,
            input_value_ctl,
            on_open_change_complete: None,
            on_item_highlighted: None,
        }
    }

    #[test]
    fn translate_combobox_key_maps_navigation_and_modifiers() {
        assert_eq!(
            translate_combobox_key(&Key::Named(NamedKey::ArrowUp), Modifiers::ALT),
            Some(ComboboxNavKey::AltArrowUp)
        );
        assert_eq!(
            translate_combobox_key(&Key::Named(NamedKey::ArrowUp), Modifiers::empty()),
            Some(ComboboxNavKey::ArrowUp)
        );
        assert_eq!(
            translate_combobox_key(&Key::Character(" ".into()), Modifiers::empty()),
            Some(ComboboxNavKey::Space)
        );
        assert_eq!(
            translate_combobox_key(&Key::Character("a".into()), Modifiers::empty()),
            Some(ComboboxNavKey::Printable)
        );
        assert_eq!(
            translate_combobox_key(&Key::Character("a".into()), Modifiers::CONTROL),
            None
        );
    }

    #[test]
    fn combobox_runtime_filters_selects_and_manages_chips_on_noop_host() {
        fn app() -> Element {
            let items = vec![
                ComboboxItemData::new("apple", "Apple", false),
                ComboboxItemData::new("banana", "Banana", false),
                ComboboxItemData::new("cherry", "Cherry", true),
            ];
            let rt = use_combobox_runtime_with_host(
                make_test_init(items, ComboboxMode::Single),
                NOOP_HOST,
                &NOOP_COMBOBOX_HOST,
            );

            assert!(!rt.is_open_untracked());
            assert_eq!(rt.filtered_items().len(), 3);

            rt.handle_input_change("ban".into());
            assert!(rt.is_open_untracked());
            let filtered = rt.filtered_items();
            assert_eq!(filtered.len(), 1);
            assert_eq!(filtered[0].value, "banana");

            rt.select_item("banana");
            assert_eq!(rt.value_untracked().as_deref(), Some("banana"));
            assert_eq!(rt.input_value_untracked(), "Banana");
            assert!(!rt.is_open_untracked());

            // Disabled item selection is ignored.
            rt.select_item("cherry");
            assert_eq!(rt.value_untracked().as_deref(), Some("banana"));

            rt.clear_selection();
            assert_eq!(rt.value_untracked(), None);
            assert_eq!(rt.input_value_untracked(), "");

            // Suppress-next-click is one-shot.
            rt.set_suppress_next_click(true);
            assert!(rt.take_suppress_next_click());
            assert!(!rt.take_suppress_next_click());

            rsx! {}
        }

        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
    }

    #[test]
    fn combobox_runtime_multiple_mode_and_scroll_metrics_work_on_noop_host() {
        fn app() -> Element {
            let items = vec![
                ComboboxItemData::new("rust", "Rust", false),
                ComboboxItemData::new("dioxus", "Dioxus", false),
            ];
            let rt = use_combobox_runtime_with_host(
                make_test_init(items, ComboboxMode::Multiple),
                NOOP_HOST,
                &NOOP_COMBOBOX_HOST,
            );

            rt.select_item("rust");
            rt.select_item("dioxus");
            assert_eq!(rt.values_untracked(), vec!["rust", "dioxus"]);

            assert!(rt.remove_chip_value("rust"));
            assert_eq!(rt.values_untracked(), vec!["dioxus"]);

            rt.apply_combobox_scroll_metrics(Some(ComboboxScrollMetrics {
                scroll_top: 10.0,
                scroll_left: 0.0,
                client_height: 100.0,
                scroll_height: 250.0,
                can_scroll_up: false,
                can_scroll_down: false,
            }));
            assert!(rt.can_scroll_up());
            assert!(rt.can_scroll_down());

            let vars = combobox_content_css_variables(&GeometryVars::new(
                "combobox", 0.0, 0.0, 0.0, 0.0, 200.0, 300.0, 120.0, 32.0, 120.0, 200.0,
            ));
            let serialized = serialize_combobox_css_custom_properties(&vars);
            assert!(serialized.contains("--monoxus-combobox-anchor-width: 120px;"));
            assert!(serialized.contains("--bits-combobox-anchor-width: 120px;"));

            rsx! {}
        }

        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
    }

    #[test]
    fn combobox_runtime_virtualized_data_slice_and_scroll_host_api() {
        use std::cell::RefCell;

        thread_local! {
            static SCROLLED_TO: RefCell<Option<(String, f64, f64)>> = const { RefCell::new(None) };
        }

        struct ScrollMockAdapter;
        impl ComboboxHostAdapter for ScrollMockAdapter {
            fn get_scroll_metrics(&self, id: &str) -> Option<ComboboxScrollMetrics> {
                if id == "virt-list" {
                    Some(ComboboxScrollMetrics {
                        scroll_top: 120.0,
                        scroll_left: 0.0,
                        client_height: 240.0,
                        scroll_height: 360_000.0,
                        can_scroll_up: true,
                        can_scroll_down: true,
                    })
                } else {
                    None
                }
            }

            fn scroll_to(&self, id: &str, x: f64, y: f64) -> bool {
                SCROLLED_TO.with(|s| *s.borrow_mut() = Some((id.to_owned(), x, y)));
                true
            }
        }
        static SCROLL_MOCK: ScrollMockAdapter = ScrollMockAdapter;

        fn app() -> Element {
            let mut items = Vec::with_capacity(100);
            for i in 0..100 {
                items.push(ComboboxItemData::new(
                    format!("item-{i}"),
                    format!("Item {i}"),
                    i == 50,
                ));
            }
            let mut init = make_test_init(items, ComboboxMode::Single);
            init.virtualized = true;
            init.initial_open = true;
            let last_hl: Rc<RefCell<Option<(Option<String>, ComboboxHighlightDetails)>>> =
                Rc::new(RefCell::new(None));
            let last_hl_cb = Rc::clone(&last_hl);
            init.on_item_highlighted = Some(EventHandler::new(move |ev| {
                *last_hl_cb.borrow_mut() = Some(ev);
            }));

            let rt = use_combobox_runtime_with_host(init, NOOP_HOST, &SCROLL_MOCK);
            rt.open_menu();

            // Register only rows 0..5 (simulating a virtualized viewport window).
            for i in 0..5 {
                rt.register_item(
                    format!("item-{i}"),
                    format!("Item {i}"),
                    format!("dom-item-{i}"),
                    false,
                );
            }

            // Highlight an unmounted item far beyond the mounted 5-row slice -> valid + exact index.
            rt.set_highlighted_with_reason(
                Some("item-75".into()),
                false,
                ComboboxHighlightReason::Keyboard,
            );
            assert_eq!(rt.highlighted_value_untracked().as_deref(), Some("item-75"));
            let (_, details) = last_hl.borrow().clone().expect("highlight callback");
            assert_eq!(details.index, Some(75));

            // Disabled unmounted item (item-50) cannot be highlighted or selected.
            rt.set_highlighted_with_reason(
                Some("item-50".into()),
                false,
                ComboboxHighlightReason::Keyboard,
            );
            assert_eq!(rt.highlighted_value_untracked(), None);
            rt.select_item("item-50");
            assert_eq!(rt.value_untracked(), None);

            // Unmounting a currently highlighted mounted row while virtualized preserves highlight.
            rt.set_highlighted_with_reason(
                Some("item-2".into()),
                false,
                ComboboxHighlightReason::Keyboard,
            );
            rt.unregister_item("dom-item-2");
            assert_eq!(
                rt.highlighted_value_untracked().as_deref(),
                Some("item-2"),
                "virtualized unmount must not replace highlight"
            );

            // Select an unmounted item (item-75) -> resolves label from seeded data,
            // and re-selecting with default `allow_deselect: false` keeps it selected and closes.
            rt.select_item("item-75");
            assert_eq!(rt.value_untracked().as_deref(), Some("item-75"));
            assert_eq!(rt.input_value_untracked(), "Item 75");
            assert!(!rt.is_open_untracked());

            rt.open_menu();
            rt.select_item("item-75");
            assert_eq!(rt.value_untracked().as_deref(), Some("item-75"));
            assert!(!rt.is_open_untracked());

            // Cross-host scroll_element_to & element_scroll_metrics.
            assert!(rt.scroll_element_to("virt-list", 0.0, 360.0));
            assert_eq!(
                SCROLLED_TO.with(|s| s.borrow().clone()),
                Some(("virt-list".to_owned(), 0.0, 360.0))
            );
            let metrics = rt
                .element_scroll_metrics("virt-list")
                .expect("scroll metrics");
            assert_eq!(metrics.scroll_top, 120.0);
            assert_eq!(metrics.scroll_height, 360_000.0);

            rsx! {}
        }

        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
    }

    #[test]
    fn combobox_runtime_virtualized_memo_rc_o1_highlight_and_zero_registry_churn() {
        use std::cell::RefCell;

        fn app() -> Element {
            let mut items = Vec::with_capacity(200);
            for i in 0..200 {
                items.push(ComboboxItemData::new(
                    format!("item-{i}"),
                    format!("Item {i}"),
                    i == 100,
                ));
            }
            let mut init = make_test_init(items, ComboboxMode::Single);
            init.virtualized = true;
            init.initial_open = true;
            let last_hl: Rc<RefCell<Option<(Option<String>, ComboboxHighlightDetails)>>> =
                Rc::new(RefCell::new(None));
            let last_hl_cb = Rc::clone(&last_hl);
            init.on_item_highlighted = Some(EventHandler::new(move |ev| {
                *last_hl_cb.borrow_mut() = Some(ev);
            }));

            let rt = use_combobox_runtime_with_host(init, NOOP_HOST, &NOOP_COMBOBOX_HOST);
            rt.open_menu();

            assert!(rt.is_virtualized_seeded());
            assert!(rt.is_virtualized_seeded_untracked());
            assert_eq!(*rt.state.registry_version.peek(), 0);

            // Repeated filtered_items_rc() calls return the same Rc allocation without cloning.
            let rc1 = rt.filtered_items_rc();
            let rc2 = rt.filtered_items_rc();
            assert!(Rc::ptr_eq(&rc1, &rc2));
            assert_eq!(rc1.len(), 200);
            assert_eq!(rt.visible_item_count(), 200);
            assert!(!rt.is_empty());

            // O(1) index_hint path resolves highlighted item + exact index without rescanning.
            rt.set_highlighted_with_reason_and_index(
                Some("item-142".into()),
                false,
                ComboboxHighlightReason::Pointer,
                Some(142),
            );
            assert_eq!(rt.highlighted_value_untracked().as_deref(), Some("item-142"));
            let (_, details) = last_hl.borrow().clone().expect("highlight details");
            assert_eq!(details.reason, ComboboxHighlightReason::Pointer);
            assert_eq!(details.index, Some(142));

            // Disabled item at matching index_hint is still rejected.
            rt.set_highlighted_with_reason_and_index(
                Some("item-100".into()),
                false,
                ComboboxHighlightReason::Pointer,
                Some(100),
            );
            assert_eq!(rt.highlighted_value_untracked(), None);

            // Stale index_hint safely falls back to filtered slice lookup.
            rt.set_highlighted_with_reason_and_index(
                Some("item-77".into()),
                false,
                ComboboxHighlightReason::Pointer,
                Some(3),
            );
            assert_eq!(rt.highlighted_value_untracked().as_deref(), Some("item-77"));
            let (_, details) = last_hl.borrow().clone().expect("fallback details");
            assert_eq!(details.index, Some(77));

            // Filtering updates the memoized Rc, count, and emptiness cleanly.
            rt.handle_input_change("Item 199".into());
            let rc_filtered = rt.filtered_items_rc();
            assert!(!Rc::ptr_eq(&rc1, &rc_filtered));
            assert_eq!(rc_filtered.len(), 1);
            assert_eq!(rc_filtered[0].value, "item-199");
            assert_eq!(rt.visible_item_count(), 1);
            assert!(!rt.is_empty());

            rt.handle_input_change("no-such-match".into());
            assert_eq!(rt.visible_item_count(), 0);
            assert!(rt.is_empty());

            // Registry version stayed 0 throughout (no item registry writes).
            assert_eq!(*rt.state.registry_version.peek(), 0);

            rsx! {}
        }

        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
    }

    #[test]
    fn pending_open_scroll_retries_on_false_and_cancels_on_user_scroll() {
        use crate::host::{ClockHost, HostGuard, NOOP_HOST};
        use std::cell::RefCell;

        struct FrameClock {
            frames: RefCell<Vec<Rc<dyn Fn()>>>,
        }

        impl FrameClock {
            fn new() -> Self {
                Self {
                    frames: RefCell::new(Vec::new()),
                }
            }

            fn flush_one_frame(&self) {
                let pending = std::mem::take(&mut *self.frames.borrow_mut());
                for cb in pending {
                    cb();
                }
            }
        }

        impl ClockHost for FrameClock {
            fn now_ms(&self) -> Option<u64> {
                Some(0)
            }

            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 1, 1)
            }

            fn set_timeout(&self, _delay_ms: u64, _on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                None
            }

            fn schedule_next_frame(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                self.frames.borrow_mut().push(on_fire);
                Some(HostGuard::new(()))
            }
        }

        thread_local! {
            static SCROLL_CALLS: RefCell<Vec<(String, ComboboxScrollAlignment)>> = const { RefCell::new(Vec::new()) };
            static FAIL_REMAINING: RefCell<usize> = const { RefCell::new(0) };
        }

        struct RecordingAdapter;
        impl ComboboxHostAdapter for RecordingAdapter {
            fn try_scroll_item_in_viewport(
                &self,
                _list_id: Option<&str>,
                _viewport_id: &str,
                _fallback_content_id: &str,
                item_id: &str,
                alignment: ComboboxScrollAlignment,
            ) -> bool {
                SCROLL_CALLS.with(|c| c.borrow_mut().push((item_id.to_owned(), alignment)));
                FAIL_REMAINING.with(|rem| {
                    let mut n = rem.borrow_mut();
                    if *n > 0 {
                        *n -= 1;
                        false
                    } else {
                        true
                    }
                })
            }
        }

        static RECORDING_ADAPTER: RecordingAdapter = RecordingAdapter;
        let clock_box: &'static FrameClock = Box::leak(Box::new(FrameClock::new()));
        let host = HostHandle::new(999, NOOP_HOST.focus(), clock_box, NOOP_HOST.announce());

        SCROLL_CALLS.with(|c| c.borrow_mut().clear());
        FAIL_REMAINING.with(|rem| *rem.borrow_mut() = 1);

        let rt_out: Rc<RefCell<Option<ComboboxRuntime>>> = Rc::new(RefCell::new(None));
        let rt_capture = Rc::clone(&rt_out);

        let mut dom = VirtualDom::new_with_props(
            move |slot: Rc<RefCell<Option<ComboboxRuntime>>>| {
                let mut init = make_test_init(Vec::new(), ComboboxMode::Single);
                init.auto_highlight = ComboboxAutoHighlight::Off;
                init.value_ctl = crate::foundation::state::use_controllable_signal(
                    None,
                    Some("item-9".to_string()),
                    None,
                );
                let rt = use_combobox_runtime_with_host(init, host, &RECORDING_ADAPTER);
                rt.register_item("item-1".into(), "Item 1".into(), "item-1-dom".into(), false);
                rt.register_item("item-9".into(), "Item 9".into(), "item-9-dom".into(), false);
                *slot.borrow_mut() = Some(rt);
                rsx! {}
            },
            rt_capture,
        );
        dom.rebuild_in_place();

        let rt = rt_out.borrow().clone().expect("runtime captured");
        dom.in_scope(ScopeId::APP, || {
            rt.open_menu();
            assert_eq!(
                *rt.state.pending_open_highlight.peek(),
                Some(ComboboxPendingHighlight::Selected)
            );
            let mut seen = 0_u64;
            rt.flush_pending_open_and_input_reconcile(&mut seen, 0);
            assert_eq!(rt.highlighted_value_untracked().as_deref(), Some("item-9"));
        });

        // Frame 0 returned false, so 1 attempt happened and 1 retry is queued on FrameClock.
        assert_eq!(SCROLL_CALLS.with(|c| c.borrow().len()), 1);
        assert_eq!(
            SCROLL_CALLS.with(|c| c.borrow()[0].clone()),
            ("item-9-dom".to_string(), ComboboxScrollAlignment::Nearest)
        );
        assert!(rt.state.pending_open_scroll_timer.is_pending());

        // Advancing one frame succeeds on attempt 2.
        dom.in_scope(ScopeId::APP, || {
            clock_box.flush_one_frame();
        });
        assert_eq!(SCROLL_CALLS.with(|c| c.borrow().len()), 2);
        assert!(!rt.state.pending_open_scroll_timer.is_pending());

        // Now verify set_user_has_scrolled(true) clears pending_open_scroll and cancels timer.
        SCROLL_CALLS.with(|c| c.borrow_mut().clear());
        FAIL_REMAINING.with(|rem| *rem.borrow_mut() = 3);
        dom.in_scope(ScopeId::APP, || {
            rt.close_menu();
            rt.open_menu();
            rt.schedule_or_run_open_scroll("item-9".into(), ComboboxScrollAlignment::Nearest);
            assert!(rt.state.pending_open_scroll_timer.is_pending());
            rt.set_user_has_scrolled(true);
            assert!(!rt.state.pending_open_scroll_timer.is_pending());
            assert!(rt.state.pending_open_scroll.peek().is_none());
            clock_box.flush_one_frame();
        });
        assert_eq!(
            SCROLL_CALLS.with(|c| c.borrow().len()),
            1,
            "cancelled retry must not invoke try_scroll_item_in_viewport after user scroll"
        );
    }

    #[test]
    fn pending_open_scroll_dedups_repeated_registry_ticks_and_resets_on_reopen() {
        use crate::host::{ClockHost, HostGuard};
        use std::cell::RefCell;

        struct DedupClock {
            frames: RefCell<Vec<Rc<dyn Fn()>>>,
        }

        impl DedupClock {
            fn new() -> Self {
                Self {
                    frames: RefCell::new(Vec::new()),
                }
            }

            fn flush_one_frame(&self) {
                let pending = std::mem::take(&mut *self.frames.borrow_mut());
                for cb in pending {
                    cb();
                }
            }
        }

        impl ClockHost for DedupClock {
            fn now_ms(&self) -> Option<u64> {
                Some(0)
            }

            fn local_today_ymd(&self) -> (i32, u8, u8) {
                (2026, 1, 1)
            }

            fn set_timeout(&self, _delay_ms: u64, _on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                None
            }

            fn schedule_next_frame(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
                self.frames.borrow_mut().push(on_fire);
                Some(HostGuard::new(()))
            }
        }

        thread_local! {
            static DEDUP_SCROLL_CALLS: RefCell<Vec<(String, ComboboxScrollAlignment)>> = const { RefCell::new(Vec::new()) };
            static DEDUP_FAIL_REMAINING: RefCell<usize> = const { RefCell::new(0) };
        }

        struct DedupAdapter;
        impl ComboboxHostAdapter for DedupAdapter {
            fn try_scroll_item_in_viewport(
                &self,
                _list_id: Option<&str>,
                _viewport_id: &str,
                _fallback_content_id: &str,
                item_id: &str,
                alignment: ComboboxScrollAlignment,
            ) -> bool {
                DEDUP_SCROLL_CALLS.with(|c| c.borrow_mut().push((item_id.to_owned(), alignment)));
                DEDUP_FAIL_REMAINING.with(|rem| {
                    let mut n = rem.borrow_mut();
                    if *n > 0 {
                        *n -= 1;
                        false
                    } else {
                        true
                    }
                })
            }
        }

        static DEDUP_ADAPTER: DedupAdapter = DedupAdapter;
        let clock_box: &'static DedupClock = Box::leak(Box::new(DedupClock::new()));
        let host = HostHandle::new(1000, NOOP_HOST.focus(), clock_box, NOOP_HOST.announce());

        DEDUP_SCROLL_CALLS.with(|c| c.borrow_mut().clear());
        DEDUP_FAIL_REMAINING.with(|rem| *rem.borrow_mut() = 0);

        let rt_out: Rc<RefCell<Option<ComboboxRuntime>>> = Rc::new(RefCell::new(None));
        let rt_capture = Rc::clone(&rt_out);

        let mut dom = VirtualDom::new_with_props(
            move |slot: Rc<RefCell<Option<ComboboxRuntime>>>| {
                let mut init = make_test_init(Vec::new(), ComboboxMode::Single);
                init.auto_highlight = ComboboxAutoHighlight::Off;
                init.value_ctl = crate::foundation::state::use_controllable_signal(
                    None,
                    Some("item-10".to_string()),
                    None,
                );
                let rt = use_combobox_runtime_with_host(init, host, &DEDUP_ADAPTER);
                *slot.borrow_mut() = Some(rt);
                rsx! {}
            },
            rt_capture,
        );
        dom.rebuild_in_place();

        let rt = rt_out.borrow().clone().expect("runtime captured");
        dom.in_scope(ScopeId::APP, || {
            rt.open_menu();
            let mut seen = 0_u64;
            // Register 23 items one-by-one, flushing reconcile on each tick.
            // Selected item-10 arrives at index 10; ticks 11..23 must not re-invoke scroll.
            for idx in 0..23 {
                rt.register_item(
                    format!("item-{idx}"),
                    format!("Item {idx}"),
                    format!("item-{idx}-dom"),
                    false,
                );
                rt.flush_pending_open_and_input_reconcile(&mut seen, 0);
            }
        });
        assert_eq!(
            DEDUP_SCROLL_CALLS.with(|c| c.borrow().clone()),
            vec![("item-10-dom".to_string(), ComboboxScrollAlignment::Nearest)],
            "23 registry ticks must invoke try_scroll_item_in_viewport exactly once"
        );

        // Programmatic onscroll -> set_user_has_scrolled(true) + false must preserve Completed latch.
        dom.in_scope(ScopeId::APP, || {
            rt.set_user_has_scrolled(true);
            rt.set_user_has_scrolled(false);
            rt.schedule_or_run_open_scroll("item-10".into(), ComboboxScrollAlignment::Nearest);
        });
        assert_eq!(
            DEDUP_SCROLL_CALLS.with(|c| c.borrow().len()),
            1,
            "Completed latch must survive set_user_has_scrolled(true/false) within the same open cycle"
        );

        // Late First -> Selected upgrade (different value) must scroll the new target.
        dom.in_scope(ScopeId::APP, || {
            rt.close_menu();
            rt.open_menu();
            DEDUP_SCROLL_CALLS.with(|c| c.borrow_mut().clear());
            rt.schedule_or_run_open_scroll("item-0".into(), ComboboxScrollAlignment::Nearest);
            rt.schedule_or_run_open_scroll("item-10".into(), ComboboxScrollAlignment::Nearest);
        });
        assert_eq!(
            DEDUP_SCROLL_CALLS.with(|c| c.borrow().clone()),
            vec![
                ("item-0-dom".to_string(), ComboboxScrollAlignment::Nearest),
                ("item-10-dom".to_string(), ComboboxScrollAlignment::Nearest),
            ],
            "late First -> Selected target upgrade must scroll the new selected value"
        );

        // Failed attempt (false) must keep retrying without latching Completed prematurely.
        dom.in_scope(ScopeId::APP, || {
            rt.close_menu();
            rt.open_menu();
            DEDUP_SCROLL_CALLS.with(|c| c.borrow_mut().clear());
            DEDUP_FAIL_REMAINING.with(|rem| *rem.borrow_mut() = 1);
            rt.schedule_or_run_open_scroll("item-10".into(), ComboboxScrollAlignment::Nearest);
            assert!(rt.state.pending_open_scroll_timer.is_pending());
            // Duplicate trigger while InFlight with pending timer must not cancel or double-invoke.
            rt.schedule_or_run_open_scroll("item-10".into(), ComboboxScrollAlignment::Nearest);
            assert_eq!(DEDUP_SCROLL_CALLS.with(|c| c.borrow().len()), 1);
            clock_box.flush_one_frame();
            assert!(!rt.state.pending_open_scroll_timer.is_pending());
        });
        assert_eq!(
            DEDUP_SCROLL_CALLS.with(|c| c.borrow().len()),
            2,
            "failed attempt must retry on next frame and succeed once"
        );

        // Close and reopen same value must reset latch and scroll again.
        dom.in_scope(ScopeId::APP, || {
            rt.close_menu();
            rt.open_menu();
            DEDUP_SCROLL_CALLS.with(|c| c.borrow_mut().clear());
            rt.schedule_or_run_open_scroll("item-10".into(), ComboboxScrollAlignment::Nearest);
        });
        assert_eq!(
            DEDUP_SCROLL_CALLS.with(|c| c.borrow().clone()),
            vec![("item-10-dom".to_string(), ComboboxScrollAlignment::Nearest)],
            "close & reopen must reset open_scroll_state and scroll same value again"
        );
    }
}
