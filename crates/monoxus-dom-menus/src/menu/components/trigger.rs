use std::{cell::RefCell, rc::Rc};

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

use crate::menu::{
    AnyMenuHandle, MENU_DEFAULT_HOVER_CLOSE_DELAY_MS, MENU_DEFAULT_HOVER_OPEN_DELAY_MS,
    MenuHandleProp, MenuKey, MenuOpenFocusTarget, MenuPart, MenuRootContext,
    MenuTriggerAttributes, MenuVariant, OverlayPayload, runtime::lookup_detached_menu_runtime,
    translate_menu_key,
};
use crate::menubar::{MenubarRuntimeContext, MenubarSingleMenuContext};
use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr, push_event_handler,
    },
    keyboard::is_ime_composing_key,
    overlay::{
        Point2D, is_modal_pointer_lock_active, use_cancellable_delay, use_overlay_handle_version,
    },
    shared::use_stable_id,
    state::sync_signal,
};

#[derive(Props, Clone, PartialEq)]
pub struct MenuTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub open_on_hover: bool,
    #[props(default)]
    pub delay: Option<u64>,
    #[props(default)]
    pub close_delay: Option<u64>,
    #[props(default, into)]
    pub handle: MenuHandleProp,
    #[props(default)]
    pub payload: Option<OverlayPayload>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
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

