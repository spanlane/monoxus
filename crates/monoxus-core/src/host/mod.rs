//! Orthogonal host capability traits, RAII timer guard, and dual-lane-safe
//! [`HostHandle`] / [`MonoxusHostContext`] plumbing.

use std::any::Any;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::{try_consume_context, use_context_provider};
use ui_sdk::foundation::overlay::{
    dismiss::DismissBehavior,
    floating::{FloatingPlacement, FloatingPositionMethod, Size as FloatingSize},
    focus::CloseFocusLocation,
    grace::{Point2D, Rect2D},
    presence::PresenceCloseCycleId,
};
pub use ui_sdk::foundation::shared::ElementScrollMetrics;

use crate::foundation::compose::MountedHandle;
use crate::foundation::overlay::floating::FloatingMonitorSpec;

mod smooth_scroll;
pub use self::smooth_scroll::{
    SMOOTH_SCROLL_DURATION_MS, SMOOTH_SCROLL_SNAP_THRESHOLD_PX, SmoothScrollController,
    cubic_ease_out,
};

#[cfg(test)]
mod tests;

/// Host-neutral viewport scroll geometry snapshot, aliasing
/// [`ui_sdk::foundation::shared::ElementScrollMetrics`].
pub type ScrollMetrics = ElementScrollMetrics;

/// Lane ID reserved for [`NOOP_HOST`] (headless tests and fallback contexts).
pub const NOOP_LANE_ID: u64 = 0;

static NEXT_HOST_LANE_ID: AtomicU64 = AtomicU64::new(1024);

/// Allocates a globally unique lane identifier for custom or test [`HostHandle`] instances.
pub fn next_host_lane_id() -> u64 {
    NEXT_HOST_LANE_ID.fetch_add(1, Ordering::Relaxed)
}

/// Originating modality of a programmatic focus request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusOrigin {
    Keyboard,
    Programmatic,
}

/// Focus request payload propagating both modality (`origin`) and scroll suppression
/// (`prevent_scroll`) across host lanes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FocusRequest {
    pub origin: FocusOrigin,
    pub prevent_scroll: bool,
}

impl FocusRequest {
    pub const fn keyboard() -> Self {
        Self {
            origin: FocusOrigin::Keyboard,
            prevent_scroll: false,
        }
    }

    pub const fn programmatic() -> Self {
        Self {
            origin: FocusOrigin::Programmatic,
            prevent_scroll: false,
        }
    }

    pub const fn with_prevent_scroll(mut self, prevent_scroll: bool) -> Self {
        self.prevent_scroll = prevent_scroll;
        self
    }
}

/// Focus request payload for overlay focus operations, extending [`FocusRequest`] with an
/// optional host-level `focus_visible` hint without altering [`FocusRequest`] struct literals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OverlayFocusRequest {
    pub request: FocusRequest,
    pub focus_visible: Option<bool>,
}

impl OverlayFocusRequest {
    pub const fn new(request: FocusRequest) -> Self {
        Self {
            request,
            focus_visible: None,
        }
    }

    pub const fn with_focus_visible(mut self, focus_visible: Option<bool>) -> Self {
        self.focus_visible = focus_visible;
        self
    }
}

/// Opaque RAII handle cancelling the underlying host timer, listener, or registration on `Drop`.
pub struct HostGuard(#[allow(dead_code)] Box<dyn Any>);

impl HostGuard {
    pub fn new<T: 'static>(guard: T) -> Self {
        Self(Box::new(guard))
    }
}

impl fmt::Debug for HostGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostGuard(..)")
    }
}

/// Backward-compatible alias for [`HostGuard`].
pub type HostTimerGuard = HostGuard;

/// Orthogonal focus capability implemented by each host lane.
pub trait FocusHost {
    fn focus_by_id(&self, id: &str, request: FocusRequest);

    /// Removes focus from the element identified by `id` if it is currently focused.
    fn blur_by_id(&self, _id: &str) {}

    fn query_descendant_order(
        &self,
        root_id: &str,
        candidate_ids: &[&str],
    ) -> Option<Vec<String>>;

    fn is_focus_within(&self, id: &str) -> bool;
}

/// Orthogonal clock and timer capability implemented by each host lane.
pub trait ClockHost {
    fn now_ms(&self) -> Option<u64>;

