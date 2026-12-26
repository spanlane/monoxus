//! Shared host-neutral Drawer contexts and visual state pub/sub store.

use std::{
    borrow::Borrow,
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

use dioxus::prelude::*;
use ui_sdk::{
    drawer::{
        AXIS_LOCK_BIAS, AXIS_LOCK_SLOP, DrawerBackdropAttributes, DrawerCloseAttributes,
        DrawerCloseFocusPolicy, DrawerContentAttributes, DrawerDescriptionAttributes,
        DrawerDirection, DrawerHandleAction, DrawerHandleAttributes, DrawerHandleKeyIntent,
        DrawerMode, DrawerOpenChangeReason, DrawerOpenFocusPolicy, DrawerOutletAttributes,
        DrawerOverlayAttributes, DrawerPopupAttributes, DrawerPortalAttributes,
        DrawerRelationships, DrawerReleaseDecision, DrawerRootAttributes, DrawerSnapContext,
        DrawerSnapPoint, DrawerSnapPointChangeReason, DrawerState, DrawerSwipeDirection,
        DrawerSwipeHandleAttributes, DrawerTitleAttributes, DrawerTriggerAttributes,
        DrawerVelocityTracker, DrawerViewportAttributes, FAST_SWIPE_VELOCITY, MAX_SNAP_VELOCITY,
        MIN_SWIPE_THRESHOLD, REVERSE_CANCEL_THRESHOLD, ResolvedSnapPoint, SNAP_VELOCITY_MULTIPLIER,
        SNAP_VELOCITY_THRESHOLD, SwipeOpenFrame, compute_snap_swipe_progress,
        compute_swipe_progress, compute_swipe_release_strength, get_snap_point_swipe_movement,
        should_yield_cross_axis_for_direction,
    },
    foundation::{overlay::coordinator::OverlayLayerSpec, shared::Direction},
    kernel::ChangeEvent,
};

use crate::{
    foundation::{
        overlay::{
            AnyDrawerHandle, DismissBehavior, DismissCallbacks, DismissEvent, OverlayDismissConfig,
            OverlayDismissLayerHandle, OverlayFocusScopeConfig, OverlayFocusScopeHandle,
            PresenceHandle, PressGestureState,
            grace::{GuardSlot, use_guard_slot},
            use_overlay_dismiss_layer_with_host, use_overlay_focus_scope_with_host,
            use_presence_with_keep_mounted_and_host,
        },
        state::{ControllableSignal, DataState, sync_signal},
    },
    host::{HostGuard, HostHandle},
};

/// Live visual state shared from the active top-level drawer to `DrawerIndent`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawerVisualState {
    /// Normalized swipe/snap progress (`0.0` = open / expanded .. `1.0` = dismissed).
    pub swipe_progress: f64,
    /// Height in pixels of the frontmost open drawer while progress is active (`0.0` when idle).
    pub frontmost_height: f64,
}

type VisualStateListener = Rc<RefCell<dyn FnMut(DrawerVisualState)>>;

/// Lightweight pub/sub visual state store owned by `DrawerProvider`.
///
/// Updates notify subscribed `DrawerIndent` consumers without forcing
/// full-tree re-renders of the provider or unrelated children.
#[derive(Clone, Copy)]
pub struct DrawerVisualStateStore {
    state: Signal<DrawerVisualState>,
    listeners: CopyValue<HashMap<u64, VisualStateListener>>,
    next_listener_id: CopyValue<u64>,
}

impl DrawerVisualStateStore {
    #[doc(hidden)]
    pub fn new() -> Self {
        Self {
            state: use_signal(DrawerVisualState::default),
            listeners: use_hook(|| CopyValue::new(HashMap::new())),
            next_listener_id: use_hook(|| CopyValue::new(1_u64)),
        }
    }

    /// Reads the current snapshot without subscribing the caller's reactive scope.
    pub fn get_snapshot(&self) -> DrawerVisualState {
        self.state.try_peek().map(|v| *v).unwrap_or_default()
    }

    /// Reads the current visual state reactively (intended strictly for `DrawerIndent`).
    pub fn read_reactive(&self) -> DrawerVisualState {
        *self.state.read()
    }

    /// Updates `swipe_progress` and/or `frontmost_height`, notifying subscribers only on change.
    pub fn set(&self, swipe_progress: Option<f64>, frontmost_height: Option<f64>) {
        let current = self.get_snapshot();
        let next_progress = match swipe_progress {
            Some(v) if v.is_finite() => v.clamp(0.0, 1.0),
            Some(_) => 0.0,
            None => current.swipe_progress,
        };
        let next_height = match frontmost_height {
            Some(v) if v.is_finite() && v > 0.0 => v,
            Some(_) => 0.0,
            None => current.frontmost_height,
        };
        let next = DrawerVisualState {
            swipe_progress: next_progress,
            frontmost_height: next_height,
        };
        if next.swipe_progress.to_bits() == current.swipe_progress.to_bits()
            && next.frontmost_height.to_bits() == current.frontmost_height.to_bits()
        {
            return;
        }
        let mut sig = self.state;
        sync_signal(&mut sig, next);

        let snapshot_listeners: Vec<VisualStateListener> = self
            .listeners
            .try_read()
            .map(|map| map.values().cloned().collect())
            .unwrap_or_default();
        for listener in snapshot_listeners {
            if let Ok(mut cb) = listener.try_borrow_mut() {
                cb(next);
            }
        }
    }

    /// Subscribes a listener invoked whenever visual state changes, returning a token for removal.
    pub fn subscribe(&self, listener: impl FnMut(DrawerVisualState) + 'static) -> u64 {
        let mut id_slot = self.next_listener_id;
        let id = id_slot
            .try_write()
            .map(|mut cur| {
                let assigned = *cur;
                *cur = cur.wrapping_add(1).max(1);
                assigned
            })
            .unwrap_or(0);
        let mut listeners = self.listeners;
        if let Ok(mut map) = listeners.try_write() {
            map.insert(id, Rc::new(RefCell::new(listener)));
        }
        id
    }

    /// Removes a previously subscribed listener by token.
    pub fn unsubscribe(&self, id: u64) {
        let mut listeners = self.listeners;
        if let Ok(mut map) = listeners.try_write() {
            map.remove(&id);
        }
    }
}

/// Shared context provided by `DrawerProvider` coordinating open-drawer
/// presence and [`DrawerVisualStateStore`] across sibling `DrawerIndent` / `DrawerIndentBackground`.
#[derive(Clone, Copy)]
pub struct DrawerProviderContext {
    open_drawers: CopyValue<HashSet<u64>>,
    active: Signal<bool>,
    visual_state_store: DrawerVisualStateStore,
}

impl DrawerProviderContext {
    #[doc(hidden)]
    pub fn new() -> Self {
        Self {
            open_drawers: use_hook(|| CopyValue::new(HashSet::new())),
            active: use_signal(|| false),
            visual_state_store: DrawerVisualStateStore::new(),
        }
    }

    /// Returns `true` when at least one drawer within this provider is currently open.
    pub fn is_active(&self) -> bool {
        *self.active.read()
    }

    /// Registers or unregisters `drawer_id` as open within this provider.
    pub fn set_drawer_open(&self, drawer_id: u64, open: bool) {
        let mut set_slot = self.open_drawers;
        let next_active = {
            let Ok(mut set) = set_slot.try_write() else {
                return;
            };
            let already = set.contains(&drawer_id);
            if already == open {
                return;
            }
            if open {
                set.insert(drawer_id);
            } else {
                set.remove(&drawer_id);
            }
            !set.is_empty()
        };
        let mut active_sig = self.active;
        sync_signal(&mut active_sig, next_active);
        if !next_active {
            self.visual_state_store.set(Some(0.0), Some(0.0));
        }
    }

    /// Removes `drawer_id` from the tracked open set on unmount.
    pub fn remove_drawer(&self, drawer_id: u64) {
        self.set_drawer_open(drawer_id, false);
    }

    /// Returns the shared [`DrawerVisualStateStore`].
    pub const fn visual_state_store(&self) -> DrawerVisualStateStore {
        self.visual_state_store
    }

    /// Convenience helper updating the visual state store.
    pub fn set_visual_state(&self, swipe_progress: Option<f64>, frontmost_height: Option<f64>) {
        self.visual_state_store
            .set(swipe_progress, frontmost_height);
    }
}

/// Returns the enclosing [`DrawerProviderContext`] if rendered inside a `DrawerProvider`.
pub fn try_use_drawer_provider_context() -> Option<DrawerProviderContext> {
    try_consume_context::<DrawerProviderContext>()
}

/// Context tracking nested drawer hierarchy metrics across `DrawerRoot` / `DrawerNestedRoot` trees.
///
/// Strictly scoped to `Drawer` primitives so nested `Dialog` / `AlertDialog` overlays
/// never increment `--nested-drawers` or freeze parent drawer height.
#[derive(Clone, Copy)]
pub struct DrawerNestingContext {
    pub drawer_id: u64,
    pub parent: CopyValue<Option<DrawerNestingContext>>,
    pub child_counts: Signal<HashMap<u64, usize>>,
    pub child_presence: Signal<HashMap<u64, bool>>,
    pub child_frontmost_heights: Signal<HashMap<u64, f64>>,
    pub child_swiping: Signal<HashMap<u64, bool>>,
    pub child_swipe_progress: Signal<HashMap<u64, f64>>,
}

impl DrawerNestingContext {
    /// Synchronously propagates nested swiping status and progress up the entire
    /// ancestor drawer chain in one tick so multi-level (3–4+ level) stacks update immediately.
    #[doc(hidden)]
    pub fn propagate_swiping_up(&self, child_id: u64, swiping: bool, progress: f64) {
        self.set_child_swiping(child_id, swiping);
        self.set_child_swipe_progress(child_id, if swiping { progress } else { 0.0 });
        if let Ok(parent_opt) = self.parent.try_read()
            && let Some(parent) = *parent_opt
        {
            let agg_swiping = self
                .child_swiping
                .try_peek()
                .map(|m| m.values().any(|&v| v))
                .unwrap_or(swiping);
            let agg_progress = self
                .child_swipe_progress
                .try_peek()
                .map(|m| m.values().copied().fold(0.0_f64, f64::max))
                .unwrap_or(0.0);
            parent.propagate_swiping_up(self.drawer_id, agg_swiping, agg_progress);
        }
    }

    #[doc(hidden)]
    pub fn set_child_count(&self, child_id: u64, count: Option<usize>) {
        let mut sig = self.child_counts;
        let needs_update = sig
            .try_peek()
            .is_ok_and(|map| map.get(&child_id).copied() != count);
        if needs_update && let Ok(mut map) = sig.try_write() {
            match count {
                Some(c) if c > 0 => {
                    map.insert(child_id, c);
                }
                _ => {
                    map.remove(&child_id);
                }
            }
        }
    }

    #[doc(hidden)]
    pub fn set_child_presence(&self, child_id: u64, present: bool) {
        let mut sig = self.child_presence;
        let current = sig
            .try_peek()
            .ok()
            .and_then(|map| map.get(&child_id).copied())
            .unwrap_or(false);
        if current != present && let Ok(mut map) = sig.try_write() {
            if present {
                map.insert(child_id, true);
            } else {
                map.remove(&child_id);
            }
        }
    }

    #[doc(hidden)]
    pub fn set_child_frontmost_height(&self, child_id: u64, height: Option<f64>) {
        let normalized = height.filter(|h| h.is_finite() && *h > 0.0);
        let mut sig = self.child_frontmost_heights;
        let same = sig
            .try_peek()
            .is_ok_and(|map| match (map.get(&child_id), normalized) {
                (Some(a), Some(b)) => a.to_bits() == b.to_bits(),
                (None, None) => true,
                _ => false,
            });
        if !same && let Ok(mut map) = sig.try_write() {
            match normalized {
                Some(h) => {
                    map.insert(child_id, h);
                }
                None => {
                    map.remove(&child_id);
                }
            }
        }
    }

    #[doc(hidden)]
    pub fn set_child_swiping(&self, child_id: u64, swiping: bool) {
        let mut sig = self.child_swiping;
        let current = sig
            .try_peek()
            .ok()
            .and_then(|map| map.get(&child_id).copied())
            .unwrap_or(false);
        if current != swiping && let Ok(mut map) = sig.try_write() {
            if swiping {
                map.insert(child_id, true);
            } else {
                map.remove(&child_id);
            }
        }
    }

    #[doc(hidden)]
    pub fn set_child_swipe_progress(&self, child_id: u64, progress: f64) {
        let normalized = if progress.is_finite() && progress > 0.0 {
            Some(progress.clamp(0.0, 1.0))
        } else {
            None
        };
        let mut sig = self.child_swipe_progress;
        let same = sig
            .try_peek()
            .is_ok_and(|map| match (map.get(&child_id), normalized) {
                (Some(a), Some(b)) => a.to_bits() == b.to_bits(),
                (None, None) => true,
                _ => false,
            });
        if !same && let Ok(mut map) = sig.try_write() {
            match normalized {
                Some(p) => {
                    map.insert(child_id, p);
                }
                None => {
                    map.remove(&child_id);
                }
            }
        }
    }

