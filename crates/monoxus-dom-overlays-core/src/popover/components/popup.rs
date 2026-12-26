use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, join_styles, merge_props, push_attr_opt, push_bool_data_attr,
        push_event_handler,
    },
    overlay::{
        DismissBehavior, OverlayBranchContext, OverlayEscapeGuardContext, OverlayEscapeGuardFn,
        use_overlay_branch_provider, use_register_parent_overlay_branches,
    },
    shared::use_active_direction_context,
};

use crate::popover::types::{
    CloseAutoFocusEvent, EscapeKeyDownEvent, InteractOutsideEvent, OpenAutoFocusEvent,
    PointerDownOutsideEvent, PopoverCloseFocusPolicy, PopoverOpenFocusPolicy,
    PopoverOutsideInteractionPolicy, PopoverScrollLockPolicy,
};

use super::{
    PopoverContext, portal::try_use_popover_portal_context,
    positioner::PopoverPositionerContext,
};

#[derive(Props, Clone, PartialEq)]
pub struct PopoverPopupProps {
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
    pub initial_focus: Option<PopoverOpenFocusPolicy>,
    #[props(default)]
    pub final_focus: Option<PopoverCloseFocusPolicy>,
    #[props(default)]
    pub open_focus: Option<PopoverOpenFocusPolicy>,
    #[props(default)]
    pub close_focus: Option<PopoverCloseFocusPolicy>,
    #[props(default)]
    pub scroll_lock: Option<PopoverScrollLockPolicy>,
    #[props(default)]
    pub outside_interaction: Option<PopoverOutsideInteractionPolicy>,
    #[props(default)]
    pub prevent_body_pointer_events: Option<bool>,
    #[props(default)]
    pub escape_key_down_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub interact_outside_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn PopoverPopup(props: PopoverPopupProps) -> Element {
    let PopoverPopupProps {
        id,
        class,
        style,
        force_mount,
        keep_mounted,
        initial_focus,
        final_focus,
        open_focus,
        close_focus,
        scroll_lock,
        outside_interaction,
        prevent_body_pointer_events,
        escape_key_down_behavior,
        interact_outside_behavior,
        on_open_auto_focus,
        on_close_auto_focus,
        on_escape_key_down,
        on_pointer_down_outside,
        on_interact_outside,
        child,
        on_mounted,
        attributes,
        children,
    } = props;

    let mut ctx = use_context::<PopoverContext>();
    let portal_ctx = try_use_popover_portal_context();
    let positioner_ctx = try_consume_context::<PopoverPositionerContext>();
    let runtime = ctx.runtime.read().clone();

    let effective_keep = keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());
    if positioner_ctx.is_none() {
        runtime.set_keep_mounted(effective_keep);
    }

    let resolved_open_focus = initial_focus.or(open_focus);
    let resolved_close_focus = final_focus.or(close_focus);
    runtime.set_content_policy_overrides(
        resolved_open_focus,
        resolved_close_focus,
        scroll_lock,
        outside_interaction,
        prevent_body_pointer_events,
        escape_key_down_behavior,
        interact_outside_behavior,
    );
    runtime.set_content_event_handlers(
        on_open_auto_focus,
        on_close_auto_focus,
        on_escape_key_down,
        on_pointer_down_outside,
        on_interact_outside,
    );

    let should_render = force_mount || effective_keep || runtime.should_render_content();
    let is_open = runtime.is_open();

    let popup = runtime.popup();
    let popup_id = id.unwrap_or_else(|| popup.id().to_string());
    let portal_id = runtime.relationships().scope().qualify("portal");

    let parent_branch = try_consume_context::<OverlayBranchContext>();
    use_register_parent_overlay_branches(
        parent_branch,
        is_open,
        vec![popup_id.clone(), portal_id],
    );

    let latest_pid = use_hook(|| Rc::new(RefCell::new(popup_id.clone())));
    {
        let mut prev = latest_pid.borrow_mut();
        if *prev != popup_id {
            if ctx.content_id.peek().as_deref() == Some(prev.as_str()) {
                ctx.content_id.set(None);
            }
            runtime.unregister_content_id(&prev);
            *prev = popup_id.clone();
        }
    }

    if should_render {
        if ctx.content_id.peek().as_deref() != Some(popup_id.as_str()) {
            ctx.content_id.set(Some(popup_id.clone()));
        }
        runtime.register_content_id(&popup_id);
    } else {
        if ctx.content_id.peek().as_deref() == Some(popup_id.as_str()) {
            ctx.content_id.set(None);
        }
        runtime.unregister_content_id(&popup_id);
    }

    let pid_for_drop = Rc::clone(&latest_pid);
    let mut cid_sig_drop = ctx.content_id;
    let runtime_for_drop = runtime.clone();
    use_drop(move || {
        let current_pid = pid_for_drop.borrow().clone();
        if let Ok(mut sig) = cid_sig_drop.try_write()
            && sig.as_deref() == Some(current_pid.as_str())
        {
            *sig = None;
        }
        runtime_for_drop.unregister_content_id(&current_pid);
        runtime_for_drop.clear_popup_size();
        runtime_for_drop.set_content_policy_overrides(None, None, None, None, None, None, None);
        runtime_for_drop.set_content_event_handlers(None, None, None, None, None);
    });

