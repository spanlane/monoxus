use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, join_styles, merge_props, push_attr_opt, push_event_handler,
    },
    keyboard::{is_escape_key, is_ime_composing_key},
    overlay::{
        DismissBehavior, FloatingCollisionAvoidance, FloatingPositionMethod, FloatingReadiness,
        GeometryVars, OverlayBranchContext, PlacementAlign, PlacementSide, PresenceState,
        StickyStrategy, use_overlay_branch_provider, use_register_parent_overlay_branches,
    },
    shared::{
        CloseAutoFocusEvent, EscapeKeyDownEvent, FocusOutsideEvent, OpenAutoFocusEvent,
        PointerDownOutsideEvent, use_direction_context,
    },
    state::sync_signal,
};

use crate::combobox::{
    attrs::{
        ComboboxBackdropAttrs, ComboboxListAttrs, ComboboxPopupAttrs, ComboboxPositionerAttrs,
    },
    components::portal::try_use_combobox_portal_context,
    monitors::ComboboxInteractOutsideEvent,
    runtime::use_combobox_context,
    types::InComboboxContentContext,
};

/// Context provided by [`ComboboxPositioner`] to [`ComboboxPopup`] and [`crate::combobox::ComboboxArrow`].
#[derive(Clone, Copy, PartialEq)]
pub struct ComboboxPositionerContext {
    pub side: Signal<PlacementSide>,
    pub align: Signal<PlacementAlign>,
    pub anchor_hidden: Signal<bool>,
    pub arrow_x: Signal<Option<f32>>,
    pub arrow_y: Signal<Option<f32>>,
    pub arrow_uncentered: Signal<bool>,
    pub positioner_id: Signal<String>,
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxBackdropProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn ComboboxBackdrop(props: ComboboxBackdropProps) -> Element {
    let ctx = use_combobox_context();
    let portal_ctx = try_use_combobox_portal_context();

    let backdrop_id = props
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().backdrop_id().to_owned());
    ctx.runtime.set_backdrop_id(Some(backdrop_id.clone()));

    {
        let drop_rt = ctx.runtime.clone();
        let drop_id = backdrop_id.clone();
        use_drop(move || {
            if drop_rt.backdrop_id().as_deref() == Some(drop_id.as_str()) {
                drop_rt.set_backdrop_id(None);
            }
        });
    }

    let effective_keep =
        props.keep_mounted || portal_ctx.as_ref().is_some_and(|p| *p.keep_mounted.read());
    let presence_mounted = ctx.runtime.should_render_content();
    let should_render = props.force_mount || effective_keep || presence_mounted;
    if !should_render {
        return rsx! {};
    }

    let is_open = ctx.runtime.is_open();
    let attrs = ComboboxBackdropAttrs::new(backdrop_id, is_open)
        .with_starting_style(ctx.runtime.data_starting_style().is_some())
        .with_ending_style(ctx.runtime.data_ending_style().is_some());

    let is_hidden = !props.force_mount && (!presence_mounted || ctx.runtime.is_hidden());
    let mut style_parts: Vec<&str> = Vec::with_capacity(2);
    style_parts.push("user-select: none; -webkit-user-select: none;");
    if !is_open {
        style_parts.push("pointer-events: none;");
    }
    let base_style = join_styles(style_parts);