    #[doc(hidden)]
    pub fn is_child_swiping_reactive(&self) -> bool {
        self.child_swiping.read().values().any(|&v| v)
    }

    #[doc(hidden)]
    pub fn max_child_swipe_progress_reactive(&self) -> f64 {
        self.child_swipe_progress
            .read()
            .values()
            .copied()
            .fold(0.0_f64, f64::max)
    }

    #[doc(hidden)]
    pub fn has_child_presence_reactive(&self) -> bool {
        self.child_presence.read().values().any(|&v| v)
    }

    #[doc(hidden)]
    pub fn max_child_frontmost_height_reactive(&self) -> Option<f64> {
        self.child_frontmost_heights
            .read()
            .values()
            .copied()
            .filter(|h| h.is_finite() && *h > 0.0)
            .reduce(f64::max)
    }

    #[doc(hidden)]
    pub fn remove_child(&self, child_id: u64) {
        self.set_child_count(child_id, None);
        self.set_child_presence(child_id, false);
        self.set_child_frontmost_height(child_id, None);
        self.set_child_swiping(child_id, false);
        self.set_child_swipe_progress(child_id, 0.0);
    }
}

/// Context provided by `DrawerPortal` propagating `keep_mounted` to portal children.
#[derive(Clone, Copy)]
pub struct DrawerPortalContext {
    pub keep_mounted: Signal<bool>,
}

/// Returns the enclosing [`DrawerPortalContext`] if rendered inside a `DrawerPortal`.
pub fn try_use_drawer_portal_context() -> Option<DrawerPortalContext> {
    try_consume_context::<DrawerPortalContext>()
}

/// Context provided by `DrawerViewport` exposing gesture ownership to `DrawerPopup`.
#[derive(Clone, Copy)]
pub struct DrawerViewportContext {
    pub viewport_id: Signal<Option<String>>,
    pub swiping: Signal<bool>,
    pub swipe_dismiss: Signal<bool>,
    pub swipe_strength: Signal<Option<f64>>,
}

/// Returns the enclosing [`DrawerViewportContext`] if rendered inside a `DrawerViewport`.
pub fn try_use_drawer_viewport_context() -> Option<DrawerViewportContext> {
    try_consume_context::<DrawerViewportContext>()
}

/// Mounted element handle captured by drawer parts.
pub type DrawerMountedHandle = Rc<MountedData>;

/// Pointer movement slop (in CSS px) before a mouse/pen gesture enters the `dragging` phase.
pub const DRAWER_MOUSE_SLOP_PX: f64 = 4.0;
/// Pointer movement slop (in CSS px) before a touch gesture enters the `dragging` phase.
pub const DRAWER_TOUCH_SLOP_PX: f64 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragPhase {
    Pending,
    Dragging,
}

#[derive(Clone, Copy, Debug)]
pub struct DragSession {
    pub phase: DragPhase,
    pub pointer_id: Option<i32>,
    pub is_touch: bool,
    pub start_x: f64,
    pub start_y: f64,
    pub slop_px: f64,
    pub can_scroll_up: bool,
    pub can_scroll_down: bool,
    pub can_scroll_left: bool,
    pub can_scroll_right: bool,
    /// Un-dampened pointer travel along the dismiss axis (`> 0` toward dismissal, `< 0` toward expansion).
    pub raw_dismiss_offset: f64,
    /// Peak positive travel along the dismiss axis reached during this gesture (for reverse-cancel).
    pub peak_dismiss_offset: f64,
    pub velocity_tracker: DrawerVelocityTracker,
}

/// Outcome returned by [`DrawerRuntime::advance_drag`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawerDragMoveOutcome {
    /// No active drag session or event belongs to a different pointer ID.
    Ignored,
    /// Pointer is still within the slop threshold; drag has not started yet.
    Pending,
    /// Off-axis movement exceeded slop or a scrollable descendant had scroll headroom;
    /// pending session was aborted back to idle.
    Aborted,
    /// Movement crossed slop along the drawer axis and transitioned `pending -> dragging`.
    Started {
        offset_px: f64,
        progress: f64,
        pointer_id: Option<i32>,
    },
    /// Active drag moved to a new effective offset.
    Moved { offset_px: f64, progress: f64 },
}

/// Detailed release result returned by [`DrawerRuntime::finish_drag_with_details`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerSwipeReleaseResult {
    pub decision: DrawerReleaseDecision,
    pub release_strength: Option<f64>,
    pub dismiss_delta_px: f64,
    pub velocity_px_per_ms: f64,
    pub is_touch: bool,
}

/// State machine guarding against trailing physical release clicks immediately
/// following a `DrawerSwipeArea` gesture (`W2-GAP-1`, `FM-W2-DR-4`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwipeReleaseGuardState {
    /// Normal operation: outside presses may dismiss the drawer as configured.
    #[default]
    Idle,
    /// A `DrawerSwipeArea` gesture is actively in progress; outside-press dismissal is suppressed.
    Swiping,
    /// The swipe gesture ended (release or mid-gesture disable); waiting for a fresh
    /// `PointerDown` or virtual/keyboard click (`detail == 0 || !is_trusted`) to disarm,
    /// while ignoring the trailing physical release click (`detail != 0 && is_trusted`).
    AwaitingFreshPress,
}

/// Computed CSS/canvas projection metrics for a drawer surface, backdrop, and outlet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerVisualMetrics {
    pub snap_offset_px: f64,
    pub drag_offset_px: f64,
    pub progress: f64,
    pub swipe_progress: f64,
    pub expand: f64,
    pub dim: f64,
}

/// Narrow substrate adapter for host-specific drawer operations.
pub trait DrawerHostAdapter {
    /// Synchronous viewport extent along the drawer axis (`height` if vertical, `width` if horizontal).
    fn viewport_extent(&self, _is_vertical: bool) -> Option<f64> {
        None
    }

    /// Root font size in pixels for `rem` snap-point resolution.
    fn root_font_size(&self) -> f64 {
        16.0
    }

    /// Synchronous element extent along the drawer axis for `id`.
    fn element_extent(&self, _id: &str, _is_vertical: bool) -> Option<f64> {
        None
    }

    /// Returns `true` when the host document body currently has pointer events locked.
    fn is_body_pointer_events_locked(&self) -> bool {
        false
    }

    /// Synchronizes the DOM overlay coordinator layer spec (no-op on Canvas).
    fn sync_overlay_layer_spec(&self, _spec: OverlayLayerSpec) {}

    /// Whether `use_drawer_runtime_with_host` should register a root-level
    /// [`OverlayDismissLayerHandle`] (`true` on DOM; `false` on Canvas where
    /// `DrawerPopup` registers its own dismiss layer).
    fn register_root_dismiss_layer(&self) -> bool {
        true
    }

    /// Whether `OverlayFocusScopeHandle` performs open autofocus (`true` on DOM;
    /// `false` on Canvas where `DrawerPopup` calls `apply_open_focus_for_content`).
    fn auto_focus_on_open_in_scope(&self) -> bool {
        true
    }

    /// Whether backdrop presence is gated on `effective_mode.is_modal()` (`true` on DOM;
    /// `false` on Canvas where legacy `DrawerOverlay` compatibility renders independently).
    fn backdrop_presence_requires_modal(&self) -> bool {
        true
    }

    /// Whether presence `retain_mount` reads `drawer.presence().retain_mount()` (`true` on Canvas)
    /// vs always `true` (`false` on DOM).
    fn retain_mount_from_drawer_state(&self) -> bool {
        false
    }

    /// Subscribes to global pointer-down events for topmost press latching & swipe-release disarm (Canvas).
    fn subscribe_pointer_down(&self, _on_down: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }

    /// Returns `true` when a live canvas host bridge is attached.
    fn has_live_host_bridge(&self) -> bool {
        false
    }

    /// Returns `true` when the latest user input modality was keyboard.
    fn had_keyboard_event(&self) -> bool {
        true
    }

    /// Synchronous host hook when swipe-dismiss begins (DOM sets `data-swipe-dismiss`/`data-ending-style`).
    fn on_swipe_dismiss_begin(&self, _popup_id: &str, _backdrop_id: &str) {}

    /// Synchronous host hook when swipe-dismiss is reverted (DOM removes `data-swipe-dismiss`/`data-ending-style`).
    fn on_swipe_dismiss_revert(&self, _popup_id: &str, _backdrop_id: &str) {}
}

/// Default no-op [`DrawerHostAdapter`] for headless tests and SSR.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopDrawerHost;

impl DrawerHostAdapter for NoopDrawerHost {}

/// Shared static [`NoopDrawerHost`] instance.
pub static NOOP_DRAWER_HOST: NoopDrawerHost = NoopDrawerHost;

/// Shared reactive and non-reactive state bag for [`DrawerRuntime`].
#[derive(Clone, Copy)]
pub struct DrawerRuntimeState {
    pub trigger_handle: Signal<Option<DrawerMountedHandle>>,
    pub popup_handle: Signal<Option<DrawerMountedHandle>>,
    pub backdrop_presence: PresenceHandle,
    pub popup_presence: PresenceHandle,
    pub dismiss_layer: OverlayDismissLayerHandle,
    pub focus_scope: OverlayFocusScopeHandle,
    pub popup_keep_mounted: Signal<bool>,
    pub backdrop_keep_mounted: Signal<bool>,
    pub portal_keep_mounted: Signal<bool>,
    pub prevent_unmount_on_close: Signal<bool>,
    pub last_dismiss_was_pointer: CopyValue<bool>,
    pub backdrop_id: Signal<Option<String>>,
    pub viewport_id: Signal<Option<String>>,
    pub popup_id: Signal<Option<String>>,
    pub trigger_id: Signal<Option<String>>,
    pub open_focus_override: Signal<Option<DrawerOpenFocusPolicy>>,
    pub close_focus_override: Signal<Option<DrawerCloseFocusPolicy>>,
    pub branches: Signal<Vec<String>>,
    pub child_branch_count: CopyValue<usize>,
    pub is_nested: Signal<bool>,
    pub nested_open_count: Signal<usize>,
    pub dragging: Signal<bool>,
    pub drag_offset_px: Signal<f64>,
    pub swipe_progress: Signal<f64>,
    pub swipe_dismiss: Signal<bool>,
    pub swipe_ending_style: Signal<bool>,
    pub swipe_strength: Signal<Option<f64>>,
    pub measured_extent_px: Signal<Option<f64>>,
    pub measured_viewport_extent_px: Signal<Option<f64>>,
    pub resolved_snap_points: Signal<Vec<ResolvedSnapPoint>>,
    pub drag_session: CopyValue<Option<DragSession>>,
    pub pending_open_focus: CopyValue<bool>,
    pub opened_via_keyboard: CopyValue<Option<bool>>,
    pub press_gesture: CopyValue<PressGestureState>,
    pub pointer_down_was_topmost: CopyValue<bool>,
    pub attached_handle: CopyValue<Option<(AnyDrawerHandle, String)>>,
    pub suppress_trigger_restore: Signal<bool>,
    pub swipe_area_active: Signal<bool>,
    pub swipe_open_frame: Signal<Option<SwipeOpenFrame>>,
    pub swipe_release_guard: CopyValue<SwipeReleaseGuardState>,
    pub swipe_open_reapply: CopyValue<Option<Rc<dyn Fn()>>>,
    #[allow(clippy::type_complexity)]
    pub on_dismiss_details_request:
        CopyValue<Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>>,
    pub on_open_change_complete: CopyValue<Option<EventHandler<bool>>>,
}

/// Host-neutral drawer runtime managing presence, dismiss layering, focus scope,
/// snap-point resolution, drag/swipe physics, and attribute projection.
#[derive(Clone)]
pub struct DrawerRuntime {
    drawer: DrawerState,
    pub state: DrawerRuntimeState,
    host: HostHandle,
    adapter: &'static dyn DrawerHostAdapter,
}