    fn now_ms_f64(&self) -> Option<f64> {
        self.now_ms().map(|ms| ms as f64)
    }

    fn local_today_ymd(&self) -> (i32, u8, u8);

    fn set_timeout(
        &self,
        delay_ms: u64,
        on_fire: Rc<dyn Fn()>,
    ) -> Option<HostGuard>;

    fn schedule_next_frame(&self, on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        self.set_timeout(16, on_fire)
    }
}

/// Orthogonal polite live-region announcement capability implemented by each host lane.
pub trait AnnounceHost {
    fn announce_polite(&self, text: &str);
}

/// Orthogonal scroll measurement, box padding/gap, imperative scroll, and reduced-motion capability.
pub trait ScrollHost {
    /// Reads synchronous scroll offset, scroll dimensions, and client viewport size for `id`.
    fn viewport_scroll_metrics(&self, _id: &str) -> Option<ScrollMetrics> {
        None
    }

    /// Reads resolved `(padding_top, padding_bottom, row_gap)` in logical pixels for `id`.
    fn node_box_padding_and_gap(&self, _id: &str) -> Option<(f32, f32, f32)> {
        None
    }

    /// Scrolls `id` to logical offset `(x, y)`. When `smooth` is `true`, hosts animate unless
    /// [`Self::prefers_reduced_motion`] is active; returns `true` when `id` was found.
    fn scroll_to(&self, _id: &str, _x: f32, _y: f32, _smooth: bool) -> bool {
        false
    }

    /// Returns `true` when the user or host platform prefers reduced motion.
    fn prefers_reduced_motion(&self) -> bool {
        false
    }
}

/// Host-neutral pointer device modality reported by [`OverlayPointerHost`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OverlayPointerKind {
    Mouse,
    Pen,
    Touch,
    Unknown,
}

/// Orthogonal overlay pointer stream and bounding-box geometry capability.
pub trait OverlayPointerHost {
    fn subscribe_pointer_move(
        &self,
        on_move: Rc<dyn Fn(Point2D, OverlayPointerKind)>,
    ) -> Option<HostGuard>;

    fn element_rect(&self, id: &str) -> Option<Rect2D>;
}

/// Opaque host-owned focusable node handle (e.g. DOM element or retained widget ID) stored inside
/// [`HostFocusTarget::Opaque`].
pub trait HostFocusNode: Any + fmt::Debug {
    fn as_any(&self) -> &dyn Any;

    fn eq_node(&self, other: &dyn HostFocusNode) -> bool;
}

/// Host-neutral focus restoration target passed into `ui_sdk`'s `FocusReturnCandidates`.
#[derive(Clone, Debug)]
pub enum HostFocusTarget {
    Id(String),
    Opaque {
        node: Rc<dyn HostFocusNode>,
        dom_id: Option<String>,
    },
}

impl HostFocusTarget {
    /// Returns the non-empty DOM/element ID associated with this focus target, if any.
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Id(id) => (!id.is_empty()).then_some(id.as_str()),
            Self::Opaque { dom_id, .. } => dom_id.as_deref().filter(|id| !id.is_empty()),
        }
    }
}

impl PartialEq for HostFocusTarget {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Id(a), Self::Id(b)) => a == b,
            (
                Self::Opaque {
                    node: a,
                    dom_id: a_id,
                },
                Self::Opaque {
                    node: b,
                    dom_id: b_id,
                },
            ) => {
                if let (Some(ai), Some(bi)) = (
                    a_id.as_deref().filter(|s| !s.is_empty()),
                    b_id.as_deref().filter(|s| !s.is_empty()),
                ) && ai == bi
                {
                    return true;
                }
                a.eq_node(b.as_ref())
            }
            (Self::Id(id), Self::Opaque { dom_id, .. })
            | (Self::Opaque { dom_id, .. }, Self::Id(id)) => {
                !id.is_empty() && dom_id.as_deref() == Some(id.as_str())
            }
        }
    }
}

impl Eq for HostFocusTarget {}

/// Orthogonal overlay focus capture, classification, and restoration capability.
pub trait OverlayFocusHost {
    fn capture_active_target(&self, container_id: &str) -> Option<HostFocusTarget>;

    fn classify_close_location(&self, container_id: &str) -> CloseFocusLocation;

    fn is_target_eligible(&self, target: &HostFocusTarget) -> bool;