    let mut base = Vec::with_capacity(11);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new("data-combobox-backdrop", "", None, false));
    push_attr_opt(&mut base, "style", base_style);
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("data-state", attrs.data_state_str(), None, false));
    push_attr_opt(&mut base, "data-open", attrs.data_open());
    push_attr_opt(&mut base, "data-closed", attrs.data_closed());
    push_attr_opt(&mut base, "data-starting-style", attrs.data_starting_style());
    push_attr_opt(&mut base, "data-ending-style", attrs.data_ending_style());

    let user = collect_user_attrs(props.class, props.style, props.attributes);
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

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxPositionerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub side: Option<PlacementSide>,
    #[props(default)]
    pub align: Option<PlacementAlign>,
    #[props(default = 0.0)]
    pub side_offset: f32,
    #[props(default = 0.0)]
    pub align_offset: f32,
    #[props(default = 5.0)]
    pub arrow_padding: f32,
    #[props(default = 5.0)]
    pub collision_padding: f32,
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    #[props(default)]
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    #[props(default = true)]
    pub avoid_collisions: bool,
    #[props(default)]
    pub sticky: Option<StickyStrategy>,
    #[props(default = false)]
    pub hide_when_detached: bool,
    #[props(default)]
    pub position_method: Option<FloatingPositionMethod>,
    #[props(default = false)]
    pub disable_anchor_tracking: bool,
    #[props(default, into)]
    pub anchor: Option<String>,
    #[props(default, into)]
    pub custom_anchor: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn ComboboxPositioner(props: ComboboxPositionerProps) -> Element {
    let ctx = use_combobox_context();
    let portal_ctx = try_use_combobox_portal_context();

    let effective_keep =
        props.keep_mounted || portal_ctx.as_ref().is_some_and(|p| *p.keep_mounted.read());
    let positioner_id = props
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().positioner_id().to_owned());

    let next_side = props.side.unwrap_or(PlacementSide::Bottom);
    let next_align = props.align.unwrap_or(PlacementAlign::Center);
    let resolved_anchor = props.anchor.or(props.custom_anchor);

    ctx.runtime.set_uses_positioner(true);
    ctx.runtime.set_positioner_id(Some(positioner_id.clone()));
    ctx.runtime.set_is_static_content(false);
    {
        let mut s = ctx.runtime.state.preferred_side;
        sync_signal(&mut s, next_side);
        let mut a = ctx.runtime.state.preferred_align;
        sync_signal(&mut a, next_align);
        let mut so = ctx.runtime.state.side_offset;
        sync_signal(&mut so, props.side_offset);
        let mut ao = ctx.runtime.state.align_offset;
        sync_signal(&mut ao, props.align_offset);
        let mut ap = ctx.runtime.state.arrow_padding;
        sync_signal(&mut ap, props.arrow_padding);
        let mut cp = ctx.runtime.state.collision_padding;
        sync_signal(&mut cp, props.collision_padding);
        let mut cb = ctx.runtime.state.collision_boundary;
        sync_signal(&mut cb, props.collision_boundary.clone());
        let mut ca = ctx.runtime.state.collision_avoidance;
        sync_signal(&mut ca, props.collision_avoidance);
        let mut ac = ctx.runtime.state.avoid_collisions;
        sync_signal(&mut ac, props.avoid_collisions);
        let mut st = ctx.runtime.state.sticky;
        sync_signal(&mut st, props.sticky);
        let mut hwd = ctx.runtime.state.hide_when_detached;
        sync_signal(&mut hwd, props.hide_when_detached);
        let mut pm = ctx.runtime.state.position_method;
        sync_signal(&mut pm, props.position_method);
        let mut dat = ctx.runtime.state.disable_anchor_tracking;
        sync_signal(&mut dat, props.disable_anchor_tracking);
        let mut anc = ctx.runtime.state.custom_anchor;
        sync_signal(&mut anc, resolved_anchor);
        let mut fm = ctx.runtime.state.force_mount;
        sync_signal(&mut fm, props.force_mount);
        ctx.runtime.set_keep_mounted(effective_keep);
    }

    {
        let drop_rt = ctx.runtime.clone();
        let drop_pid = positioner_id.clone();
        use_drop(move || {
            if drop_rt.positioner_id().as_deref() == Some(drop_pid.as_str()) {
                drop_rt.set_positioner_id(None);
                drop_rt.set_uses_positioner(false);
            }
            let mut ca = drop_rt.state.collision_avoidance;
            sync_signal(&mut ca, None);
            let mut dat = drop_rt.state.disable_anchor_tracking;
            sync_signal(&mut dat, false);
            drop_rt.set_position_method(None);
            drop_rt.set_keep_mounted(false);
        });
    }

    let is_open = ctx.runtime.is_open();
    let presence_mounted = ctx.runtime.should_render_content();
    let should_render = props.force_mount || effective_keep || presence_mounted;

    let parent_branch = try_consume_context::<OverlayBranchContext>();
    use_register_parent_overlay_branches(parent_branch, is_open, vec![positioner_id.clone()]);

    let readiness_now = ctx.runtime.content_readiness();
    let placement_now = ctx.runtime.placement();

    let resolved_side = placement_now
        .as_ref()
        .map(|p| p.side())
        .unwrap_or(next_side);
    let resolved_align = placement_now
        .as_ref()
        .map(|p| p.align())
        .unwrap_or(next_align);
    let anchor_hidden = placement_now
        .as_ref()
        .is_some_and(|p| p.reference_hidden());
    let arrow_pos = placement_now.as_ref().map(|p| *p.arrow());
    let arrow_x_val = arrow_pos.and_then(|a| a.x());
    let arrow_y_val = arrow_pos.and_then(|a| a.y());
    let arrow_uncentered_val = arrow_pos.is_some_and(|a| a.uncentered());

    let mut side_sig = use_signal(|| resolved_side);
    let mut align_sig = use_signal(|| resolved_align);
    let mut anchor_hidden_sig = use_signal(|| anchor_hidden);
    let mut arrow_x_sig = use_signal(|| arrow_x_val);
    let mut arrow_y_sig = use_signal(|| arrow_y_val);
    let mut arrow_uncentered_sig = use_signal(|| arrow_uncentered_val);
    let mut pos_id_sig = use_signal(|| positioner_id.clone());

    sync_signal(&mut side_sig, resolved_side);
    sync_signal(&mut align_sig, resolved_align);
    sync_signal(&mut anchor_hidden_sig, anchor_hidden);
    sync_signal(&mut arrow_x_sig, arrow_x_val);
    sync_signal(&mut arrow_y_sig, arrow_y_val);
    sync_signal(&mut arrow_uncentered_sig, arrow_uncentered_val);
    sync_signal(&mut pos_id_sig, positioner_id.clone());

    use_context_provider(|| ComboboxPositionerContext {
        side: side_sig,
        align: align_sig,
        anchor_hidden: anchor_hidden_sig,
        arrow_x: arrow_x_sig,
        arrow_y: arrow_y_sig,
        arrow_uncentered: arrow_uncentered_sig,
        positioner_id: pos_id_sig,
    });

    if !should_render {
        return rsx! {};
    }

    let is_ready = readiness_now == FloatingReadiness::Ready && placement_now.is_some();
    let is_hidden = !props.force_mount && (!presence_mounted || ctx.runtime.is_hidden());
    let content_z_index = ctx.runtime.content_z_index();

    let pos_style = if is_ready {
        placement_now
            .as_ref()
            .expect("is_ready implies placement_now is Some")
            .wrapper_style(readiness_now, content_z_index.as_deref())
    } else {
        FloatingReadiness::wrapper_measuring_style_for_method(
            ctx.runtime.effective_position_method(),
            content_z_index.as_deref(),
        )
    };

    let css_vars = if is_ready {
        ctx.runtime.content_css_custom_properties()
    } else {
        GeometryVars::unprefixed_seeded_css_custom_properties().to_string()
    };
    let pointer_style = if !is_open || !is_ready {
        "pointer-events: none;"
    } else {
        ""
    };
    let base_style = join_styles([pos_style.as_str(), css_vars.as_str(), pointer_style]);

    let attrs = ComboboxPositionerAttrs::new(positioner_id, is_open, resolved_side, resolved_align)
        .with_anchor_hidden(anchor_hidden)
        .with_empty(ctx.runtime.is_empty())
        .with_instant(ctx.runtime.instant_reason());

    let mut base = Vec::with_capacity(16);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new(
        "data-monoxus-floating-content-wrapper",
        "",
        None,
        false,
    ));
    base.push(Attribute::new("data-combobox-positioner", "", None, false));
    push_attr_opt(&mut base, "style", base_style);
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("data-state", attrs.data_state_str(), None, false));
    push_attr_opt(&mut base, "data-open", attrs.data_open());
    push_attr_opt(&mut base, "data-closed", attrs.data_closed());
    base.push(Attribute::new("data-side", attrs.data_side_str(), None, false));
    base.push(Attribute::new("data-align", attrs.data_align_str(), None, false));
    push_attr_opt(&mut base, "data-anchor-hidden", attrs.data_anchor_hidden());
    push_attr_opt(&mut base, "data-empty", attrs.data_empty());
    push_attr_opt(&mut base, "data-instant", attrs.data_instant());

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

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxPopupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub initial_focus: Option<String>,
    #[props(default, into)]
    pub final_focus: Option<String>,
    #[props(default)]
    pub escape_key_down_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub interact_outside_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_focus_outside: Option<EventHandler<FocusOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<ComboboxInteractOutsideEvent>>,
    #[props(default)]
    pub on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn ComboboxPopup(props: ComboboxPopupProps) -> Element {
    let ctx = use_combobox_context();
    let positioner_ctx = try_consume_context::<ComboboxPositionerContext>();
    let resolved_dir = use_direction_context(None);
    use_context_provider(|| InComboboxContentContext);

    let default_popup_id = ctx.runtime.relationships().popup_id().to_owned();
    let popup_id = props
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| default_popup_id.clone());

    ctx.runtime.set_content_id(popup_id.clone());
    {
        let mut init_f = ctx.runtime.state.initial_focus;
        sync_signal(&mut init_f, props.initial_focus.clone());
        let mut final_f = ctx.runtime.state.final_focus;
        sync_signal(&mut final_f, props.final_focus.clone());
        let mut ekb = ctx.runtime.state.escape_key_down_behavior;
        sync_signal(&mut ekb, props.escape_key_down_behavior);
        let mut iob = ctx.runtime.state.interact_outside_behavior;
        sync_signal(&mut iob, props.interact_outside_behavior);
        let mut oek = ctx.runtime.state.on_escape_key_down;
        oek.set(props.on_escape_key_down);
        let mut opdo = ctx.runtime.state.on_pointer_down_outside;
        opdo.set(props.on_pointer_down_outside);
        let mut ofo = ctx.runtime.state.on_focus_outside;
        ofo.set(props.on_focus_outside);
        let mut oio = ctx.runtime.state.on_interact_outside;
        oio.set(props.on_interact_outside);
        let mut ooaf = ctx.runtime.state.on_open_auto_focus;
        ooaf.set(props.on_open_auto_focus);
        let mut ocaf = ctx.runtime.state.on_close_auto_focus;
        ocaf.set(props.on_close_auto_focus);
    }

    let is_open = ctx.runtime.is_open();
    let is_suspended = ctx.runtime.presence_state() == PresenceState::Suspended;
    let should_render = ctx.runtime.should_render_content()
        || ctx.runtime.force_mount()
        || *ctx.runtime.state.keep_mounted.read();
    let is_hidden = !ctx.runtime.force_mount() && ctx.runtime.is_hidden();

    {
        let rt = ctx.runtime.clone();
        use_effect(use_reactive((&should_render,), move |(mounted,)| {
            rt.set_content_mounted(mounted);
        }));
    }

    let parent_branch = try_consume_context::<OverlayBranchContext>();
    use_register_parent_overlay_branches(parent_branch, is_open, vec![popup_id.clone()]);

    {
        let dismiss_handle = ctx.runtime.state.dismiss;
        let branch_ctx = use_overlay_branch_provider();
        branch_ctx.set_on_change(Some(std::rc::Rc::new(move |ids: &[String]| {
            dismiss_handle.set_context_branches(ids);
        })));
    }

    // Tracked DOM order sync + post-render open/input highlight reconciliation.
    let is_virtualized_seeded = ctx.runtime.is_virtualized_seeded();
    let reg_ver = if is_virtualized_seeded {
        0
    } else {
        *ctx.runtime.state.registry_version.read()
    };
    let reconcile_ver = *ctx.runtime.state.pending_input_reconcile.read();
    let filter_query = ctx.runtime.effective_filter_query();
    let should_filter = ctx.runtime.should_filter();
    let filter_mode = ctx.runtime.filter_mode();
    let auto_highlight = ctx.runtime.auto_highlight();
    let seen_reconcile: Rc<RefCell<u64>> = use_hook(|| Rc::new(RefCell::new(0)));
    {
        let cid = popup_id.clone();
        let rt = ctx.runtime.clone();
        let seen = Rc::clone(&seen_reconcile);
        let open_and_virt = (is_open, is_virtualized_seeded);
        use_effect(use_reactive(
            (
                &open_and_virt,
                &reg_ver,
                &reconcile_ver,
                &cid,
                &filter_query,
                &should_filter,
                &filter_mode,
                &auto_highlight,
            ),
            move |((open, virt_seeded), _ver, r_ver, cur_cid, _q, _sf, _fm, _ah)| {
                if open {
                    if !virt_seeded && !rt.is_virtualized_untracked() {
                        rt.sync_dom_order(&cur_cid);
                    }
                    rt.flush_pending_open_and_input_reconcile(&mut seen.borrow_mut(), r_ver);
                    rt.refresh_scroll_buttons();
                }
            },
        ));
    }

    // Flush deferred open-scroll once the floating positioner reaches `FloatingReadiness::Ready`
    // (or immediately when rendered without a positioner).
    let open_scroll_ready = !ctx.runtime.uses_positioner()
        || (ctx.runtime.content_readiness() == FloatingReadiness::Ready
            && ctx.runtime.placement().is_some());
    {
        let rt = ctx.runtime.clone();
        use_effect(use_reactive(
            (&is_open, &open_scroll_ready),
            move |(open, ready)| {
                if open && ready {
                    rt.flush_pending_open_scroll();
                }
            },
        ));
    }

    {
        let rt = ctx.runtime.clone();
        let default_cid = ctx.runtime.relationships().content_id().to_owned();
        let drop_pid = popup_id.clone();
        use_drop(move || {
            rt.set_content_mounted(false);
            rt.clear_content_z_index();
            if rt.current_content_id_untracked() == drop_pid {
                rt.set_content_id(default_cid);
            }
        });
    }

    if !should_render {
        return rsx! {};
    }

    let (eff_side, eff_align, anchor_hidden) = if let Some(pos_ctx) = positioner_ctx {
        (
            *pos_ctx.side.read(),
            *pos_ctx.align.read(),
            *pos_ctx.anchor_hidden.read(),
        )
    } else {
        (
            ctx.runtime.side(),
            ctx.runtime.align(),
            ctx.runtime
                .placement()
                .is_some_and(|p| p.reference_hidden()),
        )
    };

    let is_dialog = ctx.runtime.is_input_in_content();
    let attrs = ComboboxPopupAttrs::new(popup_id, is_dialog, is_open, eff_side, eff_align)
        .with_empty(ctx.runtime.is_empty())
        .with_instant(ctx.runtime.instant_reason())
        .with_starting_style(ctx.runtime.data_starting_style().is_some())
        .with_ending_style(ctx.runtime.data_ending_style().is_some());

    let display_style = if !is_open && !is_suspended && ctx.runtime.force_mount() {
        "display: none;"
    } else {
        "display: flex;"
    };
    let pointer_events_style = if !is_open {
        "pointer-events: none;"
    } else {
        "pointer-events: auto;"
    };
    let base_style = join_styles([
        display_style,
        "flex-direction: column; box-sizing: border-box; outline: none;",
        pointer_events_style,
    ]);

    let key_rt = ctx.runtime.clone();
    let user_kd = props.on_key_down;
    let on_key_down = EventHandler::new(move |evt: KeyboardEvent| {
        if let Some(ref cb) = user_kd {
            cb.call(evt.clone());
        }
        if is_ime_composing_key(&evt) || key_rt.is_composing_untracked() {
            return;
        }
        if is_escape_key(&evt.key()) {
            let _ = key_rt.handle_escape_keydown(&evt);
        }
    });

    let focus_in_rt = ctx.runtime.clone();
    let on_focus_in = EventHandler::new(move |evt: FocusEvent| {
        focus_in_rt.notify_composite_focus_in(evt);
    });
    let focus_out_rt = ctx.runtime.clone();
    let on_focus_out = EventHandler::new(move |evt: FocusEvent| {
        focus_out_rt.notify_composite_focus_out(evt);
    });
    let mount_rt = ctx.runtime.clone();
    let user_mounted = props.on_mounted;
    let on_mounted = EventHandler::new(move |evt: MountedEvent| {
        mount_rt.capture_content_mount(evt.data());
        if let Some(ref cb) = user_mounted {
            cb.call(evt);
        }
    });

    let mut base = Vec::with_capacity(24);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new("tabindex", attrs.tabindex(), None, false));
    base.push(Attribute::new("dir", resolved_dir.as_str(), None, false));
    base.push(Attribute::new("data-combobox-popup", "", None, false));
    base.push(Attribute::new("data-state", attrs.data_state_str(), None, false));
    push_attr_opt(&mut base, "data-open", attrs.data_open());
    push_attr_opt(&mut base, "data-closed", attrs.data_closed());
    base.push(Attribute::new("data-side", attrs.data_side_str(), None, false));
    base.push(Attribute::new("data-align", attrs.data_align_str(), None, false));
    if anchor_hidden {
        base.push(Attribute::new("data-anchor-hidden", "", None, false));
    }
    push_attr_opt(&mut base, "data-empty", attrs.data_empty());
    push_attr_opt(&mut base, "data-instant", attrs.data_instant());
    push_attr_opt(&mut base, "data-starting-style", attrs.data_starting_style());
    push_attr_opt(&mut base, "data-ending-style", attrs.data_ending_style());
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    push_attr_opt(&mut base, "style", base_style);
    push_event_handler(&mut base, "onkeydown", Some(on_key_down));
    push_event_handler(&mut base, "onfocusin", Some(on_focus_in));
    push_event_handler(&mut base, "onfocusout", Some(on_focus_out));
    push_event_handler(&mut base, "onmounted", Some(on_mounted));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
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

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxListProps {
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
    pub children: Element,
}

