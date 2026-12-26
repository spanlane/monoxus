use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_core::foundation::overlay::grace::use_cancellable_delay_with_host;

use crate::context_menu::{
    CONTEXT_MENU_LONG_PRESS_DELAY_MS, CONTEXT_MENU_LONG_PRESS_MOVE_THRESHOLD_PX,
    CONTEXT_MENU_TOUCH_CALLOUT_STYLE, ContextMenuTriggerAttributes, VirtualAnchorPoint,
};
use crate::menu::{MenuOpenFocusTarget, MenuPart, MenuRootContext, MenuVariant};
use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    host::dom_host,
    state::sync_signal,
};

#[derive(Props, Clone, PartialEq)]
pub struct ContextMenuTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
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

/// Interactive region capturing right-click `contextmenu` and `700ms` non-mouse long-press (`CM-1`..`CM-7`).
#[component]
pub fn ContextMenuTrigger(props: ContextMenuTriggerProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let id = props
        .id
        .unwrap_or_else(|| root.relationships.trigger_id().to_owned());

    {
        let mut tid = root.trigger_id;
        sync_signal(&mut tid, id.clone());
    }

    let lp_origin = use_hook(|| Rc::new(Cell::new(None::<VirtualAnchorPoint>)));
    let lp_delay = use_cancellable_delay_with_host(dom_host());

    let cancel_lp = {
        let lp_origin = lp_origin.clone();
        Rc::new(move || {
            lp_origin.set(None);
            lp_delay.cancel();
        })
    };

    let drop_cancel = cancel_lp.clone();
    dioxus::core::use_drop(move || {
        drop_cancel();
    });

    let effective_disabled = props.disabled || root.is_disabled();
    if effective_disabled {
        cancel_lp();
    }

    let is_open = root.is_open();
    let attrs = ContextMenuTriggerAttributes::from_parts(id, is_open, effective_disabled);

    let cm_root = root.clone();
    let cm_cancel = cancel_lp.clone();
    let on_context_menu = EventHandler::new(move |evt: MouseEvent| {
        if effective_disabled {
            return;
        }
        cm_cancel();
        evt.prevent_default();
        evt.stop_propagation();
        let coords = evt.data().client_coordinates();
        {
            let mut va = cm_root.virtual_anchor;
            let _ = va.try_write().map(|mut w| *w = Some((coords.x, coords.y)));
            let mut va_touch = cm_root.virtual_anchor_is_touch;
            let _ = va_touch.try_write().map(|mut w| *w = false);
            let mut tgt = cm_root.root_surface.open_focus_target;
            let _ = tgt
                .try_write()
                .map(|mut w| *w = MenuOpenFocusTarget::ContentContainer);
        }
        cm_root.request_open_change(true);
    });

    let pd_root = root;
    let pd_origin = lp_origin.clone();
    let pd_cancel = cancel_lp.clone();
    let on_pointer_down = EventHandler::new(move |evt: PointerEvent| {
        if effective_disabled || evt.pointer_type() == "mouse" {
            return;
        }
        evt.stop_propagation();
        pd_cancel();
        let coords = evt.data().client_coordinates();
        pd_origin.set(Some(VirtualAnchorPoint::new(coords.x, coords.y)));
        let origin_ref = pd_origin.clone();
        let timer_root = pd_root.clone();
        lp_delay.schedule(CONTEXT_MENU_LONG_PRESS_DELAY_MS, move || {
            origin_ref.set(None);
            {
                let mut va = timer_root.virtual_anchor;
                let _ = va.try_write().map(|mut w| *w = Some((coords.x, coords.y)));
                let mut va_touch = timer_root.virtual_anchor_is_touch;
                let _ = va_touch.try_write().map(|mut w| *w = true);
                let mut tgt = timer_root.root_surface.open_focus_target;
                let _ = tgt
                    .try_write()
                    .map(|mut w| *w = MenuOpenFocusTarget::ContentContainer);
            }
            timer_root.request_open_change(true);
        });
    });

    let pm_cancel = cancel_lp.clone();
    let pm_origin = lp_origin;
    let on_pointer_move = EventHandler::new(move |evt: PointerEvent| {
        if evt.pointer_type() != "mouse"
            && let Some(origin) = pm_origin.get()
        {
            let coords = evt.data().client_coordinates();
            if origin.exceeded_long_press_slop(
                coords.x,
                coords.y,
                CONTEXT_MENU_LONG_PRESS_MOVE_THRESHOLD_PX,
            ) {
                pm_cancel();
            }
        }
    });

    let pu_cancel = cancel_lp.clone();
    let on_pointer_up = EventHandler::new(move |_evt: PointerEvent| {
        pu_cancel();
    });

    let pc_cancel = cancel_lp;
    let on_pointer_cancel = EventHandler::new(move |_evt: PointerEvent| {
        pc_cancel();
    });

    let data_state_str = attrs.data_state.as_str();
    let data_popup_open = attrs.data_popup_open();
    let data_pressed = attrs.data_pressed();
    let part_attr = MenuPart::Trigger.static_data_attr_name(MenuVariant::ContextMenu);

    let mut base = Vec::with_capacity(13);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new(
        "style",
        CONTEXT_MENU_TOUCH_CALLOUT_STYLE,
        None,
        false,
    ));
    base.push(Attribute::new("data-state", data_state_str, None, false));
    push_attr_opt(&mut base, "data-popup-open", data_popup_open);
    push_attr_opt(&mut base, "data-pressed", data_pressed);
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    base.push(Attribute::new(part_attr, "", None, false));
    push_event_handler::<MouseData>(&mut base, "oncontextmenu", Some(on_context_menu));
    push_event_handler::<PointerData>(&mut base, "onpointerdown", Some(on_pointer_down));
    push_event_handler::<PointerData>(&mut base, "onpointermove", Some(on_pointer_move));
    push_event_handler::<PointerData>(&mut base, "onpointerup", Some(on_pointer_up));
    push_event_handler::<PointerData>(&mut base, "onpointercancel", Some(on_pointer_cancel));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler::<MouseData>(&mut user, "onclick", props.on_click);
    push_event_handler::<KeyboardData>(&mut user, "onkeydown", props.on_key_down);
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
