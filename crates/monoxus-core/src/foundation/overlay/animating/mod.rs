//! Host-neutral popup auto-resize morphing, viewport `[data-previous]` cross-fade snapshot
//! orchestration, and trigger-switch transition coordination backed by [`HostHandle`].

use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::foundation::overlay::floating::{PlacementSide, Size};
pub use ui_sdk::foundation::overlay::viewport::*;

use crate::foundation::{
    overlay::{FloatingHandle, FloatingReadiness},
    state::sync_signal,
};
use crate::host::{HostGuard, HostHandle, HostSubtreeSnapshot};

/// Computes the CSS `data-activation-direction` token string (`"left"`, `"right"`,
/// `"up"`, `"down"`, or `"right down"` etc.) between two trigger elements using
/// `host.overlay_pointer().element_rect(...)` and `ui_sdk`'s `5px` tolerance.
pub fn compute_activation_direction_with_host(
    host: HostHandle,
    prev_trigger_id: &str,
    next_trigger_id: &str,
) -> Option<String> {
    if prev_trigger_id.is_empty()
        || next_trigger_id.is_empty()
        || prev_trigger_id == next_trigger_id
    {
        return None;
    }
    let pointer = host.overlay_pointer();
    let prev = pointer.element_rect(prev_trigger_id).map(|r| {
        (
            r.x as f32 + r.width as f32 / 2.0,
            r.y as f32 + r.height as f32 / 2.0,
        )
    })?;
    let next = pointer.element_rect(next_trigger_id).map(|r| {
        (
            r.x as f32 + r.width as f32 / 2.0,
            r.y as f32 + r.height as f32 / 2.0,
        )
    })?;
    compute_activation_direction_from_centers(prev.0, prev.1, next.0, next.1)
}

fn format_px_value(v: f32) -> String {
    let rounded = (v * 100.0).ceil() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-4 {
        format!("{}px", rounded.round() as i64)
    } else {
        format!("{rounded}px")
    }
}

fn write_positioner_size_imperative(host: HostHandle, positioner_id: Option<&str>, size: Size) {
    if let Some(pos_id) = positioner_id.filter(|id| !id.is_empty()) {
        let w = format_px_value(size.width());
        let h = format_px_value(size.height());
        let anim = host.overlay_animating();
        anim.set_style_property(pos_id, "--positioner-width", &w);
        anim.set_style_property(pos_id, "--positioner-height", &h);
    }
}

fn write_popup_size_imperative(host: HostHandle, popup_id: &str, value: PopupSizeValue) {
    if popup_id.is_empty() {
        return;
    }
    let anim = host.overlay_animating();
    match value {
        PopupSizeValue::Auto => {
            anim.set_style_property(popup_id, "--popup-width", "auto");
            anim.set_style_property(popup_id, "--popup-height", "auto");
        }
        PopupSizeValue::Fixed(size) => {
            let w = format_px_value(size.width());
            let h = format_px_value(size.height());
            anim.set_style_property(popup_id, "--popup-width", &w);
            anim.set_style_property(popup_id, "--popup-height", &h);
        }
    }
}

/// Zero-overhead `Copy` handle returned by [`use_popup_auto_resize_with_host`].
#[derive(Clone, Copy, PartialEq)]
pub struct PopupAutoResizeHandle {
    host: HostHandle,
    state: Signal<PopupAutoResizeState>,
    floating: Option<FloatingHandle>,
    frame_guard: CopyValue<Option<HostGuard>>,
    anim_guard: CopyValue<Option<HostGuard>>,
    alive: CopyValue<bool>,
}

impl PopupAutoResizeHandle {
    pub fn state(&self) -> PopupAutoResizeState {
        *self.state.read()
    }

    /// Formats `--popup-width: ...; --popup-height: ...;` CSS custom properties.
    pub fn size_vars(&self) -> Option<String> {
        self.state.read().format_popup_size_vars()
    }

    /// Alias for [`Self::size_vars`].
    pub fn popup_size_vars(&self) -> Option<String> {
        self.size_vars()
    }