#[component]
pub fn ComboboxList(props: ComboboxListProps) -> Element {
    let ctx = use_combobox_context();
    let list_id = props
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().list_id().to_owned());

    ctx.runtime.set_list_id(Some(list_id.clone()));
    ctx.runtime.set_viewport_id(list_id.clone());

    {
        let drop_rt = ctx.runtime.clone();
        let drop_id = list_id.clone();
        let default_vp = ctx.runtime.relationships().viewport_id().to_owned();
        use_drop(move || {
            if drop_rt.list_id_untracked().as_deref() == Some(drop_id.as_str()) {
                drop_rt.set_list_id(None);
                drop_rt.set_viewport_id(default_vp);
            }
        });
    }

    // Inline mode does not mount `ComboboxPopup`, so reconcile order/highlight here when inline.
    let is_inline = ctx.runtime.is_inline();
    let is_virtualized_seeded = ctx.runtime.is_virtualized_seeded();
    let reg_ver = if is_virtualized_seeded {
        0
    } else {
        *ctx.runtime.state.registry_version.read()
    };
    let reconcile_ver = *ctx.runtime.state.pending_input_reconcile.read();
    let seen_reconcile: Rc<RefCell<u64>> = use_hook(|| Rc::new(RefCell::new(0)));
    {
        let lid = list_id.clone();
        let rt = ctx.runtime.clone();
        let seen = Rc::clone(&seen_reconcile);
        use_effect(use_reactive(
            (
                &is_inline,
                &is_virtualized_seeded,
                &reg_ver,
                &reconcile_ver,
                &lid,
            ),
            move |(inline_now, virt_seeded, _ver, r_ver, cur_lid)| {
                if inline_now {
                    if !virt_seeded && !rt.is_virtualized_untracked() {
                        rt.sync_dom_order(&cur_lid);
                    }
                    let mut seen_ref = seen.borrow_mut();
                    if r_ver != *seen_ref {
                        *seen_ref = r_ver;
                        rt.reconcile_highlight_for_input();
                    }
                }
            },
        ));
    }

    let attrs = ComboboxListAttrs::new(
        list_id,
        ctx.runtime.mode(),
        ctx.runtime.is_grid(),
        ctx.runtime.is_read_only(),
    )
    .with_empty(ctx.runtime.is_empty());

    let scroll_rt = ctx.runtime.clone();
    let on_scroll = EventHandler::new(move |_evt: ScrollEvent| {
        scroll_rt.set_user_has_scrolled(true);
        scroll_rt.refresh_scroll_buttons();
    });

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new("tabindex", attrs.tabindex(), None, false));
    push_attr_opt(&mut base, "aria-multiselectable", attrs.aria_multiselectable());
    push_attr_opt(&mut base, "aria-readonly", attrs.aria_readonly());
    base.push(Attribute::new("data-combobox-list", "", None, false));
    push_attr_opt(&mut base, "data-empty", attrs.data_empty());
    push_event_handler(&mut base, "onscroll", Some(on_scroll));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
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
