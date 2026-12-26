//! Host-neutral floating overlay positioning runtime built over [`OverlayFloatingHost`].

use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::foundation::shared::Direction;
pub use ui_sdk::foundation::overlay::floating::*;

use crate::foundation::{
    compose::MountedHandle,
    overlay::grace::{GuardSlot, use_guard_slot},
    state::sync_signal,
};
use crate::host::{
    FloatingAnchorSpec, FloatingUpdateMode, FloatingWrapperCoordinateMode, HostHandle,
    OverlayFloatingAutoUpdateEvent, try_consume_monoxus_host,
};

/// Host-neutral replacement for DOM `WatcherSlot` managing an active [`HostGuard`] with monotonic
/// generation invalidation.
pub type HostGuardSlot = GuardSlot;

/// Allocates a [`HostGuardSlot`] that clears and drops its active guard on unmount.
pub fn use_host_guard_slot() -> HostGuardSlot {
    use_guard_slot()
}

/// Scroll reaction policy for [`use_floating_layer_with_host`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FloatingScrollPolicy {
    /// Reposition continuously on ancestor scroll (Popover, Select, Combobox, Menu, PreviewCard).
    #[default]
    Reposition,
    /// Close on scroll unless a 1-frame focus-scroll guard is armed (Tooltip `FM-OVL-7`).
    CloseOnScrollUnlessGuarded,
}

/// Owned specification passed to [`use_floating_layer_with_host`] driving live sync, 1-frame,
/// host-pushed convergence, and async `MountedHandle` placement plus z-index hoisting and
/// auto-update monitoring.
#[derive(Clone, Debug, PartialEq)]
pub struct FloatingMonitorSpec {
    pub anchor_id: String,
    pub virtual_anchor: Option<(f32, f32, f32, f32, Option<String>)>,
    pub content_id: String,
    pub wrapper_id: Option<String>,
    pub measurement_id: Option<String>,
    pub arrow_id: Option<String>,
    pub boundary_id: Option<String>,
    pub side: PlacementSide,
    pub align: PlacementAlign,
    pub direction: Direction,
    pub side_offset: f32,
    pub align_offset: f32,
    pub avoid_collisions: bool,
    pub collision_padding: f32,
    pub arrow_padding: f32,
    pub hide_when_detached: bool,
    pub sticky: bool,
    pub namespace: Option<String>,
    pub scroll_policy: FloatingScrollPolicy,
    pub position_method: FloatingPositionMethod,
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    pub shift_root_boundary: Option<RootBoundary>,
    pub limit_shift: bool,
    pub adaptive_origin: bool,
    pub emit_unprefixed_vars: bool,
    pub include_arrow_height_in_offset: bool,
    pub update_mode: FloatingUpdateMode,
    pub arrow_dimensions: Option<(f32, f32)>,
}

impl FloatingMonitorSpec {
    pub fn new(anchor_id: impl Into<String>, content_id: impl Into<String>) -> Self {
        let default_method = try_consume_monoxus_host()
            .map(|h| h.overlay_floating().default_position_method())
            .unwrap_or(FloatingPositionMethod::Absolute);
        Self::new_with_position_method(anchor_id, content_id, default_method)
    }

    pub fn new_with_host(
        host: HostHandle,
        anchor_id: impl Into<String>,
        content_id: impl Into<String>,
    ) -> Self {
        Self::new_with_position_method(
            anchor_id,
            content_id,
            host.overlay_floating().default_position_method(),
        )
    }

    fn new_with_position_method(
        anchor_id: impl Into<String>,
        content_id: impl Into<String>,
        position_method: FloatingPositionMethod,
    ) -> Self {
        Self {
            anchor_id: anchor_id.into(),
            virtual_anchor: None,
            content_id: content_id.into(),
            wrapper_id: None,
            measurement_id: None,
            arrow_id: None,
            boundary_id: None,
            side: PlacementSide::Bottom,
            align: PlacementAlign::Center,
            direction: Direction::Ltr,
            side_offset: 0.0,
            align_offset: 0.0,
            avoid_collisions: true,
            collision_padding: 0.0,
            arrow_padding: 0.0,
            hide_when_detached: false,
            sticky: false,
            namespace: None,
            scroll_policy: FloatingScrollPolicy::Reposition,
            position_method,
            collision_avoidance: None,
            shift_root_boundary: None,
            limit_shift: true,
            adaptive_origin: false,
            emit_unprefixed_vars: false,
            include_arrow_height_in_offset: true,
            update_mode: FloatingUpdateMode::Pull,
            arrow_dimensions: None,
        }
    }

    pub fn with_wrapper_id(mut self, wrapper_id: impl Into<String>) -> Self {
        self.wrapper_id = Some(wrapper_id.into());
        self
    }

    pub fn with_update_mode(mut self, update_mode: FloatingUpdateMode) -> Self {
        self.update_mode = update_mode;
        self
    }