/// Initializes a host-neutral [`DrawerRuntime`] over `host` and `adapter`.
pub fn use_drawer_runtime_with_host(
    mut drawer: DrawerState,
    host: HostHandle,
    adapter: &'static dyn DrawerHostAdapter,
) -> DrawerRuntime {
    let trigger_handle = use_signal(|| None::<DrawerMountedHandle>);
    let popup_handle = use_signal(|| None::<DrawerMountedHandle>);
    let popup_keep_mounted = use_signal(|| false);
    let backdrop_keep_mounted = use_signal(|| false);
    let portal_keep_mounted = use_signal(|| false);
    let prevent_unmount_on_close = use_signal(|| false);
    let last_dismiss_was_pointer = use_hook(|| CopyValue::new(false));
    let backdrop_id_sig = use_signal(|| None::<String>);
    let viewport_id_sig = use_signal(|| None::<String>);
    let popup_id_sig = use_signal(|| None::<String>);
    let trigger_id_sig = use_signal(|| None::<String>);
    let open_focus_override = use_signal(|| None::<DrawerOpenFocusPolicy>);
    let close_focus_override = use_signal(|| None::<DrawerCloseFocusPolicy>);
    let branches = use_signal(Vec::<String>::new);
    let child_branch_count = use_hook(|| CopyValue::new(0usize));
    let mut is_nested = use_signal(|| drawer.is_nested());
    sync_signal(&mut is_nested, drawer.is_nested());
    let mut nested_open_count = use_signal(|| drawer.nested_open_count());
    sync_signal(&mut nested_open_count, drawer.nested_open_count());
    let dragging = use_signal(|| false);
    let drag_offset_px = use_signal(|| 0.0_f64);
    let swipe_progress = use_signal(|| 0.0_f64);
    let swipe_dismiss = use_signal(|| false);
    let swipe_ending_style = use_signal(|| false);
    let swipe_strength = use_signal(|| None::<f64>);
    let measured_extent_px = use_signal(|| None::<f64>);
    let measured_viewport_extent_px = use_signal(|| None::<f64>);
    let mut resolved_snap_points = use_signal(Vec::<ResolvedSnapPoint>::new);
    let drag_session = use_hook(|| CopyValue::new(Option::<DragSession>::None));
    let last_open = use_hook(|| CopyValue::new(drawer.is_open()));
    let pending_open_focus = use_hook(|| CopyValue::new(drawer.is_open()));
    let opened_via_keyboard = use_hook(|| CopyValue::new(Option::<bool>::None));
    let press_gesture = use_hook(|| CopyValue::new(PressGestureState::default()));
    let pointer_down_was_topmost = use_hook(|| CopyValue::new(false));
    let pointer_down_guard: GuardSlot = use_guard_slot();
    let attached_handle = use_hook(|| CopyValue::new(Option::<(AnyDrawerHandle, String)>::None));
    let suppress_trigger_restore = use_signal(|| false);
    let swipe_area_active = use_signal(|| false);
    let swipe_open_frame = use_signal(|| Option::<SwipeOpenFrame>::None);
    let swipe_release_guard = use_hook(|| CopyValue::new(SwipeReleaseGuardState::Idle));
    let swipe_open_reapply = use_hook(|| CopyValue::new(Option::<Rc<dyn Fn()>>::None));
    let on_dismiss_details_request = use_hook(|| {
        CopyValue::new(Option::<EventHandler<(DismissEvent, ChangeEvent<bool>)>>::None)
    });
    let on_open_change_complete = use_hook(|| CopyValue::new(Option::<EventHandler<bool>>::None));

    // Resolve snap points persistently from real measured viewport & popup extents.
    let current_content_extent = *measured_extent_px.read();
    let current_viewport_extent = *measured_viewport_extent_px.read();
    if drawer.has_snap_points()
        && let Some(content) = current_content_extent
        && content.is_finite()
        && content > 0.0
    {
        let is_vertical = drawer.direction().is_vertical();
        let container = current_viewport_extent
            .filter(|v| v.is_finite() && *v > 0.0)
            .or_else(|| {
                adapter
                    .viewport_extent(is_vertical)
                    .filter(|v| v.is_finite() && *v > 0.0)
            })
            .unwrap_or(content);
        let resolved = drawer
            .resolve_snaps(
                DrawerSnapContext::new(container, content)
                    .with_root_font_size(adapter.root_font_size()),
            )
            .to_vec();
        sync_signal(&mut resolved_snap_points, resolved);
    } else if !resolved_snap_points.peek().is_empty() {
        sync_signal(&mut resolved_snap_points, Vec::new());
    }

    let is_open = drawer.is_open();
    let effective_mode = drawer.effective_mode();
    let is_modal_layer = effective_mode.is_modal();
    let traps_focus = effective_mode.traps_focus();
    let dismissible = drawer.is_dismissible();
    let disable_pointer_dismissal = drawer.is_pointer_dismissal_disabled();
    let retain_mount = if adapter.retain_mount_from_drawer_state() {
        drawer.presence().retain_mount()
    } else {
        true
    };

    let effective_backdrop_id = backdrop_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().backdrop_id().to_string());
    let effective_popup_id = popup_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().popup_id().to_string());
    let effective_trigger_id = trigger_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().trigger_id().to_string());

    let effective_keep_portal = *portal_keep_mounted.read();
    let effective_prevent_unmount = *prevent_unmount_on_close.read();
    let effective_backdrop_keep =
        *backdrop_keep_mounted.read() || effective_keep_portal || effective_prevent_unmount;
    let effective_popup_keep =
        *popup_keep_mounted.read() || effective_keep_portal || effective_prevent_unmount;

    let on_presence_complete = use_hook(move || {
        EventHandler::new(move |open: bool| {
            if let Some(cb) = on_open_change_complete.try_read().ok().and_then(|s| *s) {
                cb.call(open);
            }
        })
    });

    let backdrop_present = if adapter.backdrop_presence_requires_modal() {
        is_open && is_modal_layer
    } else {
        is_open
    };
    let backdrop_presence = use_presence_with_keep_mounted_and_host(
        host,
        backdrop_present,
        &effective_backdrop_id,
        retain_mount,
        effective_backdrop_keep,
        None,
    );
    let popup_presence = use_presence_with_keep_mounted_and_host(
        host,
        is_open,
        &effective_popup_id,
        retain_mount,
        effective_popup_keep,
        Some(on_presence_complete),
    );

    let escape_behavior = if dismissible {
        DismissBehavior::Close
    } else {
        DismissBehavior::Ignore
    };
    let pointer_dismiss_allowed = dismissible && !disable_pointer_dismissal;
    let outside_press_behavior = if pointer_dismiss_allowed {
        DismissBehavior::Close
    } else {
        DismissBehavior::Ignore
    };
    let focus_outside_behavior =
        if effective_mode == DrawerMode::NonModal && pointer_dismiss_allowed {
            DismissBehavior::Close
        } else {
            DismissBehavior::Ignore
        };

    let mut dismiss_boundaries = vec![
        effective_popup_id.clone(),
        effective_trigger_id.clone(),
        drawer.relationships().focus_guard_before_id().to_string(),
        drawer.relationships().focus_guard_after_id().to_string(),
    ];
    for branch in drawer.dismiss_layer().branches() {
        if !dismiss_boundaries.contains(branch) {
            dismiss_boundaries.push(branch.clone());
        }
    }
    for branch in branches.read().iter() {
        if !dismiss_boundaries.contains(branch) {
            dismiss_boundaries.push(branch.clone());
        }
    }

    let dismiss_config = OverlayDismissConfig::new(effective_popup_id.clone())
        .with_overlay_id(Some(effective_backdrop_id))
        .with_trigger_id(Some(effective_trigger_id.clone()))
        .with_boundaries(dismiss_boundaries)
        .with_modal(is_modal_layer)
        .with_disable_outside_pointer_events(false)
        .with_escape_behavior(escape_behavior)
        .with_pointer_down_outside_behavior(outside_press_behavior)
        .with_focus_outside_behavior(focus_outside_behavior);

    let on_dismiss_details = use_hook(move || {
        EventHandler::new(
            move |(evt, change_evt): (DismissEvent, ChangeEvent<bool>)| {
                if let Some(handler) = on_dismiss_details_request.try_read().ok().and_then(|g| *g)
                {
                    handler.call((evt, change_evt));
                }
            },
        )
    });

    let dismiss_layer = use_overlay_dismiss_layer_with_host(
        host,
        is_open && adapter.register_root_dismiss_layer(),
        dismiss_config,
        DismissCallbacks::default(),
        Some(on_dismiss_details),
    );

    if is_open && !effective_popup_id.is_empty() {
        let mut layer_spec = OverlayLayerSpec::new(effective_popup_id.clone())
            .with_modal(is_modal_layer)
            .with_escape_behavior(escape_behavior)
            .with_outside_press_behavior(outside_press_behavior);
        if !pointer_dismiss_allowed {
            layer_spec = layer_spec.with_disable_pointer_dismissal(true);
        }
        adapter.sync_overlay_layer_spec(layer_spec);
    }

    let effective_open_focus = open_focus_override
        .read()
        .clone()
        .unwrap_or_else(|| drawer.open_focus().clone());
    let (auto_focus_on_open, open_focus_target_id) = if !adapter.auto_focus_on_open_in_scope() {
        (false, None)
    } else {
        match effective_open_focus {
            DrawerOpenFocusPolicy::Popup => (true, Some(effective_popup_id.clone())),
            DrawerOpenFocusPolicy::FirstFocusable => (true, None),
            DrawerOpenFocusPolicy::Target(target) => (true, Some(target)),
            DrawerOpenFocusPolicy::Suppress => (false, None),
        }
    };

    let effective_close_focus = close_focus_override
        .read()
        .clone()
        .unwrap_or_else(|| drawer.close_focus().clone());
    let mounted_trigger_id = if adapter.auto_focus_on_open_in_scope() {
        Some(effective_trigger_id)
    } else {
        trigger_id_sig.read().clone().filter(|id| !id.is_empty())
    };
    let (restore_focus_on_close, restore_target_id, explicit_restore_target) =
        match effective_close_focus {
            DrawerCloseFocusPolicy::Trigger => {
                if *suppress_trigger_restore.read() {
                    (true, None, false)
                } else {
                    (true, mounted_trigger_id, false)
                }
            }
            DrawerCloseFocusPolicy::Target(target) => (true, Some(target), true),
            DrawerCloseFocusPolicy::None => (false, None, false),
        };

    let mut focus_cfg = OverlayFocusScopeConfig::new(effective_popup_id);
    focus_cfg.restore_target_id = restore_target_id;
    focus_cfg.explicit_restore_target = explicit_restore_target;
    focus_cfg.open_focus_target_id = open_focus_target_id;
    focus_cfg.trap_focus = traps_focus;
    focus_cfg.loop_focus = traps_focus;
    focus_cfg.auto_focus_on_open = auto_focus_on_open;
    focus_cfg.restore_focus_on_close = restore_focus_on_close;
    let focus_scope = use_overlay_focus_scope_with_host(host, is_open, focus_cfg, None, None);

    // Mark pending open focus synchronously during render on `false -> true` transitions
    // so child `DrawerContent` effects always observe `pending_open_focus == true`.
    if is_open && !last_open.try_read().map(|v| *v).unwrap_or(false) {
        let mut pf = pending_open_focus;
        let _ = pf.try_write().map(|mut w| *w = true);
        let mut pd = last_dismiss_was_pointer;
        let _ = pd.try_write().map(|mut w| *w = false);
    }

    {
        let mut last_open_eff = last_open;
        let mut pending_open_eff = pending_open_focus;
        let mut opened_via_kb_eff = opened_via_keyboard;
        let mut ptr_dismiss_eff = last_dismiss_was_pointer;
        let mut dragging_eff = dragging;
        let mut offset_eff = drag_offset_px;
        let mut progress_eff = swipe_progress;
        let mut swipe_dismiss_eff = swipe_dismiss;
        let mut swipe_ending_eff = swipe_ending_style;
        let mut swipe_strength_eff = swipe_strength;
        let mut prevent_unmount_eff = prevent_unmount_on_close;
        let mut session_eff = drag_session;
        let mut swipe_area_eff = swipe_area_active;
        let mut swipe_open_frame_eff = swipe_open_frame;
        let mut press_gesture_eff = press_gesture;
        let mut topmost_eff = pointer_down_was_topmost;
        use_effect(use_reactive((&is_open,), move |(open_now,)| {
            let prev = last_open_eff.try_read().map(|g| *g).unwrap_or(false);
            if open_now && !prev {
                let _ = pending_open_eff.try_write().map(|mut w| *w = true);
                let _ = ptr_dismiss_eff.try_write().map(|mut w| *w = false);
                let _ = press_gesture_eff
                    .try_write()
                    .map(|mut w| *w = PressGestureState::default());
                let _ = topmost_eff.try_write().map(|mut w| *w = false);
                sync_signal(&mut prevent_unmount_eff, false);
                sync_signal(&mut swipe_dismiss_eff, false);
                sync_signal(&mut swipe_ending_eff, false);
                sync_signal(&mut swipe_strength_eff, None);
                sync_signal(&mut offset_eff, 0.0);
                sync_signal(&mut progress_eff, 0.0);
            } else if !open_now && prev {
                let _ = pending_open_eff.try_write().map(|mut w| *w = false);
                let _ = opened_via_kb_eff.try_write().map(|mut w| *w = None);
                pointer_down_guard.clear();
                let _ = press_gesture_eff
                    .try_write()
                    .map(|mut w| *w = PressGestureState::default());
                let _ = topmost_eff.try_write().map(|mut w| *w = false);
                let was_pointer = ptr_dismiss_eff.try_read().map(|g| *g).unwrap_or(false);
                focus_scope.apply_close_focus(was_pointer);
                sync_signal(&mut dragging_eff, false);
                sync_signal(&mut offset_eff, 0.0);
                sync_signal(&mut progress_eff, 0.0);
                sync_signal(&mut swipe_area_eff, false);
                sync_signal(&mut swipe_open_frame_eff, None);
                if let Ok(mut slot) = session_eff.try_write() {
                    *slot = None;
                }
            }
            if prev != open_now
                && let Ok(mut w) = last_open_eff.try_write()
            {
                *w = open_now;
            }

            if open_now {
                if !pointer_down_guard.is_armed() {
                    let pg_slot = press_gesture;
                    let tm_slot = pointer_down_was_topmost;
                    let nested_sig = nested_open_count;
                    let child_cnt_slot = child_branch_count;
                    let srg_slot = swipe_release_guard;
                    if let Some(guard) = adapter.subscribe_pointer_down(Rc::new(move || {
                        let mut srg = srg_slot;
                        if let Ok(mut guard_state) = srg.try_write()
                            && *guard_state == SwipeReleaseGuardState::AwaitingFreshPress
                        {
                            *guard_state = SwipeReleaseGuardState::Idle;
                        }
                        let topmost = nested_sig.try_peek().is_ok_and(|c| *c == 0)
                            && child_cnt_slot.try_read().is_ok_and(|c| *c == 0);
                        let mut pg_slot = pg_slot;
                        if let Ok(mut pg) = pg_slot.try_write() {
                            pg.saw_press_while_open = true;
                            pg.press_started_inside = false;
                            pg.suppress_next_outside_click = false;
                            pg.handled_pointer_down_outside = false;
                        }
                        let mut tm_slot = tm_slot;
                        if let Ok(mut tm) = tm_slot.try_write() {
                            *tm = topmost;
                        }
                    })) {
                        pointer_down_guard.replace(guard);
                    }
                }
            } else {
                pointer_down_guard.clear();
            }
        }));
    }

    let state = DrawerRuntimeState {
        trigger_handle,
        popup_handle,
        backdrop_presence,
        popup_presence,
        dismiss_layer,
        focus_scope,
        popup_keep_mounted,
        backdrop_keep_mounted,
        portal_keep_mounted,
        prevent_unmount_on_close,
        last_dismiss_was_pointer,
        backdrop_id: backdrop_id_sig,
        viewport_id: viewport_id_sig,
        popup_id: popup_id_sig,
        trigger_id: trigger_id_sig,
        open_focus_override,
        close_focus_override,
        branches,
        child_branch_count,
        is_nested,
        nested_open_count,
        dragging,
        drag_offset_px,
        swipe_progress,
        swipe_dismiss,
        swipe_ending_style,
        swipe_strength,
        measured_extent_px,
        measured_viewport_extent_px,
        resolved_snap_points,
        drag_session,
        pending_open_focus,
        opened_via_keyboard,
        press_gesture,
        pointer_down_was_topmost,
        attached_handle,
        suppress_trigger_restore,
        swipe_area_active,
        swipe_open_frame,
        swipe_release_guard,
        swipe_open_reapply,
        on_dismiss_details_request,
        on_open_change_complete,
    };

    DrawerRuntime {
        drawer,
        state,
        host,
        adapter,
    }
}

