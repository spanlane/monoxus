use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, merge_attributes_with_part, merge_global_attributes, merge_props,
        push_attr_opt, push_bool_data_attr, push_event_handler,
    },
    overlay::{
        AnyPopoverHandle, OverlayPayload, PopoverHandleProp, is_modal_pointer_lock_active,
        use_cancellable_delay, use_overlay_handle_version,
    },
    shared::{data_disabled_attr, use_stable_id},
};
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};
use crate::popover::{components::PopoverContext, types::PopoverStateRequest};

#[derive(Props, Clone, PartialEq)]
pub struct PopoverTriggerProps {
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
    pub handle: PopoverHandleProp,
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
    #[props(default)]
    pub children: Element,
}

/// Specification for [`render_popover_trigger_surface`] (plain Rust function, zero internal
/// `#[component]` overhead per `Dioxus #5894`, shared by `DatePickerTrigger` and
/// `DateRangePickerTrigger`).
#[allow(dead_code)]
pub(crate) struct PopoverTriggerSurfaceSpec {
    pub id: Option<String>,
    pub class: Option<String>,
    pub style: Option<String>,
    pub disabled: bool,
    pub as_child: bool,
    pub extra_data_attr: Option<&'static str>,
    pub on_click: Option<EventHandler<MouseEvent>>,
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    pub on_blur: Option<EventHandler<FocusEvent>>,
    pub on_focus_in: Option<EventHandler<FocusEvent>>,
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// View passed to `render_as_child` inside [`render_popover_trigger_surface`].
#[allow(dead_code)]
pub(crate) struct PopoverTriggerSurfaceView {
    pub id: String,
    pub disabled: bool,
    pub is_open: bool,
    pub aria_haspopup: &'static str,
    pub aria_expanded: bool,
    pub aria_controls: Option<String>,
    pub data_state: &'static str,
    pub data_disabled: Option<&'static str>,
    pub tabindex: Option<&'static str>,
    pub class: Option<String>,
    pub style: Option<String>,
    pub on_mounted: EventHandler<MountedEvent>,
    pub on_pointer_down: EventHandler<PointerEvent>,
    pub on_click: EventHandler<MouseEvent>,
    pub on_key_down: EventHandler<KeyboardEvent>,
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Plain Rust monomorphized render helper for picker triggers (zero internal `#[component]`,
/// compliant with `Dioxus #5894` and `Dioxus #3717`).
#[allow(dead_code)]
pub(crate) fn render_popover_trigger_surface<F>(
    spec: PopoverTriggerSurfaceSpec,
    render_as_child: F,
) -> Element
where
    F: FnOnce(PopoverTriggerSurfaceView) -> Option<Element>,
{
    let ctx = use_context::<PopoverContext>();
    let runtime = ctx.runtime.read().clone();
    let trigger = runtime.trigger();
    let trigger_id = spec.id.unwrap_or_else(|| trigger.id().to_string());

    let latest_tid = use_hook(|| Rc::new(RefCell::new(trigger_id.clone())));
    {
        let mut prev = latest_tid.borrow_mut();
        if *prev != trigger_id {
            runtime.unregister_trigger_id(&prev);
            *prev = trigger_id.clone();
        }
    }
    runtime.register_trigger_id(&trigger_id);
    let tid_for_drop = Rc::clone(&latest_tid);
    let runtime_for_drop = runtime.clone();
    use_drop(move || {
        let current = tid_for_drop.borrow().clone();
        runtime_for_drop.unregister_trigger_id(&current);
    });

    let disabled = spec.disabled;
    let is_open = runtime.is_open();
    let tabindex = (!disabled).then_some("0");
    let data_disabled = data_disabled_attr(disabled);
    let data_state = match trigger.data_state() {
        monoxus_dom_foundation::foundation::state::DataState::Open => "open",
        _ => "closed",
    };
    let aria_expanded = trigger.aria_expanded();
    let aria_controls = trigger.aria_controls().map(str::to_owned);

    let consumer_mounted = spec.on_mounted;
    let consumer_click = spec.on_click;
    let consumer_key_down = spec.on_key_down;
    let mut blur_slot = use_hook(|| CopyValue::new(spec.on_blur));
    blur_slot.set(spec.on_blur);
    let mut focus_in_slot = use_hook(|| CopyValue::new(spec.on_focus_in));
    focus_in_slot.set(spec.on_focus_in);
    let mut focus_out_slot = use_hook(|| CopyValue::new(spec.on_focus_out));
    focus_out_slot.set(spec.on_focus_out);

    let attrs_with_part = match spec.extra_data_attr {
        Some(part_attr) => merge_attributes_with_part(spec.attributes, part_attr),
        None => spec.attributes,
    };

    if spec.as_child {
        let on_mounted = {
            let mut mount_cb = runtime.mount_trigger();
            EventHandler::new(move |evt: MountedEvent| {
                mount_cb(evt.clone());
                if let Some(handler) = consumer_mounted {
                    handler.call(evt);
                }
            })
        };
        let on_pointer_down = {
            let mut pd_cb = runtime.trigger_pointer_down();
            EventHandler::new(move |evt: PointerEvent| {
                if !disabled {
                    pd_cb(evt);
                }
            })
        };
        let on_click = {
            let mut click_cb = runtime.trigger_click();
            EventHandler::new(move |evt: MouseEvent| {
                if disabled {
                    return;
                }
                click_cb(evt.clone());
                if let Some(handler) = consumer_click {
                    handler.call(evt);
                }
            })
        };
        let on_key_down = EventHandler::new(move |evt: KeyboardEvent| {
            if let Some(handler) = consumer_key_down {
                handler.call(evt);
            }
        });
        let view = PopoverTriggerSurfaceView {
            id: trigger_id.clone(),
            disabled,
            is_open,
            aria_haspopup: "dialog",
            aria_expanded,
            aria_controls: aria_controls.clone(),
            data_state,
            data_disabled,
            tabindex,
            class: spec.class.clone(),
            style: spec.style.clone(),
            on_mounted,
            on_pointer_down,
            on_click,
            on_key_down,
            attributes: attrs_with_part.clone(),
            children: spec.children.clone(),
        };
        if let Some(el) = render_as_child(view) {
            return el;
        }
    }

    let merged = merge_global_attributes(
        spec.class.as_deref(),
        spec.style.as_deref(),
        attrs_with_part,
    );

    let mut mount_cb = runtime.mount_trigger();
    let mut pd_cb = runtime.trigger_pointer_down();
    let mut click_cb = runtime.trigger_click();

    rsx! {
        button {
            id: "{trigger_id}",
            r#type: "button",
            class: merged.class.as_deref(),
            style: merged.style.as_deref(),
            disabled: disabled,
            tabindex: tabindex,
            aria_haspopup: "dialog",
            aria_expanded: "{aria_expanded}",
            aria_controls: aria_controls.as_deref(),
            "data-state": data_state,
            "data-disabled": data_disabled,
            onmounted: move |evt: MountedEvent| {
                mount_cb(evt.clone());
                if let Some(handler) = consumer_mounted {
                    handler.call(evt);
                }
            },
            onpointerdown: move |evt: PointerEvent| {
                if !disabled {
                    pd_cb(evt);
                }
            },
            onclick: move |evt: MouseEvent| {
                if disabled {
                    return;
                }
                click_cb(evt.clone());
                if let Some(handler) = consumer_click {
                    handler.call(evt);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if let Some(handler) = consumer_key_down {
                    handler.call(evt);
                }
            },
            onblur: move |evt: FocusEvent| {
                if let Some(handler) = blur_slot.try_read().ok().and_then(|s| *s) {
                    handler.call(evt);
                }
            },
            onfocusin: move |evt: FocusEvent| {
                if let Some(handler) = focus_in_slot.try_read().ok().and_then(|s| *s) {
                    handler.call(evt);
                }
            },
            onfocusout: move |evt: FocusEvent| {
                if let Some(handler) = focus_out_slot.try_read().ok().and_then(|s| *s) {
                    handler.call(evt);
                }
            },
            ..merged.rest,
            {spec.children}
        }
    }
}

#[component]
pub fn PopoverTrigger(props: PopoverTriggerProps) -> Element {
    let PopoverTriggerProps {
        id,
        class,
        style,
        disabled,
        open_on_hover,
        delay,
        close_delay,
        handle,
        payload,
        on_click,
        on_key_down,
        on_mounted,
        child,
        attributes,
        children,
    } = props;

    let _handle_version = use_overlay_handle_version(handle.as_any());
    let stable_id = use_stable_id(None);
    let detached_open_delay = use_cancellable_delay();
    let detached_close_delay = use_cancellable_delay();
    let ctx = try_consume_context::<PopoverContext>();
    let runtime = ctx.as_ref().map(|c| c.runtime.read().clone());
    let inline_trigger = runtime.as_ref().map(|rt| rt.trigger());

    let trigger_id = if let Some(custom_id) = id {
        custom_id
    } else if handle.is_none()
        && let Some(ref trigger) = inline_trigger
    {
        trigger.id().to_string()
    } else {
        format!("popover-trigger-{stable_id}")
    };

    let mounted_slot: Rc<RefCell<Option<Rc<MountedData>>>> =
        use_hook(|| Rc::new(RefCell::new(None)));

    // Register/unregister with inline PopoverRuntime only when no detached handle is active.
    let latest_inline_tid: Rc<RefCell<Option<String>>> = use_hook(|| Rc::new(RefCell::new(None)));
    if handle.is_none() {
        let rt = runtime
            .as_ref()
            .expect("PopoverTrigger must be rendered inside PopoverRoot or given a `handle` prop");
        let mut prev = latest_inline_tid.borrow_mut();
        if prev.as_deref() != Some(trigger_id.as_str()) {
            if let Some(old) = prev.as_deref() {
                rt.unregister_inline_trigger(old);
            }
            *prev = Some(trigger_id.clone());
        }
        rt.register_inline_trigger(&trigger_id);
    } else if let Some(old) = latest_inline_tid.borrow_mut().take()
        && let Some(ref rt) = runtime
    {
        rt.unregister_inline_trigger(&old);
    }

    let tid_for_inline_drop = Rc::clone(&latest_inline_tid);
    let runtime_for_drop = runtime.clone();
    use_drop(move || {
        detached_open_delay.cancel();
        detached_close_delay.cancel();
        if let Some(current) = tid_for_inline_drop.borrow_mut().take()
            && let Some(rt) = runtime_for_drop
        {
            rt.unregister_inline_trigger(&current);
        }
    });

    // Register/update/unregister on detached handle when `handle` is provided.
    let registered_handle_entry: Rc<RefCell<Option<(AnyPopoverHandle, String)>>> =
        use_hook(|| Rc::new(RefCell::new(None)));
    {
        let mut slot = registered_handle_entry.borrow_mut();
        match (&*slot, handle.as_any()) {
            (Some((prev_h, prev_id)), Some(next_h))
                if prev_h == next_h && prev_id == &trigger_id =>
            {
                next_h.update_trigger_payload(&trigger_id, payload.clone());
            }
            (_, Some(next_h)) => {
                if let Some((prev_h, prev_id)) = slot.take() {
                    prev_h.unregister_trigger(&prev_id);
                }
                next_h.register_trigger(
                    trigger_id.clone(),
                    mounted_slot.borrow().clone(),
                    payload.clone(),
                );
                *slot = Some((next_h.clone(), trigger_id.clone()));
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

    let tabindex = (!disabled).then_some("0");
    let (is_trigger_open, data_state, aria_expanded, aria_controls) =
        if let Some(any_handle) = handle.as_any() {
            let opened_by_this = any_handle.is_opened_by_trigger(&trigger_id);
            let controls = if opened_by_this {
                any_handle.attached_popup_id().or_else(|| {
                    inline_trigger
                        .as_ref()
                        .and_then(|t| t.aria_controls().map(str::to_owned))
                })
            } else {
                None
            };
            (
                opened_by_this,
                if opened_by_this { "open" } else { "closed" },
                if opened_by_this { "true" } else { "false" },
                controls,
            )
        } else {
            let rt = runtime
                .as_ref()
                .expect("PopoverTrigger requires PopoverContext when `handle` is not provided");
            let trigger = inline_trigger
                .as_ref()
                .expect("PopoverTrigger requires PopoverContext when `handle` is not provided");
            let opened_by_this = rt.is_opened_by_inline_trigger(&trigger_id);
            let ds = if opened_by_this { "open" } else { "closed" };
            let ae = if opened_by_this { "true" } else { "false" };
            let controls = if opened_by_this {
                trigger.aria_controls().map(str::to_owned)
            } else {
                None
            };
            (opened_by_this, ds, ae, controls)
        };

    let handle_for_mount = handle.as_any().cloned();
    let tid_for_mount = trigger_id.clone();
    let mounted_slot_for_cb = Rc::clone(&mounted_slot);
    let runtime_for_mount = if handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let mut inline_pd_cb = if handle.is_none() {
        runtime.as_ref().map(|rt| rt.trigger_pointer_down())
    } else {
        None
    };

    let handle_for_click = handle.as_any().cloned();
    let runtime_for_click = runtime.clone();
    let tid_for_click = trigger_id.clone();

    let force_pointer_events_auto = is_trigger_open
        && (runtime
            .as_ref()
            .is_some_and(|rt| rt.lifecycle().is_modal() && rt.is_open())
            || handle
                .as_any()
                .is_some_and(|h| h.is_open() && is_modal_pointer_lock_active()));

    let hover_delay_ms = delay.unwrap_or(300);
    let hover_close_delay_ms = close_delay.unwrap_or(0);
    let handle_for_enter = handle.as_any().cloned();
    let runtime_for_enter = runtime.clone();
    let tid_for_enter = trigger_id.clone();
    let handle_for_leave = handle.as_any().cloned();
    let runtime_for_leave = runtime.clone();
    let tid_for_leave = trigger_id.clone();

    let opened_via_hover = runtime
        .as_ref()
        .cloned()
        .or_else(|| {
            handle
                .as_any()
                .and_then(crate::popover::runtime::lookup_detached_popover_runtime)
        })
        .is_some_and(|rt| rt.is_opened_via_hover());

    let mut base = Vec::with_capacity(18);
    base.push(Attribute::new("id", trigger_id, None, false));
    base.push(Attribute::new("type", "button", None, false));
    if disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_attr_opt(&mut base, "tabindex", tabindex);
    base.push(Attribute::new("aria-haspopup", "dialog", None, false));
    base.push(Attribute::new("aria-expanded", aria_expanded, None, false));
    push_attr_opt(&mut base, "aria-controls", aria_controls);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", is_trigger_open);
    push_bool_data_attr(&mut base, "data-closed", !is_trigger_open);
    push_bool_data_attr(&mut base, "data-popup-open", is_trigger_open);
    push_bool_data_attr(
        &mut base,
        "data-pressed",
        is_trigger_open && !opened_via_hover,
    );
    push_bool_data_attr(&mut base, "data-disabled", disabled);
    if force_pointer_events_auto {
        base.push(Attribute::new("style", "pointer-events: auto;", None, false));
    }
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            let data = evt.data();
            *mounted_slot_for_cb.borrow_mut() = Some(data.clone());
            if let Some(ref h) = handle_for_mount {
                h.update_trigger_mounted(&tid_for_mount, Some(data));
            } else if let Some(ref rt) = runtime_for_mount {
                rt.capture_inline_trigger(&tid_for_mount, data);
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !disabled && let Some(ref mut cb) = inline_pd_cb {
                cb(evt);
            }
        })),
    );
    if open_on_hover {
        push_event_handler(
            &mut base,
            "onpointerenter",
            Some(EventHandler::new(move |evt: PointerEvent| {
                if disabled || evt.pointer_type() == "touch" {
                    return;
                }
                detached_close_delay.cancel();
                let effective_rt = runtime_for_enter.clone().or_else(|| {
                    handle_for_enter
                        .as_ref()
                        .and_then(crate::popover::runtime::lookup_detached_popover_runtime)
                });
                if let Some(ref rt) = effective_rt {
                    let rt_open = rt.clone();
                    let h_open = handle_for_enter.clone();
                    let tid = tid_for_enter.clone();
                    rt.schedule_hover_open_for_trigger(
                        Some(tid.clone()),
                        hover_delay_ms,
                        hover_close_delay_ms,
                        move || {
                            if let Some(ref h) = h_open {
                                h.activate_trigger(&tid, true);
                            } else {
                                let switched = rt_open.is_open()
                                    && !rt_open.is_opened_by_inline_trigger(&tid);
                                rt_open.activate_inline_trigger(&tid);
                                let ctx =
                                    ChangeContext::new(ChangeReason::Open, ChangeSource::Mouse);
                                if switched {
                                    rt_open.mark_trigger_open();
                                    rt_open.notify_open_trigger_switch_with_context(ctx);
                                } else {
                                    rt_open
                                        .request_state_with_context(PopoverStateRequest::Open, ctx);
                                }
                            }
                        },
                    );
                } else if let Some(ref h) = handle_for_enter {
                    let h_open = h.clone();
                    let tid = tid_for_enter.clone();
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
        push_event_handler(
            &mut base,
            "onpointerleave",
            Some(EventHandler::new(move |evt: PointerEvent| {
                if disabled || evt.pointer_type() == "touch" {
                    return;
                }
                detached_open_delay.cancel();
                let coords = evt.data().client_coordinates();
                let exit_point =
                    monoxus_dom_foundation::foundation::overlay::Point2D::new(coords.x, coords.y);
                let effective_rt = runtime_for_leave.clone().or_else(|| {
                    handle_for_leave
                        .as_ref()
                        .and_then(crate::popover::runtime::lookup_detached_popover_runtime)
                });
                if let Some(ref rt) = effective_rt {
                    let rt_close = rt.clone();
                    let h_close = handle_for_leave.clone();
                    let tid = tid_for_leave.clone();
                    rt.on_trigger_hover_leave(
                        &tid,
                        exit_point,
                        hover_close_delay_ms,
                        move || {
                            if !rt_close.is_live_open() || !rt_close.is_opened_via_hover() {
                                return;
                            }
                            rt_close.set_ignore_close_auto_focus(true);
                            if let Some(ref h) = h_close {
                                h.close();
                            } else {
                                rt_close.request_state_with_context(
                                    PopoverStateRequest::Close,
                                    ChangeContext::new(ChangeReason::Close, ChangeSource::Mouse),
                                );
                            }
                        },
                    );
                } else if let Some(ref h) = handle_for_leave {
                    let h_close = h.clone();
                    if hover_close_delay_ms == 0 {
                        detached_close_delay.schedule_next_frame(move || {
                            h_close.close();
                        });
                    } else {
                        detached_close_delay.schedule(hover_close_delay_ms, move || {
                            h_close.close();
                        });
                    }
                }
            })),
        );
    }
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if disabled {
                evt.prevent_default();
                return;
            }
            if evt.default_action_enabled() {
                detached_open_delay.cancel();
                detached_close_delay.cancel();
                let effective_rt = runtime_for_click.clone().or_else(|| {
                    handle_for_click
                        .as_ref()
                        .and_then(crate::popover::runtime::lookup_detached_popover_runtime)
                });
                if let Some(ref rt) = effective_rt
                    && rt.should_stick_and_promote_on_trigger_press(&tid_for_click)
                {
                    rt.mark_trigger_open();
                    return;
                }
                if let Some(ref rt) = effective_rt {
                    rt.cancel_hover_timers();
                }
                if let Some(ref h) = handle_for_click {
                    if h.is_opened_by_trigger(&tid_for_click) {
                        h.close();
                    } else {
                        if let Some(ref rt) = effective_rt {
                            rt.record_click_open(Some(&tid_for_click));
                            rt.mark_trigger_open();
                        }
                        h.activate_trigger(&tid_for_click, true);
                    }
                } else if let Some(ref rt) = runtime_for_click {
                    rt.set_opened_via_hover(false);
                    if rt.is_open() && !rt.is_opened_by_inline_trigger(&tid_for_click) {
                        rt.activate_inline_trigger(&tid_for_click);
                        rt.record_click_open(Some(&tid_for_click));
                        rt.mark_trigger_open();
                        rt.notify_open_trigger_switch_with_context(ChangeContext::new(
                            ChangeReason::Activation,
                            ChangeSource::Mouse,
                        ));
                    } else {
                        rt.activate_inline_trigger(&tid_for_click);
                        if !rt.is_open() {
                            rt.record_click_open(Some(&tid_for_click));
                            rt.mark_trigger_open();
                        }
                        rt.request_state_with_context(
                            PopoverStateRequest::Toggle,
                            ChangeContext::new(ChangeReason::Activation, ChangeSource::Mouse),
                        );
                    }
                }
            }
        })),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler(&mut user, "onmounted", on_mounted);
    if !disabled {
        push_event_handler(&mut user, "onclick", on_click);
    }
    push_event_handler(&mut user, "onkeydown", on_key_down);

    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}