    pub fn with_arrow_dimensions(mut self, arrow_dimensions: Option<(f32, f32)>) -> Self {
        self.arrow_dimensions = arrow_dimensions;
        self
    }

    pub fn effective_measurement_id(&self) -> &str {
        self.measurement_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .unwrap_or(self.content_id.as_str())
    }

    /// Returns the structured [`FloatingAnchorSpec`] derived from `virtual_anchor` or `anchor_id`.
    pub fn anchor_spec(&self) -> FloatingAnchorSpec {
        match &self.virtual_anchor {
            Some((x, y, width, height, context_element_id)) => FloatingAnchorSpec::VirtualRect {
                x: *x,
                y: *y,
                width: *width,
                height: *height,
                context_element_id: context_element_id.clone(),
            },
            None => FloatingAnchorSpec::Element(self.anchor_id.clone()),
        }
    }
}

/// Zero-overhead `Copy` handle returned by [`use_floating_layer_with_host`] encapsulating live
/// placement, readiness, z-index hoisting, `arrow_id` registration, focus-scroll guard, and
/// async `MountedHandle` fallback.
#[derive(Clone, Copy, PartialEq)]
pub struct FloatingHandle {
    host: HostHandle,
    placement: Signal<Option<FloatingPlacement>>,
    readiness: Signal<FloatingReadiness>,
    content_z_index: Signal<Option<String>>,
    anchor_handle: Signal<Option<MountedHandle>>,
    content_handle: Signal<Option<MountedHandle>>,
    arrow_id: Signal<Option<String>>,
    focus_scroll_guard: CopyValue<bool>,
    focus_scroll_guard_frame: HostGuardSlot,
    refresh_frame: HostGuardSlot,
    watcher: HostGuardSlot,
    spec: CopyValue<FloatingMonitorSpec>,
    on_scroll_close: CopyValue<Option<EventHandler<()>>>,
    alive: CopyValue<bool>,
}

impl FloatingHandle {
    pub const fn host(&self) -> HostHandle {
        self.host
    }

    pub fn placement(&self) -> Option<FloatingPlacement> {
        self.placement.cloned()
    }

    pub fn readiness(&self) -> FloatingReadiness {
        *self.readiness.read()
    }

    pub fn content_z_index(&self) -> Option<String> {
        self.content_z_index.cloned()
    }

    pub fn wrapper_style(&self) -> String {
        let z_index = self.content_z_index.read();
        let (adaptive, position_method) = self
            .spec
            .try_read()
            .map(|s| (s.adaptive_origin, s.position_method))
            .unwrap_or((false, self.host.overlay_floating().default_position_method()));
        let readiness = self.readiness();
        match self.host.overlay_floating().wrapper_coordinate_mode() {
            FloatingWrapperCoordinateMode::TransformTranslate => match self.placement() {
                Some(ref placement) => placement.wrapper_style(readiness, z_index.as_deref()),
                None if adaptive => FloatingReadiness::wrapper_measuring_style_adaptive_for_method(
                    position_method,
                    z_index.as_deref(),
                ),
                None => FloatingReadiness::wrapper_measuring_style_for_method(
                    position_method,
                    z_index.as_deref(),
                ),
            },
            FloatingWrapperCoordinateMode::ExplicitLeftTop => match self.placement() {
                Some(ref placement) if readiness == FloatingReadiness::Ready => {
                    format_explicit_left_top_wrapper_style(placement, z_index.as_deref(), false)
                }
                _ if adaptive => FloatingReadiness::wrapper_measuring_style_adaptive_for_method(
                    position_method,
                    z_index.as_deref(),
                ),
                _ => FloatingReadiness::wrapper_measuring_style_for_method(
                    position_method,
                    z_index.as_deref(),
                ),
            },
        }
    }

    /// Adaptive-origin wrapper style for `Positioner` components.
    ///
    /// Always uses [`FloatingReadiness::wrapper_measuring_style_adaptive_for_method`] while
    /// unpositioned/measuring—even on Frame 0 before `Root` flushes `spec.adaptive_origin = true`—
    /// so `min-width: max-content; width: max-content;` is never emitted into inline `style`.
    pub fn wrapper_style_adaptive(
        &self,
        position_method_override: Option<FloatingPositionMethod>,
    ) -> String {
        let z_index = self.content_z_index.read();
        let spec_method = self
            .spec
            .try_read()
            .map(|s| s.position_method)
            .unwrap_or_else(|_| self.host.overlay_floating().default_position_method());
        let position_method = match position_method_override {
            Some(method) => self
                .host
                .overlay_floating()
                .resolve_effective_position_method(Some(method)),
            None => spec_method,
        };
        let readiness = self.readiness();
        match self.host.overlay_floating().wrapper_coordinate_mode() {
            FloatingWrapperCoordinateMode::TransformTranslate => match self.placement() {
                Some(ref placement) if readiness == FloatingReadiness::Ready => {
                    placement.wrapper_style(readiness, z_index.as_deref())
                }
                _ => FloatingReadiness::wrapper_measuring_style_adaptive_for_method(
                    position_method,
                    z_index.as_deref(),
                ),
            },
            FloatingWrapperCoordinateMode::ExplicitLeftTop => match self.placement() {
                Some(ref placement) if readiness == FloatingReadiness::Ready => {
                    format_explicit_left_top_wrapper_style(placement, z_index.as_deref(), true)
                }
                _ => FloatingReadiness::wrapper_measuring_style_adaptive_for_method(
                    position_method,
                    z_index.as_deref(),
                ),
            },
        }
    }