    fn is_target_within(&self, container_id: &str, target: &HostFocusTarget) -> bool;

    fn is_element_mounted(&self, id: &str) -> bool;

    fn is_active_focus_in_another_overlay(&self, container_id: &str) -> bool;

    fn is_target_in_another_overlay(&self, target: &HostFocusTarget) -> bool;

    fn focus_target(&self, target: &HostFocusTarget, request: OverlayFocusRequest) -> bool;

    /// Overlay-guarded focus restoration used when closing an overlay or returning focus to a
    /// trigger (preventing deferred close focus restoration from stealing focus back out of a
    /// newly opened overlay). Defaults to [`Self::focus_target`].
    fn restore_focus_target(&self, target: &HostFocusTarget, request: OverlayFocusRequest) -> bool {
        self.focus_target(target, request)
    }

    fn schedule_deferred_return(&self, _on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }

    fn try_focus_container(
        &self,
        _container_id: &str,
        _preferred_id: Option<&str>,
        _selector: Option<&str>,
    ) -> bool {
        true
    }

    fn prefers_deferred_pointer_return(&self) -> bool {
        false
    }

    fn had_keyboard_modality(&self) -> bool {
        true
    }

    fn set_tab_order_suppressed(&self, _container_id: &str, _suppressed: bool) {}
}

/// Host-neutral dismiss trigger reason delivered to [`OverlayDismissHost`] callbacks.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum OverlayDismissReason {
    Escape,
    PointerDownOutside { target_id: Option<String> },
    FocusOutside { target_id: Option<String> },
}

/// Decision returned from overlay dismiss dispatch back to the host stack walk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct OverlayDismissDecision {
    pub consumed: bool,
    pub canceled: bool,
    pub allow_propagation: bool,
}

/// Declarative registration payload passed to [`OverlayDismissHost`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayDismissRegistration {
    pub layer_id: String,
    pub overlay_id: Option<String>,
    pub trigger_id: Option<String>,
    pub boundaries: Vec<String>,
    pub modal: bool,
    pub disable_outside_pointer_events: bool,
    pub escape_behavior: DismissBehavior,
    pub pointer_down_outside_behavior: DismissBehavior,
    pub focus_outside_behavior: DismissBehavior,
    pub dismiss_on_secondary_down_outside: bool,
    pub secondary_inside_id: Option<String>,
}

/// Orthogonal overlay dismiss-layer registration and LIFO topmost capability.
pub trait OverlayDismissHost {
    fn register_layer(
        &self,
        registration: &OverlayDismissRegistration,
        on_dismiss: Rc<dyn Fn(OverlayDismissReason) -> OverlayDismissDecision>,
    ) -> Option<HostGuard>;

    fn update_layer(&self, registration: &OverlayDismissRegistration);

    fn update_layer_boundaries(&self, layer_id: &str, boundaries: &[String]);

    fn rename_layer(&self, old_id: &str, new_id: &str);

    fn is_topmost(&self, layer_id: &str) -> bool;

    fn is_topmost_for_outside_press(&self, layer_id: &str) -> bool {
        self.is_topmost(layer_id)
    }

    fn mark_outside_press_propagating(&self, _layer_id: &str) {}
}

/// Orthogonal overlay presence cadence and exit-animation settlement capability.
pub trait OverlayPresenceHost {
    fn enter_frame_count(&self) -> u8 {
        1
    }

    fn deferred_ending_frame_count(&self) -> u8 {
        2
    }

    fn arms_deferred_exit_in_effect(&self) -> bool {
        false
    }

    fn arm_exit_settlement(
        &self,
        element_id: &str,
        cycle_id: PresenceCloseCycleId,
        on_settled: Rc<dyn Fn(PresenceCloseCycleId)>,
    ) -> Option<HostGuard>;

    fn on_ending_committed(&self, _element_id: &str) {}

    fn on_exit_cleanup(&self, _element_id: &str, _defer_one_frame: bool) {}
}

/// Host-neutral auto-update notification kind delivered by [`OverlayFloatingHost`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OverlayFloatingAutoUpdateEvent {
    Scroll,
    Update,
}

/// Host-neutral anchor target for [`FloatingMonitorSpec`].
#[derive(Clone, Debug, PartialEq)]
pub enum FloatingAnchorSpec {
    Element(String),
    VirtualRect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        context_element_id: Option<String>,
    },
}

