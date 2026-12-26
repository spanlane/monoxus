use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, join_styles, merge_props, push_attr_opt, push_bool_data_attr,
        push_event_handler,
    },
    overlay::{
        DismissBehavior, OverlayBranchContext, use_overlay_branch_provider,
        use_register_parent_overlay_branches,
    },
    shared::{
        Direction, EscapeKeyDownEvent, InteractOutsideEvent, PointerDownOutsideEvent,
        use_active_direction_context,
    },
};

use crate::tooltip::runtime::TooltipDismissConfig;

use super::{
    TooltipRootContext, portal::try_use_tooltip_portal_context,
    positioner::TooltipPositionerContext,
};

#[derive(Props, Clone, PartialEq)]
pub struct TooltipPopupProps {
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
    pub dir: Option<Direction>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    #[props(default)]
    pub escape_key_down_behavior: DismissBehavior,
    #[props(default)]
    pub interact_outside_behavior: DismissBehavior,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn TooltipPopup(props: TooltipPopupProps) -> Element {
    let TooltipPopupProps {
        id,
        class,
        style,
        force_mount,
        keep_mounted,
        dir,
        on_escape_key_down,
        on_pointer_down_outside,
        on_interact_outside,
        escape_key_down_behavior,
        interact_outside_behavior,
        child,
        on_mounted,
        attributes,
        children,
    } = props;

    let ctx = use_context::<TooltipRootContext>();
    let portal_ctx = try_use_tooltip_portal_context();
    let positioner_ctx = try_consume_context::<TooltipPositionerContext>();
    let runtime = ctx.runtime.read().clone();

    let effective_keep = keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());
    if positioner_ctx.is_none() {
        runtime.set_keep_mounted(effective_keep);
    }

    runtime.set_dismiss_config(TooltipDismissConfig {
        escape_key_down_behavior,
        interact_outside_behavior,
        on_escape_key_down,
        on_pointer_down_outside,
        on_interact_outside,
    });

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
            runtime.unregister_content_id(&prev);
            *prev = popup_id.clone();
        }
    }

    if should_render {
        runtime.register_content_id(popup_id.clone());
    } else {
        runtime.unregister_content_id(&popup_id);
    }

    let pid_for_drop = Rc::clone(&latest_pid);
    let runtime_for_drop = runtime.clone();
    let has_positioner_drop = positioner_ctx.is_some();
    use_drop(move || {
        let current_pid = pid_for_drop.borrow().clone();
        runtime_for_drop.unregister_content_id(&current_pid);
        runtime_for_drop.clear_popup_size();
        runtime_for_drop.set_dismiss_config(TooltipDismissConfig::default());
        if !has_positioner_drop {
            runtime_for_drop.set_keep_mounted(false);
        }
    });

    let rt_reg_branch = runtime.clone();
    let rt_unreg_branch = runtime.clone();
    let branch_ctx = use_overlay_branch_provider();
    monoxus_dom_foundation::foundation::overlay::bind_overlay_branch_callbacks(
        &branch_ctx,
        move |branch: String| rt_reg_branch.register_branch(branch),
        move |branch: &str| rt_unreg_branch.unregister_branch(branch),
    );

    if !should_render {
        return rsx! {};
    }

    let data_state = popup.data_state().as_str();
    let data_side = positioner_ctx
        .map(|p| p.side.read().as_str())
        .unwrap_or_else(|| popup.data_side());
    let data_align = positioner_ctx
        .map(|p| p.align.read().as_str())
        .unwrap_or_else(|| popup.data_align());
    let is_hidden =
        !force_mount && (!runtime.should_render_content() || runtime.is_presence_hidden());
    let active_dir = dir
        .or_else(use_active_direction_context)
        .map(|d| d.as_str());

    let resolved_side = positioner_ctx
        .map(|p| *p.side.read())
        .or_else(|| runtime.placement().map(|p| p.side()))
        .unwrap_or(monoxus_dom_foundation::foundation::overlay::PlacementSide::Top);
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
    if !is_open || runtime.is_hoverable_disabled() {
        style_parts.push("pointer-events: none;");
    } else if !has_pointer_events {
        style_parts.push("pointer-events: auto;");
    }
    let base_style = join_styles(style_parts);

    let rt_mount = runtime.clone();
    let pid_mount = popup_id.clone();
    let has_positioner = positioner_ctx.is_some();
    let rt_enter = runtime.clone();
    let rt_leave = runtime.clone();
    let rt_keydown = runtime.clone();

    let mut base = Vec::with_capacity(20);
    base.push(Attribute::new("id", popup_id, None, false));
    base.push(Attribute::new("role", popup.role(), None, false));
    push_attr_opt(&mut base, "dir", active_dir);
    push_attr_opt(&mut base, "style", base_style);
    base.push(Attribute::new("tabindex", "-1", None, false));
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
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
    push_attr_opt(&mut base, "data-instant", popup.data_instant());
    base.push(Attribute::new(
        "data-monoxus-tooltip-popup",
        "",
        None,
        false,
    ));
    push_event_handler::<MountedData>(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            if has_positioner {
                rt_mount.mount_content_static()(evt);
            } else {
                rt_mount.mount_content()(evt);
            }
            rt_mount.measure_popup_size(&pid_mount);
        })),
    );
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerenter",
        Some(EventHandler::new(move |evt: PointerEvent| {
            rt_enter.handle_content_pointer_enter(&evt);
        })),
    );
    push_event_handler::<PointerData>(
        &mut base,
        "onpointerleave",
        Some(EventHandler::new(move |evt: PointerEvent| {
            rt_leave.handle_content_pointer_leave(&evt);
        })),
    );
    push_event_handler::<KeyboardData>(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            rt_keydown.handle_escape_keydown(&evt);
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