    /// Serializes `--monoxus-<ns>-*` variables (plus optional Radix compatibility aliases
    /// and unprefixed `--available-*`/`--anchor-*`/`--transform-origin` vars when
    /// `spec.emit_unprefixed_vars` is enabled) via
    /// `ui_sdk::foundation::overlay::floating::serialize_css_custom_properties`.
    pub fn css_custom_properties(&self, compat_alias: Option<(&str, &str)>) -> String {
        let emit_unprefixed = self
            .spec
            .try_read()
            .is_ok_and(|s| s.emit_unprefixed_vars);
        let Some(placement) = self.placement() else {
            return if emit_unprefixed {
                GeometryVars::unprefixed_seeded_css_custom_properties().to_string()
            } else {
                String::new()
            };
        };
        let geom = placement.geometry();
        let mut vars: Vec<(String, String)> = match compat_alias {
            Some((prefix, anchor_label)) => geom
                .css_iter()
                .chain(geom.compatibility_alias_iter(prefix, anchor_label))
                .collect(),
            None => geom.css_iter().collect(),
        };
        if emit_unprefixed {
            vars.extend(geom.unprefixed_css_iter());
        }
        serialize_css_custom_properties(&vars)
    }

    /// Serializes unprefixed floating CSS custom properties (`--available-width`,
    /// `--available-height`, `--anchor-width`, `--anchor-height`, `--transform-origin`),
    /// seeded to `100vw`/`100vh` prior to first measurement.
    pub fn unprefixed_css_custom_properties(&self) -> String {
        format_unprefixed_floating_css_vars(self.placement().as_ref().map(|p| p.geometry()))
    }

    /// Serializes opt-in unprefixed `--positioner-width` and `--positioner-height` CSS custom
    /// properties ONLY when measured content dimensions are strictly positive (`> 0.0`).
    pub fn unprefixed_positioner_size_css_properties(&self) -> String {
        let Some(placement) = self.placement() else {
            return String::new();
        };
        let entries = placement.geometry().unprefixed_positioner_size_entries();
        if entries.is_empty() {
            return String::new();
        }
        let owned: Vec<(String, String)> = entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect();
        serialize_css_custom_properties(&owned)
    }

    pub fn arrow_id(&self) -> Option<String> {
        self.arrow_id.cloned()
    }

    pub fn register_arrow_id(&self, id: impl Into<String>) {
        let id = id.into();
        if id.is_empty() {
            return;
        }
        let mut sig = self.arrow_id;
        sync_signal(&mut sig, Some(id));
    }

    pub fn unregister_arrow_id(&self, id: &str) {
        let mut sig = self.arrow_id;
        if sig.try_peek().is_ok_and(|cur| cur.as_deref() == Some(id))
            && let Ok(mut w) = sig.try_write()
        {
            *w = None;
        }
    }

    pub fn capture_anchor(&self, handle: MountedHandle) {
        let mut sig = self.anchor_handle;
        if let Ok(mut w) = sig.try_write() {
            *w = Some(handle);
        }
        self.refresh();
    }

    pub fn capture_content(&self, handle: MountedHandle) {
        let mut sig = self.content_handle;
        if let Ok(mut w) = sig.try_write() {
            *w = Some(handle);
        }
        self.sync_z_index();
        self.refresh();
    }

    /// Arms a 1-frame scroll-close guard so focus-triggered scrolls reposition rather than close
    /// (`FM-OVL-7`).
    pub fn arm_focus_scroll_guard(&self) {
        let mut guard = self.focus_scroll_guard;
        if let Ok(mut w) = guard.try_write() {
            *w = true;
        }
        let handle = *self;
        let runtime = dioxus::core::Runtime::try_current();
        self.focus_scroll_guard_frame.arm_with(move |expected_gen| {
            let cb: Rc<dyn Fn()> = Rc::new(move || {
                let _rt_guard = runtime
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                if !handle.alive.try_read().is_ok_and(|a| *a)
                    || handle.focus_scroll_guard_frame.generation() != expected_gen
                {
                    return;
                }
                handle
                    .focus_scroll_guard_frame
                    .clear_if_generation(expected_gen);
                let mut g = handle.focus_scroll_guard;
                if let Ok(mut w) = g.try_write() {
                    *w = false;
                }
            });
            handle
                .host
                .overlay_floating()
                .schedule_next_frame(Rc::clone(&cb))
                .or_else(|| handle.host.clock().schedule_next_frame(cb))
        });
    }