/// Host-neutral wrapper coordinate rendering strategy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FloatingWrapperCoordinateMode {
    /// DOM lane: `transform: translate(x, y)` (or adaptive inset).
    #[default]
    TransformTranslate,
    /// Canvas/Taffy lane: explicit `left: x; top: y;` so Taffy layout matches hit-testing.
    ExplicitLeftTop,
}

/// Disambiguates pull-based geometry recalculation from host-pushed convergence updates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FloatingUpdateMode {
    /// Pull-based recalculation via `compute_position` + `on_event` notifications (DOM, Canvas pull).
    #[default]
    Pull,
    /// Host-pushed placement convergence via `on_host_resolved` (external GPU-host bridge).
    HostPush,
}

/// Orthogonal overlay floating placement, z-index hoisting, and auto-update capability.
pub trait OverlayFloatingHost {
    /// Host default position method (`Absolute` on Web, `Fixed` on Blitz Native / Canvas).
    fn default_position_method(&self) -> FloatingPositionMethod {
        FloatingPositionMethod::Absolute
    }

    /// Coerces requested position method for host limitations (e.g., Blitz Native -> `Fixed`).
    fn resolve_effective_position_method(
        &self,
        requested: Option<FloatingPositionMethod>,
    ) -> FloatingPositionMethod {
        requested.unwrap_or_else(|| self.default_position_method())
    }

    /// Wrapper coordinate rendering strategy (`TransformTranslate` on DOM, `ExplicitLeftTop` on Canvas).
    fn wrapper_coordinate_mode(&self) -> FloatingWrapperCoordinateMode {
        FloatingWrapperCoordinateMode::TransformTranslate
    }

    /// Synchronously computes placement for `spec` with optional dynamically registered `arrow_id`.
    /// Returns `None` if host measurement is not yet available (or if host uses push-registration).
    fn compute_position(
        &self,
        spec: &FloatingMonitorSpec,
        effective_arrow_id: Option<&str>,
    ) -> Option<FloatingPlacement>;

    /// Reads normalized hoisted `z-index` for `measurement_id` / `content_id`.
    fn read_hoisted_z_index(&self, _measurement_id: &str, _content_id: &str) -> Option<String> {
        None
    }

    /// Reads normalized hoisted `z-index` directly from a captured [`MountedHandle`].
    fn read_hoisted_z_index_from_mounted(&self, _handle: &MountedHandle) -> Option<String> {
        None
    }

    /// Asynchronously fetches the host viewport dimensions for `MountedHandle` fallback measurement.
    fn fetch_viewport_size(&self) -> Pin<Box<dyn Future<Output = Option<FloatingSize>>>> {
        Box::pin(std::future::ready(None))
    }

    /// Starts host-native auto-update monitoring supporting both pull (`on_event`) and push
    /// (`on_host_resolved`) placement updates. Dropping the returned [`HostGuard`] cancels all
    /// subscriptions or registrations.
    fn start_auto_update(
        &self,
        spec: &FloatingMonitorSpec,
        effective_arrow_id: Option<&str>,
        on_event: Rc<dyn Fn(OverlayFloatingAutoUpdateEvent)>,
        on_host_resolved: Rc<dyn Fn(FloatingPlacement)>,
    ) -> Option<HostGuard>;

    /// Schedules a 1-frame deferred callback for focus-scroll guards or deferred measurement.
    fn schedule_next_frame(&self, _on_fire: Rc<dyn Fn()>) -> Option<HostGuard> {
        None
    }
}

/// Opaque host-owned child subtree snapshot (e.g. cloned DOM nodes or retained GPU widgets)
/// captured before a viewport content switch and mounted into `[data-previous]`.
#[derive(Clone)]
pub struct HostSubtreeSnapshot(pub Rc<dyn Any>);

impl HostSubtreeSnapshot {
    pub fn new<T: 'static>(snapshot: T) -> Self {
        Self(Rc::new(snapshot))
    }

    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.0.downcast_ref::<T>()
    }
}

impl fmt::Debug for HostSubtreeSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostSubtreeSnapshot(..)")
    }
}