impl DrawerRuntime {
    pub fn drawer(&self) -> &DrawerState {
        &self.drawer
    }

    pub const fn is_open(&self) -> bool {
        self.drawer.is_open()
    }

    pub const fn direction(&self) -> DrawerDirection {
        self.drawer.direction()
    }

    pub const fn swipe_direction(&self) -> DrawerSwipeDirection {
        self.drawer.swipe_direction()
    }

    pub const fn mode(&self) -> DrawerMode {
        self.drawer.mode()
    }

    pub const fn is_dismissible(&self) -> bool {
        self.drawer.is_dismissible()
    }

    pub const fn is_pointer_dismissal_disabled(&self) -> bool {
        self.drawer.is_pointer_dismissal_disabled()
    }

    pub fn effective_mode(&self) -> DrawerMode {
        self.drawer.effective_mode()
    }

    pub fn is_modal(&self) -> bool {
        self.drawer.is_modal()
    }

    pub fn should_trap_focus(&self) -> bool {
        self.drawer.effective_mode().traps_focus()
    }

    pub fn is_interactive(&self) -> bool {
        self.drawer.is_interactive()
    }

    pub const fn should_scale_background(&self) -> bool {
        self.drawer.should_scale_background()
    }

    pub fn has_snap_points(&self) -> bool {
        self.drawer.has_snap_points()
    }

    pub const fn snap_to_sequential_points(&self) -> bool {
        self.drawer.snap_to_sequential_points()
    }

    pub const fn active_snap_point(&self) -> Option<DrawerSnapPoint> {
        self.drawer.active_snap_point()
    }

    pub fn resolved_snap_points_reactive(&self) -> Vec<ResolvedSnapPoint> {
        let resolved = self.state.resolved_snap_points.read();
        if !resolved.is_empty() {
            resolved.clone()
        } else {
            self.drawer.resolved_snap_points().to_vec()
        }
    }

    pub fn resolved_snap_points_peek(&self) -> Vec<ResolvedSnapPoint> {
        if let Ok(resolved) = self.state.resolved_snap_points.try_peek()
            && !resolved.is_empty()
        {
            return resolved.clone();
        }
        self.drawer.resolved_snap_points().to_vec()
    }

    pub fn first_snap_point(&self) -> Option<DrawerSnapPoint> {
        if !self.drawer.has_snap_points() {
            return None;
        }
        let resolved = self.state.resolved_snap_points.try_peek().ok();
        if let Some(snaps) = resolved
            && let Some(first) = snaps.first()
        {
            return Some(first.value);
        }
        self.drawer
            .resolved_snap_points()
            .first()
            .map(|entry| entry.value)
            .or_else(|| self.drawer.effective_snap_points().first().copied())
    }

    pub fn data_state(&self) -> DataState {
        self.drawer.data_state()
    }

    pub fn relationships(&self) -> &DrawerRelationships {
        self.drawer.relationships()
    }

    pub fn root(&self) -> DrawerRootAttributes {
        self.drawer.root()
    }

    pub fn trigger(&self) -> DrawerTriggerAttributes {
        let popup_id = self.popup_element_id();
        let mut attrs = self.drawer.trigger();
        if self.drawer.is_open() {
            attrs = DrawerTriggerAttributes::new(
                attrs.id().to_string(),
                popup_id.clone(),
                Some(popup_id),
                true,
                attrs.is_disabled(),
                attrs.data_state().clone(),
                attrs.open_request(),
            );
        }
        attrs
    }

    pub fn portal(&self) -> DrawerPortalAttributes {
        self.drawer.portal()
    }