    pub fn sync_z_index(&self) {
        let Ok(spec) = self.spec.try_read() else {
            return;
        };
        let measurement_id = spec.effective_measurement_id().to_owned();
        let content_id = spec.content_id.clone();
        drop(spec);

        let floating_host = self.host.overlay_floating();
        let next = normalize_hoisted_z_index(
            floating_host
                .read_hoisted_z_index(&measurement_id, &content_id)
                .as_deref(),
        )
        .or_else(|| {
            let handle = self
                .content_handle
                .try_peek()
                .ok()
                .and_then(|h| h.clone())?;
            normalize_hoisted_z_index(
                floating_host
                    .read_hoisted_z_index_from_mounted(&handle)
                    .as_deref(),
            )
        });

        let mut sig = self.content_z_index;
        sync_signal(&mut sig, next);
    }

    pub fn clear_z_index(&self) {
        let mut sig = self.content_z_index;
        sync_signal(&mut sig, None);
    }

    /// Commits a computed or host-pushed [`FloatingPlacement`] with positive-size readiness
    /// protection (preserving `Ready` across transient 0x0 frames, and staying `Measuring`
    /// without committing `Some(0x0)` before first positive measurement so seeded
    /// `--available-width: 100vw; --available-height: 100vh;` remain intact).
    /// Returns `true` when placement is `Ready`.
    pub fn apply_placement(&self, computed: FloatingPlacement) -> bool {
        let geom = computed.geometry();
        let has_positive_size = geom.content_width() > 0.0 && geom.content_height() > 0.0;
        if !has_positive_size {
            if self
                .readiness
                .try_peek()
                .is_ok_and(|r| *r == FloatingReadiness::Ready)
            {
                return true;
            }
            let mut readiness_sig = self.readiness;
            sync_signal(&mut readiness_sig, FloatingReadiness::Measuring);
            return false;
        }

        let mut readiness_sig = self.readiness;
        sync_signal(&mut readiness_sig, FloatingReadiness::Ready);

        let mut placement_sig = self.placement;
        sync_signal(&mut placement_sig, Some(computed));

        true
    }

    /// Computes live placement synchronously via [`OverlayFloatingHost::compute_position`].
    /// Returns `true` when positive content dimensions were measured and placement is ready.
    pub fn recalculate_sync(&self) -> bool {
        let Ok(spec) = self.spec.try_read().map(|g| g.clone()) else {
            return false;
        };
        let registered_arrow = self.arrow_id.try_peek().ok().and_then(|a| a.clone());
        let effective_arrow = registered_arrow.or_else(|| spec.arrow_id.clone());

        self.sync_z_index();

        let Some(computed) = self
            .host
            .overlay_floating()
            .compute_position(&spec, effective_arrow.as_deref())
        else {
            return false;
        };

        self.apply_placement(computed)
    }

    /// Runs [`Self::recalculate_sync`] and falls back to async `MountedHandle::get_client_rect`
    /// measurement when synchronous host measurement is unavailable.
    pub async fn recalculate_with_async_fallback(&self) {
        if self.recalculate_sync() {
            return;
        }
        let anchor_h = self.anchor_handle.try_peek().ok().and_then(|h| h.clone());
        let content_h = self.content_handle.try_peek().ok().and_then(|h| h.clone());
        let (Some(ah), Some(ch)) = (anchor_h, content_h) else {
            return;
        };
        let (Ok(anchor_rect), Ok(content_rect)) =
            (ah.get_client_rect().await, ch.get_client_rect().await)
        else {
            return;
        };
        if !self.alive.try_read().is_ok_and(|a| *a) {
            return;
        }
        let Ok(spec) = self.spec.try_read().map(|g| g.clone()) else {
            return;
        };

        let anchor = Rect::new(
            anchor_rect.origin.x as f32,
            anchor_rect.origin.y as f32,
            anchor_rect.width() as f32,
            anchor_rect.height() as f32,
        );
        let content_size = Size::new(content_rect.width() as f32, content_rect.height() as f32);
        let avail_size = self.host.overlay_floating().fetch_viewport_size().await;

        let mut layer = FloatingLayer::new(spec.side)
            .with_css_prefix("monoxus")
            .with_align(spec.align)
            .with_direction(spec.direction)
            .with_side_offset(spec.side_offset)
            .with_align_offset(spec.align_offset)
            .with_avoid_collisions(spec.avoid_collisions)
            .with_collision_padding(spec.collision_padding)
            .with_arrow_padding(spec.arrow_padding)
            .with_sticky(if spec.sticky {
                StickyStrategy::Always
            } else {
                StickyStrategy::Partial
            })
            .with_hide_when_detached(spec.hide_when_detached);
        if let Some(ca) = spec.collision_avoidance {
            layer = layer.with_collision_avoidance(ca);
        }
        if let Some(ns) = spec.namespace {
            layer = layer.with_namespace(ns);
        }

        let placement = match avail_size {
            Some(avail) => layer
                .with_available_space(avail)
                .position_with_available_size(anchor, content_size, avail),
            None => layer.position(anchor, content_size),
        };

        self.sync_z_index();
        let _ = self.apply_placement(placement);
    }

