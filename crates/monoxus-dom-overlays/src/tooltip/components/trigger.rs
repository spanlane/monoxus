use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr},
    keyboard::is_escape_key,
    overlay::{AnyTooltipHandle, OverlayPayload, TooltipHandleProp, use_overlay_handle_version},
    shared::use_stable_id,
};
use crate::tooltip::{
    components::TooltipRootContext,
    runtime::{FloatingTooltipRootContext, lookup_detached_tooltip_runtime},
};

#[derive(Props, Clone, PartialEq)]
pub struct TooltipTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub delay: Option<u64>,
    #[props(default)]
    pub close_delay: Option<u64>,
    #[props(default)]
    pub close_on_click: Option<bool>,
    #[props(default, into)]
    pub handle: TooltipHandleProp,
    #[props(default)]
    pub payload: Option<OverlayPayload>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn TooltipTrigger(props: TooltipTriggerProps) -> Element {
    let _handle_version = use_overlay_handle_version(props.handle.as_any());
    let stable_id = use_stable_id(None);
    let ctx = try_consume_context::<TooltipRootContext>();
    let floating_ctx = try_consume_context::<FloatingTooltipRootContext>();
    let runtime = ctx.as_ref().map(|c| c.runtime.read().clone());
    let inline_trigger = runtime.as_ref().map(|rt| rt.trigger());

    let trigger_id = if let Some(ref custom_id) = props.id {
        custom_id.clone()
    } else if props.handle.is_none()
        && let Some(ref trigger) = inline_trigger
    {
        trigger.id().to_string()
    } else {
        format!("tooltip-trigger-{stable_id}")
    };

    let mounted_slot: Rc<RefCell<Option<Rc<MountedData>>>> =
        use_hook(|| Rc::new(RefCell::new(None)));

    let registered_id_cell = use_hook(|| Rc::new(RefCell::new(None::<String>)));
    if props.handle.is_none() {
        let fctx = floating_ctx
            .expect("TooltipTrigger must be rendered inside TooltipRoot or given a `handle` prop");
        let rt = runtime
            .as_ref()
            .expect("TooltipTrigger must be rendered inside TooltipRoot or given a `handle` prop");
        if registered_id_cell.borrow().as_deref() != Some(trigger_id.as_str()) {
            if let Some(prev) = registered_id_cell.borrow().as_deref() {
                rt.unregister_inline_trigger(prev);
                fctx.unregister_trigger_id(prev);
            }
            rt.register_inline_trigger(trigger_id.clone());
            if props.id.is_some() {
                fctx.register_trigger_id(trigger_id.clone());
            }
            *registered_id_cell.borrow_mut() = Some(trigger_id.clone());
        }
    } else if let Some(prev) = registered_id_cell.borrow_mut().take() {
        if let Some(ref rt) = runtime {
            rt.unregister_inline_trigger(&prev);
        }
        if let Some(fctx) = floating_ctx {
            fctx.unregister_trigger_id(&prev);
        }
    }

    let cleanup_id_cell = Rc::clone(&registered_id_cell);
    let cleanup_runtime = runtime.clone();
    use_drop(move || {
        if let Some(id) = cleanup_id_cell.borrow_mut().take() {
            if let Some(rt) = cleanup_runtime {
                rt.unregister_inline_trigger(&id);
            }
            if let Some(fctx) = floating_ctx {
                fctx.unregister_trigger_id(&id);
            }
        }
    });

    // Register/update/unregister on detached handle when `handle` is provided.
    let registered_handle_entry: Rc<RefCell<Option<(AnyTooltipHandle, String)>>> =
        use_hook(|| Rc::new(RefCell::new(None)));
    {
        let mut slot = registered_handle_entry.borrow_mut();
        match (&*slot, props.handle.as_any()) {
            (Some((prev_h, prev_id)), Some(next_h))
                if prev_h == next_h && prev_id == &trigger_id =>
            {
                next_h.update_trigger_payload(&trigger_id, props.payload.clone());
            }
            (_, Some(next_h)) => {
                if let Some((prev_h, prev_id)) = slot.take() {
                    prev_h.unregister_trigger(&prev_id);
                }
                next_h.register_trigger(
                    trigger_id.clone(),
                    mounted_slot.borrow().clone(),
                    props.payload.clone(),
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

    let mounted_once = use_hook(|| Rc::new(Cell::new(false)));
    let runtime_sig_opt = ctx.as_ref().map(|c| c.runtime);
    use_effect(use_reactive((&trigger_id,), move |_| {
        if mounted_once.get() {
            if let Some(sig) = runtime_sig_opt {
                sig.peek().resync_positioning_if_open();
            }
        } else {
            mounted_once.set(true);
        }
    }));

    let (aria_describedby, is_trigger_open, root_disabled) =
        if let Some(any_handle) = props.handle.as_any() {
            let detached_rt = lookup_detached_tooltip_runtime(any_handle);
            let opened_by_this = any_handle.is_opened_by_trigger(&trigger_id);
            let describedby = if opened_by_this {
                detached_rt
                    .as_ref()
                    .filter(|rt| !rt.is_content_hidden())
                    .map(|rt| rt.effective_content_id())
                    .or_else(|| {
                        inline_trigger
                            .as_ref()
                            .and_then(|t| t.aria_describedby().map(str::to_owned))
                    })
            } else {
                None
            };
            let rt_disabled = detached_rt.as_ref().is_some_and(|rt| rt.is_disabled());
            (describedby, opened_by_this, rt_disabled)
        } else {
            let rt = runtime
                .as_ref()
                .expect("TooltipTrigger requires TooltipRootContext when `handle` is not provided");
            let active = rt.is_trigger_active(&trigger_id);
            let describedby = if active {
                inline_trigger
                    .as_ref()
                    .and_then(|t| t.aria_describedby().map(str::to_owned))
            } else {
                None
            };
            (describedby, active, rt.is_disabled())
        };
    let data_state = if is_trigger_open { "open" } else { "closed" };

    let disabled = props.disabled;
    let trigger_disabled = props.disabled || root_disabled;
    let delay = props.delay;
    let close_delay = props.close_delay;
    let close_on_click = props.close_on_click;

    let handle_for_mount = props.handle.as_any().cloned();
    let tid_for_mount = trigger_id.clone();
    let mounted_slot_cb = Rc::clone(&mounted_slot);
    let inline_rt_mount = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let handle_for_pd = props.handle.as_any().cloned();
    let tid_for_pd = trigger_id.clone();
    let inline_rt_pd = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let handle_for_pc = props.handle.as_any().cloned();
    let inline_rt_pc = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let handle_for_enter = props.handle.as_any().cloned();
    let tid_for_enter = trigger_id.clone();
    let inline_rt_enter = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let handle_for_leave = props.handle.as_any().cloned();
    let tid_for_leave = trigger_id.clone();
    let inline_rt_leave = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let handle_for_move = props.handle.as_any().cloned();
    let inline_rt_move = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let handle_for_focus = props.handle.as_any().cloned();
    let tid_for_focus = trigger_id.clone();
    let inline_rt_focus = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let handle_for_blur = props.handle.as_any().cloned();
    let tid_for_blur = trigger_id.clone();
    let inline_rt_blur = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let handle_for_click = props.handle.as_any().cloned();
    let tid_for_click = trigger_id.clone();
    let inline_rt_click = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let handle_for_keydown = props.handle.as_any().cloned();
    let tid_for_keydown = trigger_id.clone();
    let inline_rt_keydown = if props.handle.is_none() {
        runtime.clone()
    } else {
        None
    };

    let mut base = Vec::with_capacity(22);
    base.push(Attribute::new("id", trigger_id, None, false));
    base.push(Attribute::new("type", "button", None, false));
    // HTML `disabled` and `data-disabled` are keyed strictly on `props.disabled`
    // so toggling `TooltipRoot.disabled` never disables the trigger button itself.
    if props.disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_attr_opt(&mut base, "aria-describedby", aria_describedby);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_bool_data_attr(&mut base, "data-open", is_trigger_open);
    push_bool_data_attr(&mut base, "data-closed", !is_trigger_open);
    push_bool_data_attr(&mut base, "data-popup-open", is_trigger_open);
    push_bool_data_attr(&mut base, "data-disabled", props.disabled);
    push_bool_data_attr(&mut base, "data-trigger-disabled", trigger_disabled);
    base.push(Attribute::new(
        "data-monoxus-tooltip-trigger",
        "",
        None,
        false,
    ));
    base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let mounted_evt = evt.map(|d| MountedData::from(d));
                let data = mounted_evt.data();
                *mounted_slot_cb.borrow_mut() = Some(data.clone());
                if let Some(ref h) = handle_for_mount {
                    h.update_trigger_mounted(&tid_for_mount, Some(data));
                } else if let Some(ref rt) = inline_rt_mount {
                    rt.capture_inline_trigger(&tid_for_mount, data);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerdown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt = evt.map(|d| PointerData::from(d));
                if let Some(ref h) = handle_for_pd {
                    if let Some(rt) = lookup_detached_tooltip_runtime(h) {
                        rt.handle_trigger_pointer_down(close_on_click, &ptr_evt);
                    } else if close_on_click.unwrap_or(true) && h.is_opened_by_trigger(&tid_for_pd)
                    {
                        h.close();
                    }
                } else if let Some(ref rt) = inline_rt_pd {
                    rt.handle_trigger_pointer_down(close_on_click, &ptr_evt);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointercancel",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                if let Some(ref h) = handle_for_pc {
                    if let Some(rt) = lookup_detached_tooltip_runtime(h) {
                        rt.handle_trigger_pointer_cancel();
                    }
                } else if let Some(ref rt) = inline_rt_pc {
                    rt.handle_trigger_pointer_cancel();
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerenter",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt = evt.map(|d| PointerData::from(d));
                if let Some(ref h) = handle_for_enter {
                    if let Some(rt) = lookup_detached_tooltip_runtime(h) {
                        rt.handle_trigger_pointer_enter(
                            Some(&tid_for_enter),
                            Some(h),
                            disabled,
                            delay,
                            close_delay,
                            &ptr_evt,
                        );
                    } else if !disabled && ptr_evt.pointer_type() != "touch" {
                        h.activate_trigger(&tid_for_enter, true);
                    }
                } else if let Some(ref rt) = inline_rt_enter {
                    rt.handle_trigger_pointer_enter(
                        Some(&tid_for_enter),
                        None,
                        disabled,
                        delay,
                        close_delay,
                        &ptr_evt,
                    );
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerleave",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt = evt.map(|d| PointerData::from(d));
                if let Some(ref h) = handle_for_leave {
                    if let Some(rt) = lookup_detached_tooltip_runtime(h) {
                        rt.handle_trigger_pointer_leave(disabled, close_delay, &ptr_evt);
                    } else if !disabled
                        && ptr_evt.pointer_type() != "touch"
                        && h.is_opened_by_trigger(&tid_for_leave)
                    {
                        h.close();
                    }
                } else if let Some(ref rt) = inline_rt_leave {
                    rt.handle_trigger_pointer_leave(disabled, close_delay, &ptr_evt);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointermove",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt = evt.map(|d| PointerData::from(d));
                if let Some(ref h) = handle_for_move {
                    if let Some(rt) = lookup_detached_tooltip_runtime(h) {
                        rt.handle_trigger_pointer_move(&ptr_evt);
                    }
                } else if let Some(ref rt) = inline_rt_move {
                    rt.handle_trigger_pointer_move(&ptr_evt);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onfocus",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                if let Some(ref h) = handle_for_focus {
                    if let Some(rt) = lookup_detached_tooltip_runtime(h) {
                        rt.handle_trigger_focus(
                            Some(&tid_for_focus),
                            Some(h),
                            disabled,
                            delay,
                            close_delay,
                        );
                    } else if !disabled {
                        h.activate_trigger(&tid_for_focus, true);
                    }
                } else if let Some(ref rt) = inline_rt_focus {
                    rt.handle_trigger_focus(
                        Some(&tid_for_focus),
                        None,
                        disabled,
                        delay,
                        close_delay,
                    );
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onblur",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                if let Some(ref h) = handle_for_blur {
                    if let Some(rt) = lookup_detached_tooltip_runtime(h) {
                        rt.handle_trigger_blur(close_delay);
                    } else if h.is_opened_by_trigger(&tid_for_blur) {
                        h.close();
                    }
                } else if let Some(ref rt) = inline_rt_blur {
                    rt.handle_trigger_blur(close_delay);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                if let Some(ref h) = handle_for_click {
                    if let Some(rt) = lookup_detached_tooltip_runtime(h) {
                        rt.handle_trigger_click(close_on_click);
                    } else if close_on_click.unwrap_or(true)
                        && h.is_opened_by_trigger(&tid_for_click)
                    {
                        h.close();
                    }
                } else if let Some(ref rt) = inline_rt_click {
                    rt.handle_trigger_click(close_on_click);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onkeydown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let kb_evt = evt.map(|d| KeyboardData::from(d));
                if let Some(ref h) = handle_for_keydown {
                    if let Some(rt) = lookup_detached_tooltip_runtime(h) {
                        rt.handle_escape_keydown(&kb_evt);
                    } else if is_escape_key(&kb_evt.key())
                        && h.is_opened_by_trigger(&tid_for_keydown)
                    {
                        h.close();
                    }
                } else if let Some(ref rt) = inline_rt_keydown {
                    rt.handle_escape_keydown(&kb_evt);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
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