    pub fn backdrop(&self) -> DrawerBackdropAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state
            .backdrop()
            .with_starting_style(self.backdrop_data_starting_style().is_some())
            .with_ending_style(self.backdrop_data_ending_style().is_some())
            .with_swipe_dismiss(self.is_swipe_dismiss_reactive())
            .with_swipe_progress(self.swipe_progress_reactive())
            .with_swipe_strength(Some(self.swipe_strength_reactive().unwrap_or(1.0)))
    }

    pub fn overlay(&self) -> DrawerOverlayAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.overlay()
    }

    pub fn viewport(&self) -> DrawerViewportAttributes {
        self.drawer
            .viewport()
            .with_starting_style(self.popup_data_starting_style().is_some())
            .with_ending_style(self.popup_data_ending_style().is_some())
            .with_nested(self.is_nested_reactive())
            .with_modal(self.is_modal())
    }

    pub fn popup(&self) -> DrawerPopupAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() || self.swipe_open_frame_reactive().is_some() {
            let _ = state.start_drag();
        }
        state
            .popup()
            .with_starting_style(self.popup_data_starting_style().is_some())
            .with_ending_style(self.popup_data_ending_style().is_some())
            .with_swipe_dismiss(self.is_swipe_dismiss_reactive())
            .with_swipe_strength(Some(self.swipe_strength_reactive().unwrap_or(1.0)))
            .with_nested(self.is_nested_reactive())
            .with_nested_drawers(self.nested_open_count_reactive())
            .with_nested_drawer_open(self.nested_open_count_reactive() > 0)
    }

    pub fn content(&self) -> DrawerContentAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.content()
    }

    pub fn swipe_handle(&self, interactive: bool) -> DrawerSwipeHandleAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.swipe_handle(interactive)
    }

    pub fn handle(&self) -> DrawerHandleAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.handle()
    }

    pub fn title(&self) -> DrawerTitleAttributes {
        self.drawer.title()
    }

    pub fn description(&self) -> DrawerDescriptionAttributes {
        self.drawer.description()
    }

    pub fn close(&self) -> DrawerCloseAttributes {
        self.drawer.close()
    }

    pub fn outlet_attrs(&self) -> DrawerOutletAttributes {
        let mut state = self.state_with_resolved_snaps();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
            let raw_offset = self
                .state
                .drag_session
                .try_read()
                .ok()
                .and_then(|g| g.as_ref().map(|s| s.raw_dismiss_offset))
                .unwrap_or_else(|| self.drag_offset_px_reactive());
            let _ = state.update_drag(raw_offset);
        }
        state.outlet(state.relationships())
    }

    pub fn should_render_portal(&self) -> bool {
        self.should_render_backdrop() || self.should_render_popup()
    }

    pub fn should_render_backdrop(&self) -> bool {
        self.drawer.effective_mode().is_modal() && self.state.backdrop_presence.should_render()
    }

    pub fn should_render_overlay(&self) -> bool {
        self.should_render_backdrop()
    }

    pub fn should_render_popup(&self) -> bool {
        self.state.popup_presence.should_render()
    }

    pub fn should_render_content(&self) -> bool {
        self.should_render_popup()
    }

    pub fn popup_data_starting_style(&self) -> Option<&'static str> {
        self.state.popup_presence.data_starting_style()
    }

    pub fn popup_data_ending_style(&self) -> Option<&'static str> {
        self.state
            .popup_presence
            .data_ending_style()
            .or_else(|| (*self.state.swipe_ending_style.read()).then_some(""))
    }

    pub fn is_popup_ending(&self) -> bool {
        self.state.popup_presence.transition_status().is_ending()
            || *self.state.swipe_ending_style.read()
    }

    pub fn is_popup_hidden(&self) -> bool {
        self.state.popup_presence.is_hidden()
    }

    pub fn backdrop_data_starting_style(&self) -> Option<&'static str> {
        self.state.backdrop_presence.data_starting_style()
    }

    pub fn backdrop_data_ending_style(&self) -> Option<&'static str> {
        self.state
            .backdrop_presence
            .data_ending_style()
            .or_else(|| (*self.state.swipe_ending_style.read()).then_some(""))
    }

    pub fn is_backdrop_hidden(&self) -> bool {
        self.state.backdrop_presence.is_hidden()
    }

    pub fn content_data_starting_style(&self) -> Option<&'static str> {
        self.popup_data_starting_style()
    }

    pub fn content_data_ending_style(&self) -> Option<&'static str> {
        self.popup_data_ending_style()
    }

    pub fn is_content_hidden(&self) -> bool {
        self.is_popup_hidden()
    }

    pub fn overlay_data_starting_style(&self) -> Option<&'static str> {
        self.backdrop_data_starting_style()
    }

    pub fn overlay_data_ending_style(&self) -> Option<&'static str> {
        self.backdrop_data_ending_style()
    }

    pub fn is_overlay_hidden(&self) -> bool {
        self.is_backdrop_hidden()
    }

    pub fn set_popup_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.popup_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_content_keep_mounted(&self, keep_mounted: bool) {
        self.set_popup_keep_mounted(keep_mounted);
    }

    pub fn set_backdrop_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.backdrop_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_overlay_keep_mounted(&self, keep_mounted: bool) {
        self.set_backdrop_keep_mounted(keep_mounted);
    }

    pub fn set_portal_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.portal_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn prevent_unmount_on_close(&self) {
        let mut sig = self.state.prevent_unmount_on_close;
        sync_signal(&mut sig, true);
    }

    pub fn set_open_focus_override(&self, policy: Option<DrawerOpenFocusPolicy>) {
        let mut sig = self.state.open_focus_override;
        sync_signal(&mut sig, policy.clone());
        let effective = policy.unwrap_or_else(|| self.drawer.open_focus().clone());
        let popup_id = self.popup_element_id();
        match effective {
            DrawerOpenFocusPolicy::Popup => {
                self.state
                    .focus_scope
                    .set_open_focus_target_id(Some(popup_id));
            }
            DrawerOpenFocusPolicy::Target(target) => {
                self.state
                    .focus_scope
                    .set_open_focus_target_id(Some(target));
            }
            DrawerOpenFocusPolicy::FirstFocusable | DrawerOpenFocusPolicy::Suppress => {
                self.state.focus_scope.set_open_focus_target_id(None);
            }
        }
    }

    pub fn set_close_focus_override(&self, policy: Option<DrawerCloseFocusPolicy>) {
        let mut sig = self.state.close_focus_override;
        sync_signal(&mut sig, policy.clone());
        let effective = policy.unwrap_or_else(|| self.drawer.close_focus().clone());
        match effective {
            DrawerCloseFocusPolicy::Target(target) => {
                self.state
                    .focus_scope
                    .set_explicit_restore_target(Some(target));
            }
            DrawerCloseFocusPolicy::Trigger => {
                self.state.focus_scope.set_explicit_restore_target(None);
                if self
                    .state
                    .suppress_trigger_restore
                    .try_peek()
                    .map(|v| *v)
                    .unwrap_or(false)
                {
                    self.state.focus_scope.set_restore_target(None);
                } else {
                    self.state
                        .focus_scope
                        .set_restore_target(Some(self.trigger_element_id()));
                }
            }
            DrawerCloseFocusPolicy::None => {
                self.state.focus_scope.set_explicit_restore_target(None);
                self.state.focus_scope.set_restore_target(None);
            }
        }
    }

    /// Updates the focus-restoration target ID on the underlying [`OverlayFocusScopeHandle`].
    /// Passing `None` suppresses restoring focus to an unrelated trigger when opened imperatively.
    pub fn set_restore_focus_target(&self, target_id: Option<String>) {
        let has_target = target_id.as_deref().is_some_and(|id| !id.is_empty());
        let mut suppress = self.state.suppress_trigger_restore;
        sync_signal(&mut suppress, !has_target);
        self.state.focus_scope.set_restore_target(target_id);
    }

    pub fn set_attached_handle(&self, entry: Option<(AnyDrawerHandle, String)>) {
        let mut slot = self.state.attached_handle;
        if let Ok(mut w) = slot.try_write() {
            *w = entry;
        }
    }

    pub fn registered_popup_id_peek(&self) -> Option<String> {
        self.state.popup_id.try_peek().ok().and_then(|v| v.clone())
    }

    pub fn set_on_open_change_complete(&self, handler: Option<EventHandler<bool>>) {
        let mut slot = self.state.on_open_change_complete;
        let _ = slot.try_write().map(|mut w| *w = handler);
    }

    pub fn capture_trigger(&self, mounted: DrawerMountedHandle) {
        let mut trigger_handle = self.state.trigger_handle;
        trigger_handle.set(Some(mounted));
    }

    pub fn capture_popup(&self, mounted: DrawerMountedHandle) {
        let mut popup_handle = self.state.popup_handle;
        popup_handle.set(Some(mounted));
    }

    pub fn capture_content(&self, mounted: DrawerMountedHandle) {
        self.capture_popup(mounted);
    }

    pub fn trigger_handle(&self) -> Option<DrawerMountedHandle> {
        self.state.trigger_handle.cloned()
    }

    pub fn popup_handle(&self) -> Option<DrawerMountedHandle> {
        self.state.popup_handle.cloned()
    }

    pub fn content_handle(&self) -> Option<DrawerMountedHandle> {
        self.popup_handle()
    }

    pub fn set_measured_extent_px(&self, extent_px: f64) {
        if extent_px.is_finite() && extent_px > 0.0 {
            let mut sig = self.state.measured_extent_px;
            sync_signal(&mut sig, Some(extent_px));
        }
    }

    pub fn clear_measured_extent_px(&self) {
        let mut sig = self.state.measured_extent_px;
        sync_signal(&mut sig, None);
    }

    pub fn measured_extent_px(&self) -> Option<f64> {
        self.state
            .measured_extent_px
            .try_peek()
            .ok()
            .and_then(|v| *v)
    }

    pub fn measured_extent_px_reactive(&self) -> Option<f64> {
        *self.state.measured_extent_px.read()
    }

    pub fn set_measured_viewport_extent_px(&self, extent_px: f64) {
        if extent_px.is_finite() && extent_px > 0.0 {
            let mut sig = self.state.measured_viewport_extent_px;
            sync_signal(&mut sig, Some(extent_px));
        }
    }

    pub fn clear_measured_viewport_extent_px(&self) {
        let mut sig = self.state.measured_viewport_extent_px;
        sync_signal(&mut sig, None);
    }

    pub fn measured_viewport_extent_px(&self) -> Option<f64> {
        self.state
            .measured_viewport_extent_px
            .try_peek()
            .ok()
            .and_then(|v| *v)
    }

    pub fn measured_viewport_extent_px_reactive(&self) -> Option<f64> {
        *self.state.measured_viewport_extent_px.read()
    }

    pub fn register_trigger_id(&self, id: impl Into<String>) {
        let mut trigger_id = self.state.trigger_id;
        let id = id.into();
        if trigger_id.peek().as_deref() != Some(id.as_str()) {
            trigger_id.set(Some(id));
        }
    }

    pub fn trigger_element_id(&self) -> String {
        self.state
            .trigger_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.drawer.relationships().trigger_id().to_string())
    }

    pub fn register_backdrop_id(&self, id: impl Into<String>) {
        let mut backdrop_id = self.state.backdrop_id;
        let id = id.into();
        if backdrop_id.peek().as_deref() != Some(id.as_str()) {
            backdrop_id.set(Some(id));
        }
    }

    pub fn register_overlay_id(&self, id: impl Into<String>) {
        self.register_backdrop_id(id);
    }

    pub fn register_viewport_id(&self, id: impl Into<String>) {
        let mut viewport_id = self.state.viewport_id;
        let id = id.into();
        if viewport_id.peek().as_deref() != Some(id.as_str()) {
            viewport_id.set(Some(id));
        }
    }

    pub fn unregister_viewport_id(&self, id: &str) {
        let mut viewport_id = self.state.viewport_id;
        if let Ok(mut current) = viewport_id.try_write()
            && current.as_deref() == Some(id)
        {
            *current = None;
        }
    }

    pub fn register_popup_id(&self, id: impl Into<String>) {
        let mut popup_id = self.state.popup_id;
        let id = id.into();
        if popup_id.peek().as_deref() != Some(id.as_str()) {
            popup_id.set(Some(id.clone()));
        }
        if let Ok(guard) = self.state.attached_handle.try_read()
            && let Some((ref handle, ref root_id)) = *guard
        {
            handle.set_root_popup_id(root_id, Some(id.clone()));
        }
        self.state.dismiss_layer.rename(&id);
        self.state.focus_scope.rename_container_id(&id);
        let effective_open_focus = self
            .state
            .open_focus_override
            .try_peek()
            .ok()
            .and_then(|v| v.clone())
            .unwrap_or_else(|| self.drawer.open_focus().clone());
        if matches!(effective_open_focus, DrawerOpenFocusPolicy::Popup) {
            self.state.focus_scope.set_open_focus_target_id(Some(id));
        }
    }

    pub fn unregister_popup_id(&self, id: &str) {
        let mut popup_id = self.state.popup_id;
        let mut cleared = false;
        if let Ok(mut current) = popup_id.try_write()
            && current.as_deref() == Some(id)
        {
            *current = None;
            cleared = true;
        }
        if cleared
            && let Ok(guard) = self.state.attached_handle.try_read()
            && let Some((ref handle, ref root_id)) = *guard
        {
            handle.set_root_popup_id(root_id, None);
        }
    }

    pub fn register_content_id(&self, id: impl Into<String>) {
        self.register_popup_id(id);
    }

    pub fn unregister_content_id(&self, id: &str) {
        self.unregister_popup_id(id);
    }

    pub fn backdrop_element_id_reactive(&self) -> String {
        self.state
            .backdrop_id
            .read()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().backdrop_id().to_string())
    }

    pub fn backdrop_element_id(&self) -> String {
        self.state
            .backdrop_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.drawer.relationships().backdrop_id().to_string())
    }

    pub fn overlay_element_id_reactive(&self) -> String {
        self.backdrop_element_id_reactive()
    }

    pub fn viewport_element_id_reactive(&self) -> String {
        self.state
            .viewport_id
            .read()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().viewport_id().to_string())
    }

    pub fn viewport_element_id(&self) -> String {
        self.state
            .viewport_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.drawer.relationships().viewport_id().to_string())
    }

    pub fn popup_element_id(&self) -> String {
        self.state
            .popup_id
            .try_peek()
            .ok()
            .and_then(|g| g.clone())
            .unwrap_or_else(|| self.drawer.relationships().popup_id().to_string())
    }

    pub fn content_element_id(&self) -> String {
        self.popup_element_id()
    }

    pub fn register_branch(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut changed = false;
        let mut branches = self.state.branches;
        if !branches.try_peek().is_ok_and(|list| list.contains(&id))
            && let Ok(mut guard) = branches.try_write()
        {
            guard.push(id);
            changed = true;
        }
        if changed && let Ok(snapshot) = branches.try_peek() {
            self.state.dismiss_layer.update_boundaries(&snapshot);
        }
    }

    pub fn unregister_branch(&self, id: &str) {
        let mut changed = false;
        let mut branches = self.state.branches;
        if let Ok(mut guard) = branches.try_write() {
            let before = guard.len();
            guard.retain(|branch| branch != id);
            changed = guard.len() != before;
        }
        if changed && let Ok(snapshot) = branches.try_peek() {
            self.state.dismiss_layer.update_boundaries(&snapshot);
        }
    }

    pub fn branches_signal(&self) -> Signal<Vec<String>> {
        self.state.branches
    }

    pub fn set_child_branch_count(&self, count: usize) {
        let mut slot = self.state.child_branch_count;
        if let Ok(mut guard) = slot.try_write() {
            *guard = count;
        }
    }

    pub fn should_force_pointer_events_auto(&self) -> bool {
        self.adapter.is_body_pointer_events_locked()
    }

    pub fn is_nested_reactive(&self) -> bool {
        *self.state.is_nested.read()
    }

    pub fn is_nested_peek(&self) -> bool {
        self.state.is_nested.try_peek().map(|v| *v).unwrap_or(false)
    }

    pub fn nested_open_count_reactive(&self) -> usize {
        *self.state.nested_open_count.read()
    }

    pub fn nested_open_count_peek(&self) -> usize {
        self.state
            .nested_open_count
            .try_peek()
            .map(|v| *v)
            .unwrap_or_else(|_| self.drawer.nested_open_count())
    }

    pub fn nested_open_count(&self) -> usize {
        self.nested_open_count_peek()
    }

    pub fn is_topmost_drawer(&self) -> bool {
        if self.adapter.register_root_dismiss_layer() {
            self.nested_open_count_peek() == 0 && self.state.dismiss_layer.is_topmost()
        } else {
            self.nested_open_count_peek() == 0
                && self
                    .state
                    .child_branch_count
                    .try_read()
                    .map(|c| *c == 0)
                    .unwrap_or(true)
        }
    }

    pub fn has_drag_session(&self) -> bool {
        self.state
            .drag_session
            .try_read()
            .ok()
            .is_some_and(|g| g.is_some())
    }

    pub fn active_drag_pointer_id(&self) -> Option<i32> {
        self.state
            .drag_session
            .try_read()
            .ok()
            .and_then(|g| g.as_ref().and_then(|s| s.pointer_id))
    }

    pub fn is_dragging(&self) -> bool {
        self.state.dragging.try_peek().map(|v| *v).unwrap_or(false)
    }

    pub fn is_dragging_reactive(&self) -> bool {
        *self.state.dragging.read()
    }

    pub fn is_swipe_dismiss_reactive(&self) -> bool {
        *self.state.swipe_dismiss.read()
    }

    pub fn swipe_strength_reactive(&self) -> Option<f64> {
        *self.state.swipe_strength.read()
    }

    pub fn swipe_progress_reactive(&self) -> f64 {
        *self.state.swipe_progress.read()
    }

    pub fn drag_offset_px(&self) -> f64 {
        self.state
            .drag_offset_px
            .try_peek()
            .map(|v| *v)
            .unwrap_or(0.0)
    }

    pub fn drag_offset_px_reactive(&self) -> f64 {
        *self.state.drag_offset_px.read()
    }

    /// Returns the measured popup size along the active swipe axis.
    pub fn popup_axis_size_px(&self) -> f64 {
        self.popup_axis_size_px_with(self.measured_extent_px())
    }

    /// Reactive variant of [`Self::popup_axis_size_px`] subscribing to `measured_extent_px` so
    /// fixed `Pixels`/`Rem` snap offsets re-render when the popup's measured extent changes.
    pub fn popup_axis_size_px_reactive(&self) -> f64 {
        self.popup_axis_size_px_with(self.measured_extent_px_reactive())
    }

    fn popup_axis_size_px_with(&self, measured: Option<f64>) -> f64 {
        if let Some(measured) = measured
            && measured.is_finite()
            && measured > 0.0
        {
            return measured;
        }
        let pid = self.popup_element_id();
        let is_vertical = self.drawer.direction().is_vertical();
        if let Some(size) = self.adapter.element_extent(&pid, is_vertical)
            && size.is_finite()
            && size > 0.0
        {
            return size;
        }
        self.resolved_snap_points_peek()
            .last()
            .map(|entry| entry.extent)
            .unwrap_or(0.0)
    }

    /// Computes snap offset, drag offset, progress, swipe progress, expand, and dim metrics.
    pub fn visual_metrics(&self) -> DrawerVisualMetrics {
        let resolved = self.resolved_snap_points_reactive();
        let dragging = self.is_dragging_reactive();
        let drag_offset = if dragging {
            let offset = self.drag_offset_px_reactive();
            if offset.is_finite() { offset } else { 0.0 }
        } else {
            0.0
        };

        let popup_size = self.popup_axis_size_px_reactive();
        let max_extent = resolved
            .last()
            .map(|entry| entry.extent)
            .unwrap_or(popup_size);
        let min_extent = resolved
            .first()
            .map(|entry| entry.extent)
            .unwrap_or(max_extent);
        let active_extent = self
            .drawer
            .active_snap_index()
            .and_then(|idx| resolved.get(idx))
            .map(|entry| entry.extent)
            .unwrap_or(max_extent);

        let snap_offset_px = if self.drawer.has_snap_points()
            && max_extent.is_finite()
            && active_extent.is_finite()
        {
            (popup_size.max(max_extent) - active_extent).max(0.0)
        } else {
            0.0
        };

        let (progress, expand) = if !self.drawer.is_open() {
            (0.0, 0.0)
        } else if max_extent.is_finite() && max_extent > 0.0 {
            let current_extent = (active_extent - drag_offset).max(0.0);
            let progress = (current_extent / max_extent).clamp(0.0, 1.0);
            let expand = if max_extent > min_extent {
                ((current_extent - min_extent) / (max_extent - min_extent)).clamp(0.0, 1.0)
            } else {
                progress
            };
            (progress, expand)
        } else {
            (1.0, 1.0)
        };

        let swipe_progress = if !self.drawer.is_open() {
            0.0
        } else if dragging {
            self.swipe_progress_reactive()
        } else {
            compute_snap_swipe_progress(&resolved, popup_size.max(max_extent), snap_offset_px, 0.0)
                .unwrap_or(0.0)
        };

        let dim = if !self.drawer.is_open() || self.is_interactive() {
            0.0
        } else {
            progress
        };

        DrawerVisualMetrics {
            snap_offset_px,
            drag_offset_px: drag_offset,
            progress,
            swipe_progress,
            expand,
            dim,
        }
    }

    /// Returns the signed `(x_px, y_px)` swipe movement delta along the active drawer axis.
    pub fn swipe_movement_px(&self) -> (f64, f64) {
        if !self.is_dragging_reactive() {
            return (0.0, 0.0);
        }
        let offset = self.drag_offset_px_reactive();
        if !offset.is_finite() || offset == 0.0 {
            return (0.0, 0.0);
        }
        let dir = self.drawer.direction();
        if dir.is_vertical() && self.drawer.has_snap_points() {
            let base_offset = self.visual_metrics().snap_offset_px;
            let raw_dismiss = self
                .state
                .drag_session
                .try_read()
                .ok()
                .and_then(|g| g.as_ref().map(|s| s.raw_dismiss_offset))
                .unwrap_or(offset);
            let damped = get_snap_point_swipe_movement(base_offset, raw_dismiss);
            let signed = damped * dir.dismiss_sign();
            return (0.0, if signed == 0.0 { 0.0 } else { signed });
        }
        let signed = offset * dir.dismiss_sign();
        let signed = if signed == 0.0 { 0.0 } else { signed };
        if dir.is_vertical() {
            (0.0, signed)
        } else {
            (signed, 0.0)
        }
    }

    /// Returns the signed snap-point pixel offset along the active drawer axis.
    pub fn signed_snap_point_offset_px(&self) -> f64 {
        if !self.drawer.has_snap_points() {
            return 0.0;
        }
        let offset = self.visual_metrics().snap_offset_px;
        if !offset.is_finite() || offset.abs() <= 0.01 {
            0.0
        } else {
            offset * self.drawer.direction().dismiss_sign()
        }
    }

    /// Computes the combined `transform: translate3d(...)` style fragment (`snap_offset + drag_offset`)
    /// when the drawer is actively dragging or settled on a non-maximum snap point.
    pub fn content_transform_style(&self) -> Option<String> {
        let metrics = self.visual_metrics();
        let dragging = self.is_dragging_reactive();
        let total_offset = metrics.snap_offset_px + metrics.drag_offset_px;

        if !total_offset.is_finite() {
            return None;
        }
        if !dragging && metrics.snap_offset_px.abs() <= 0.01 {
            return None;
        }
        if !dragging && total_offset.abs() <= 0.01 {
            return None;
        }
        let signed = total_offset * self.drawer.direction().dismiss_sign();
        if self.drawer.direction().is_vertical() {
            Some(format!("transform: translate3d(0, {signed:.2}px, 0);"))
        } else {
            Some(format!("transform: translate3d({signed:.2}px, 0, 0);"))
        }
    }

    pub fn drag_transform_style(&self) -> Option<String> {
        self.content_transform_style()
    }

    fn snap_context(&self) -> Option<DrawerSnapContext> {
        let content_extent = self.measured_extent_px().or_else(|| {
            let size = self.popup_axis_size_px();
            (size.is_finite() && size > 0.0).then_some(size)
        })?;
        let is_vertical = self.drawer.direction().is_vertical();
        let container_extent = self
            .measured_viewport_extent_px()
            .filter(|v| v.is_finite() && *v > 0.0)
            .or_else(|| {
                self.adapter
                    .viewport_extent(is_vertical)
                    .filter(|v| v.is_finite() && *v > 0.0)
            })
            .unwrap_or(content_extent);
        Some(
            DrawerSnapContext::new(container_extent, content_extent)
                .with_root_font_size(self.adapter.root_font_size()),
        )
    }

    fn state_with_resolved_snaps(&self) -> DrawerState {
        let mut state = self.drawer.clone();
        if state.has_snap_points()
            && state.resolved_snap_points().is_empty()
            && let Some(ctx) = self.snap_context()
        {
            state.resolve_snaps(ctx);
        }
        state
    }

    fn compute_live_swipe_progress(&self, raw_dismiss_offset: f64) -> f64 {
        let popup_size = self.popup_axis_size_px();
        let resolved = self.resolved_snap_points_peek();
        if self.drawer.has_snap_points() && resolved.len() >= 2 && popup_size > 0.0 {
            let max_extent = resolved
                .last()
                .map(|entry| entry.extent)
                .unwrap_or(popup_size);
            let active_extent = self
                .drawer
                .active_snap_index()
                .and_then(|idx| resolved.get(idx))
                .map(|entry| entry.extent)
                .unwrap_or(max_extent);
            let active_offset = (popup_size.max(max_extent) - active_extent).max(0.0);
            if let Some(p) = compute_snap_swipe_progress(
                &resolved,
                popup_size.max(max_extent),
                active_offset,
                raw_dismiss_offset,
            ) {
                return p;
            }
        }
        compute_swipe_progress(raw_dismiss_offset, popup_size)
    }

    /// Begins a `pending` pointer gesture at `(client_x, client_y)`.
    ///
    /// Blocked when the drawer is closed or has an open nested drawer (`nested_open_count > 0`).
    pub fn begin_pending_drag(
        &self,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
        is_touch: bool,
    ) -> bool {
        self.begin_pending_drag_with_scroll_headroom(
            client_x, client_y, pointer_id, is_touch, false, false, false, false,
        )
    }

    /// Begins a `pending` pointer gesture with explicit scrollable-descendant headroom flags.
    #[allow(clippy::too_many_arguments)]
    pub fn begin_pending_drag_with_scroll_headroom(
        &self,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
        is_touch: bool,
        can_scroll_up: bool,
        can_scroll_down: bool,
        can_scroll_left: bool,
        can_scroll_right: bool,
    ) -> bool {
        if !self.drawer.is_open() || self.nested_open_count_peek() > 0 {
            return false;
        }
        let now_ms = self.host.clock().now_ms_f64().unwrap_or(0.0);
        let mut velocity_tracker = DrawerVelocityTracker::new();
        velocity_tracker.push(0.0, now_ms);

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| {
            *slot = Some(DragSession {
                phase: DragPhase::Pending,
                pointer_id,
                is_touch,
                start_x: client_x,
                start_y: client_y,
                slop_px: if is_touch {
                    DRAWER_TOUCH_SLOP_PX
                } else {
                    DRAWER_MOUSE_SLOP_PX
                },
                can_scroll_up,
                can_scroll_down,
                can_scroll_left,
                can_scroll_right,
                raw_dismiss_offset: 0.0,
                peak_dismiss_offset: 0.0,
                velocity_tracker,
            });
        });
        true
    }

    /// Starts an active pointer drag session immediately at `(client_x, client_y)`.
    pub fn begin_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) -> bool {
        if !self.drawer.is_open() || self.nested_open_count_peek() > 0 {
            return false;
        }
        let now_ms = self.host.clock().now_ms_f64().unwrap_or(0.0);
        let mut velocity_tracker = DrawerVelocityTracker::new();
        velocity_tracker.push(0.0, now_ms);

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| {
            *slot = Some(DragSession {
                phase: DragPhase::Dragging,
                pointer_id,
                is_touch: false,
                start_x: client_x,
                start_y: client_y,
                slop_px: DRAWER_MOUSE_SLOP_PX,
                can_scroll_up: false,
                can_scroll_down: false,
                can_scroll_left: false,
                can_scroll_right: false,
                raw_dismiss_offset: 0.0,
                peak_dismiss_offset: 0.0,
                velocity_tracker,
            });
        });
        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, true);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
        let mut progress = self.state.swipe_progress;
        sync_signal(&mut progress, 0.0);
        true
    }

    /// Advances the `pending -> dragging` state machine from pointer coordinates `(client_x, client_y)`.
    pub fn advance_drag(
        &self,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
    ) -> DrawerDragMoveOutcome {
        if self.nested_open_count_peek() > 0 {
            self.cancel_drag();
            return DrawerDragMoveOutcome::Aborted;
        }
        let Some(mut current) = self.state.drag_session.try_read().ok().and_then(|g| *g) else {
            return DrawerDragMoveOutcome::Ignored;
        };
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return DrawerDragMoveOutcome::Ignored;
        }

        let swipe_dir = self.drawer.swipe_direction();
        let dx = client_x - current.start_x;
        let dy = client_y - current.start_y;
        let (axis_delta, cross_delta) = if swipe_dir.is_vertical() {
            (dy, dx)
        } else {
            (dx, dy)
        };

        let mut just_started = false;
        if current.phase == DragPhase::Pending {
            if current.is_touch
                && should_yield_cross_axis_for_direction(
                    dx,
                    dy,
                    swipe_dir,
                    AXIS_LOCK_SLOP.min(current.slop_px),
                    AXIS_LOCK_BIAS,
                )
            {
                let mut session = self.state.drag_session;
                let _ = session.try_write().map(|mut slot| *slot = None);
                return DrawerDragMoveOutcome::Aborted;
            }
            if !current.is_touch
                && cross_delta.abs() > axis_delta.abs()
                && cross_delta.abs() >= current.slop_px
            {
                let mut session = self.state.drag_session;
                let _ = session.try_write().map(|mut slot| *slot = None);
                return DrawerDragMoveOutcome::Aborted;
            }
            if axis_delta.abs() < current.slop_px {
                return DrawerDragMoveOutcome::Pending;
            }
            if cross_delta.abs() > axis_delta.abs() {
                let mut session = self.state.drag_session;
                let _ = session.try_write().map(|mut slot| *slot = None);
                return DrawerDragMoveOutcome::Aborted;
            }
            // Refuse swipe if a scrollable descendant still has scroll headroom in the
            // drag direction (e.g., dragging down while `can_scroll_up` is true).
            let blocked_by_scroll = if swipe_dir.is_vertical() {
                (axis_delta > 0.0 && current.can_scroll_up)
                    || (axis_delta < 0.0 && current.can_scroll_down)
            } else {
                (axis_delta > 0.0 && current.can_scroll_left)
                    || (axis_delta < 0.0 && current.can_scroll_right)
            };
            if blocked_by_scroll {
                let mut session = self.state.drag_session;
                let _ = session.try_write().map(|mut slot| *slot = None);
                return DrawerDragMoveOutcome::Aborted;
            }
            current.phase = DragPhase::Dragging;
            just_started = true;
            let mut dragging = self.state.dragging;
            sync_signal(&mut dragging, true);
        }

        let raw_dismiss_offset = axis_delta * swipe_dir.dismiss_sign();
        if raw_dismiss_offset > current.peak_dismiss_offset {
            current.peak_dismiss_offset = raw_dismiss_offset;
        }

        let mut state = self.state_with_resolved_snaps();
        let _ = state.start_drag();
        let effective_offset = state.update_drag(raw_dismiss_offset);
        let progress = self.compute_live_swipe_progress(raw_dismiss_offset);

        let now_ms = self.host.clock().now_ms_f64().unwrap_or(0.0);
        current.raw_dismiss_offset = raw_dismiss_offset;
        current.velocity_tracker.push(raw_dismiss_offset, now_ms);

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = Some(current));

        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, effective_offset);
        let mut progress_sig = self.state.swipe_progress;
        sync_signal(&mut progress_sig, progress);

        if just_started {
            DrawerDragMoveOutcome::Started {
                offset_px: effective_offset,
                progress,
                pointer_id: current.pointer_id,
            }
        } else {
            DrawerDragMoveOutcome::Moved {
                offset_px: effective_offset,
                progress,
            }
        }
    }

    /// Updates the active drag session from pointer coordinates `(client_x, client_y)`.
    pub fn move_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) -> Option<f64> {
        match self.advance_drag(client_x, client_y, pointer_id) {
            DrawerDragMoveOutcome::Started { offset_px, .. }
            | DrawerDragMoveOutcome::Moved { offset_px, .. } => Some(offset_px),
            DrawerDragMoveOutcome::Ignored
            | DrawerDragMoveOutcome::Pending
            | DrawerDragMoveOutcome::Aborted => None,
        }
    }

    /// Finishes the active drag session and evaluates Base UI snap-point & swipe release physics.
    pub fn finish_drag_with_details(
        &self,
        pointer_id: Option<i32>,
    ) -> Option<DrawerSwipeReleaseResult> {
        let current = self.state.drag_session.try_read().ok().and_then(|g| *g)?;
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return None;
        }

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = None);

        if current.phase == DragPhase::Pending {
            return None;
        }

        let now_ms = self.host.clock().now_ms_f64().unwrap_or(0.0);
        let velocity = current.velocity_tracker.velocity_at(now_ms);
        let dismiss_delta = current.raw_dismiss_offset;
        let reversed = dismiss_delta > 0.0
            && (current.peak_dismiss_offset - dismiss_delta) >= REVERSE_CANCEL_THRESHOLD;
        let popup_size = self.popup_axis_size_px();
        let dismissible = self.drawer.is_dismissible();
        let fast_velocity_threshold = self
            .drawer
            .physics()
            .velocity_threshold
            .max(FAST_SWIPE_VELOCITY);

        let state = self.state_with_resolved_snaps();
        let resolved = state.resolved_snap_points().to_vec();

        let (decision, release_strength) = if !state.has_snap_points() || resolved.is_empty() {
            if dismiss_delta <= 0.0 || reversed {
                (DrawerReleaseDecision::SpringBack, None)
            } else {
                let base_threshold = (popup_size * 0.5).max(MIN_SWIPE_THRESHOLD);
                let wants_dismiss =
                    velocity >= fast_velocity_threshold || dismiss_delta > base_threshold;
                if wants_dismiss {
                    if dismissible {
                        let remaining = (popup_size - dismiss_delta).max(0.0);
                        let strength = compute_swipe_release_strength(remaining, velocity);
                        (DrawerReleaseDecision::Dismiss, Some(strength))
                    } else {
                        (DrawerReleaseDecision::AttemptDismiss, None)
                    }
                } else {
                    (DrawerReleaseDecision::SpringBack, None)
                }
            }
        } else {
            let max_extent = resolved
                .last()
                .map(|entry| entry.extent)
                .unwrap_or(popup_size);
            let popup_height = popup_size.max(max_extent);
            let active_extent = state
                .active_snap_index()
                .and_then(|idx| resolved.get(idx))
                .map(|entry| entry.extent)
                .unwrap_or(max_extent);
            let current_offset = (popup_height - active_extent).max(0.0);
            let drag_target_offset = (current_offset + dismiss_delta).clamp(0.0, popup_height);

            let mut ordered: Vec<(usize, f64, DrawerSnapPoint)> = resolved
                .iter()
                .enumerate()
                .map(|(idx, sp)| (idx, (popup_height - sp.extent).max(0.0), sp.value))
                .collect();
            ordered.sort_by(|a, b| a.1.total_cmp(&b.1));

            let closest_ordered = |target: f64| -> usize {
                let mut best = 0;
                let mut best_dist = (ordered[0].1 - target).abs();
                for (i, entry) in ordered.iter().enumerate().skip(1) {
                    let dist = (entry.1 - target).abs();
                    if dist < best_dist {
                        best = i;
                        best_dist = dist;
                    }
                }
                best
            };

            let velocity_offset = if velocity.abs() >= SNAP_VELOCITY_THRESHOLD {
                velocity.clamp(-MAX_SNAP_VELOCITY, MAX_SNAP_VELOCITY) * SNAP_VELOCITY_MULTIPLIER
            } else {
                0.0
            };

            if state.snap_to_sequential_points() {
                let current_idx = closest_ordered(current_offset);
                let mut target_idx = closest_ordered(drag_target_offset);
                let mut effective_offset = drag_target_offset;
                let drag_sign = dismiss_delta.signum();
                let vel_sign = velocity.signum();
                let should_advance = dismiss_delta != 0.0
                    && velocity != 0.0
                    && drag_sign == vel_sign
                    && velocity.abs() >= SNAP_VELOCITY_THRESHOLD;

                let mut force_dismiss = false;
                if should_advance {
                    if drag_sign > 0.0 {
                        if current_idx + 1 < ordered.len() {
                            let adj = current_idx + 1;
                            if drag_target_offset < ordered[adj].1 {
                                target_idx = adj;
                                effective_offset = ordered[adj].1;
                            }
                        } else if !reversed {
                            force_dismiss = true;
                        }
                    } else if drag_sign < 0.0 && current_idx > 0 {
                        let adj = current_idx - 1;
                        if drag_target_offset > ordered[adj].1 {
                            target_idx = adj;
                            effective_offset = ordered[adj].1;
                        }
                    }
                }

                let close_dist = (effective_offset - popup_height).abs();
                let snap_dist = (effective_offset - ordered[target_idx].1).abs();
                let wants_dismiss = !reversed && (force_dismiss || close_dist < snap_dist);

                if wants_dismiss {
                    if dismissible {
                        let remaining = (popup_height - (current_offset + dismiss_delta)).max(0.0);
                        let strength = compute_swipe_release_strength(remaining, velocity);
                        (DrawerReleaseDecision::Dismiss, Some(strength))
                    } else {
                        (DrawerReleaseDecision::AttemptDismiss, None)
                    }
                } else {
                    let (orig_idx, _, point) = ordered[target_idx];
                    (
                        DrawerReleaseDecision::SnapTo {
                            index: orig_idx,
                            point,
                        },
                        None,
                    )
                }
            } else {
                let target_offset = (drag_target_offset + velocity_offset).clamp(0.0, popup_height);
                let closest_idx = closest_ordered(target_offset);
                let close_dist = (target_offset - popup_height).abs();
                let snap_dist = (target_offset - ordered[closest_idx].1).abs();
                let wants_dismiss = !reversed
                    && ((velocity >= fast_velocity_threshold && dismiss_delta > 0.0)
                        || close_dist < snap_dist);
                if wants_dismiss {
                    if dismissible {
                        let remaining = (popup_height - (current_offset + dismiss_delta)).max(0.0);
                        let strength = compute_swipe_release_strength(remaining, velocity);
                        (DrawerReleaseDecision::Dismiss, Some(strength))
                    } else {
                        (DrawerReleaseDecision::AttemptDismiss, None)
                    }
                } else {
                    let (orig_idx, _, point) = ordered[closest_idx];
                    (
                        DrawerReleaseDecision::SnapTo {
                            index: orig_idx,
                            point,
                        },
                        None,
                    )
                }
            }
        };

        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, false);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
        let mut progress = self.state.swipe_progress;
        sync_signal(&mut progress, 0.0);

        Some(DrawerSwipeReleaseResult {
            decision,
            release_strength,
            dismiss_delta_px: dismiss_delta,
            velocity_px_per_ms: velocity,
            is_touch: current.is_touch,
        })
    }

    /// Finishes the active drag session and returns only its [`DrawerReleaseDecision`].
    pub fn finish_drag(&self, pointer_id: Option<i32>) -> Option<DrawerReleaseDecision> {
        self.finish_drag_with_details(pointer_id)
            .map(|res| res.decision)
    }

    /// Synchronously marks the drawer as swipe-dismissing and applies `data-ending-style=""`
    /// and `data-swipe-dismiss=""` before `on_open_change(false)` commits.
    pub fn begin_swipe_dismiss(&self, strength: Option<f64>) {
        let clamped = strength.map(|s| if s.is_finite() { s.clamp(0.1, 1.0) } else { 1.0 });
        let mut dismiss_sig = self.state.swipe_dismiss;
        sync_signal(&mut dismiss_sig, true);
        let mut ending_sig = self.state.swipe_ending_style;
        sync_signal(&mut ending_sig, true);
        let mut strength_sig = self.state.swipe_strength;
        sync_signal(&mut strength_sig, clamped);

        self.adapter
            .on_swipe_dismiss_begin(&self.popup_element_id(), &self.backdrop_element_id());
    }

    /// Reverts swipe-dismiss visual state after a canceled or controlled-rejected dismissal.
    pub fn revert_swipe_dismiss(&self) {
        self.cancel_drag();
        self.clear_swipe_release();
        self.adapter
            .on_swipe_dismiss_revert(&self.popup_element_id(), &self.backdrop_element_id());
    }

    /// Clears swipe-release flags (`data-swipe-dismiss`, synchronous `data-ending-style`, strength).
    pub fn clear_swipe_release(&self) {
        let mut dismiss_sig = self.state.swipe_dismiss;
        sync_signal(&mut dismiss_sig, false);
        let mut ending_sig = self.state.swipe_ending_style;
        sync_signal(&mut ending_sig, false);
        let mut strength_sig = self.state.swipe_strength;
        sync_signal(&mut strength_sig, None);
    }

    /// Cancels an active or pending drag without changing open state or snap point.
    pub fn cancel_drag(&self) {
        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = None);
        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, false);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
        let mut progress = self.state.swipe_progress;
        sync_signal(&mut progress, 0.0);
    }

    /// Cancels an active or pending drag only if `pointer_id` matches the active session.
    pub fn cancel_drag_for_pointer(&self, pointer_id: Option<i32>) -> bool {
        let Some(current) = self.state.drag_session.try_read().ok().and_then(|g| *g) else {
            return false;
        };
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return false;
        }
        self.cancel_drag();
        true
    }

    /// Computes the next snap point for a handle action (click or keyboard).
    pub fn step_handle_action(
        &self,
        action: DrawerHandleAction,
        reason: DrawerSnapPointChangeReason,
    ) -> Option<DrawerSnapPoint> {
        let mut state = self.state_with_resolved_snaps();
        state.step_handle(action, reason)
    }

    /// Computes the next snap point for a keyboard intent on the drawer handle.
    pub fn step_handle_key(&self, intent: DrawerHandleKeyIntent) -> Option<DrawerSnapPoint> {
        let mut state = self.state_with_resolved_snaps();
        state.handle_key(intent)
    }

    pub fn set_dismiss_details_callback(
        &self,
        callback: Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>,
    ) {
        let mut cb_slot = self.state.on_dismiss_details_request;
        if let Ok(mut w) = cb_slot.try_write() {
            *w = callback;
        }
    }

    pub fn mark_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        if let Ok(mut w) = ptr.try_write() {
            *w = true;
        }
    }

    pub fn clear_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        if let Ok(mut w) = ptr.try_write() {
            *w = false;
        }
    }

    pub fn mark_opened_via_keyboard(&self) {
        let mut kb = self.state.opened_via_keyboard;
        let _ = kb.try_write().map(|mut w| *w = Some(true));
    }

    pub fn mark_opened_via_pointer(&self) {
        let mut kb = self.state.opened_via_keyboard;
        let _ = kb.try_write().map(|mut w| *w = Some(false));
    }

    pub fn opened_via_keyboard(&self) -> bool {
        self.state
            .opened_via_keyboard
            .try_read()
            .ok()
            .and_then(|v| *v)
            .unwrap_or_else(|| self.adapter.had_keyboard_event())
    }

    pub fn mark_press_started_inside(&self) {
        let mut pg = self.state.press_gesture;
        if let Ok(mut guard) = pg.try_write() {
            guard.saw_press_while_open = true;
            guard.press_started_inside = true;
        }
    }

    pub fn on_overlay_pointer_down(&self) {
        let saw_press = self
            .state
            .press_gesture
            .try_read()
            .map(|g| g.saw_press_while_open)
            .unwrap_or(false);
        if !saw_press {
            let topmost = self.is_topmost_drawer();
            let mut pg = self.state.press_gesture;
            let _ = pg.try_write().map(|mut w| {
                w.saw_press_while_open = true;
                w.press_started_inside = false;
                w.suppress_next_outside_click = false;
                w.handled_pointer_down_outside = false;
            });
            let mut tm = self.state.pointer_down_was_topmost;
            let _ = tm.try_write().map(|mut w| *w = topmost);
        }

        let was_topmost = self
            .state
            .pointer_down_was_topmost
            .try_read()
            .map(|v| *v)
            .unwrap_or(false);
        if was_topmost && self.is_modal() && self.is_dismissible() {
            self.mark_pointer_dismiss();
        }
    }

    pub fn can_handle_overlay_click(&self) -> bool {
        if !self.is_topmost_drawer() || !self.is_modal() {
            return false;
        }
        let pg = self
            .state
            .press_gesture
            .try_read()
            .map(|g| *g)
            .unwrap_or_default();
        let was_topmost = self
            .state
            .pointer_down_was_topmost
            .try_read()
            .map(|v| *v)
            .unwrap_or(false);
        if pg.saw_press_while_open {
            return was_topmost && !pg.press_started_inside;
        }
        // No pointerdown observed while open: deny on live canvas (prevents trailing pre-open
        // clicks), allow direct synthetic onclick in standalone VirtualDom unit tests.
        !self.adapter.has_live_host_bridge()
    }

    pub fn mark_trigger_open(&self) {
        self.state.focus_scope.mark_trigger_open();
    }

    pub fn is_swipe_area_active(&self) -> bool {
        self.state
            .swipe_area_active
            .try_peek()
            .map(|v| *v)
            .unwrap_or(false)
    }

    pub fn is_swipe_area_active_reactive(&self) -> bool {
        *self.state.swipe_area_active.read()
    }

    pub fn set_swipe_area_active(&self, active: bool) {
        let mut sig = self.state.swipe_area_active;
        sync_signal(&mut sig, active);
    }

    pub fn swipe_open_frame_reactive(&self) -> Option<SwipeOpenFrame> {
        *self.state.swipe_open_frame.read()
    }

    pub fn set_swipe_open_frame(&self, frame: Option<SwipeOpenFrame>) {
        let mut sig = self.state.swipe_open_frame;
        sync_signal(&mut sig, frame);
    }

    pub fn swipe_release_guard_state(&self) -> SwipeReleaseGuardState {
        self.state
            .swipe_release_guard
            .try_read()
            .map(|g| *g)
            .unwrap_or(SwipeReleaseGuardState::Idle)
    }

    pub fn begin_swipe_release_guard(&self) {
        let mut slot = self.state.swipe_release_guard;
        if let Ok(mut w) = slot.try_write() {
            *w = SwipeReleaseGuardState::Swiping;
        }
    }

    pub fn arm_swipe_release_guard(&self) {
        let mut slot = self.state.swipe_release_guard;
        if let Ok(mut w) = slot.try_write() {
            *w = SwipeReleaseGuardState::AwaitingFreshPress;
        }
    }

    pub fn disarm_swipe_release_guard(&self) {
        let mut slot = self.state.swipe_release_guard;
        if let Ok(mut w) = slot.try_write() {
            *w = SwipeReleaseGuardState::Idle;
        }
    }

    pub fn is_outside_press_suppressed(&self) -> bool {
        self.swipe_release_guard_state() != SwipeReleaseGuardState::Idle
    }

    pub fn set_swipe_open_reapply(&self, callback: Option<Rc<dyn Fn()>>) {
        let mut slot = self.state.swipe_open_reapply;
        if let Ok(mut w) = slot.try_write() {
            *w = callback;
        }
    }

    pub fn trigger_swipe_open_reapply(&self) {
        if !self.is_swipe_area_active() {
            return;
        }
        let cb = self
            .state
            .swipe_open_reapply
            .try_read()
            .ok()
            .and_then(|g| g.clone());
        if let Some(cb) = cb {
            cb();
        }
    }

    pub fn can_dismiss_with(&self, reason: DrawerOpenChangeReason) -> bool {
        if matches!(reason, DrawerOpenChangeReason::OutsidePress)
            && self.is_outside_press_suppressed()
        {
            return false;
        }
        let mut state = self.drawer.clone();
        state.set_open(false, reason)
    }
}

