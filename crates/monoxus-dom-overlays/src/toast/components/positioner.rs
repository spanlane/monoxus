use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    browser::spawn_root_task,
    compose::{collect_user_attrs, join_styles, merge_props, push_attr_opt, push_event_handler},
    overlay::{
        FloatingArrowPosition, FloatingCollisionAvoidance, FloatingHandle, FloatingMonitorSpec,
        FloatingPositionMethod, FloatingReadiness, PlacementAlign, PlacementSide, RootBoundary,
        use_floating_layer,
    },
    shared::{Direction, use_direction_context},
    state::sync_signal,
};
use crate::toast::attrs::{ToastPositionerAttrs, ToastPositionerAttrsInput};
use crate::toast::components::provider::use_toast_toaster_id;
use crate::toast::runtime::toast_store_signal;
use crate::toast::types::{
    ToastDirection, ToastId, ToastPhase, ToastPositionerConfig, ToastTransitionStatus,
};

#[derive(Clone, PartialEq)]
struct PositionerLockKey {
    positioner_id: String,
    anchor: Option<String>,
    position_method: FloatingPositionMethod,
    side: PlacementSide,
    align: PlacementAlign,
    side_offset_bits: u32,
    align_offset_bits: u32,
    collision_boundary: Option<String>,
    collision_padding_bits: u32,
    arrow_padding_bits: u32,
    sticky: bool,
    disable_anchor_tracking: bool,
    collision_avoidance: FloatingCollisionAvoidance,
}

/// Context provided by [`ToastPositioner`] to [`crate::toast::ToastArrow`] and
/// [`crate::toast::ToastRoot`].
#[derive(Clone, Copy, PartialEq)]
pub struct ToastPositionerContext {
    pub floating: FloatingHandle,
    pub is_anchored: Signal<bool>,
    pub side: Signal<PlacementSide>,
    pub align: Signal<PlacementAlign>,
    pub anchor_hidden: Signal<bool>,
    pub arrow_x: Signal<Option<f32>>,
    pub arrow_y: Signal<Option<f32>>,
    pub arrow_uncentered: Signal<bool>,
    pub arrow_position: Signal<Option<FloatingArrowPosition>>,
    pub positioner_id: Signal<String>,
}

impl ToastPositionerContext {
    /// Returns whether this positioner currently resolves to an active anchor element.
    pub fn is_anchored(&self) -> bool {
        *self.is_anchored.read()
    }

    /// Returns the currently registered [`crate::toast::ToastArrow`] DOM element ID, if any.
    pub fn arrow_id(&self) -> Option<String> {
        self.floating.arrow_id()
    }

    /// Registers a descendant [`crate::toast::ToastArrow`] DOM element ID with the floating engine.
    pub fn register_arrow(&self, id: impl Into<String>) {
        self.floating.register_arrow_id(id);
    }