/// Orthogonal overlay animating capability for popup auto-resize morphing,
/// viewport `[data-previous]` subtree snapshots, and transition settlement watching.
pub trait OverlayAnimatingHost {
    /// Measures `id`'s untransformed border-box offset size `(width, height)`.
    fn element_offset_size(&self, _id: &str) -> Option<FloatingSize> {
        None
    }

    /// Sets an inline style property (e.g. `--popup-width`) on `id` imperatively.
    fn set_style_property(&self, _id: &str, _property: &str, _value: &str) {}

    /// Removes an inline style property from `id` imperatively.
    fn remove_style_property(&self, _id: &str, _property: &str) {}

    /// Watches `id` until active CSS transitions/animations finish (or next frame if none run)
    /// and invokes `on_finish` once. Dropping the returned [`HostGuard`] cancels the watch.
    fn watch_animations_finish(
        &self,
        _id: &str,
        _on_finish: Rc<dyn Fn()>,
    ) -> Option<HostGuard> {
        None
    }

    /// Measures `popup_id`'s unconstrained natural border-box size by temporarily clearing
    /// self-referential `--popup-*` / `--positioner-*` / `--available-*` locks, `position`,
    /// `transform`, `scale`, and hiding `[data-previous]` in one atomic layout pass.
    fn measure_popup_unconstrained(
        &self,
        _popup_id: &str,
        _positioner_id: Option<&str>,
        _previous_id: Option<&str>,
        _current_id: Option<&str>,
    ) -> Option<FloatingSize> {
        None
    }

    /// Deep-clones all child nodes of `source_id` into an opaque ID-stripped snapshot.
    fn capture_children_snapshot(&self, _source_id: &str) -> Option<HostSubtreeSnapshot> {
        None
    }

    /// Mounts `snapshot` into an empty leaf `target_id` (e.g. `[data-previous]`).
    fn mount_children_snapshot(
        &self,
        _target_id: &str,
        _snapshot: &HostSubtreeSnapshot,
    ) -> bool {
        false
    }

    /// Clears any previously mounted snapshot children from `target_id`.
    fn clear_children_snapshot(&self, _target_id: &str) {}
}

/// Zero-allocation `Copy` bundle of a lane's orthogonal host capabilities plus its
/// isolation `lane_id`.
#[derive(Clone, Copy)]
pub struct HostHandle {
    lane_id: u64,
    focus: &'static dyn FocusHost,
    clock: &'static dyn ClockHost,
    announce: &'static dyn AnnounceHost,
    scroll: &'static dyn ScrollHost,
    overlay_pointer: &'static dyn OverlayPointerHost,
    overlay_focus: &'static dyn OverlayFocusHost,
    overlay_dismiss: &'static dyn OverlayDismissHost,
    overlay_presence: &'static dyn OverlayPresenceHost,
    overlay_floating: &'static dyn OverlayFloatingHost,
    overlay_animating: &'static dyn OverlayAnimatingHost,
}

impl HostHandle {
    pub const fn new(
        lane_id: u64,
        focus: &'static dyn FocusHost,
        clock: &'static dyn ClockHost,
        announce: &'static dyn AnnounceHost,
    ) -> Self {
        Self {
            lane_id,
            focus,
            clock,
            announce,
            scroll: &NOOP_HOST_IMPL,
            overlay_pointer: &NOOP_HOST_IMPL,
            overlay_focus: &NOOP_HOST_IMPL,
            overlay_dismiss: &NOOP_HOST_IMPL,
            overlay_presence: &NOOP_HOST_IMPL,
            overlay_floating: &NOOP_HOST_IMPL,
            overlay_animating: &NOOP_HOST_IMPL,
        }
    }

    #[inline]
    pub const fn with_scroll(mut self, scroll: &'static dyn ScrollHost) -> Self {
        self.scroll = scroll;
        self
    }

    #[inline]
    pub const fn with_overlay_pointer(
        mut self,
        overlay_pointer: &'static dyn OverlayPointerHost,
    ) -> Self {
        self.overlay_pointer = overlay_pointer;
        self
    }

    #[inline]
    pub const fn with_overlay_focus(
        mut self,
        overlay_focus: &'static dyn OverlayFocusHost,
    ) -> Self {
        self.overlay_focus = overlay_focus;
        self
    }

