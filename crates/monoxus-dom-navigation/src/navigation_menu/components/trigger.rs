use dioxus::prelude::*;

use monoxus_core::foundation::overlay::grace::use_cancellable_delay_with_host;
use monoxus_dom_foundation::{
    foundation::{
        browser::get_element_client_rect,
        compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
        host::dom_host,
        keyboard::is_ime_composing_key,
        overlay::{
            DEFAULT_GRACE_PADDING, GraceCorridorOutcome, GraceTransit, Point2D, is_on_opposite_side,
        },
        roving_focus::{RovingItemMeta, key_to_roving_str, use_roving_focus_item},
    },
    visually_hidden::VisuallyHiddenState,
};

use super::super::{
    runtime::{
        NavigationMenuContext, NavigationMenuItemContext, advance_guard_token,
        focus_element_reliable, update_signal_if_changed,
    },
    state::{is_content_entry_key, is_item_hover_enabled},
    types::{NAVIGATION_MENU_POINTER_CLICK_GUARD_MS, NavigationMenuOpenChangeReason},
};

const GRACE_STALL_TIMEOUT_MS: u64 = 400;

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn NavigationMenuTrigger(props: NavigationMenuTriggerProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let mut item_ctx = use_context::<NavigationMenuItemContext>();
    let item_value = item_ctx.value_str();
    let item_open_on_hover = item_ctx.open_on_hover_opt();

    let effective_content_id = item_ctx.effective_content_id(&ctx.relationships);
    let controls_target_id = ctx
        .current_popup_id()
        .unwrap_or_else(|| effective_content_id.clone());

    let mut is_pressed = use_signal(|| false);
    let is_open = ctx.current_value() == item_value;

    let trigger_attrs = ctx.trigger_attributes_with_pressed(
        &item_value,
        props.disabled,
        *is_pressed.read() || is_open,
        props.id.clone(),
        Some(controls_target_id),
    );
    let trigger_id = trigger_attrs.id().to_owned();

    if item_ctx.trigger_id.peek().as_deref() != Some(trigger_id.as_str()) {
        item_ctx.trigger_id.set(Some(trigger_id.clone()));
    }

    ctx.register_trigger(&item_value, &trigger_id, item_open_on_hover);
    use_roving_focus_item(
        ctx.roving,
        &item_value,
        RovingItemMeta::new(trigger_id.clone(), !props.disabled, is_open),
    );

    let drop_ctx = ctx.clone();
    let drop_value = item_value.clone();
    use_drop(move || {
        drop_ctx.unregister_trigger(&drop_value);
    });

    let mut has_pointer_move_opened = use_signal(|| false);
    let pointer_move_guard_token = use_signal(|| 0u64);
    let pointer_move_guard_delay = use_cancellable_delay_with_host(dom_host());
    let mut was_click_close = use_signal(|| false);

    let effective_open_on_hover =
        is_item_hover_enabled(ctx.current_activation_mode(), item_open_on_hover);

    let on_pointer_down = {
        let ctx = ctx.clone();
        let disabled = props.disabled;
        EventHandler::new(move |_: PointerEvent| {
            if disabled {
                return;
            }
            ctx.grace_corridor.clear();
            is_pressed.set(true);
        })
    };

    let on_pointer_up = EventHandler::new(move |_: PointerEvent| {
        if *is_pressed.peek() {
            is_pressed.set(false);
        }
    });

    let on_pointer_enter = {
        let ctx = ctx.clone();
        let item_value = item_value.clone();
        let trigger_id = trigger_id.clone();
        let disabled = props.disabled;
        EventHandler::new(move |evt: PointerEvent| {
            let coords = evt.client_coordinates();
            ctx.grace_corridor.record_pointer(coords.x, coords.y);
            let suppress_enter_open = *was_click_close.peek() || item_ctx.was_escape_close();
            if *was_click_close.peek() {
                was_click_close.set(false);
            }
            item_ctx.set_was_escape_close(false);
            if evt.pointer_type() == "mouse"
                && evt.held_buttons().is_empty()
                && !disabled
                && effective_open_on_hover
                && !suppress_enter_open
            {
                ctx.grace_corridor.clear();
                if ctx.is_popup_mounted() {
                    ctx.update_activation_direction_for_trigger(&trigger_id);
                }
                ctx.on_trigger_enter(&item_value, item_open_on_hover);
                has_pointer_move_opened.set(true);
                let token = advance_guard_token(pointer_move_guard_token);
                let ctx_alive = ctx.clone();
                pointer_move_guard_delay.schedule(
                    NAVIGATION_MENU_POINTER_CLICK_GUARD_MS,
                    move || {
                        if !ctx_alive.is_alive() {
                            return;
                        }
                        if pointer_move_guard_token
                            .try_peek()
                            .is_ok_and(|cur| *cur == token)
                            && let Ok(mut guard) = has_pointer_move_opened.try_write()
                        {
                            *guard = false;
                        }
                    },
                );
            }
        })
    };

    let on_pointer_move = {
        let ctx = ctx.clone();
        let item_value = item_value.clone();
        let trigger_id = trigger_id.clone();
        let disabled = props.disabled;
        EventHandler::new(move |evt: PointerEvent| {
            if evt.pointer_type() != "mouse" {
                return;
            }
            let coords = evt.client_coordinates();
            ctx.grace_corridor.record_pointer(coords.x, coords.y);
            if disabled
                || *was_click_close.peek()
                || item_ctx.was_escape_close()
                || !effective_open_on_hover
                || ctx.value.try_peek().is_ok_and(|v| *v == item_value)
                || ctx.is_open_timer_pending_for(&item_value)
            {
                return;
            }
            if ctx.is_popup_mounted() {
                ctx.update_activation_direction_for_trigger(&trigger_id);
            }
            ctx.on_trigger_enter(&item_value, item_open_on_hover);
            has_pointer_move_opened.set(true);
            let token = advance_guard_token(pointer_move_guard_token);
            let ctx_alive = ctx.clone();
            pointer_move_guard_delay.schedule(
                NAVIGATION_MENU_POINTER_CLICK_GUARD_MS,
                move || {
                    if !ctx_alive.is_alive() {
                        return;
                    }
                    if pointer_move_guard_token
                        .try_peek()
                        .is_ok_and(|cur| *cur == token)
                        && let Ok(mut guard) = has_pointer_move_opened.try_write()
                    {
                        *guard = false;
                    }
                },
            );
        })
    };

    let on_pointer_leave = {
        let ctx = ctx.clone();
        let trigger_id = trigger_id.clone();
        let item_value = item_value.clone();
        let disabled = props.disabled;
        EventHandler::new(move |evt: PointerEvent| {
            if *is_pressed.peek() {
                is_pressed.set(false);
            }
            if evt.pointer_type() != "mouse" || disabled {
                return;
            }
            let _ = advance_guard_token(pointer_move_guard_token);
            pointer_move_guard_delay.cancel();
            if *has_pointer_move_opened.peek() {
                has_pointer_move_opened.set(false);
            }
            if !effective_open_on_hover || ctx.is_click_promoted_open() {
                return;
            }
            if ctx.is_inline_nested_peek() && !ctx.value.try_peek().is_ok_and(|v| v.is_empty()) {
                ctx.on_trigger_leave(item_open_on_hover);
                return;
            }
            if ctx.has_open_hover_child() {
                ctx.on_trigger_leave(item_open_on_hover);
                return;
            }
            if ctx
                .value
                .try_peek()
                .is_ok_and(|v| !v.is_empty() && *v != item_value)
            {
                return;
            }

            let coords = evt.client_coordinates();
            let exit_point = Point2D::new(coords.x, coords.y);
            ctx.grace_corridor.record_pointer(exit_point.x, exit_point.y);

            // When a floating Positioner or Viewport is open, arm diagonal safe-polygon transit
            // via `use_grace_corridor` so moving diagonally across `sideOffset` stays open (`FM-NM-3`).
            let hover_popup_id = ctx
                .positioner_id
                .try_peek()
                .ok()
                .and_then(|g| g.clone())
                .or_else(|| ctx.viewport_id.try_peek().ok().and_then(|g| g.clone()));
            if !ctx.value.try_peek().is_ok_and(|v| v.is_empty())
                && let Some(ref popup_id) = hover_popup_id
                && let Some(trigger_rect) = get_element_client_rect(&trigger_id)
                && let Some(popup_rect) = get_element_client_rect(popup_id)
            {
                if popup_rect.contains_point(exit_point) {
                    ctx.on_content_enter();
                    return;
                }
                if is_on_opposite_side(exit_point, &trigger_rect, &popup_rect) {
                    ctx.grace_corridor.clear();
                    ctx.on_trigger_leave(item_open_on_hover);
                    return;
                }
                let transit = GraceTransit::new(
                    exit_point,
                    trigger_rect,
                    popup_rect,
                    Some(DEFAULT_GRACE_PADDING),
                    true,
                );
                let ctx_gc = ctx.clone();
                let leaving_value = item_value.clone();
                let _ = ctx.grace_corridor.start_with_exit_point(
                    exit_point,
                    transit,
                    Some(GRACE_STALL_TIMEOUT_MS),
                    move |outcome| {
                        if !ctx_gc.is_alive() {
                            return;
                        }
                        match outcome {
                            GraceCorridorOutcome::ReachedTarget(_) => {
                                ctx_gc.on_content_enter();
                            }
                            GraceCorridorOutcome::ExitedCorridor(pt) => {
                                if ctx_gc
                                    .value
                                    .try_peek()
                                    .is_ok_and(|v| *v != leaving_value)
                                {
                                    return;
                                }
                                if ctx_gc.has_open_hover_child() {
                                    ctx_gc.mark_pending_child_hover_close();
                                    return;
                                }
                                let over_any_trigger =
                                    ctx_gc.triggers.try_peek().is_ok_and(|list| {
                                        list.iter().any(|t| {
                                            get_element_client_rect(&t.dom_id)
                                                .is_some_and(|r| r.contains_point(pt))
                                        })
                                    });
                                if over_any_trigger {
                                    return;
                                }
                                ctx_gc.on_trigger_leave(item_open_on_hover);
                            }
                            GraceCorridorOutcome::Stalled => {
                                if ctx_gc
                                    .value
                                    .try_peek()
                                    .is_ok_and(|v| *v != leaving_value)
                                {
                                    return;
                                }
                                if ctx_gc.has_open_hover_child() {
                                    ctx_gc.mark_pending_child_hover_close();
                                    return;
                                }
                                ctx_gc.on_trigger_leave(item_open_on_hover);
                            }
                            GraceCorridorOutcome::InTransit(_) => {}
                        }
                    });
                return;
            }

            ctx.on_trigger_leave(item_open_on_hover);
        })
    };

    let on_click = {
        let ctx = ctx.clone();
        let item_value = item_value.clone();
        let trigger_id = trigger_id.clone();
        let disabled = props.disabled;
        EventHandler::new(move |evt: MouseEvent| {
            if disabled {
                evt.prevent_default();
                return;
            }
            let currently_open = ctx.value.try_peek().is_ok_and(|v| *v == item_value);
            // 500ms patient-click stick-if-open (`FM-NM-10`) + rapid pointermove click guard.
            if currently_open
                && (*has_pointer_move_opened.peek() || !ctx.should_close_on_trigger_click(true))
            {
                let _ = advance_guard_token(pointer_move_guard_token);
                if *has_pointer_move_opened.peek() {
                    has_pointer_move_opened.set(false);
                }
                ctx.promote_hover_open_to_click();
                return;
            }
            let _ = advance_guard_token(pointer_move_guard_token);
            pointer_move_guard_delay.cancel();
            if *has_pointer_move_opened.peek() {
                has_pointer_move_opened.set(false);
            }

            if !currently_open && ctx.is_popup_mounted() {
                ctx.update_activation_direction_for_trigger(&trigger_id);
            }

            let disable_toggle = ctx.disable_toggle.try_peek().map(|d| *d).unwrap_or(false)
                || ctx.is_inline_nested_peek();
            let should_close = currently_open && !disable_toggle;
            ctx.on_item_select_with_reason(
                &item_value,
                NavigationMenuOpenChangeReason::TriggerPress,
            );
            was_click_close.set(should_close);
        })
    };

    let on_focus = {
        let ctx = ctx.clone();
        let trigger_id = trigger_id.clone();
        let item_value = item_value.clone();
        let disabled = props.disabled;
        EventHandler::new(move |_: FocusEvent| {
            ctx.record_element_focus(&trigger_id);
            ctx.roving.handle_item_focus(&item_value, !disabled);
            if ctx.value.try_peek().is_ok_and(|v| *v == item_value) {
                ctx.set_viewport_inert(false);
            }
        })
    };

    let on_key_down = {
        let ctx = ctx.clone();
        let item_value = item_value.clone();
        let trigger_id = trigger_id.clone();
        let disabled = props.disabled;
        EventHandler::new(move |evt: KeyboardEvent| {
            if disabled || is_ime_composing_key(&evt) {
                return;
            }
            let currently_open = ctx.value.try_peek().is_ok_and(|v| *v == item_value);
            if let Some(ks) = key_to_roving_str(&evt.key())
                && is_content_entry_key(ctx.current_orientation(), ctx.current_dir(), ks)
            {
                if currently_open {
                    item_ctx.on_entry_key_down(&ctx.relationships);
                    evt.prevent_default();
                    evt.stop_propagation();
                    return;
                } else if !ctx.nested {
                    if ctx.is_popup_mounted() {
                        ctx.update_activation_direction_for_trigger(&trigger_id);
                    }
                    let _ = ctx.set_value_with_reason(
                        item_value.clone(),
                        NavigationMenuOpenChangeReason::ListNavigation,
                    );
                    evt.prevent_default();
                    evt.stop_propagation();
                    return;
                }
            }
            if !ctx.nested {
                ctx.roving
                    .handle_keydown(Some(&item_value), &evt, None::<fn(&str)>);
            }
        })
    };

    let focus_proxy_attrs = ctx.focus_proxy_attributes(&item_value);
    let after_guard_id = format!("{}-after", focus_proxy_attrs.id);
    let owns_target_id = ctx
        .current_viewport_id()
        .unwrap_or_else(|| effective_content_id.clone());
    let aria_owns_attrs = ctx.aria_owns_attributes(&item_value, Some(owns_target_id));
    let vh_attrs = VisuallyHiddenState::new().attributes();

    if *item_ctx.focus_proxy_id.peek() != focus_proxy_attrs.id {
        item_ctx.focus_proxy_id.set(focus_proxy_attrs.id.clone());
    }
    if is_open {
        update_signal_if_changed(ctx.before_outside_id, Some(focus_proxy_attrs.id.clone()));
        update_signal_if_changed(ctx.after_outside_id, Some(after_guard_id.clone()));
    }

    let on_before_proxy_focus = {
        let ctx = ctx.clone();
        let trigger_id = trigger_id.clone();
        let content_id = effective_content_id.clone();
        move |_| {
            ctx.handle_focus_proxy_focus(&item_ctx, &trigger_id, &content_id);
        }
    };

    let on_after_proxy_focus = {
        let ctx = ctx.clone();
        let trigger_id = trigger_id.clone();
        let content_id = effective_content_id.clone();
        move |_| {
            let from_popup = ctx
                .focus_tracker
                .try_borrow()
                .is_ok_and(|ft| {
                    let mut ids = vec![content_id.clone()];
                    if let Ok(g) = ctx.popup_id.try_peek()
                        && let Some(ref pid) = *g
                    {
                        ids.push(pid.clone());
                    }
                    if let Ok(g) = ctx.viewport_id.try_peek()
                        && let Some(ref vid) = *g
                    {
                        ids.push(vid.clone());
                    }
                    ft.prev_within_any(&ids)
                });
            if !from_popup {
                ctx.set_viewport_inert(false);
                if let Ok(Some(after_in)) = ctx.after_inside_id.try_peek().map(|g| g.clone()) {
                    focus_element_reliable(&after_in);
                } else {
                    item_ctx.on_focus_proxy_enter(
                        &ctx.relationships,
                        super::super::types::NavigationMenuFocusProxySide::End,
                    );
                }
            } else {
                focus_element_reliable(&trigger_id);
            }
        }
    };

    let show_aria_owns = is_open && (ctx.has_viewport() || ctx.has_positioner());
    let proxies = rsx! {
        if is_open {
            span {
                id: "{focus_proxy_attrs.id}",
                aria_hidden: "{focus_proxy_attrs.aria_hidden}",
                tabindex: "{focus_proxy_attrs.tabindex}",
                style: "{vh_attrs.style}",
                "data-monoxus-focus-guard": "",
                "data-visually-hidden-root": "{vh_attrs.data_visually_hidden_root}",
                onfocus: on_before_proxy_focus,
            }
            if show_aria_owns {
                span {
                    id: "{aria_owns_attrs.id}",
                    aria_owns: "{aria_owns_attrs.aria_owns}",
                    style: "{vh_attrs.style}",
                }
            }
            span {
                id: "{after_guard_id}",
                aria_hidden: "true",
                tabindex: "0",
                style: "{vh_attrs.style}",
                "data-monoxus-focus-guard": "",
                "data-visually-hidden-root": "{vh_attrs.data_visually_hidden_root}",
                onfocus: on_after_proxy_focus,
            }
        }
    };

    let mut base = Vec::with_capacity(22);
    base.push(Attribute::new(
        "id",
        trigger_attrs.id().to_owned(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "type",
        trigger_attrs.button_type(),
        None,
        false,
    ));
    if trigger_attrs.is_disabled() {
        base.push(Attribute::new("disabled", true, None, false));
    }
    base.push(Attribute::new(
        "aria-expanded",
        trigger_attrs.aria_expanded(),
        None,
        false,
    ));
    push_attr_opt(
        &mut base,
        "aria-controls",
        trigger_attrs.aria_controls().map(str::to_owned),
    );
    base.push(Attribute::new(
        "data-state",
        trigger_attrs.data_state().as_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-popup-open", trigger_attrs.data_popup_open());
    push_attr_opt(&mut base, "data-pressed", trigger_attrs.data_pressed());
    push_attr_opt(&mut base, "data-disabled", trigger_attrs.data_disabled());
    base.push(Attribute::new(
        "data-navigation-menu-trigger",
        trigger_attrs.data_navigation_menu_trigger(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-value",
        trigger_attrs.data_value().to_owned(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-monoxus-navigation-menu-trigger",
        trigger_attrs.data_monoxus_navigation_menu_trigger(),
        None,
        false,
    ));
    push_event_handler::<PointerData>(&mut base, "onpointerdown", Some(on_pointer_down));
    push_event_handler::<PointerData>(&mut base, "onpointerup", Some(on_pointer_up));
    push_event_handler::<PointerData>(&mut base, "onpointerenter", Some(on_pointer_enter));
    push_event_handler::<PointerData>(&mut base, "onpointermove", Some(on_pointer_move));
    push_event_handler::<PointerData>(&mut base, "onpointerleave", Some(on_pointer_leave));
    push_event_handler::<MouseData>(&mut base, "onclick", Some(on_click));
    push_event_handler::<FocusData>(&mut base, "onfocus", Some(on_focus));
    push_event_handler::<KeyboardData>(&mut base, "onkeydown", Some(on_key_down));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MouseData>(&mut user, "onclick", props.on_click);
    push_event_handler::<KeyboardData>(&mut user, "onkeydown", props.on_key_down);
    push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
    let merged = merge_props(base, user);

    let trigger_el = if let Some(child) = props.child {
        child.call(merged)
    } else {
        rsx! {
            button {
                ..merged,
                {props.children}
            }
        }
    };

    rsx! {
        {trigger_el}
        {proxies}
    }
}