    /// Unregisters a descendant [`crate::toast::ToastArrow`] DOM element ID on unmount or ID swap.
    pub fn unregister_arrow(&self, id: &str) {
        self.floating.unregister_arrow_id(id);
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct ToastPositionerProps {
    pub toast_id: ToastId,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub toaster_id: Option<String>,
    #[props(default, into)]
    pub anchor: Option<String>,
    #[props(default)]
    pub position_method: Option<FloatingPositionMethod>,
    #[props(default)]
    pub side: Option<PlacementSide>,
    #[props(default)]
    pub align: Option<PlacementAlign>,
    #[props(default)]
    pub side_offset: Option<f32>,
    #[props(default)]
    pub align_offset: Option<f32>,
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    #[props(default)]
    pub collision_padding: Option<f32>,
    #[props(default)]
    pub arrow_padding: Option<f32>,
    #[props(default)]
    pub sticky: Option<bool>,
    #[props(default)]
    pub disable_anchor_tracking: Option<bool>,
    #[props(default)]
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

fn is_anchor_missing_in_dom(anchor_id: &str) -> bool {
    oxidase::dom::Document::current().is_some_and(|doc| doc.element_by_id(anchor_id).is_none())
}

/// Floating UI positioner anchoring a toast notification to an arbitrary DOM element.
///
/// Resolves configuration with 3-tier precedence (`explicit_prop > toast.positioner_props > defaults`),
/// uses `TransformTranslate` positioning without double arrow offset, preserves `--toast-index` during
/// `Ending` transitions, detects dynamic anchor unmounts (`data-anchor-hidden=""`), re-arms
/// `disable_anchor_tracking` on live updates, and falls back cleanly when unanchored.
#[component]
pub fn ToastPositioner(props: ToastPositionerProps) -> Element {
    let resolved_toaster_id = use_toast_toaster_id(props.toaster_id.as_deref());
    let positioner_id = props.id.clone().unwrap_or_else(|| {
        match resolved_toaster_id.as_deref() {
            Some(tid) => format!("monoxus-toast-positioner-{tid}-{}", props.toast_id.0),
            None => format!("monoxus-toast-positioner-{}", props.toast_id.0),
        }
    });

    let store_sig = toast_store_signal(resolved_toaster_id.as_deref());
    let (toast_pos_cfg, toast_index, transition_status, store_dir) = {
        let store = store_sig.read();
        let item = store.toasts.iter().find(|t| t.id == props.toast_id);
        let metrics = store.item_metrics(props.toast_id);
        let transition_status = item
            .map(|t| {
                if t.phase != ToastPhase::Active {
                    ToastTransitionStatus::Ending
                } else {
                    t.transition_status
                }
            })
            .unwrap_or(ToastTransitionStatus::Active);
        let is_ending = transition_status == ToastTransitionStatus::Ending;
        let toast_index = metrics.map(|m| m.css_toast_index(is_ending)).unwrap_or(0);
        let cfg = item.and_then(|t| t.meta.positioner_props.clone());
        (cfg, toast_index, transition_status, store.config.dir)
    };

    let props_override = ToastPositionerConfig {
        anchor: props.anchor.clone().filter(|a| !a.is_empty()),
        position_method: props.position_method,
        side: props.side,
        align: props.align,
        side_offset: props.side_offset,
        align_offset: props.align_offset,
        collision_boundary: props.collision_boundary.clone().filter(|b| !b.is_empty()),
        collision_padding: props.collision_padding,
        arrow_padding: props.arrow_padding,
        sticky: props.sticky,
        disable_anchor_tracking: props.disable_anchor_tracking,
        collision_avoidance: props.collision_avoidance,
    };
    let resolved = ToastPositionerConfig::resolve_with_override(
        &props_override,
        toast_pos_cfg.as_ref(),
    );

    let effective_anchor = resolved.anchor.clone().filter(|a| !a.is_empty());
    let is_anchored = effective_anchor.is_some();
    let effective_boundary = resolved.collision_boundary.clone().filter(|b| !b.is_empty());

    let context_dir = use_direction_context(None);
    let dir = match store_dir {
        ToastDirection::Auto => context_dir,
        ToastDirection::Ltr => Direction::Ltr,
        ToastDirection::Rtl => Direction::Rtl,
    };

    // W2-GAP-4: Track all resolved placement inputs so live `ToastManager::update` or prop
    // changes re-arm `disable_anchor_tracking` cleanly before re-locking.
    let lock_key = PositionerLockKey {
        positioner_id: positioner_id.clone(),
        anchor: effective_anchor.clone(),
        position_method: resolved.position_method,
        side: resolved.side,
        align: resolved.align,
        side_offset_bits: resolved.side_offset.to_bits(),
        align_offset_bits: resolved.align_offset.to_bits(),
        collision_boundary: effective_boundary.clone(),
        collision_padding_bits: resolved.collision_padding.to_bits(),
        arrow_padding_bits: resolved.arrow_padding.to_bits(),
        sticky: resolved.sticky,
        disable_anchor_tracking: resolved.disable_anchor_tracking,
        collision_avoidance: resolved.collision_avoidance,
    };

    let mut last_lock_key = use_hook(|| CopyValue::new(lock_key.clone()));
    let mut awaiting_recalc = use_hook(|| CopyValue::new(false));
    let mut tracking_locked = use_signal(|| false);
    let mut lock_epoch = use_signal(|| 0_u64);
    let alive = use_hook(|| CopyValue::new(true));
    let anchor_watch_gen = use_hook(|| CopyValue::new(0_u64));
    let anchor_missing_sig = use_signal(|| false);

    let key_changed = last_lock_key
        .try_read()
        .is_ok_and(|prev| *prev != lock_key);
    if key_changed {
        let _ = last_lock_key.try_write().map(|mut w| *w = lock_key);
        let _ = awaiting_recalc.try_write().map(|mut w| *w = true);
        if *tracking_locked.peek() {
            tracking_locked.set(false);
        }
        let next_epoch = lock_epoch.peek().wrapping_add(1);
        lock_epoch.set(next_epoch);
    }

    let is_locked = if key_changed || !is_anchored || !resolved.disable_anchor_tracking {
        false
    } else {
        *tracking_locked.read()
    };

    // Native Blitz portals remain in-place (no VDOM reparenting or CSS Top Layer yet),
    // so resolve Absolute -> Fixed to avoid ancestor `overflow: hidden` clipping.
    // Tracked at spanlane/blitz#62 (ah:01M9SEBWKNA9RX348V8RYCB2NX).
    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
    let effective_position_method = match resolved.position_method {
        FloatingPositionMethod::Absolute | FloatingPositionMethod::Fixed => {
            FloatingPositionMethod::Fixed
        }
    };
    #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
    let effective_position_method = resolved.position_method;

    let mut spec = FloatingMonitorSpec::new(
        effective_anchor.clone().unwrap_or_default(),
        positioner_id.clone(),
    );
    spec.side = resolved.side;
    spec.align = resolved.align;
    spec.direction = dir;
    spec.side_offset = resolved.side_offset;
    spec.align_offset = resolved.align_offset;
    spec.avoid_collisions = true;
    spec.boundary_id = effective_boundary;
    spec.collision_padding = resolved.collision_padding;
    spec.arrow_padding = resolved.arrow_padding;
    spec.hide_when_detached = true;
    spec.sticky = resolved.sticky;
    spec.namespace = Some("toast".to_string());
    spec.position_method = effective_position_method;
    spec.collision_avoidance = Some(resolved.collision_avoidance);
    spec.shift_root_boundary = Some(RootBoundary::LayoutViewport);
    spec.limit_shift = true;
    spec.adaptive_origin = false;
    spec.emit_unprefixed_vars = true;
    spec.include_arrow_height_in_offset = false;

    let active_floating = is_anchored && (!resolved.disable_anchor_tracking || !is_locked);
    let floating = use_floating_layer(active_floating, spec, None);

    // Re-lock `disable_anchor_tracking` strictly after `use_floating_layer` completes a fresh
    // calculation for the current `lock_epoch`.
    let disable_tracking = resolved.disable_anchor_tracking;
    let cur_epoch = *lock_epoch.read();
    let is_ready = floating.readiness() == FloatingReadiness::Ready;
    let placement_for_lock = if is_anchored {
        floating.placement()
    } else {
        None
    };
    use_effect(use_reactive(
        (
            &is_anchored,
            &disable_tracking,
            &is_ready,
            &cur_epoch,
            &placement_for_lock,
        ),
        move |(anchored, disable, ready, _epoch, _placement)| {
            if !anchored || !disable {
                let _ = awaiting_recalc.try_write().map(|mut w| *w = false);
                sync_signal(&mut tracking_locked, false);
                return;
            }
            if *tracking_locked.peek() {
                return;
            }
            if awaiting_recalc.try_read().is_ok_and(|a| *a) {
                if floating.recalculate_sync() {
                    let _ = awaiting_recalc.try_write().map(|mut w| *w = false);
                    sync_signal(&mut tracking_locked, true);
                }
            } else if ready || floating.readiness() == FloatingReadiness::Ready {
                sync_signal(&mut tracking_locked, true);
            }
        },
    ));

    // W2-GAP-2: Detect dynamic anchor unmount when anchored and `!sticky`, preserving last coords.
    let sticky = resolved.sticky;
    use_effect(use_reactive(
        (&effective_anchor, &sticky),
        move |(anchor_opt, is_sticky)| {
            let mut gen_slot = anchor_watch_gen;
            let expected_gen = gen_slot
                .try_write()
                .map(|mut g| {
                    *g = g.wrapping_add(1);
                    *g
                })
                .unwrap_or(0);

            let mut missing_sig = anchor_missing_sig;
            let Some(anchor_id) = anchor_opt.filter(|_| !is_sticky) else {
                sync_signal(&mut missing_sig, false);
                return;
            };

            let initial_missing = is_anchor_missing_in_dom(&anchor_id);
            sync_signal(&mut missing_sig, initial_missing);

            spawn_root_task(async move {
                let mut missing_sig = anchor_missing_sig;
                loop {
                    let _ = oxidase::frame::next_frame().await;
                    if !alive.try_read().is_ok_and(|a| *a)
                        || anchor_watch_gen
                            .try_read()
                            .is_ok_and(|g| *g != expected_gen)
                    {
                        break;
                    }
                    let now_missing = is_anchor_missing_in_dom(&anchor_id);
                    let prev_missing = missing_sig.try_peek().map(|v| *v).unwrap_or(false);
                    if prev_missing != now_missing {
                        sync_signal(&mut missing_sig, now_missing);
                        if !now_missing {
                            floating.refresh();
                        }
                    }
                }
            });
        },
    ));

    use_drop(move || {
        let mut alive_slot = alive;
        let _ = alive_slot.try_write().map(|mut a| *a = false);
        let mut gen_slot = anchor_watch_gen;
        let _ = gen_slot
            .try_write()
            .map(|mut g| *g = g.wrapping_add(1));
    });

    let placement = placement_for_lock;
    let resolved_side = placement
        .as_ref()
        .map(|p| p.side().to_logical(resolved.side, dir))
        .unwrap_or(resolved.side);
    let resolved_align = placement
        .as_ref()
        .map(|p| p.align())
        .unwrap_or(resolved.align);

    let anchor_missing_live = !resolved.sticky
        && effective_anchor
            .as_deref()
            .is_some_and(|anchor_id| placement.is_some() && is_anchor_missing_in_dom(anchor_id));
    let anchor_hidden = if is_anchored && !resolved.sticky {
        placement.as_ref().is_some_and(|p| p.reference_hidden())
            || *anchor_missing_sig.read()
            || anchor_missing_live
    } else {
        false
    };

    let arrow_pos = placement.as_ref().map(|p| *p.arrow());
    let arrow_x_val = arrow_pos.and_then(|a| a.x());
    let arrow_y_val = arrow_pos.and_then(|a| a.y());
    let arrow_uncentered_val = arrow_pos.is_some_and(|a| a.uncentered());

    let mut is_anchored_sig = use_signal(|| is_anchored);
    let mut side_sig = use_signal(|| resolved_side);
    let mut align_sig = use_signal(|| resolved_align);
    let mut anchor_hidden_sig = use_signal(|| anchor_hidden);
    let mut arrow_x_sig = use_signal(|| arrow_x_val);
    let mut arrow_y_sig = use_signal(|| arrow_y_val);
    let mut arrow_uncentered_sig = use_signal(|| arrow_uncentered_val);
    let mut arrow_position_sig = use_signal(|| arrow_pos);
    let mut pos_id_sig = use_signal(|| positioner_id.clone());

    sync_signal(&mut is_anchored_sig, is_anchored);
    sync_signal(&mut side_sig, resolved_side);
    sync_signal(&mut align_sig, resolved_align);
    sync_signal(&mut anchor_hidden_sig, anchor_hidden);
    sync_signal(&mut arrow_x_sig, arrow_x_val);
    sync_signal(&mut arrow_y_sig, arrow_y_val);
    sync_signal(&mut arrow_uncentered_sig, arrow_uncentered_val);
    sync_signal(&mut arrow_position_sig, arrow_pos);
    sync_signal(&mut pos_id_sig, positioner_id.clone());

    use_context_provider(|| ToastPositionerContext {
        floating,
        is_anchored: is_anchored_sig,
        side: side_sig,
        align: align_sig,
        anchor_hidden: anchor_hidden_sig,
        arrow_x: arrow_x_sig,
        arrow_y: arrow_y_sig,
        arrow_uncentered: arrow_uncentered_sig,
        arrow_position: arrow_position_sig,
        positioner_id: pos_id_sig,
    });

    // FM-W2-TO-8: When unanchored, bypass `floating.wrapper_style()` completely so the
    // positioner never stalls in `visibility: hidden; pointer-events: none;`.
    let floating_style = if is_anchored {
        let wrapper_style = floating.wrapper_style();
        let unprefixed_vars = floating.unprefixed_css_custom_properties();
        join_styles([wrapper_style.as_str(), unprefixed_vars.as_str()])
    } else {
        None
    };

    let pos_attrs = ToastPositionerAttrs::from_input(&ToastPositionerAttrsInput {
        side: resolved_side,
        align: resolved_align,
        anchor_hidden,
        toast_index,
        transition_status,
        floating_style,
    });

    let on_internal_mounted = EventHandler::new(move |evt: MountedEvent| {
        if *is_anchored_sig.peek() {
            floating.capture_content(evt.data());
        }
    });

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", positioner_id, None, false));
    base.push(Attribute::new("role", pos_attrs.role, None, false));
    base.push(Attribute::new("data-side", pos_attrs.data_side, None, false));
    base.push(Attribute::new(
        "data-align",
        pos_attrs.data_align,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-anchor-hidden", pos_attrs.data_anchor_hidden);
    push_attr_opt(
        &mut base,
        "style",
        (!pos_attrs.style.is_empty()).then_some(pos_attrs.style),
    );
    push_event_handler::<MountedData>(&mut base, "onmounted", Some(on_internal_mounted));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