    #[inline]
    pub const fn with_overlay_dismiss(
        mut self,
        overlay_dismiss: &'static dyn OverlayDismissHost,
    ) -> Self {
        self.overlay_dismiss = overlay_dismiss;
        self
    }

    #[inline]
    pub const fn with_overlay_presence(
        mut self,
        overlay_presence: &'static dyn OverlayPresenceHost,
    ) -> Self {
        self.overlay_presence = overlay_presence;
        self
    }

    #[inline]
    pub const fn with_overlay_floating(
        mut self,
        overlay_floating: &'static dyn OverlayFloatingHost,
    ) -> Self {
        self.overlay_floating = overlay_floating;
        self
    }

    #[inline]
    pub const fn with_overlay_animating(
        mut self,
        overlay_animating: &'static dyn OverlayAnimatingHost,
    ) -> Self {
        self.overlay_animating = overlay_animating;
        self
    }

    #[inline]
    pub const fn lane_id(&self) -> u64 {
        self.lane_id
    }

    #[inline]
    pub const fn focus(&self) -> &'static dyn FocusHost {
        self.focus
    }

    #[inline]
    pub const fn clock(&self) -> &'static dyn ClockHost {
        self.clock
    }

    #[inline]
    pub const fn announce(&self) -> &'static dyn AnnounceHost {
        self.announce
    }

    #[inline]
    pub const fn scroll(&self) -> &'static dyn ScrollHost {
        self.scroll
    }

    #[inline]
    pub const fn overlay_pointer(&self) -> &'static dyn OverlayPointerHost {
        self.overlay_pointer
    }

    #[inline]
    pub const fn overlay_focus(&self) -> &'static dyn OverlayFocusHost {
        self.overlay_focus
    }

    #[inline]
    pub const fn overlay_dismiss(&self) -> &'static dyn OverlayDismissHost {
        self.overlay_dismiss
    }

    #[inline]
    pub const fn overlay_presence(&self) -> &'static dyn OverlayPresenceHost {
        self.overlay_presence
    }

    #[inline]
    pub const fn overlay_floating(&self) -> &'static dyn OverlayFloatingHost {
        self.overlay_floating
    }

    #[inline]
    pub const fn overlay_animating(&self) -> &'static dyn OverlayAnimatingHost {
        self.overlay_animating
    }
}

impl PartialEq for HostHandle {
    fn eq(&self, other: &Self) -> bool {
        self.lane_id == other.lane_id
            && core::ptr::addr_eq(self.focus, other.focus)
            && core::ptr::addr_eq(self.clock, other.clock)
            && core::ptr::addr_eq(self.announce, other.announce)
            && core::ptr::addr_eq(self.scroll, other.scroll)
            && core::ptr::addr_eq(self.overlay_pointer, other.overlay_pointer)
            && core::ptr::addr_eq(self.overlay_focus, other.overlay_focus)
            && core::ptr::addr_eq(self.overlay_dismiss, other.overlay_dismiss)
            && core::ptr::addr_eq(self.overlay_presence, other.overlay_presence)
            && core::ptr::addr_eq(self.overlay_floating, other.overlay_floating)
            && core::ptr::addr_eq(self.overlay_animating, other.overlay_animating)
    }
}

impl Eq for HostHandle {}

impl fmt::Debug for HostHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HostHandle")
            .field("lane_id", &self.lane_id)
            .finish()
    }
}

/// Headless no-op host adapter used by [`NOOP_HOST`].
pub struct NoopHost;

impl FocusHost for NoopHost {
    fn focus_by_id(&self, _id: &str, _request: FocusRequest) {}

    fn query_descendant_order(
        &self,
        _root_id: &str,
        _candidate_ids: &[&str],
    ) -> Option<Vec<String>> {
        None
    }

    fn is_focus_within(&self, _id: &str) -> bool {
        false
    }
}

impl ClockHost for NoopHost {
    fn now_ms(&self) -> Option<u64> {
        None
    }

    fn local_today_ymd(&self) -> (i32, u8, u8) {
        (2026, 1, 1)
    }

    fn set_timeout(
        &self,
        _delay_ms: u64,
        _on_fire: Rc<dyn Fn()>,
    ) -> Option<HostGuard> {
        None
    }
}

impl AnnounceHost for NoopHost {
    fn announce_polite(&self, _text: &str) {}
}

impl ScrollHost for NoopHost {}