    /// Triggers an immediate sync placement pass plus a 1-frame deferred measurement pass.
    pub fn refresh(&self) {
        let _ = self.recalculate_sync();
        let handle = *self;
        let expected_watcher_gen = self.watcher.generation();
        let runtime = dioxus::core::Runtime::try_current();
        self.refresh_frame.arm_with(move |expected_frame_gen| {
            let cb: Rc<dyn Fn()> = Rc::new(move || {
                let _rt_guard = runtime
                    .as_ref()
                    .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                if !handle.alive.try_read().is_ok_and(|a| *a)
                    || handle.refresh_frame.generation() != expected_frame_gen
                    || handle.watcher.generation() != expected_watcher_gen
                {
                    return;
                }
                handle.refresh_frame.clear_if_generation(expected_frame_gen);
                if handle.recalculate_sync() {
                    return;
                }
                if dioxus::core::Runtime::try_current().is_some() {
                    spawn(async move {
                        if handle.alive.try_read().is_ok_and(|a| *a)
                            && handle.watcher.generation() == expected_watcher_gen
                        {
                            handle.recalculate_with_async_fallback().await;
                        }
                    });
                }
            });
            handle
                .host
                .overlay_floating()
                .schedule_next_frame(Rc::clone(&cb))
                .or_else(|| handle.host.clock().schedule_next_frame(cb))
        });
    }

    /// Stops live auto-update watching and resets placement, z-index, and readiness state.
    pub fn clear(&self) {
        self.watcher.clear();
        self.refresh_frame.clear();
        self.focus_scroll_guard_frame.clear();
        let mut content_h = self.content_handle;
        if content_h.try_peek().is_ok_and(|h| h.is_some())
            && let Ok(mut w) = content_h.try_write()
        {
            *w = None;
        }
        let mut placement_sig = self.placement;
        sync_signal(&mut placement_sig, None);
        self.clear_z_index();
        let mut readiness_sig = self.readiness;
        sync_signal(&mut readiness_sig, FloatingReadiness::Measuring);
    }
}

fn format_explicit_left_top_wrapper_style(
    placement: &FloatingPlacement,
    z_index: Option<&str>,
    adaptive_mode: bool,
) -> String {
    let geom = placement.geometry();
    let pos = placement.position_method().as_str();
    let is_adaptive_inset = matches!(
        placement.style_mode(),
        FloatingPositionStyleMode::InsetAdaptiveOrigin { .. }
    );
    let mut style = if adaptive_mode {
        if is_adaptive_inset {
            format!(
                "position: {pos}; left: {}px; right: auto; top: {}px; bottom: auto; visibility: visible; pointer-events: auto;",
                geom.x(),
                geom.y()
            )
        } else {
            format!(
                "position: {pos}; left: {}px; right: auto; top: {}px; bottom: auto; visibility: visible; pointer-events: auto; min-width: max-content;",
                geom.x(),
                geom.y()
            )
        }
    } else if is_adaptive_inset {
        format!(
            "position: {pos}; left: {}px; right: auto; top: {}px; bottom: auto; visibility: visible; pointer-events: auto;",
            geom.x(),
            geom.y()
        )
    } else {
        format!(
            "position: {pos}; left: {}px; top: {}px; visibility: visible; pointer-events: auto; min-width: max-content;",
            geom.x(),
            geom.y()
        )
    };
    if let Some(z) = z_index {
        style.push_str(&format!(" z-index: {z};"));
    }
    if placement.reference_hidden() {
        style.push_str(" visibility: hidden; pointer-events: none;");
    }
    style
}

/// Context provided by [`use_floating_layer_with_host`] so child portal teleportation hooks can
/// immediately recompute placement after reparenting out of a transformed ancestor wrapper.
#[derive(Clone, Copy)]
pub struct PortalTeleportRecalcContext(pub FloatingHandle);

