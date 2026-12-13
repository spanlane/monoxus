use std::{
    borrow::Cow,
    collections::HashMap,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use dioxus::prelude::*;
use ui_sdk::{
    agent::{ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, SnapshotValue},
    drawer::{
        DrawerCloseFocusPolicy, DrawerDef, DrawerDirection, DrawerDragPhysics, DrawerMode,
        DrawerOpenFocusPolicy, DrawerSnapPoint, DrawerSnapPointChangeReason, DrawerState,
        DrawerSwipeDirection, MIN_SWIPE_THRESHOLD,
    },
    kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource},
};

use crate::compat::drawer::push_drawer_progress_var;
use monoxus_dom_foundation::{
    agent::{
        ActionDispatcher, DispatchExecResult, SnapshotReader, SurfaceMetaDefaults,
        current_change_context, use_agent_surface,
    },
    foundation::{
        compose::{collect_user_attrs, merge_props, push_attr_opt},
        overlay::{AnyDrawerHandle, DrawerHandleProp, use_overlay_handle_version},
        shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
        state::{
            ControllableConfig, ControllableSignal, sync_signal, use_controllable_signal_config,
        },
    },
};

use super::super::{
    context::{DrawerContext, DrawerNestingContext, try_use_drawer_provider_context},
    runtime::{DrawerRuntime, use_drawer_runtime},
};

static NEXT_DRAWER_NESTING_ID: AtomicU64 = AtomicU64::new(1);

#[allow(clippy::too_many_arguments)]
fn use_drawer_handle_attachment(
    handle: Option<AnyDrawerHandle>,
    root_id: String,
    is_open: bool,
    trigger_id: Option<String>,
    default_trigger_id: Option<String>,
    open_signal: Signal<bool>,
    open_ctl: ControllableSignal<bool>,
    runtime: &DrawerRuntime,
    runtime_sig: Signal<DrawerRuntime>,
) {
    let mut attached: CopyValue<Option<(AnyDrawerHandle, String)>> =
        use_hook(|| CopyValue::new(None));
    let mut applied_default_trigger: CopyValue<bool> = use_hook(|| CopyValue::new(false));

    let needs_rebind = {
        let current = attached.try_read().ok().and_then(|g| g.clone());
        match (&current, &handle) {
            (Some((prev_h, prev_id)), Some(next_h)) => prev_h != next_h || prev_id != &root_id,
            (Some(_), None) | (None, Some(_)) => true,
            (None, None) => false,
        }
    };

    if needs_rebind {
        if let Some((prev_h, prev_id)) = attached.try_write().ok().and_then(|mut g| g.take()) {
            prev_h.set_root_popup_id(&prev_id, None);
            prev_h.detach_root(&prev_id);
        }
        if let Some(ref next_h) = handle {
            let open_sig_cb = open_signal;
            let open_ctl_cb = open_ctl;
            let runtime_sig_cb = runtime_sig;
            next_h.attach_root(
                root_id.clone(),
                Rc::new(move || open_sig_cb.try_peek().map(|v| *v).unwrap_or(false)),
                Rc::new(move |next: bool| {
                    if let Ok(rt) = runtime_sig_cb.try_peek() {
                        rt.clear_pointer_dismiss();
                    }
                    let ctx =
                        ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic);
                    open_ctl_cb.set_with_context(next, ctx);
                }),
            );
            next_h.set_root_popup_id(&root_id, runtime.registered_popup_id_peek());
            runtime.set_attached_handle(Some((next_h.clone(), root_id.clone())));
            attached.set(Some((next_h.clone(), root_id.clone())));
        } else {
            runtime.set_attached_handle(None);
        }
    }

    if let Some(ref tid) = trigger_id
        && !tid.is_empty()
    {
        if let Some(ref h) = handle
            && h.active_trigger_id().as_deref() != Some(tid.as_str())
        {
            h.activate_trigger(tid, false);
        }
        runtime.register_trigger_id(tid);
        runtime.set_restore_focus_target(Some(tid.clone()));
    } else if !applied_default_trigger.try_read().map(|g| *g).unwrap_or(false) {
        if let Ok(mut w) = applied_default_trigger.try_write() {
            *w = true;
        }
        if let Some(ref tid) = default_trigger_id
            && !tid.is_empty()
        {
            if let Some(ref h) = handle
                && h.active_trigger_id().is_none()
                && !h.opened_without_trigger()
            {
                h.activate_trigger(tid, false);
            }
            runtime.register_trigger_id(tid);
            runtime.set_restore_focus_target(Some(tid.clone()));
        }
    }

    if let Some(ref h) = handle {
        h.sync_open_state_for_root(&root_id, is_open);
        if let Some(active_tid) = h.active_trigger_id() {
            runtime.register_trigger_id(&active_tid);
            runtime.set_restore_focus_target(Some(active_tid));
        } else if h.opened_without_trigger() {
            runtime.set_restore_focus_target(None);
        }
    }

    let rt_for_drop = runtime_sig;
    use_drop(move || {
        if let Some((prev_h, prev_id)) = attached.try_write().ok().and_then(|mut g| g.take()) {
            prev_h.set_root_popup_id(&prev_id, None);
            prev_h.detach_root(&prev_id);
        }
        if let Ok(rt) = rt_for_drop.try_peek() {
            rt.set_attached_handle(None);
        }
    });
}