    /// Formats `--positioner-width: ...; --positioner-height: ...;` CSS custom properties.
    pub fn positioner_size_vars(&self) -> Option<String> {
        self.state.read().format_positioner_size_vars()
    }

    pub fn committed_size(&self) -> Option<Size> {
        self.state.read().committed_size()
    }

    pub fn previous_size(&self) -> Option<Size> {
        self.state.read().previous_size()
    }

    pub fn is_transitioning(&self) -> bool {
        self.state.read().is_transitioning()
    }

    /// Returns `true` once `Positioner` has reached `FloatingReadiness::Ready` AND
    /// `auto_resize` has committed explicit `--positioner-width` / `--positioner-height`
    /// dimensions.
    pub fn has_positioner_dimensions(&self) -> bool {
        let floating_ready = self
            .floating
            .map(|fl| fl.readiness() == FloatingReadiness::Ready)
            .unwrap_or(true);
        floating_ready && self.state.read().committed_size().is_some()
    }

    /// Returns Base UI's side-aware `Popup` anchoring style when `has_viewport` is true
    /// and the positioner has committed explicit dimensions (never while `Positioner` is
    /// unmeasured `0px` in `FloatingReadiness::Measuring`).
    pub fn anchoring_style(
        &self,
        side: PlacementSide,
        is_rtl: bool,
        has_viewport: bool,
    ) -> Option<&'static str> {
        if !has_viewport || !self.has_positioner_dimensions() {
            return None;
        }
        popup_anchoring_style(side, is_rtl)
    }

    pub fn cancel_guards(&self) {
        let mut fg = self.frame_guard;
        let _ = fg.try_write().map(|mut g| g.take());
        let mut ag = self.anim_guard;
        let _ = ag.try_write().map(|mut g| g.take());
    }

    pub fn reset(&self) {
        self.cancel_guards();
        let mut st = self.state;
        if let Ok(mut w) = st.try_write()
            && (*w != PopupAutoResizeState::new() || w.committed_size().is_some())
        {
            w.reset();
        }
    }

    /// Measures `popup_id` unconstrained and drives the two-frame `--popup-width/height`
    /// and `--positioner-width/height` resize choreography.
    pub fn measure_and_transition(
        &self,
        popup_id: &str,
        positioner_id: Option<&str>,
        previous_id: Option<&str>,
        current_id: Option<&str>,
        floating: Option<FloatingHandle>,
    ) {
        if !self.alive.try_read().is_ok_and(|a| *a) {
            return;
        }
        let Some(measured) = self.host.overlay_animating().measure_popup_unconstrained(
            popup_id,
            positioner_id,
            previous_id,
            current_id,
        ) else {
            return;
        };

        self.cancel_guards();

        let step = {
            let mut st = self.state;
            let Ok(mut w) = st.try_write() else {
                return;
            };
            w.record_measurement(measured)
        };

        match step {
            PopupAutoResizeStep::InitialOpen { size } => {
                write_positioner_size_imperative(self.host, positioner_id, size);
                write_popup_size_imperative(self.host, popup_id, PopupSizeValue::Auto);
                if let Some(fl) = floating
                    && fl.readiness() == FloatingReadiness::Ready
                {
                    fl.recalculate_sync();
                }
            }
            PopupAutoResizeStep::Switch {
                from,
                to,
                generation,
            } => {
                write_popup_size_imperative(self.host, popup_id, PopupSizeValue::Fixed(from));
                write_positioner_size_imperative(self.host, positioner_id, to);
                if let Some(fl) = floating {
                    fl.recalculate_sync();
                }

                let handle = *self;
                let pid = popup_id.to_owned();
                if let Some(guard) = self.host.clock().schedule_next_frame(Rc::new(move || {
                    if !handle.alive.try_read().is_ok_and(|a| *a) {
                        return;
                    }
                    let committed = {
                        let mut st = handle.state;
                        st.try_write()
                            .map(|mut w| w.commit_animation_frame(generation))
                            .unwrap_or(false)
                    };
                    if !committed {
                        return;
                    }
                    write_popup_size_imperative(handle.host, &pid, PopupSizeValue::Fixed(to));

                    // Wait one animation frame for the host to start the width/height
                    // transition before arming `watch_animations_finish`.
                    let handle_watch = handle;
                    let pid_watch = pid.clone();
                    if let Some(guard2) =
                        handle.host.clock().schedule_next_frame(Rc::new(move || {
                            if !handle_watch.alive.try_read().is_ok_and(|a| *a) {
                                return;
                            }
                            if handle_watch
                                .state
                                .try_peek()
                                .is_ok_and(|s| s.generation() != generation)
                            {
                                return;
                            }
                            let handle_done = handle_watch;
                            let pid_done = pid_watch.clone();
                            let watcher =
                                handle_watch.host.overlay_animating().watch_animations_finish(
                                    &pid_watch,
                                    Rc::new(move || {
                                        if !handle_done.alive.try_read().is_ok_and(|a| *a) {
                                            return;
                                        }
                                        let finished = {
                                            let mut st = handle_done.state;
                                            st.try_write()
                                                .map(|mut w| w.finish_transition(generation))
                                                .unwrap_or(false)
                                        };
                                        if finished {
                                            write_popup_size_imperative(
                                                handle_done.host,
                                                &pid_done,
                                                PopupSizeValue::Auto,
                                            );
                                        }
                                    }),
                                );
                            let mut ag = handle_watch.anim_guard;
                            let _ = ag.try_write().map(|mut g| *g = watcher);
                        }))
                    {
                        let mut fg = handle.frame_guard;
                        let _ = fg.try_write().map(|mut g| *g = Some(guard2));
                    }
                })) {
                    let mut fg = self.frame_guard;
                    let _ = fg.try_write().map(|mut g| *g = Some(guard));
                }
            }
        }
    }
}