/// Shared zero-overhead host-neutral floating placement runtime hook unifying sync measurement,
/// 1-frame deferred layout refinement, host-pushed convergence, async `MountedHandle` fallback,
/// z-index hoisting, arrow ID tracking, and scroll policy handling.
pub fn use_floating_layer_with_host(
    host: HostHandle,
    active: bool,
    spec: FloatingMonitorSpec,
    on_scroll_close: Option<EventHandler<()>>,
) -> FloatingHandle {
    let placement = use_signal(|| None);
    let readiness = use_signal(FloatingReadiness::default);
    let content_z_index = use_signal(|| None);
    let anchor_handle = use_signal(|| None);
    let content_handle = use_signal(|| None);
    let arrow_id = use_signal(|| spec.arrow_id.clone());
    let focus_scroll_guard = use_hook(|| CopyValue::new(false));
    let focus_scroll_guard_frame = use_host_guard_slot();
    let refresh_frame = use_host_guard_slot();
    let watcher = use_host_guard_slot();
    let mut spec_slot = use_hook(|| CopyValue::new(spec.clone()));
    let mut on_scroll_close_slot = use_hook(|| CopyValue::new(on_scroll_close));
    let mut alive = use_hook(|| CopyValue::new(true));

    spec_slot.set(spec.clone());
    on_scroll_close_slot.set(on_scroll_close);

    let handle = FloatingHandle {
        host,
        placement,
        readiness,
        content_z_index,
        anchor_handle,
        content_handle,
        arrow_id,
        focus_scroll_guard,
        focus_scroll_guard_frame,
        refresh_frame,
        watcher,
        spec: spec_slot,
        on_scroll_close: on_scroll_close_slot,
        alive,
    };

    use_context_provider(|| PortalTeleportRecalcContext(handle));

    use_effect(use_reactive(
        (&active, &spec),
        move |(is_active, cur_spec)| {
            let registered_arrow = handle.arrow_id.read().clone();
            if !is_active {
                handle.watcher.clear();
                handle.refresh_frame.clear();
                return;
            }

            let effective_arrow = registered_arrow.or_else(|| cur_spec.arrow_id.clone());
            let scroll_policy = cur_spec.scroll_policy;
            let update_mode = cur_spec.update_mode;
            let runtime = dioxus::core::Runtime::try_current();

            // Arm the auto-update watcher BEFORE calling `refresh()` so the generation bump
            // inside `arm_with` does not cancel `refresh()`'s deferred next-frame fallback.
            handle.watcher.arm_with(move |expected_gen| {
                let rt_event = runtime.clone();
                let on_event: Rc<dyn Fn(OverlayFloatingAutoUpdateEvent)> = Rc::new(move |event| {
                    let _rt_guard = rt_event
                        .as_ref()
                        .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                    if !handle.alive.try_read().is_ok_and(|a| *a)
                        || handle.watcher.generation() != expected_gen
                    {
                        return;
                    }
                    match event {
                        OverlayFloatingAutoUpdateEvent::Scroll => match scroll_policy {
                            FloatingScrollPolicy::Reposition => {
                                let _ = handle.recalculate_sync();
                            }
                            FloatingScrollPolicy::CloseOnScrollUnlessGuarded => {
                                let guarded = handle
                                    .focus_scroll_guard
                                    .try_read()
                                    .map(|g| *g)
                                    .unwrap_or(false);
                                if guarded {
                                    let _ = handle.recalculate_sync();
                                } else if let Some(cb) =
                                    handle.on_scroll_close.try_read().ok().and_then(|s| *s)
                                {
                                    cb.call(());
                                }
                            }
                        },
                        OverlayFloatingAutoUpdateEvent::Update => {
                            let _ = handle.recalculate_sync();
                        }
                    }
                });

                let rt_push = runtime;
                let on_host_resolved: Rc<dyn Fn(FloatingPlacement)> = Rc::new(move |resolved| {
                    let _rt_guard = rt_push
                        .as_ref()
                        .map(|rt| dioxus::core::RuntimeGuard::new(rt.clone()));
                    if !handle.alive.try_read().is_ok_and(|a| *a)
                        || handle.watcher.generation() != expected_gen
                    {
                        return;
                    }
                    handle.sync_z_index();
                    let _ = handle.apply_placement(resolved);
                });

                handle.host.overlay_floating().start_auto_update(
                    &cur_spec,
                    effective_arrow.as_deref(),
                    on_event,
                    on_host_resolved,
                )
            });

            if update_mode == FloatingUpdateMode::Pull {
                handle.refresh();
            }
        },
    ));

    use_drop(move || {
        if let Ok(mut flag) = alive.try_write() {
            *flag = false;
        }
        handle.watcher.clear();
        handle.refresh_frame.clear();
        handle.focus_scroll_guard_frame.clear();
        handle.clear_z_index();
    });

    handle
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{
        FloatingArrowPosition, FloatingHandle, FloatingMonitorSpec, FloatingPlacement,
        FloatingPositionMethod, FloatingReadiness, FloatingScrollPolicy, GeometryVars,
        PlacementAlign, PlacementSide, use_floating_layer_with_host,
    };
    use crate::host::{
        FloatingUpdateMode, FloatingWrapperCoordinateMode, HostGuard, HostHandle, NOOP_HOST,
        OverlayFloatingAutoUpdateEvent, OverlayFloatingHost, next_host_lane_id,
    };

    type EventCb = Rc<dyn Fn(OverlayFloatingAutoUpdateEvent)>;
    type PushCb = Rc<dyn Fn(FloatingPlacement)>;
    type FrameCb = Rc<dyn Fn()>;

    fn sample_placement(x: f32, y: f32, method: FloatingPositionMethod) -> FloatingPlacement {
        let geom = GeometryVars::new("popover", x, y, 0.0, 0.0, 400.0, 300.0, 80.0, 32.0, 160.0, 80.0)
            .with_css_prefix("monoxus");
        FloatingPlacement::new(
            PlacementSide::Bottom,
            PlacementAlign::Start,
            geom,
            FloatingArrowPosition::default(),
            false,
        )
        .with_position_method(method)
    }

    #[test]
    fn pull_and_push_modes_coordinate_modes_and_scroll_policy_dispatch() {
        thread_local! {
            static COORD_MODE: Cell<FloatingWrapperCoordinateMode> =
                const { Cell::new(FloatingWrapperCoordinateMode::TransformTranslate) };
            static COMPUTED: RefCell<Option<FloatingPlacement>> = const { RefCell::new(None) };
            static EVENT_CB: RefCell<Option<EventCb>> = const { RefCell::new(None) };
            static PUSH_CB: RefCell<Option<PushCb>> = const { RefCell::new(None) };
            static FRAME_CBS: RefCell<Vec<FrameCb>> = const { RefCell::new(Vec::new()) };
            static LAST_MODE: Cell<FloatingUpdateMode> = const { Cell::new(FloatingUpdateMode::Pull) };
        }

        struct MockFloatingHost;
        impl OverlayFloatingHost for MockFloatingHost {
            fn wrapper_coordinate_mode(&self) -> FloatingWrapperCoordinateMode {
                COORD_MODE.with(Cell::get)
            }

            fn compute_position(
                &self,
                _spec: &FloatingMonitorSpec,
                _effective_arrow_id: Option<&str>,
            ) -> Option<FloatingPlacement> {
                COMPUTED.with(|c| c.borrow().clone())
            }

            fn start_auto_update(
                &self,
                spec: &FloatingMonitorSpec,
                _effective_arrow_id: Option<&str>,
                on_event: EventCb,
                on_host_resolved: PushCb,
            ) -> Option<HostGuard> {
                LAST_MODE.with(|m| m.set(spec.update_mode));
                EVENT_CB.with(|slot| *slot.borrow_mut() = Some(on_event));
                PUSH_CB.with(|slot| *slot.borrow_mut() = Some(on_host_resolved));
                Some(HostGuard::new(()))
            }

            fn schedule_next_frame(&self, on_fire: FrameCb) -> Option<HostGuard> {
                FRAME_CBS.with(|q| q.borrow_mut().push(on_fire));
                Some(HostGuard::new(()))
            }
        }

        static HOST_IMPL: MockFloatingHost = MockFloatingHost;

        let host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        )
        .with_overlay_floating(&HOST_IMPL);

        // 1. Pull mode + TransformTranslate + CloseOnScrollUnlessGuarded
        COORD_MODE.with(|m| m.set(FloatingWrapperCoordinateMode::TransformTranslate));
        COMPUTED.with(|c| *c.borrow_mut() = Some(sample_placement(24.0, 48.0, FloatingPositionMethod::Fixed)));
        FRAME_CBS.with(|q| q.borrow_mut().clear());

        let scroll_closes = Rc::new(Cell::new(0usize));
        let scroll_closes_c = Rc::clone(&scroll_closes);
        let captured: Rc<RefCell<Option<FloatingHandle>>> = Rc::new(RefCell::new(None));
        let captured_c = Rc::clone(&captured);

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let mut spec = FloatingMonitorSpec::new_with_host(host, "anchor-1", "content-1");
                spec.scroll_policy = FloatingScrollPolicy::CloseOnScrollUnlessGuarded;
                let scroll_closes_cb = Rc::clone(&scroll_closes_c);
                let cb = EventHandler::new(move |()| {
                    scroll_closes_cb.set(scroll_closes_cb.get() + 1);
                });
                let handle = use_floating_layer_with_host(host, true, spec, Some(cb));
                *captured_c.borrow_mut() = Some(handle);
                rsx! {}
            },
            (),
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        let handle = captured.borrow().expect("floating handle");
        assert_eq!(LAST_MODE.with(Cell::get), FloatingUpdateMode::Pull);
        assert_eq!(handle.readiness(), FloatingReadiness::Ready);
        let dom_style = handle.wrapper_style();
        assert!(
            dom_style.contains("transform: translate(24px, 48px);"),
            "TransformTranslate expected, got: {dom_style}"
        );

        // Arm focus-scroll guard: scroll repositions instead of closing.
        handle.arm_focus_scroll_guard();
        let on_event = EVENT_CB.with(|s| s.borrow().clone()).expect("event cb");
        on_event(OverlayFloatingAutoUpdateEvent::Scroll);
        assert_eq!(scroll_closes.get(), 0, "guarded scroll must not close");

        // Flush next-frame callback to disarm focus-scroll guard, then scroll closes.
        let frames: Vec<FrameCb> = FRAME_CBS.with(|q| std::mem::take(&mut *q.borrow_mut()));
        for f in frames {
            f();
        }
        on_event(OverlayFloatingAutoUpdateEvent::Scroll);
        assert_eq!(scroll_closes.get(), 1, "unguarded scroll must invoke on_scroll_close");

        // 2. HostPush mode + ExplicitLeftTop (Canvas lane)
        COORD_MODE.with(|m| m.set(FloatingWrapperCoordinateMode::ExplicitLeftTop));
        COMPUTED.with(|c| *c.borrow_mut() = None);
        FRAME_CBS.with(|q| q.borrow_mut().clear());

        let captured_push: Rc<RefCell<Option<FloatingHandle>>> = Rc::new(RefCell::new(None));
        let captured_push_c = Rc::clone(&captured_push);
        let mut dom_push = VirtualDom::new_with_props(
            move |()| {
                let spec = FloatingMonitorSpec::new_with_host(host, "anchor-2", "content-2")
                    .with_update_mode(FloatingUpdateMode::HostPush)
                    .with_arrow_dimensions(Some((10.0, 5.0)));
                let handle = use_floating_layer_with_host(host, true, spec, None);
                *captured_push_c.borrow_mut() = Some(handle);
                rsx! {}
            },
            (),
        );
        dom_push.rebuild_in_place();
        dom_push.render_immediate(&mut dioxus::core::NoOpMutations);

        let push_handle = captured_push.borrow().expect("push handle");
        assert_eq!(LAST_MODE.with(Cell::get), FloatingUpdateMode::HostPush);
        assert_eq!(push_handle.readiness(), FloatingReadiness::Measuring);
        assert!(
            FRAME_CBS.with(|q| q.borrow().is_empty()),
            "HostPush must not schedule pull refresh frame"
        );

        // Host pushes resolved placement.
        let on_push = PUSH_CB.with(|s| s.borrow().clone()).expect("push cb");
        on_push(sample_placement(120.0, 64.0, FloatingPositionMethod::Fixed));
        assert_eq!(push_handle.readiness(), FloatingReadiness::Ready);

        let canvas_style = push_handle.wrapper_style();
        assert!(
            canvas_style.contains("left: 120px; top: 64px;"),
            "ExplicitLeftTop expected, got: {canvas_style}"
        );
        assert!(
            !canvas_style.contains("transform: translate"),
            "ExplicitLeftTop must not emit transform: translate"
        );
    }

    #[test]
    fn zero_size_apply_placement_preserves_none_and_seeded_available_vars() {
        let host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            NOOP_HOST.announce(),
        );
        let captured: Rc<RefCell<Option<FloatingHandle>>> = Rc::new(RefCell::new(None));
        let captured_c = Rc::clone(&captured);

        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let spec = FloatingMonitorSpec::new_with_host(host, "anchor-zero", "content-zero")
                    .with_update_mode(FloatingUpdateMode::HostPush);
                let handle = use_floating_layer_with_host(host, true, spec, None);
                *captured_c.borrow_mut() = Some(handle);
                rsx! {}
            },
            (),
        );
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);

        let handle = captured.borrow().expect("floating handle");
        let zero_geom = GeometryVars::new(
            "navigation-menu",
            10.0,
            20.0,
            0.0,
            0.0,
            0.0,
            0.0,
            80.0,
            32.0,
            0.0,
            0.0,
        );
        let zero_placement = FloatingPlacement::new(
            PlacementSide::Bottom,
            PlacementAlign::Start,
            zero_geom,
            FloatingArrowPosition::default(),
            false,
        )
        .with_position_method(FloatingPositionMethod::Fixed);

        assert!(!handle.apply_placement(zero_placement.clone()));
        assert_eq!(handle.readiness(), FloatingReadiness::Measuring);
        assert!(
            handle.placement().is_none(),
            "0x0 measurement must not commit placement = Some(0x0)"
        );
        let seeded = handle.unprefixed_css_custom_properties();
        assert!(
            seeded.contains("--available-width: 100vw;")
                && seeded.contains("--available-height: 100vh;"),
            "seeded 100vw/100vh must remain intact on 0x0 measurement, got: {seeded}"
        );

        // Once positive placement commits, a transient 0x0 measurement preserves Ready placement.
        let positive = sample_placement(40.0, 80.0, FloatingPositionMethod::Fixed);
        assert!(handle.apply_placement(positive.clone()));
        assert_eq!(handle.readiness(), FloatingReadiness::Ready);
        assert_eq!(handle.placement(), Some(positive.clone()));

        assert!(handle.apply_placement(zero_placement));
        assert_eq!(handle.readiness(), FloatingReadiness::Ready);
        assert_eq!(handle.placement(), Some(positive));
    }
}