fn use_drawer_agent_surface(
    default_label: String,
    agent: Option<&AgentHints>,
    open_signal: Signal<bool>,
    snap_signal: Signal<Option<DrawerSnapPoint>>,
    open_ctl: ControllableSignal<bool>,
) {
    let is_open = open_signal.try_peek().map(|v| *v).unwrap_or(false);
    let snap_str = snap_signal
        .try_peek()
        .ok()
        .and_then(|v| *v)
        .map(|p| p.id());
    use_agent_surface(
        agent,
        SurfaceMetaDefaults::default(),
        || {
            let mut snapshot =
                ComponentSnapshot::new().with_field("open", SnapshotValue::Bool(is_open));
            if let Some(snap_id) = snap_str {
                snapshot = snapshot.with_field("snap_point", SnapshotValue::text(snap_id));
            }
            AgentSurface::new("drawer", default_label)
                .with_snapshot(snapshot)
                .with_action(ActionDescriptor::new("open", "Open drawer", false))
                .with_action(ActionDescriptor::new("close", "Close drawer", false))
        },
        || {
            let dispatcher: ActionDispatcher =
                Rc::new(move |dispatch| match dispatch.action.as_str() {
                    "open" => {
                        let ctx = current_change_context()
                            .unwrap_or_else(|| ChangeContext::agent(ChangeReason::Open));
                        let outcome = open_ctl.set_with_context(true, ctx);
                        DispatchExecResult::ok()
                            .with_canceled(outcome.is_canceled())
                            .with_expected("open", SnapshotValue::Bool(true))
                    }
                    "close" => {
                        let ctx = current_change_context()
                            .unwrap_or_else(|| ChangeContext::agent(ChangeReason::Close));
                        let outcome = open_ctl.set_with_context(false, ctx);
                        DispatchExecResult::ok()
                            .with_canceled(outcome.is_canceled())
                            .with_expected("open", SnapshotValue::Bool(false))
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unsupported action `{other}`")),
                });
            dispatcher
        },
        || {
            let reader: SnapshotReader = Rc::new(move || {
                let open_now = open_signal.try_peek().map(|v| *v).unwrap_or(false);
                let mut snapshot =
                    ComponentSnapshot::new().with_field("open", SnapshotValue::Bool(open_now));
                if let Some(point) = snap_signal.try_peek().ok().and_then(|v| *v) {
                    snapshot = snapshot.with_field("snap_point", SnapshotValue::text(point.id()));
                }
                snapshot
            });
            reader
        },
    );
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_dismiss_attempt: Option<EventHandler<()>>,
    /// Base UI swipe direction (`Down | Up | Left | Right`); takes precedence over `direction`.
    #[props(default)]
    pub swipe_direction: Option<DrawerSwipeDirection>,
    /// Compat edge direction (`Bottom | Top | Left | Right`); bridged to `swipe_direction`.
    #[props(default)]
    pub direction: Option<DrawerDirection>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub snap_points: Vec<DrawerSnapPoint>,
    /// Controlled active snap point (Base UI prop name; takes precedence over `active_snap_point`).
    #[props(default)]
    pub snap_point: Option<DrawerSnapPoint>,
    /// Controlled active snap point (compat alias).
    #[props(default)]
    pub active_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub default_snap_point: Option<DrawerSnapPoint>,
    /// Restricts flick momentum to advance at most one adjacent snap point per release.
    #[props(default = false)]
    pub snap_to_sequential_points: bool,
    #[props(default)]
    pub on_snap_point_change: Option<EventHandler<Option<DrawerSnapPoint>>>,
    #[props(default)]
    pub on_snap_point_change_details: Option<EventHandler<ChangeEvent<Option<DrawerSnapPoint>>>>,
    #[props(default)]
    pub modal_above: Option<DrawerSnapPoint>,
    /// Compat full-lock toggle blocking Escape, outside press, focus-out, and swipe dismissal.
    #[props(default = true)]
    pub dismissible: bool,
    /// Blocks outside-press and non-modal focus-out dismissal while keeping Escape and swipe active.
    #[props(default = false)]
    pub disable_pointer_dismissal: bool,
    /// Modality mode (`DrawerMode::Modal`, `DrawerMode::NonModal`, or `DrawerMode::TrapFocus`);
    /// accepts `bool` via `From<bool>` (`true -> Modal`, `false -> NonModal`).
    #[props(default, into)]
    pub modal: DrawerMode,
    /// Element focus policy when opening; defaults to [`DrawerOpenFocusPolicy::Popup`].
    #[props(default)]
    pub initial_focus: Option<DrawerOpenFocusPolicy>,
    /// Element focus restoration policy when closing; defaults to [`DrawerCloseFocusPolicy::Trigger`].
    #[props(default)]
    pub final_focus: Option<DrawerCloseFocusPolicy>,
    #[props(default = false)]
    pub should_scale_background: bool,
    #[props(default = false)]
    pub nested: bool,
    #[props(default)]
    pub physics: Option<DrawerDragPhysics>,
    #[props(default, into)]
    pub handle: DrawerHandleProp,
    #[props(default, into)]
    pub trigger_id: Option<String>,
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[component]
pub fn DrawerRoot(props: DrawerRootProps) -> Element {
    let DrawerRootProps {
        id,
        open,
        default_open,
        on_open_change,
        on_open_change_details,
        on_open_change_complete,
        on_dismiss_attempt,
        swipe_direction,
        direction,
        dir,
        snap_points,
        snap_point,
        active_snap_point,
        default_snap_point,
        snap_to_sequential_points,
        on_snap_point_change,
        on_snap_point_change_details,
        modal_above,
        dismissible,
        disable_pointer_dismissal,
        modal,
        initial_focus,
        final_focus,
        should_scale_background,
        nested,
        physics,
        handle,
        trigger_id: trigger_id_prop,
        default_trigger_id,
        agent,
        children,
    } = props;

    let any_handle = handle.as_any().cloned();
    let _handle_version = use_overlay_handle_version(any_handle.as_ref());

    let resolved_swipe_direction = swipe_direction
        .or_else(|| direction.map(DrawerDirection::to_swipe_direction))
        .unwrap_or(DrawerSwipeDirection::Down);
    let resolved_direction = resolved_swipe_direction.to_direction();
    let resolved_dir = use_direction_context(dir);

    let open_ctl = use_controllable_signal_config(
        ControllableConfig::new(open, default_open)
            .with_explicit_default(default_open)
            .with_on_change(on_open_change)
            .with_on_change_details(on_open_change_details)
            .with_component("Drawer")
            .with_prop("open"),
    );
    let open_signal = open_ctl.signal();
    let is_open = open_signal();

    let has_vertical_snaps = resolved_swipe_direction.is_vertical() && !snap_points.is_empty();
    let controlled_snap = if has_vertical_snaps {
        snap_point.or(active_snap_point).map(Some)
    } else {
        None
    };
    let reset_snap_target = if has_vertical_snaps {
        default_snap_point.or_else(|| snap_points.first().copied())
    } else {
        None
    };
    let initial_snap = reset_snap_target;

    let snap_ctl = use_controllable_signal_config(
        ControllableConfig::new(controlled_snap, initial_snap)
            .with_on_change(on_snap_point_change)
            .with_on_change_details(on_snap_point_change_details)
            .with_component("Drawer")
            .with_prop("snap_point"),
    );
    let snap_signal = snap_ctl.signal();
    let current_snap = if has_vertical_snaps { snap_signal() } else { None };

    // Reset active snap point back to default on non-canceled close (and ensure default on reopen).
    let mut prev_open_for_snap = use_hook(|| CopyValue::new(is_open));
    use_effect(use_reactive(
        (&is_open, &reset_snap_target, &has_vertical_snaps),
        move |(open_now, target, vertical_snaps)| {
            let prev = prev_open_for_snap.try_read().map(|g| *g).unwrap_or(false);
            if prev != open_now {
                if vertical_snaps {
                    if !open_now {
                        if snap_ctl.peek() != target {
                            let _ = snap_ctl.set_with_context(
                                target,
                                ChangeContext::new(ChangeReason::Close, ChangeSource::Programmatic),
                            );
                        }
                    } else if !snap_ctl.is_controlled() && snap_ctl.peek().is_none() {
                        let _ = snap_ctl.set_with_context(
                            target,
                            ChangeContext::new(ChangeReason::Open, ChangeSource::Programmatic),
                        );
                    }
                }
                if let Ok(mut w) = prev_open_for_snap.try_write() {
                    *w = open_now;
                }
            }
        },
    ));

    // Nested drawer hierarchy coordination (strictly scoped to Drawer, excluding Dialog/AlertDialog).
    let parent_nesting = use_hook(try_consume_context::<DrawerNestingContext>);
    let provider = use_hook(try_use_drawer_provider_context);
    let own_drawer_id = use_hook(|| NEXT_DRAWER_NESTING_ID.fetch_add(1, Ordering::Relaxed));

    let own_child_counts = use_signal(HashMap::<u64, usize>::new);
    let own_child_presence = use_signal(HashMap::<u64, bool>::new);
    let own_child_frontmost_heights = use_signal(HashMap::<u64, f64>::new);
    let own_child_swiping = use_signal(HashMap::<u64, bool>::new);
    let own_child_swipe_progress = use_signal(HashMap::<u64, f64>::new);

    let parent_nesting_slot = use_hook(|| CopyValue::new(parent_nesting));
    let own_nesting = DrawerNestingContext {
        drawer_id: own_drawer_id,
        parent: parent_nesting_slot,
        child_counts: own_child_counts,
        child_presence: own_child_presence,
        child_frontmost_heights: own_child_frontmost_heights,
        child_swiping: own_child_swiping,
        child_swipe_progress: own_child_swipe_progress,
    };
    use_context_provider(|| own_nesting);

    let is_nested = nested || parent_nesting.is_some();
    let nested_open_count: usize = own_child_counts.read().values().copied().sum();
    let own_has_nested_drawer = own_child_presence.read().values().any(|&present| present);
    let child_frontmost_height = own_child_frontmost_heights
        .read()
        .values()
        .copied()
        .filter(|h| h.is_finite() && *h > 0.0)
        .reduce(f64::max);
    let own_nested_swiping = own_child_swiping.read().values().any(|&s| s);
    let own_nested_swipe_progress = own_child_swipe_progress
        .read()
        .values()
        .copied()
        .fold(0.0_f64, f64::max);

    let popup_height_sig = use_signal(|| 0.0_f64);
    let own_popup_height = *popup_height_sig.read();
    let effective_frontmost_height = child_frontmost_height.unwrap_or(own_popup_height);

    let mut frontmost_height_sig = use_signal(|| effective_frontmost_height);
    sync_signal(&mut frontmost_height_sig, effective_frontmost_height);
    let mut has_nested_drawer_sig = use_signal(|| own_has_nested_drawer);
    sync_signal(&mut has_nested_drawer_sig, own_has_nested_drawer);
    let mut nested_swiping_sig = use_signal(|| own_nested_swiping);
    sync_signal(&mut nested_swiping_sig, own_nested_swiping);
    let mut nested_swipe_progress_sig = use_signal(|| own_nested_swipe_progress);
    sync_signal(&mut nested_swipe_progress_sig, own_nested_swipe_progress);

    let scope_id = use_stable_id(id.map(Cow::Owned));
    let scope = ScopeHandle::root("drawer").child(scope_id);
    let default_label = format!("Drawer {}", scope.token());

    let mut def = DrawerDef::new()
        .with_swipe_direction(resolved_swipe_direction)
        .with_mode(modal)
        .with_dismissible(dismissible)
        .with_disable_pointer_dismissal(disable_pointer_dismissal)
        .with_nested(is_nested)
        .with_should_scale_background(should_scale_background)
        .with_snap_points(snap_points)
        .with_default_snap_point(default_snap_point)
        .with_snap_to_sequential_points(snap_to_sequential_points)
        .with_modal_above(modal_above)
        .with_open_focus(initial_focus.unwrap_or_default())
        .with_close_focus(final_focus.unwrap_or_default());
    if let Some(p) = physics {
        def = def.with_physics(p);
    }

    let mut state = DrawerState::new(scope, def, is_open);
    state.set_nested_open_count(nested_open_count);
    if is_open
        && has_vertical_snaps
        && let Some(point) = current_snap
    {
        let _ = state.set_snap_point(point, DrawerSnapPointChangeReason::Imperative);
    }
    if let Some(ref h) = any_handle {
        for tid in h.registered_trigger_ids() {
            state.dismiss_layer_mut().register_branch(tid);
        }
    }

    let root_id = state.relationships().root_id().to_owned();
    let runtime = use_drawer_runtime(state);
    runtime.set_on_open_change_complete(on_open_change_complete);

    let mut runtime_sig = use_signal(|| runtime.clone());
    if runtime_sig.peek().drawer() != runtime.drawer() {
        runtime_sig.set(runtime.clone());
    }

    use_drawer_handle_attachment(
        any_handle.clone(),
        root_id,
        is_open,
        trigger_id_prop,
        default_trigger_id,
        open_signal,
        open_ctl,
        &runtime,
        runtime_sig,
    );

    let is_ending = runtime.is_popup_ending();
    let is_self_dragging = runtime.is_dragging_reactive();
    let self_drag_offset = runtime.drag_offset_px_reactive();
    let self_swipe_progress = if is_self_dragging {
        runtime.swipe_progress_reactive()
    } else {
        0.0
    };
    let self_nested_swiping = is_self_dragging
        && (self_drag_offset.abs() >= MIN_SWIPE_THRESHOLD || self_swipe_progress > 0.0);

    // Propagate nested drawer count, presence (open || ending), frontmost height, swiping, and progress upward.
    if let Some(parent) = parent_nesting {
        let report_count = is_open.then(|| 1usize.saturating_add(nested_open_count));
        parent.set_child_count(own_drawer_id, report_count);
        parent.set_child_presence(own_drawer_id, is_open || is_ending || own_has_nested_drawer);
        let report_height =
            (is_open && effective_frontmost_height > 0.0).then_some(effective_frontmost_height);
        parent.set_child_frontmost_height(own_drawer_id, report_height);
        parent.set_child_swiping(
            own_drawer_id,
            is_open && (self_nested_swiping || own_nested_swiping),
        );
        let report_progress = if is_open {
            self_swipe_progress.max(own_nested_swipe_progress)
        } else {
            0.0
        };
        parent.set_child_swipe_progress(own_drawer_id, report_progress);
    }

    // Report open presence and top-level visual state to enclosing DrawerProvider.
    // W2-GAP-7: Yield to `DrawerSwipeArea` while an edge swipe-open drag owns progress (`0 -> 1`).
    if let Some(prov) = provider {
        prov.set_drawer_open(own_drawer_id, is_open);
        if !is_nested && !runtime.is_swipe_area_active() {
            if is_open {
                let metrics = runtime.visual_metrics();
                let visual_progress = if is_self_dragging {
                    self_swipe_progress
                } else {
                    metrics.swipe_progress
                };
                let visual_height = if effective_frontmost_height > 0.0 {
                    effective_frontmost_height
                } else {
                    0.0
                };
                prov.set_visual_state(Some(visual_progress), Some(visual_height));
            } else {
                prov.set_visual_state(Some(0.0), Some(0.0));
            }
        }
    }

    use_drop(move || {
        if let Some(parent) = parent_nesting {
            parent.remove_child(own_drawer_id);
        }
        if let Some(prov) = provider {
            prov.remove_drawer(own_drawer_id);
        }
    });

    let mut direction_sig = use_signal(|| resolved_direction);
    sync_signal(&mut direction_sig, resolved_direction);
    let mut swipe_direction_sig = use_signal(|| resolved_swipe_direction);
    sync_signal(&mut swipe_direction_sig, resolved_swipe_direction);
    let mut dir_sig = use_signal(|| resolved_dir);
    sync_signal(&mut dir_sig, resolved_dir);
    let mut dismissible_sig = use_signal(|| dismissible);
    sync_signal(&mut dismissible_sig, dismissible);
    let mut disable_ptr_sig = use_signal(|| disable_pointer_dismissal);
    sync_signal(&mut disable_ptr_sig, disable_pointer_dismissal);
    let mut modal_sig = use_signal(|| modal);
    sync_signal(&mut modal_sig, modal);
    let mut scale_bg_sig = use_signal(|| should_scale_background);
    sync_signal(&mut scale_bg_sig, should_scale_background);
    let mut sequential_sig = use_signal(|| snap_to_sequential_points);
    sync_signal(&mut sequential_sig, snap_to_sequential_points);

    let mut on_dismiss_attempt_slot = use_hook(|| CopyValue::new(on_dismiss_attempt));
    let _ = on_dismiss_attempt_slot
        .try_write()
        .map(|mut w| *w = on_dismiss_attempt);

    let trigger_id = use_signal(|| None);
    let title_id = use_signal(|| None);
    let description_id = use_signal(|| None);
    let mut handle_sig = use_signal(|| any_handle.clone());
    sync_signal(&mut handle_sig, any_handle);

    use_drawer_agent_surface(
        default_label,
        agent.as_ref(),
        open_signal,
        snap_signal,
        open_ctl,
    );

    use_context_provider(|| DrawerContext {
        drawer_id: own_drawer_id,
        runtime: runtime_sig,
        open: open_signal,
        open_ctl,
        direction: direction_sig,
        swipe_direction: swipe_direction_sig,
        dir: dir_sig,
        active_snap_point: snap_signal,
        snap_ctl,
        dismissible: dismissible_sig,
        disable_pointer_dismissal: disable_ptr_sig,
        modal: modal_sig,
        should_scale_background: scale_bg_sig,
        snap_to_sequential_points: sequential_sig,
        trigger_id,
        title_id,
        description_id,
        on_dismiss_attempt: on_dismiss_attempt_slot,
        popup_height: popup_height_sig,
        frontmost_height: frontmost_height_sig,
        has_nested_drawer: has_nested_drawer_sig,
        nested_swiping: nested_swiping_sig,
        nested_swipe_progress: nested_swipe_progress_sig,
        own_nesting,
        parent_nesting,
        provider,
        handle: handle_sig,
    });

    rsx! {
        {children}
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerNestedRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_dismiss_attempt: Option<EventHandler<()>>,
    #[props(default)]
    pub swipe_direction: Option<DrawerSwipeDirection>,
    #[props(default)]
    pub direction: Option<DrawerDirection>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub snap_points: Vec<DrawerSnapPoint>,
    #[props(default)]
    pub snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub active_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub default_snap_point: Option<DrawerSnapPoint>,
    #[props(default = false)]
    pub snap_to_sequential_points: bool,
    #[props(default)]
    pub on_snap_point_change: Option<EventHandler<Option<DrawerSnapPoint>>>,
    #[props(default)]
    pub on_snap_point_change_details: Option<EventHandler<ChangeEvent<Option<DrawerSnapPoint>>>>,
    #[props(default)]
    pub modal_above: Option<DrawerSnapPoint>,
    #[props(default = true)]
    pub dismissible: bool,
    #[props(default = false)]
    pub disable_pointer_dismissal: bool,
    #[props(default, into)]
    pub modal: DrawerMode,
    #[props(default)]
    pub initial_focus: Option<DrawerOpenFocusPolicy>,
    #[props(default)]
    pub final_focus: Option<DrawerCloseFocusPolicy>,
    #[props(default = false)]
    pub should_scale_background: bool,
    #[props(default)]
    pub physics: Option<DrawerDragPhysics>,
    #[props(default, into)]
    pub handle: DrawerHandleProp,
    #[props(default, into)]
    pub trigger_id: Option<String>,
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[component]
pub fn DrawerNestedRoot(props: DrawerNestedRootProps) -> Element {
    rsx! {
        DrawerRoot {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            on_open_change_details: props.on_open_change_details,
            on_open_change_complete: props.on_open_change_complete,
            on_dismiss_attempt: props.on_dismiss_attempt,
            swipe_direction: props.swipe_direction,
            direction: props.direction,
            dir: props.dir,
            snap_points: props.snap_points,
            snap_point: props.snap_point,
            active_snap_point: props.active_snap_point,
            default_snap_point: props.default_snap_point,
            snap_to_sequential_points: props.snap_to_sequential_points,
            on_snap_point_change: props.on_snap_point_change,
            on_snap_point_change_details: props.on_snap_point_change_details,
            modal_above: props.modal_above,
            dismissible: props.dismissible,
            disable_pointer_dismissal: props.disable_pointer_dismissal,
            modal: props.modal,
            initial_focus: props.initial_focus,
            final_focus: props.final_focus,
            should_scale_background: props.should_scale_background,
            nested: true,
            physics: props.physics,
            handle: props.handle,
            trigger_id: props.trigger_id,
            default_trigger_id: props.default_trigger_id,
            agent: props.agent,
            {props.children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerOutletProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Compat background content wrapper that projects `--drawer-progress`, `--drawer-expand`,
/// and a background scale transform when `should_scale_background = true` and the drawer is open.
#[component]
pub fn DrawerOutlet(props: DrawerOutletProps) -> Element {
    let DrawerOutletProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read().clone();
    let outlet = runtime.outlet_attrs();
    let outlet_id = id.unwrap_or_else(|| outlet.id().to_string());

    let mut style_parts = Vec::with_capacity(4);
    push_drawer_progress_var(&mut style_parts, outlet.progress());
    style_parts.push(format!("--drawer-expand: {:.4};", outlet.expand()));
    if outlet.should_scale_background() && runtime.is_open() {
        let scale = (1.0 - 0.04 * outlet.progress()).clamp(0.92, 1.0);
        style_parts.push(format!(
            "transform: scale({scale:.4}); transform-origin: top center;"
        ));
    }
    let base_style = style_parts.join(" ");

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", outlet_id, None, false));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new(
        "data-state",
        outlet.data_state().as_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-open", outlet.data_open());
    push_attr_opt(&mut base, "data-nested-open", outlet.data_nested_open());

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}