/// Shared host-neutral popup auto-resize hook driven by
/// `(is_open, is_present, content_key, popup_id, positioner_id)`.
#[allow(clippy::too_many_arguments)]
pub fn use_popup_auto_resize_with_host(
    host: HostHandle,
    is_open: bool,
    is_present: bool,
    content_key: String,
    popup_id: String,
    positioner_id: Option<String>,
    previous_id: Option<String>,
    current_id: Option<String>,
    floating: Option<FloatingHandle>,
) -> PopupAutoResizeHandle {
    let mut state = use_signal(PopupAutoResizeState::new);
    let mut prev_content_key = use_hook(|| CopyValue::new(Option::<String>::None));
    let frame_guard = use_hook(|| CopyValue::new(Option::<HostGuard>::None));
    let anim_guard = use_hook(|| CopyValue::new(Option::<HostGuard>::None));
    let mut alive = use_hook(|| CopyValue::new(true));

    let handle = PopupAutoResizeHandle {
        host,
        state,
        floating,
        frame_guard,
        anim_guard,
        alive,
    };

    // Synchronously lock `--popup-width`/`--popup-height` to `Fixed(committed)` during render
    // when `content_key` changes while open (mirroring `use_popup_viewport_with_host`) so Frame 0
    // never flashes `auto` before `use_effect` runs `measure_and_transition`.
    if !is_present {
        let _ = prev_content_key.try_write().map(|mut g| g.take());
    } else if is_open {
        let prev_key = prev_content_key.try_read().ok().and_then(|g| g.clone());
        match prev_key {
            None => {
                let _ = prev_content_key
                    .try_write()
                    .map(|mut w| *w = Some(content_key.clone()));
            }
            Some(ref prev) if prev != &content_key => {
                let _ = prev_content_key
                    .try_write()
                    .map(|mut w| *w = Some(content_key.clone()));
                if let Ok(cur_state) = state.try_peek().map(|g| *g)
                    && let Some(committed) = cur_state.committed_size()
                {
                    handle.cancel_guards();
                    let mut locked_state = cur_state;
                    let _ = locked_state.record_measurement(committed);
                    sync_signal(&mut state, locked_state);
                }
            }
            Some(_) => {}
        }
    }

    let h_eff = handle;
    let prev_id_eff = previous_id;
    let cur_id_eff = current_id;
    let floating_ready = floating
        .map(|fl| fl.readiness() == FloatingReadiness::Ready)
        .unwrap_or(true);
    use_effect(use_reactive(
        (
            &is_open,
            &is_present,
            &floating_ready,
            &content_key,
            &popup_id,
            &positioner_id,
        ),
        move |(open, present, ready, _key, pid, pos_id)| {
            if !present {
                h_eff.reset();
                return;
            }
            if open && ready && !pid.is_empty() {
                h_eff.measure_and_transition(
                    &pid,
                    pos_id.as_deref(),
                    prev_id_eff.as_deref(),
                    cur_id_eff.as_deref(),
                    floating,
                );
            }
        },
    ));

    let h_drop = handle;
    use_drop(move || {
        if let Ok(mut w) = alive.try_write() {
            *w = false;
        }
        h_drop.cancel_guards();
    });

    handle
}