    let rt_reg_branch = runtime.clone();
    let rt_unreg_branch = runtime.clone();
    let branch_ctx = use_overlay_branch_provider();
    monoxus_dom_foundation::foundation::overlay::bind_overlay_branch_callbacks(
        &branch_ctx,
        move |branch: String| rt_reg_branch.register_branch(branch),
        move |branch: &str| rt_unreg_branch.unregister_branch(branch),
    );

    let runtime_for_escape_guard = runtime.clone();
    use_context_provider(|| {
        let rt_reg = runtime_for_escape_guard.clone();
        let rt_unreg = runtime_for_escape_guard.clone();
        OverlayEscapeGuardContext::new(
            move |id: String, guard: OverlayEscapeGuardFn| {
                rt_reg.register_escape_guard(id, guard);
            },
            move |id: String| {
                rt_unreg.unregister_escape_guard(&id);
            },
        )
    });

    if !should_render {
        return rsx! {};
    }

    let title_id = (ctx.title_id)();
    let desc_id = (ctx.description_id)();
    let aria_modal = if popup.aria_modal() { "true" } else { "false" };
    let data_state = popup.data_state().as_str();
    let data_side = positioner_ctx
        .map(|p| p.side.read().as_str())
        .unwrap_or_else(|| popup.data_side());
    let data_align = positioner_ctx
        .map(|p| p.align.read().as_str())
        .unwrap_or_else(|| popup.data_align());
    let is_hidden = !force_mount && (!runtime.should_render_content() || runtime.is_hidden());
    let active_dir = use_active_direction_context().map(|d| d.as_str());

    let resolved_side = positioner_ctx
        .map(|p| *p.side.read())
        .or_else(|| runtime.placement().map(|p| p.side()))
        .unwrap_or(monoxus_dom_foundation::foundation::overlay::PlacementSide::Bottom);
    let is_rtl = active_dir == Some("rtl");
    let popup_size_css = runtime.popup_size_vars();
    let anchoring_css = runtime.popup_anchoring_style(resolved_side, is_rtl);
    let mut style_parts: Vec<&str> = Vec::with_capacity(4);
    if let Some(ref size_css) = popup_size_css {
        style_parts.push(size_css.as_str());
    }
    if let Some(anchor_css) = anchoring_css {
        style_parts.push(anchor_css);
    }
    let has_pointer_events = style
        .as_deref()
        .is_some_and(|s| s.contains("pointer-events:"));
    if !is_open {
        style_parts.push("pointer-events: none;");
    } else if !has_pointer_events {
        style_parts.push("pointer-events: auto;");
    }
    let base_style = join_styles(style_parts);

    let rt_mount = runtime.clone();
    let pid_mount = popup_id.clone();
    let has_positioner = positioner_ctx.is_some();
    let mut keydown_cb = runtime.escape_keydown();
    let rt_enter = runtime.clone();
    let rt_leave = runtime.clone();

    let mut base = Vec::with_capacity(22);
    base.push(Attribute::new("id", popup_id, None, false));
    push_attr_opt(&mut base, "dir", active_dir);
    base.push(Attribute::new("role", popup.role(), None, false));
    base.push(Attribute::new("aria-modal", aria_modal, None, false));
    push_attr_opt(&mut base, "aria-labelledby", title_id);
    push_attr_opt(&mut base, "aria-describedby", desc_id);
    push_attr_opt(&mut base, "style", base_style);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", popup.data_open());
    push_bool_data_attr(&mut base, "data-closed", popup.data_closed());
    base.push(Attribute::new("data-side", data_side, None, false));
    base.push(Attribute::new("data-align", data_align, None, false));
    push_attr_opt(
        &mut base,
        "data-starting-style",
        runtime.data_starting_style(),
    );
    push_attr_opt(&mut base, "data-ending-style", runtime.data_ending_style());
    push_attr_opt(&mut base, "data-instant", runtime.data_instant());
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("tabindex", "-1", None, false));
    push_event_handler::<MountedData>(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            let data = evt.data();
            if has_positioner {
                rt_mount.capture_focus_target(pid_mount.clone(), data);
            } else {
                rt_mount.capture_content(data);
            }
            rt_mount.measure_popup_size(&pid_mount);
        })),
    );
    push_event_handler::<KeyboardData>(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| keydown_cb(evt))),
    );
    push_event_handler::<MouseData>(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            evt.stop_propagation();
        })),
    );
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerenter",
        Some(EventHandler::new(move |_: PointerEvent| {
            rt_enter.on_popup_hover_enter();
        })),
    );
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerleave",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if evt.pointer_type() != "touch" {
                let coords = evt.data().client_coordinates();
                rt_leave.on_popup_hover_leave(
                    monoxus_dom_foundation::foundation::overlay::Point2D::new(coords.x, coords.y),
                );
            }
        })),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", on_mounted);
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