impl OverlayPointerHost for NoopHost {
    fn subscribe_pointer_move(
        &self,
        _on_move: Rc<dyn Fn(Point2D, OverlayPointerKind)>,
    ) -> Option<HostGuard> {
        None
    }

    fn element_rect(&self, _id: &str) -> Option<Rect2D> {
        None
    }
}

impl OverlayFocusHost for NoopHost {
    fn capture_active_target(&self, _container_id: &str) -> Option<HostFocusTarget> {
        None
    }

    fn classify_close_location(&self, _container_id: &str) -> CloseFocusLocation {
        CloseFocusLocation::LostToBody
    }

    fn is_target_eligible(&self, _target: &HostFocusTarget) -> bool {
        false
    }

    fn is_target_within(&self, _container_id: &str, _target: &HostFocusTarget) -> bool {
        false
    }

    fn is_element_mounted(&self, _id: &str) -> bool {
        false
    }

    fn is_active_focus_in_another_overlay(&self, _container_id: &str) -> bool {
        false
    }

    fn is_target_in_another_overlay(&self, _target: &HostFocusTarget) -> bool {
        false
    }

    fn focus_target(&self, _target: &HostFocusTarget, _request: OverlayFocusRequest) -> bool {
        false
    }
}

impl OverlayDismissHost for NoopHost {
    fn register_layer(
        &self,
        _registration: &OverlayDismissRegistration,
        _on_dismiss: Rc<dyn Fn(OverlayDismissReason) -> OverlayDismissDecision>,
    ) -> Option<HostGuard> {
        None
    }

    fn update_layer(&self, _registration: &OverlayDismissRegistration) {}

    fn update_layer_boundaries(&self, _layer_id: &str, _boundaries: &[String]) {}

    fn rename_layer(&self, _old_id: &str, _new_id: &str) {}

    fn is_topmost(&self, _layer_id: &str) -> bool {
        true
    }
}

impl OverlayPresenceHost for NoopHost {
    fn arm_exit_settlement(
        &self,
        _element_id: &str,
        _cycle_id: PresenceCloseCycleId,
        _on_settled: Rc<dyn Fn(PresenceCloseCycleId)>,
    ) -> Option<HostGuard> {
        None
    }
}

impl OverlayFloatingHost for NoopHost {
    fn compute_position(
        &self,
        _spec: &FloatingMonitorSpec,
        _effective_arrow_id: Option<&str>,
    ) -> Option<FloatingPlacement> {
        None
    }

    fn start_auto_update(
        &self,
        _spec: &FloatingMonitorSpec,
        _effective_arrow_id: Option<&str>,
        _on_event: Rc<dyn Fn(OverlayFloatingAutoUpdateEvent)>,
        _on_host_resolved: Rc<dyn Fn(FloatingPlacement)>,
    ) -> Option<HostGuard> {
        None
    }
}

impl OverlayAnimatingHost for NoopHost {}

static NOOP_HOST_IMPL: NoopHost = NoopHost;

/// Default headless fallback [`HostHandle`] performing no host side effects.
pub const NOOP_HOST: HostHandle = HostHandle::new(
    NOOP_LANE_ID,
    &NOOP_HOST_IMPL,
    &NOOP_HOST_IMPL,
    &NOOP_HOST_IMPL,
);

/// Dioxus context carrying the active lane [`HostHandle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonoxusHostContext(pub HostHandle);

/// Provides `host` as [`MonoxusHostContext`] to descendant components.
pub fn provide_monoxus_host(host: HostHandle) -> MonoxusHostContext {
    use_context_provider(|| MonoxusHostContext(host))
}

/// Fallibly consumes [`MonoxusHostContext`] when executing inside an active Dioxus
/// component scope. Returns `None` safely outside a runtime or when unprovided.
pub fn try_consume_monoxus_host() -> Option<HostHandle> {
    let rt = dioxus::core::Runtime::try_current()?;
    let _scope = rt.try_current_scope_id()?;
    try_consume_context::<MonoxusHostContext>().map(|ctx| ctx.0)
}

/// Resolves the enclosing [`MonoxusHostContext`], falling back to `fallback` when none
/// is mounted in the active `VirtualDom`.
pub fn use_monoxus_host_or(fallback: HostHandle) -> HostHandle {
    try_consume_monoxus_host().unwrap_or(fallback)
}