/// Shared context exposed by `DrawerRoot` and `DrawerNestedRoot`, generic over host runtime `R`.
pub struct DrawerContext<R: 'static = DrawerRuntime> {
    pub drawer_id: u64,
    pub runtime: Signal<R>,
    pub open: Signal<bool>,
    pub open_ctl: ControllableSignal<bool>,
    pub direction: Signal<DrawerDirection>,
    pub swipe_direction: Signal<DrawerSwipeDirection>,
    pub dir: Signal<Direction>,
    pub active_snap_point: Signal<Option<DrawerSnapPoint>>,
    pub snap_ctl: ControllableSignal<Option<DrawerSnapPoint>>,
    pub dismissible: Signal<bool>,
    pub disable_pointer_dismissal: Signal<bool>,
    pub modal: Signal<DrawerMode>,
    pub should_scale_background: Signal<bool>,
    pub snap_to_sequential_points: Signal<bool>,
    pub trigger_id: Signal<Option<String>>,
    pub title_id: Signal<Option<String>>,
    pub description_id: Signal<Option<String>>,
    pub on_dismiss_attempt: CopyValue<Option<EventHandler<()>>>,
    pub popup_height: Signal<f64>,
    pub frontmost_height: Signal<f64>,
    pub has_nested_drawer: Signal<bool>,
    pub nested_swiping: Signal<bool>,
    pub nested_swipe_progress: Signal<f64>,
    pub own_nesting: DrawerNestingContext,
    pub parent_nesting: Option<DrawerNestingContext>,
    pub provider: Option<DrawerProviderContext>,
    pub handle: Signal<Option<AnyDrawerHandle>>,
}