/// Render state returned by [`use_popup_viewport_with_host`] for rendering `[data-previous]`
/// and keyed `[data-current]` inside `*Viewport` components.
#[derive(Clone, Debug, PartialEq)]
pub struct PopupViewportRenderState {
    pub current_id: String,
    pub previous_id: String,
    pub content_key: String,
    pub is_transitioning: bool,
    pub show_previous: bool,
    pub previous_style: String,
    pub previous_ending_style: Option<&'static str>,
    pub current_starting_style: Option<&'static str>,
}

/// Shared host-neutral viewport snapshot & directional transition hook.
///
/// Captures a detached ID-stripped child snapshot of `{viewport_id}-current`, mounts it
/// into an empty leaf `[data-previous]` node during content switches (avoiding Dioxus VDOM
/// diff collisions), choreographs frame-0 `data-starting-style` -> rAF `data-ending-style`,
/// and cleans up via `host.overlay_animating().watch_animations_finish(&current_id, ...)`
/// and `clear_children_snapshot(&previous_id)` on rapid switch, settlement, and unmount.
pub fn use_popup_viewport_with_host(
    host: HostHandle,
    viewport_id: &str,
    is_open: bool,
    is_present: bool,
    content_key: String,
    previous_size_hint: Option<Size>,
) -> PopupViewportRenderState {
    let current_id = format!("{viewport_id}-current");
    let previous_id = format!("{viewport_id}-previous");

    let mut captured_snapshot = use_hook(|| CopyValue::new(Option::<HostSubtreeSnapshot>::None));
    let mut active_prev_snapshot =
        use_hook(|| CopyValue::new(Option::<HostSubtreeSnapshot>::None));
    let mut last_measured_size = use_hook(|| CopyValue::new(Option::<Size>::None));
    let mut active_prev_size = use_signal(|| Option::<Size>::None);
    let mut prev_content_key = use_hook(|| CopyValue::new(Option::<String>::None));
    let mut is_transitioning = use_signal(|| false);
    let mut show_starting_style = use_signal(|| false);
    let mut transition_gen = use_hook(|| CopyValue::new(0_u64));
    let mut frame_guard = use_hook(|| CopyValue::new(Option::<HostGuard>::None));
    let mut anim_guard = use_hook(|| CopyValue::new(Option::<HostGuard>::None));
    let mut alive = use_hook(|| CopyValue::new(true));

    if !is_present {
        let _ = frame_guard.try_write().map(|mut g| g.take());
        let _ = anim_guard.try_write().map(|mut g| g.take());
        let _ = captured_snapshot.try_write().map(|mut g| g.take());
        let had_prev = active_prev_snapshot
            .try_write()
            .ok()
            .and_then(|mut g| g.take())
            .is_some();
        if had_prev {
            host.overlay_animating()
                .clear_children_snapshot(&previous_id);
        }
        let _ = prev_content_key.try_write().map(|mut g| g.take());
        let _ = last_measured_size.try_write().map(|mut g| g.take());
        sync_signal(&mut active_prev_size, None);
        sync_signal(&mut is_transitioning, false);
        sync_signal(&mut show_starting_style, false);
    } else if is_open {
        let prev_key = prev_content_key.try_read().ok().and_then(|g| g.clone());
        match prev_key {
            None => {
                let _ = prev_content_key
                    .try_write()
                    .map(|mut w| *w = Some(content_key.clone()));
            }
            Some(ref prev) if prev != &content_key => {
                let _ = prev_content_key
                    .try_write()
                    .map(|mut w| *w = Some(content_key.clone()));
                let _ = frame_guard.try_write().map(|mut g| g.take());
                let _ = anim_guard.try_write().map(|mut g| g.take());
                host.overlay_animating()
                    .clear_children_snapshot(&previous_id);

                let snap = captured_snapshot
                    .try_write()
                    .ok()
                    .and_then(|mut g| g.take());
                let snap_size = previous_size_hint
                    .or_else(|| last_measured_size.try_read().ok().and_then(|g| *g))
                    .or_else(|| host.overlay_animating().element_offset_size(&current_id));

                if let Some(snap) = snap {
                    let _ = transition_gen
                        .try_write()
                        .map(|mut g| *g = g.wrapping_add(1));
                    let _ = active_prev_snapshot.try_write().map(|mut w| *w = Some(snap));
                    sync_signal(&mut active_prev_size, snap_size);
                    sync_signal(&mut is_transitioning, true);
                    sync_signal(&mut show_starting_style, true);
                } else {
                    let _ = active_prev_snapshot.try_write().map(|mut g| g.take());
                    sync_signal(&mut active_prev_size, None);
                    sync_signal(&mut is_transitioning, false);
                    sync_signal(&mut show_starting_style, false);
                }
            }
            Some(_) => {}
        }
    }

    let cur_id_eff = current_id.clone();
    let prev_id_eff = previous_id.clone();
    let transitioning_now = is_transitioning();
    use_effect(use_reactive(
        (&is_open, &is_present, &content_key, &transitioning_now),
        move |(open, present, _key, transitioning)| {
            if !present {
                return;
            }
            if transitioning {
                if let Some(snap) = active_prev_snapshot.try_read().ok().and_then(|g| g.clone()) {
                    let _ = host
                        .overlay_animating()
                        .mount_children_snapshot(&prev_id_eff, &snap);
                }
                // Capture newly mounted `[data-current]` immediately so rapid mid-flight
                // T1 -> T2 -> T3 switches have T2 ready for the next `[data-previous]`.
                if let Some(next_snap) = host
                    .overlay_animating()
                    .capture_children_snapshot(&cur_id_eff)
                {
                    let _ = captured_snapshot
                        .try_write()
                        .map(|mut w| *w = Some(next_snap));
                }
                if let Some(size) = host.overlay_animating().element_offset_size(&cur_id_eff)
                    && size.width() > 0.0
                    && size.height() > 0.0
                {
                    let _ = last_measured_size.try_write().map(|mut w| *w = Some(size));
                }

                let expected_gen = transition_gen.try_read().map(|g| *g).unwrap_or(0);
                let cur_id_raf = cur_id_eff.clone();
                let prev_id_raf = prev_id_eff.clone();
                if let Some(guard) = host.clock().schedule_next_frame(Rc::new(move || {
                    if !alive.try_read().is_ok_and(|a| *a)
                        || transition_gen.try_read().map(|g| *g).unwrap_or(0) != expected_gen
                    {
                        return;
                    }
                    let mut show_starting = show_starting_style;
                    sync_signal(&mut show_starting, false);

                    let cur_id_watch = cur_id_raf.clone();
                    let prev_id_watch = prev_id_raf.clone();
                    if let Some(guard2) = host.clock().schedule_next_frame(Rc::new(move || {
                        if !alive.try_read().is_ok_and(|a| *a)
                            || transition_gen.try_read().map(|g| *g).unwrap_or(0) != expected_gen
                        {
                            return;
                        }
                        let cur_id_done = cur_id_watch.clone();
                        let prev_id_done = prev_id_watch.clone();
                        let watcher = host.overlay_animating().watch_animations_finish(
                            &cur_id_watch,
                            Rc::new(move || {
                                if !alive.try_read().is_ok_and(|a| *a)
                                    || transition_gen.try_read().map(|g| *g).unwrap_or(0)
                                        != expected_gen
                                {
                                    return;
                                }
                                let mut prev_snap = active_prev_snapshot;
                                let _ = prev_snap.try_write().map(|mut g| g.take());
                                host.overlay_animating()
                                    .clear_children_snapshot(&prev_id_done);
                                let mut prev_size = active_prev_size;
                                let mut transitioning_sig = is_transitioning;
                                let mut starting_sig = show_starting_style;
                                sync_signal(&mut prev_size, None);
                                sync_signal(&mut transitioning_sig, false);
                                sync_signal(&mut starting_sig, false);
                                if let Some(settled) = host
                                    .overlay_animating()
                                    .capture_children_snapshot(&cur_id_done)
                                {
                                    let mut cap = captured_snapshot;
                                    let _ = cap.try_write().map(|mut w| *w = Some(settled));
                                }
                            }),
                        );
                        let mut ag = anim_guard;
                        let _ = ag.try_write().map(|mut g| *g = watcher);
                    })) {
                        let mut fg = frame_guard;
                        let _ = fg.try_write().map(|mut g| *g = Some(guard2));
                    }
                })) {
                    let _ = frame_guard.try_write().map(|mut g| *g = Some(guard));
                }
            } else if open {
                if let Some(snap) = host
                    .overlay_animating()
                    .capture_children_snapshot(&cur_id_eff)
                {
                    let _ = captured_snapshot.try_write().map(|mut w| *w = Some(snap));
                }
                if let Some(size) = host.overlay_animating().element_offset_size(&cur_id_eff)
                    && size.width() > 0.0
                    && size.height() > 0.0
                {
                    let _ = last_measured_size.try_write().map(|mut w| *w = Some(size));
                }
            }
        },
    ));

    let prev_id_drop = previous_id.clone();
    use_drop(move || {
        if let Ok(mut w) = alive.try_write() {
            *w = false;
        }
        let _ = frame_guard.try_write().map(|mut g| g.take());
        let _ = anim_guard.try_write().map(|mut g| g.take());
        let _ = captured_snapshot.try_write().map(|mut g| g.take());
        let _ = active_prev_snapshot.try_write().map(|mut g| g.take());
        host.overlay_animating()
            .clear_children_snapshot(&prev_id_drop);
    });

    let starting = show_starting_style();
    let show_previous = transitioning_now;
    let previous_style = match active_prev_size() {
        Some(size) => format!(
            "position: absolute; --popup-width: {}; --popup-height: {};",
            format_px_value(size.width()),
            format_px_value(size.height()),
        ),
        None => "position: absolute;".to_owned(),
    };

    let render_key = transition_gen.try_read().map(|g| *g).unwrap_or(0);
    PopupViewportRenderState {
        current_id,
        previous_id,
        content_key: render_key.to_string(),
        is_transitioning: transitioning_now,
        show_previous,
        previous_style,
        previous_ending_style: (show_previous && !starting).then_some(""),
        current_starting_style: (transitioning_now && starting).then_some(""),
    }
}