/// Interactive button toggling an enclosing `Menu` or detached `MenuHandle` and owning return focus (`DM-1`, `DM-2`, `DM-5`).
#[component]
pub fn MenuTrigger(props: MenuTriggerProps) -> Element {
    let _handle_version = use_overlay_handle_version(props.handle.as_any());
    let stable_id = use_stable_id(None);
    let detached_open_delay = use_cancellable_delay();
    let detached_close_delay = use_cancellable_delay();
    let root = try_use_context::<MenuRootContext>();
    let menubar_ctx = try_use_context::<MenubarRuntimeContext>();
    let single_ctx = try_use_context::<MenubarSingleMenuContext>();
    let is_menubar_bridged = props.handle.is_none()
        && root
            .as_ref()
            .is_some_and(|r| r.variant == MenuVariant::Menubar)
        && menubar_ctx.is_some()
        && single_ctx.is_some();

    let id = if let Some(custom_id) = props.id {
        custom_id
    } else if is_menubar_bridged
        && let Some(ref single) = single_ctx
    {
        single.trigger_id.read().clone()
    } else if props.handle.is_none()
        && let Some(ref rt) = root
    {
        rt.relationships.trigger_id().to_owned()
    } else {
        format!("menu-trigger-{stable_id}")
    };

    if is_menubar_bridged
        && let Some(ref single) = single_ctx
    {
        let mut tid = single.trigger_id;
        sync_signal(&mut tid, id.clone());
        let mut dis = single.disabled;
        sync_signal(&mut dis, props.disabled);
    }

    let mounted_slot: Rc<RefCell<Option<Rc<MountedData>>>> =
        use_hook(|| Rc::new(RefCell::new(None)));

    // Register/unregister with inline MenuRootContext when no detached handle is active.
    let latest_inline_tid: Rc<RefCell<Option<String>>> = use_hook(|| Rc::new(RefCell::new(None)));
    if props.handle.is_none() {
        let rt = root
            .as_ref()
            .expect("MenuTrigger must be rendered inside MenuRoot or given a `handle` prop");
        let mut prev = latest_inline_tid.borrow_mut();
        if prev.as_deref() != Some(id.as_str()) {
            if let Some(old) = prev.as_deref() {
                rt.unregister_inline_trigger(old);
            }
            *prev = Some(id.clone());
        }
        rt.register_inline_trigger(&id);
    } else if let Some(old) = latest_inline_tid.borrow_mut().take()
        && let Some(ref rt) = root
    {
        rt.unregister_inline_trigger(&old);
    }

    let tid_for_inline_drop = Rc::clone(&latest_inline_tid);
    let root_for_drop = root.clone();
    use_drop(move || {
        detached_open_delay.cancel();
        detached_close_delay.cancel();
        if let Some(current) = tid_for_inline_drop.borrow_mut().take()
            && let Some(rt) = root_for_drop
        {
            rt.unregister_inline_trigger(&current);
        }
    });

    // Register/update/unregister on detached handle when `handle` is provided.
    let registered_handle_entry: Rc<RefCell<Option<(AnyMenuHandle, String)>>> =
        use_hook(|| Rc::new(RefCell::new(None)));
    {
        let mut slot = registered_handle_entry.borrow_mut();
        match (&*slot, props.handle.as_any()) {
            (Some((prev_h, prev_id)), Some(next_h)) if prev_h == next_h && prev_id == &id => {
                next_h.update_trigger_payload(&id, props.payload.clone());
            }
            (_, Some(next_h)) => {
                if let Some((prev_h, prev_id)) = slot.take() {
                    prev_h.unregister_trigger(&prev_id);
                }
                next_h.register_trigger(
                    id.clone(),
                    mounted_slot.borrow().clone(),
                    props.payload.clone(),
                );
                *slot = Some((next_h.clone(), id.clone()));
            }
            (Some(_), None) => {
                if let Some((prev_h, prev_id)) = slot.take() {
                    prev_h.unregister_trigger(&prev_id);
                }
            }
            (None, None) => {}
        }
    }
    let handle_entry_for_drop = Rc::clone(&registered_handle_entry);
    use_drop(move || {
        if let Some((prev_h, prev_id)) = handle_entry_for_drop.borrow_mut().take() {
            prev_h.unregister_trigger(&prev_id);
        }
    });

    let disabled = props.disabled || root.as_ref().is_some_and(MenuRootContext::is_disabled);
    let (is_trigger_open, content_id) = if let Some(any_handle) = props.handle.as_any() {
        let opened_by_this = any_handle.is_opened_by_trigger(&id);
        let cid = any_handle
            .attached_popup_id()
            .or_else(|| root.as_ref().map(|r| r.root_surface.current_content_id()))
            .unwrap_or_default();
        (opened_by_this, cid)
    } else {
        let rt = root
            .as_ref()
            .expect("MenuTrigger requires MenuRootContext when `handle` is not provided");
        let opened_by_this = rt.is_opened_by_inline_trigger(&id);
        let cid = rt.root_surface.current_content_id();
        (opened_by_this, cid)
    };

    let attrs = MenuTriggerAttributes::from_parts(
        id.clone(),
        &content_id,
        is_trigger_open,
        disabled,
        MenuVariant::Menu,
    );

    let toggled_on_pointer_down = use_signal(|| false);

    if let (true, Some(menubar), Some(single)) = (is_menubar_bridged, menubar_ctx, single_ctx) {
        let effective_disabled = props.disabled
            || root.as_ref().is_some_and(MenuRootContext::is_disabled)
            || menubar.state.read().is_disabled();
        let content_id = single.content_id.read().clone();
        let attrs = menubar.state.read().trigger_attrs(
            &single.value,
            id.clone(),
            &content_id,
            effective_disabled,
        );

        let handle_for_mount = props.handle.as_any().cloned();
        let tid_for_mount = id;
        let mounted_slot_for_cb = Rc::clone(&mounted_slot);

        let pd_mb = menubar.clone();
        let pd_val = single.value.clone();
        let mut pd_flag = toggled_on_pointer_down;
        let on_pointer_down = EventHandler::new(move |evt: PointerEvent| {
            if effective_disabled {
                return;
            }
            if evt.pointer_type() == "mouse"
                && evt
                    .trigger_button()
                    .is_some_and(|b| b != MouseButton::Primary)
            {
                return;
            }
            pd_flag.set(true);
            if pd_mb.is_menu_open(&pd_val) {
                pd_mb.close_menu(&pd_val);
            } else {
                pd_mb.open_menu(&pd_val, MenuOpenFocusTarget::ContentContainer);
            }
        });

        let clk_mb = menubar.clone();
        let clk_val = single.value.clone();
        let mut clk_flag = toggled_on_pointer_down;
        let on_click = EventHandler::new(move |_evt: MouseEvent| {
            if effective_disabled {
                return;
            }
            if *clk_flag.peek() {
                clk_flag.set(false);
                return;
            }
            if clk_mb.is_menu_open(&clk_val) {
                clk_mb.close_menu(&clk_val);
            } else {
                clk_mb.open_menu(&clk_val, MenuOpenFocusTarget::FirstItem);
            }
        });

        let pe_mb = menubar.clone();
        let pe_val = single.value.clone();
        let on_pointer_enter = EventHandler::new(move |evt: PointerEvent| {
            if effective_disabled || evt.pointer_type() == "touch" {
                return;
            }
            pe_mb.on_trigger_pointer_enter(&pe_val);
        });

        let f_mb = menubar.clone();
        let f_val = single.value.clone();
        let on_focus = EventHandler::new(move |_evt: FocusEvent| {
            if effective_disabled {
                return;
            }
            let mut st = f_mb.state;
            let _ = st.try_write().map(|mut w| {
                w.set_current_tabstop_value(Some(f_val.clone()));
                w.set_highlighted_value(Some(f_val.clone()));
            });
        });

        let b_mb = menubar.clone();
        let b_val = single.value.clone();
        let on_blur = EventHandler::new(move |_evt: FocusEvent| {
            let mut st = b_mb.state;
            let _ = st.try_write().map(|mut w| {
                if w.highlighted_value() == Some(b_val.as_str()) {
                    w.set_highlighted_value(None);
                }
            });
        });

        let kd_mb = menubar;
        let kd_val = single.value;
        let on_key_down = EventHandler::new(move |evt: KeyboardEvent| {
            if effective_disabled {
                return;
            }
            kd_mb.on_trigger_key(&kd_val, &evt);
        });

        let is_trigger_open = attrs.aria_expanded;
        let data_state_str = attrs.data_state.as_str();
        let data_popup_open = attrs.data_popup_open();
        let data_pressed = attrs.data_pressed();
        let part_attr = MenuPart::Trigger.static_data_attr_name(MenuVariant::Menubar);

        let mut base = Vec::with_capacity(26);
        base.push(Attribute::new("type", "button", None, false));
        base.push(Attribute::new("id", attrs.id, None, false));
        base.push(Attribute::new("role", attrs.role, None, false));
        base.push(Attribute::new("tabindex", attrs.tabindex, None, false));
        if attrs.disabled {
            base.push(Attribute::new("disabled", true, None, false));
        }
        base.push(Attribute::new(
            "aria-haspopup",
            attrs.aria_haspopup,
            None,
            false,
        ));
        base.push(Attribute::new(
            "aria-expanded",
            if attrs.aria_expanded { "true" } else { "false" },
            None,
            false,
        ));
        push_attr_opt(&mut base, "aria-controls", attrs.aria_controls);
        push_attr_opt(&mut base, "aria-disabled", attrs.aria_disabled);
        base.push(Attribute::new("data-state", data_state_str, None, false));
        push_bool_data_attr(&mut base, "data-open", is_trigger_open);
        push_bool_data_attr(&mut base, "data-closed", !is_trigger_open);
        push_attr_opt(&mut base, "data-popup-open", data_popup_open);
        push_attr_opt(&mut base, "data-pressed", data_pressed);
        push_attr_opt(&mut base, "data-highlighted", attrs.data_highlighted);
        push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
        base.push(Attribute::new(part_attr, "", None, false));
        push_event_handler::<MountedData>(
            &mut base,
            "onmounted",
            Some(EventHandler::new(move |evt: MountedEvent| {
                let data = evt.data();
                *mounted_slot_for_cb.borrow_mut() = Some(data.clone());
                if let Some(ref h) = handle_for_mount {
                    h.update_trigger_mounted(&tid_for_mount, Some(data));
                }
            })),
        );
        push_event_handler::<PointerData>(&mut base, "onpointerdown", Some(on_pointer_down));
        push_event_handler::<MouseData>(&mut base, "onclick", Some(on_click));
        push_event_handler::<PointerData>(&mut base, "onpointerenter", Some(on_pointer_enter));
        push_event_handler::<PointerData>(&mut base, "onpointermove", Some(on_pointer_enter));
        push_event_handler::<FocusData>(&mut base, "onfocus", Some(on_focus));
        push_event_handler::<FocusData>(&mut base, "onblur", Some(on_blur));
        push_event_handler::<KeyboardData>(&mut base, "onkeydown", Some(on_key_down));

        let mut user = collect_user_attrs(props.class, props.style, props.attributes);
        push_event_handler::<MouseData>(&mut user, "onclick", props.on_click);
        push_event_handler::<KeyboardData>(&mut user, "onkeydown", props.on_key_down);
        push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
        let merged = merge_props(base, user);

        if let Some(child) = props.child {
            return child.call(merged);
        }

        return rsx! {
            button {
                ..merged,
                {props.children}
            }
        };
    }

    let handle_for_mount = props.handle.as_any().cloned();
    let tid_for_mount = id.clone();
    let mounted_slot_for_cb = Rc::clone(&mounted_slot);

    let pd_root = root.clone();
    let pd_handle = props.handle.as_any().cloned();
    let pd_tid = id.clone();
    let mut pd_flag = toggled_on_pointer_down;
    let on_pointer_down = EventHandler::new(move |evt: PointerEvent| {
        if disabled {
            return;
        }
        if evt.pointer_type() == "mouse"
            && evt
                .trigger_button()
                .is_some_and(|b| b != MouseButton::Primary)
        {
            return;
        }
        detached_open_delay.cancel();
        detached_close_delay.cancel();
        let effective_root = pd_root
            .clone()
            .or_else(|| pd_handle.as_ref().and_then(lookup_detached_menu_runtime));
        if let Some(ref rt) = effective_root
            && rt.should_stick_and_promote_on_trigger_press(&pd_tid)
        {
            pd_flag.set(true);
            rt.mark_trigger_open();
            return;
        }
        if let Some(ref rt) = effective_root {
            rt.cancel_hover_timers();
            rt.set_opened_via_hover(false);
        }
        pd_flag.set(true);
        if let Some(ref h) = pd_handle {
            if h.is_opened_by_trigger(&pd_tid) {
                h.close();
            } else {
                if let Some(ref rt) = effective_root {
                    rt.record_click_open(Some(&pd_tid));
                    rt.mark_trigger_open();
                    let mut tgt = rt.root_surface.open_focus_target;
                    let _ = tgt
                        .try_write()
                        .map(|mut w| *w = MenuOpenFocusTarget::ContentContainer);
                }
                h.activate_trigger(&pd_tid, true);
            }
        } else if let Some(ref rt) = pd_root {
            if rt.is_open() && !rt.is_opened_by_inline_trigger(&pd_tid) {
                rt.activate_inline_trigger(&pd_tid);
                rt.record_click_open(Some(&pd_tid));
                rt.mark_trigger_open();
                let _ = rt.notify_open_trigger_switch_with_context(ChangeContext::new(
                    ChangeReason::Activation,
                    ChangeSource::Mouse,
                ));
            } else {
                rt.activate_inline_trigger(&pd_tid);
                let next = !rt.is_open();
                if next {
                    rt.record_click_open(Some(&pd_tid));
                    rt.mark_trigger_open();
                }
                let mut tgt = rt.root_surface.open_focus_target;
                let _ = tgt
                    .try_write()
                    .map(|mut w| *w = MenuOpenFocusTarget::ContentContainer);
                rt.request_open_change(next);
            }
        }
    });

    let clk_root = root.clone();
    let clk_handle = props.handle.as_any().cloned();
    let clk_tid = id.clone();
    let mut clk_flag = toggled_on_pointer_down;
    let on_click = EventHandler::new(move |_evt: MouseEvent| {
        if disabled {
            return;
        }
        if *clk_flag.peek() {
            clk_flag.set(false);
            return;
        }
        detached_open_delay.cancel();
        detached_close_delay.cancel();
        let effective_root = clk_root
            .clone()
            .or_else(|| clk_handle.as_ref().and_then(lookup_detached_menu_runtime));
        if let Some(ref rt) = effective_root
            && rt.should_stick_and_promote_on_trigger_press(&clk_tid)
        {
            rt.mark_trigger_open();
            return;
        }
        if let Some(ref rt) = effective_root {
            rt.cancel_hover_timers();
            rt.set_opened_via_hover(false);
        }
        if let Some(ref h) = clk_handle {
            if h.is_opened_by_trigger(&clk_tid) {
                h.close();
            } else {
                if let Some(ref rt) = effective_root {
                    rt.record_click_open(Some(&clk_tid));
                    rt.mark_trigger_open();
                    let mut tgt = rt.root_surface.open_focus_target;
                    let _ = tgt
                        .try_write()
                        .map(|mut w| *w = MenuOpenFocusTarget::FirstItem);
                }
                h.activate_trigger(&clk_tid, true);
            }
        } else if let Some(ref rt) = clk_root {
            if rt.is_open() && !rt.is_opened_by_inline_trigger(&clk_tid) {
                rt.activate_inline_trigger(&clk_tid);
                rt.record_click_open(Some(&clk_tid));
                rt.mark_trigger_open();
                let _ = rt.notify_open_trigger_switch_with_context(ChangeContext::new(
                    ChangeReason::Activation,
                    ChangeSource::Mouse,
                ));
            } else {
                rt.activate_inline_trigger(&clk_tid);
                let next = !rt.is_open();
                if next {
                    rt.record_click_open(Some(&clk_tid));
                    rt.mark_trigger_open();
                }
                let target = if next {
                    MenuOpenFocusTarget::FirstItem
                } else {
                    MenuOpenFocusTarget::ContentContainer
                };
                let mut tgt = rt.root_surface.open_focus_target;
                let _ = tgt.try_write().map(|mut w| *w = target);
                rt.request_open_change(next);
            }
        }
    });

    let kd_root = root.clone();
    let kd_handle = props.handle.as_any().cloned();
    let kd_tid = id.clone();
    let on_key_down = EventHandler::new(move |evt: KeyboardEvent| {
        if disabled || is_ime_composing_key(&evt) {
            return;
        }
        let Some(key) = translate_menu_key(&evt.key()) else {
            return;
        };
        if matches!(
            key,
            MenuKey::Enter | MenuKey::Space | MenuKey::ArrowDown | MenuKey::ArrowUp
        ) {
            evt.prevent_default();
            evt.stop_propagation();
            detached_open_delay.cancel();
            detached_close_delay.cancel();
            if let Some(ref rt) = kd_root {
                rt.cancel_hover_timers();
                rt.set_opened_via_hover(false);
                rt.mark_trigger_open();
                let focus_target = if key == MenuKey::ArrowUp {
                    MenuOpenFocusTarget::LastItem
                } else {
                    MenuOpenFocusTarget::FirstItem
                };
                let mut tgt = rt.root_surface.open_focus_target;
                let _ = tgt.try_write().map(|mut w| *w = focus_target);
            }
            if let Some(ref h) = kd_handle {
                h.activate_trigger(&kd_tid, true);
            } else if let Some(ref rt) = kd_root {
                rt.activate_inline_trigger(&kd_tid);
                rt.request_open_change(true);
            }
        }
    });

    let force_pointer_events_auto = is_trigger_open
        && (root
            .as_ref()
            .is_some_and(|rt| rt.variant == MenuVariant::Menu && rt.is_modal() && rt.is_open())
            || props
                .handle
                .as_any()
                .is_some_and(|h| h.is_open() && is_modal_pointer_lock_active()));

    let hover_delay_ms = props.delay.unwrap_or(MENU_DEFAULT_HOVER_OPEN_DELAY_MS);
    let hover_close_delay_ms = props
        .close_delay
        .unwrap_or(MENU_DEFAULT_HOVER_CLOSE_DELAY_MS);
    let enter_root = root.clone();
    let enter_handle = props.handle.as_any().cloned();
    let enter_tid = id.clone();
    let leave_root = root;
    let leave_handle = props.handle.as_any().cloned();
    let leave_tid = id.clone();

    let data_state_str = attrs.data_state.as_str();
    let part_attr = MenuPart::Trigger.static_data_attr_name(MenuVariant::Menu);

    let data_popup_open = attrs.data_popup_open();
    let data_pressed = attrs.data_pressed();

    let mut base = Vec::with_capacity(20);
    base.push(Attribute::new("type", "button", None, false));
    base.push(Attribute::new("id", attrs.id, None, false));
    if attrs.disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    base.push(Attribute::new(
        "aria-haspopup",
        attrs.aria_haspopup,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-expanded",
        if attrs.aria_expanded { "true" } else { "false" },
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-controls", attrs.aria_controls);
    base.push(Attribute::new("data-state", data_state_str, None, false));
    push_bool_data_attr(&mut base, "data-open", is_trigger_open);
    push_bool_data_attr(&mut base, "data-closed", !is_trigger_open);
    push_attr_opt(&mut base, "data-popup-open", data_popup_open);
    push_attr_opt(&mut base, "data-pressed", data_pressed);
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    if force_pointer_events_auto {
        base.push(Attribute::new("style", "pointer-events: auto;", None, false));
    }
    base.push(Attribute::new(part_attr, "", None, false));
    push_event_handler::<MountedData>(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            let data = evt.data();
            *mounted_slot_for_cb.borrow_mut() = Some(data.clone());
            if let Some(ref h) = handle_for_mount {
                h.update_trigger_mounted(&tid_for_mount, Some(data));
            }
        })),
    );
    push_event_handler::<PointerData>(&mut base, "onpointerdown", Some(on_pointer_down));
    if props.open_on_hover {
        push_event_handler::<PointerData>(
            &mut base,
            "onpointerenter",
            Some(EventHandler::new(move |evt: PointerEvent| {
                if disabled || evt.pointer_type() == "touch" {
                    return;
                }
                detached_close_delay.cancel();
                let effective_root = enter_root
                    .clone()
                    .or_else(|| enter_handle.as_ref().and_then(lookup_detached_menu_runtime));
                if let Some(ref rt) = effective_root {
                    let rt_open = rt.clone();
                    let h_open = enter_handle.clone();
                    let tid = enter_tid.clone();
                    rt.schedule_hover_open_for_trigger(
                        Some(tid.clone()),
                        hover_delay_ms,
                        hover_close_delay_ms,
                        move || {
                            let mut tgt = rt_open.root_surface.open_focus_target;
                            let _ = tgt
                                .try_write()
                                .map(|mut w| *w = MenuOpenFocusTarget::None);
                            if let Some(ref h) = h_open {
                                h.activate_trigger(&tid, true);
                            } else {
                                let switched = rt_open.is_open()
                                    && !rt_open.is_opened_by_inline_trigger(&tid);
                                rt_open.activate_inline_trigger(&tid);
                                let ctx =
                                    ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse);
                                if switched {
                                    rt_open.mark_trigger_open();
                                    let _ = rt_open.notify_open_trigger_switch_with_context(ctx);
                                } else {
                                    let _ = rt_open.request_open_change_with_context(true, ctx);
                                }
                            }
                        },
                    );
                } else if let Some(ref h) = enter_handle {
                    let h_open = h.clone();
                    let tid = enter_tid.clone();
                    if hover_delay_ms == 0 {
                        h_open.activate_trigger(&tid, true);
                    } else {
                        detached_open_delay.schedule(hover_delay_ms, move || {
                            h_open.activate_trigger(&tid, true);
                        });
                    }
                }
            })),
        );
        push_event_handler::<PointerData>(
            &mut base,
            "onpointerleave",
            Some(EventHandler::new(move |evt: PointerEvent| {
                if disabled || evt.pointer_type() == "touch" {
                    return;
                }
                detached_open_delay.cancel();
                let coords = evt.data().client_coordinates();
                let exit_point = Point2D::new(coords.x, coords.y);
                let effective_root = leave_root
                    .clone()
                    .or_else(|| leave_handle.as_ref().and_then(lookup_detached_menu_runtime));
                if let Some(ref rt) = effective_root {
                    let rt_close = rt.clone();
                    let h_close = leave_handle.clone();
                    let tid = leave_tid.clone();
                    rt.on_trigger_hover_leave(
                        &tid,
                        exit_point,
                        hover_close_delay_ms,
                        move || {
                            if !rt_close.is_open() || !rt_close.is_opened_via_hover() {
                                return;
                            }
                            let mut ig = rt_close.ignore_close_auto_focus;
                            let _ = ig.try_write().map(|mut w| *w = true);
                            if let Some(ref h) = h_close {
                                h.close();
                            } else if !rt_close
                                .request_open_change_with_context(
                                    false,
                                    ChangeContext::new(ChangeReason::Close, ChangeSource::Mouse),
                                )
                                .is_accepted()
                            {
                                let _ = ig.try_write().map(|mut w| *w = false);
                            }
                        },
                    );
                } else if let Some(ref h) = leave_handle {
                    let h_close = h.clone();
                    let tid = leave_tid.clone();
                    if hover_close_delay_ms == 0 {
                        detached_close_delay.schedule_next_frame(move || {
                            if h_close.is_opened_by_trigger(&tid) {
                                h_close.close();
                            }
                        });
                    } else {
                        detached_close_delay.schedule(hover_close_delay_ms, move || {
                            if h_close.is_opened_by_trigger(&tid) {
                                h_close.close();
                            }
                        });
                    }
                }
            })),
        );
    }
    push_event_handler::<MouseData>(&mut base, "onclick", Some(on_click));
    push_event_handler::<KeyboardData>(&mut base, "onkeydown", Some(on_key_down));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MouseData>(&mut user, "onclick", props.on_click);
    push_event_handler::<KeyboardData>(&mut user, "onkeydown", props.on_key_down);
    push_event_handler::<MountedData>(&mut user, "onmounted", props.on_mounted);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {props.children}
        }
    }
}