impl<R: 'static> Clone for DrawerContext<R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: 'static> Copy for DrawerContext<R> {}

impl<R: Borrow<DrawerRuntime> + 'static> DrawerContext<R> {
    pub fn direction(&self) -> DrawerDirection {
        *self.direction.read()
    }

    pub fn swipe_direction(&self) -> DrawerSwipeDirection {
        *self.swipe_direction.read()
    }

    pub fn dir(&self) -> Direction {
        *self.dir.read()
    }

    pub fn is_open(&self) -> bool {
        *self.open.read()
    }

    pub fn active_snap_point(&self) -> Option<DrawerSnapPoint> {
        *self.active_snap_point.read()
    }

    pub fn is_dismissible(&self) -> bool {
        *self.dismissible.read()
    }

    pub fn is_pointer_dismissal_disabled(&self) -> bool {
        *self.disable_pointer_dismissal.read()
    }

    pub fn mode(&self) -> DrawerMode {
        *self.modal.read()
    }

    pub fn is_modal(&self) -> bool {
        self.mode().is_modal()
    }

    pub fn should_scale_background(&self) -> bool {
        *self.should_scale_background.read()
    }

    pub fn is_dragging(&self) -> bool {
        let guard = self.runtime.read();
        let rt: &DrawerRuntime = (*guard).borrow();
        rt.is_dragging_reactive()
    }

    pub fn is_swiping(&self) -> bool {
        self.is_dragging()
    }

    pub fn drag_offset_px(&self) -> f64 {
        let guard = self.runtime.read();
        let rt: &DrawerRuntime = (*guard).borrow();
        rt.drag_offset_px_reactive()
    }

    /// Requests retaining the mount across the current close cycle until reopened.
    pub fn prevent_unmount_on_close(&self) {
        if let Ok(guard) = self.runtime.try_peek() {
            let rt: &DrawerRuntime = (*guard).borrow();
            rt.prevent_unmount_on_close();
        }
    }
}