/// Shared host-neutral trigger-switch `data-instant="trigger-change"` coordinator for
/// `Popover`, `PreviewCard`, `Tooltip`, and `Menu`.
///
/// Mirrors Base UI's `useTriggerSwitchTransition`:
/// - On trigger switch while open: clears `instant` immediately so Positioner/Popup animate,
///   then watches `positioner_id` via `host.overlay_animating().watch_animations_finish`
///   and restores `TriggerChange` ONLY after move animations finish if still open.
/// - On close or unmount: aborts any pending watcher and clears `TriggerChange`.
pub fn use_trigger_switch_transition_with_host(
    host: HostHandle,
    is_open: bool,
    active_trigger_id: String,
    positioner_id: String,
    on_clear_instant: Rc<dyn Fn()>,
    on_restore_trigger_change: Rc<dyn Fn()>,
) {
    let mut prev_open = use_hook(|| CopyValue::new(false));
    let mut prev_trigger_id = use_hook(|| CopyValue::new(Option::<String>::None));
    let mut switch_gen = use_hook(|| CopyValue::new(0_u64));
    let mut frame_guard = use_hook(|| CopyValue::new(Option::<HostGuard>::None));
    let mut anim_guard = use_hook(|| CopyValue::new(Option::<HostGuard>::None));
    let mut open_slot = use_hook(|| CopyValue::new(is_open));
    let mut alive = use_hook(|| CopyValue::new(true));

    open_slot.set(is_open);

    let was_open = prev_open.try_read().map(|g| *g).unwrap_or(false);
    let mut trigger_switched = false;

    if !is_open {
        if was_open {
            let _ = prev_open.try_write().map(|mut w| *w = false);
            let _ = prev_trigger_id.try_write().map(|mut w| *w = None);
            let _ = switch_gen.try_write().map(|mut g| *g = g.wrapping_add(1));
            let _ = frame_guard.try_write().map(|mut g| g.take());
            let _ = anim_guard.try_write().map(|mut g| g.take());
            on_clear_instant();
        }
    } else if !was_open {
        let _ = prev_open.try_write().map(|mut w| *w = true);
        let _ = prev_trigger_id
            .try_write()
            .map(|mut w| *w = Some(active_trigger_id.clone()));
    } else {
        let prev_tid = prev_trigger_id.try_read().ok().and_then(|g| g.clone());
        if prev_tid.as_deref() != Some(active_trigger_id.as_str()) && !active_trigger_id.is_empty()
        {
            let _ = prev_trigger_id
                .try_write()
                .map(|mut w| *w = Some(active_trigger_id.clone()));
            let _ = switch_gen.try_write().map(|mut g| *g = g.wrapping_add(1));
            let _ = frame_guard.try_write().map(|mut g| g.take());
            let _ = anim_guard.try_write().map(|mut g| g.take());
            on_clear_instant();
            trigger_switched = true;
        }
    }

    let current_gen = switch_gen.try_read().map(|g| *g).unwrap_or(0);
    let restore_cb = Rc::clone(&on_restore_trigger_change);
    use_effect(use_reactive(
        (&trigger_switched, &current_gen, &positioner_id),
        move |(switched, expected_gen, pos_id)| {
            if !switched || pos_id.is_empty() {
                return;
            }
            let restore_after = Rc::clone(&restore_cb);
            if let Some(guard) = host.clock().schedule_next_frame(Rc::new(move || {
                if !alive.try_read().is_ok_and(|a| *a)
                    || !open_slot.try_read().is_ok_and(|o| *o)
                    || switch_gen.try_read().map(|g| *g).unwrap_or(0) != expected_gen
                {
                    return;
                }
                let restore_inner = Rc::clone(&restore_after);
                let watcher = host.overlay_animating().watch_animations_finish(
                    &pos_id,
                    Rc::new(move || {
                        if !alive.try_read().is_ok_and(|a| *a)
                            || !open_slot.try_read().is_ok_and(|o| *o)
                            || switch_gen.try_read().map(|g| *g).unwrap_or(0) != expected_gen
                        {
                            return;
                        }
                        restore_inner();
                    }),
                );
                let mut ag = anim_guard;
                let _ = ag.try_write().map(|mut g| *g = watcher);
            })) {
                let _ = frame_guard.try_write().map(|mut g| *g = Some(guard));
            }
        },
    ));

    use_drop(move || {
        if let Ok(mut w) = alive.try_write() {
            *w = false;
        }
        let _ = frame_guard.try_write().map(|mut g| g.take());
        let _ = anim_guard.try_write().map(|mut g| g.take());
    });
}


#[cfg(test)]
mod tests;