/// Returns the enclosing [`DrawerContext`], panicking if called outside a `DrawerRoot`.
pub fn use_drawer_context<R: 'static>() -> DrawerContext<R> {
    use_context::<DrawerContext<R>>()
}

/// Returns the enclosing [`DrawerContext`] if rendered inside a `DrawerRoot`.
pub fn try_use_drawer_context<R: 'static>() -> Option<DrawerContext<R>> {
    try_consume_context::<DrawerContext<R>>()
}

/// Context exposed by `DrawerVirtualKeyboardProvider`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawerVirtualKeyboardContext {
    pub enabled: bool,
}

/// Returns the enclosing [`DrawerVirtualKeyboardContext`] if rendered inside a
/// `DrawerVirtualKeyboardProvider`.
pub fn try_use_drawer_virtual_keyboard_context() -> Option<DrawerVirtualKeyboardContext> {
    try_consume_context::<DrawerVirtualKeyboardContext>()
}

/// Reads the typed payload from the enclosing `DrawerRoot`'s attached handle for `DrawerContext<R>`,
/// subscribing reactively to payload and handle updates.
pub fn use_drawer_payload_for<P: Clone + 'static, R: 'static>() -> Option<P> {
    let ctx = try_consume_context::<DrawerContext<R>>()?;
    let handle = ctx.handle.read().clone()?;
    handle
        .raw_payload()
        .and_then(|payload| payload.downcast_cloned::<P>())
}

/// Reads the typed payload from the enclosing default `DrawerContext<DrawerRuntime>`'s attached
/// handle, subscribing reactively to payload and handle updates.
pub fn use_drawer_payload<P: Clone + 'static>() -> Option<P> {
    use_drawer_payload_for::<P, DrawerRuntime>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::core::NoOpMutations;
    use std::cell::Cell;

    #[test]
    fn drawer_provider_and_nesting_contexts_propagate_state() {
        let observed = Rc::new(Cell::new(0usize));
        let observed_in_app = Rc::clone(&observed);

        let mut vdom = VirtualDom::new_with_props(
            move |obs: Rc<Cell<usize>>| {
                let provider = DrawerProviderContext::new();
                let store = provider.visual_state_store();
                let obs_sub = Rc::clone(&obs);
                let token = store.subscribe(move |state| {
                    if (state.swipe_progress - 0.5).abs() < 1e-6 {
                        obs_sub.set(obs_sub.get() + 1);
                    }
                });
                provider.set_drawer_open(1, true);
                assert!(provider.is_active());
                provider.set_visual_state(Some(0.5), Some(320.0));
                assert_eq!(store.get_snapshot().frontmost_height, 320.0);
                store.unsubscribe(token);
                provider.remove_drawer(1);
                assert!(!provider.is_active());
                assert_eq!(store.get_snapshot().swipe_progress, 0.0);

                let root_nesting = DrawerNestingContext {
                    drawer_id: 10,
                    parent: use_hook(|| CopyValue::new(None)),
                    child_counts: use_signal(HashMap::new),
                    child_presence: use_signal(HashMap::new),
                    child_frontmost_heights: use_signal(HashMap::new),
                    child_swiping: use_signal(HashMap::new),
                    child_swipe_progress: use_signal(HashMap::new),
                };
                let child_nesting = DrawerNestingContext {
                    drawer_id: 20,
                    parent: use_hook(|| CopyValue::new(Some(root_nesting))),
                    child_counts: use_signal(HashMap::new),
                    child_presence: use_signal(HashMap::new),
                    child_frontmost_heights: use_signal(HashMap::new),
                    child_swiping: use_signal(HashMap::new),
                    child_swipe_progress: use_signal(HashMap::new),
                };
                child_nesting.propagate_swiping_up(30, true, 0.65);
                assert!(root_nesting.is_child_swiping_reactive());
                assert!((root_nesting.max_child_swipe_progress_reactive() - 0.65).abs() < 1e-6);
                root_nesting.set_child_presence(20, true);
                root_nesting.set_child_frontmost_height(20, Some(280.0));
                assert!(root_nesting.has_child_presence_reactive());
                assert_eq!(root_nesting.max_child_frontmost_height_reactive(), Some(280.0));
                root_nesting.remove_child(20);
                assert!(!root_nesting.has_child_presence_reactive());
                assert!(!root_nesting.is_child_swiping_reactive());
                rsx! {}
            },
            observed_in_app,
        );
        vdom.rebuild(&mut NoOpMutations);
        assert_eq!(observed.get(), 1);
    }
}
