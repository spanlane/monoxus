use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

use monoxus_dom_foundation::foundation::{
    browser::{ResizeObserverBox, start_resize_monitor},
    compose::{
        collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr, push_event_handler,
    },
    keyboard::is_activation_key,
    overlay::use_watcher_slot,
    roving_focus::{RovingItemMeta, use_roving_focus_item},
};

use super::{TabsContext, select_tab_with_dom_edges};

#[derive(Clone, PartialEq, Props)]
pub struct TabsTabProps {
    #[props(into)]
    pub value: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = true)]
    pub native_button: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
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

#[component]
pub fn TabsTab(props: TabsTabProps) -> Element {
    render_tab(
        props.value,
        props.disabled,
        props.native_button,
        props.id,
        props.class,
        props.style,
        props.on_click,
        props.on_key_down,
        props.on_mounted,
        props.child,
        props.attributes,
        props.children,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_tab(
    value: String,
    disabled: bool,
    native_button: bool,
    id: Option<String>,
    class: Option<String>,
    style: Option<String>,
    on_click: Option<EventHandler<MouseEvent>>,
    on_key_down: Option<EventHandler<KeyboardEvent>>,
    on_mounted: Option<EventHandler<MountedEvent>>,
    child: Option<Callback<Vec<Attribute>, Element>>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<TabsContext>();
    let trig_id = id.unwrap_or_else(|| ctx.runtime.tabs().relationships().trigger_id(&value));
    let effective_disabled = ctx.runtime.tabs().is_disabled() || disabled;
    let is_active = ctx.runtime.active_value() == value;

    use_roving_focus_item(
        ctx.runtime.roving(),
        &value,
        RovingItemMeta::new(trig_id.clone(), !effective_disabled, is_active),
    );

    let resize_guard = use_watcher_slot();
    let rt_for_resize = ctx.runtime.clone();
    let trig_id_for_resize = trig_id.clone();
    use_effect(use_reactive(&trig_id_for_resize, move |tid| {
        resize_guard.clear();
        rt_for_resize.bump_indicator_revision();
        let rt_cb = rt_for_resize.clone();
        resize_guard.replace(start_resize_monitor(
            &tid,
            ResizeObserverBox::BorderBox,
            move |_| {
                rt_cb.bump_indicator_revision();
            },
        ));
    }));

    let mut secondary_pointer_down: CopyValue<bool> = use_hook(|| CopyValue::new(false));

    let trig_attrs = ctx
        .runtime
        .trigger_with_native_button(&value, disabled, native_button);
    let is_disabled = trig_attrs.is_disabled();

    let runtime_click = ctx.runtime.clone();
    let val_click = value.clone();
    let runtime_focus = ctx.runtime.clone();
    let val_focus = value.clone();
    let runtime_key = ctx.runtime.clone();
    let val_key = value.clone();

    let mut base = Vec::with_capacity(18);
    base.push(Attribute::new("id", trig_id, None, false));
    push_attr_opt(&mut base, "type", trig_attrs.button_type());
    base.push(Attribute::new("role", trig_attrs.role(), None, false));
    base.push(Attribute::new(
        "tabindex",
        trig_attrs.tabindex().to_string(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-selected",
        trig_attrs.aria_selected(),
        None,
        false,
    ));
    push_attr_opt(
        &mut base,
        "aria-controls",
        trig_attrs.aria_controls().map(str::to_owned),
    );
    if trig_attrs.native_disabled() {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_attr_opt(&mut base, "aria-disabled", trig_attrs.aria_disabled());
    base.push(Attribute::new(
        "data-state",
        trig_attrs.data_state().as_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-active", trig_attrs.data_active());
    base.push(Attribute::new(
        "data-orientation",
        trig_attrs.data_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-activation-direction",
        trig_attrs.data_activation_direction(),
        None,
        false,
    ));
    push_bool_data_attr(&mut base, "data-disabled", is_disabled);

    base.push(Attribute::new(
        "onpointerdown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt: PointerEvent = evt.map(|d| PointerData::from(d));
                let is_secondary = ptr_evt
                    .trigger_button()
                    .is_some_and(|btn| btn != MouseButton::Primary);
                secondary_pointer_down.set(is_secondary);
            })
            .erase(),
        ),
        None,
        false,
    ));

    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                secondary_pointer_down.set(false);
                if is_disabled {
                    return;
                }
                if !evt.default_action_enabled() {
                    return;
                }
                let _ = select_tab_with_dom_edges(
                    &runtime_click,
                    &val_click,
                    ChangeContext::new(ChangeReason::TabChange, ChangeSource::Mouse),
                );
            })
            .erase(),
        ),
        None,
        false,
    ));

    base.push(Attribute::new(
        "onfocus",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                let suppressed = secondary_pointer_down
                    .try_read()
                    .map(|v| *v)
                    .unwrap_or(false);
                secondary_pointer_down.set(false);
                if is_disabled {
                    return;
                }
                runtime_focus.roving().handle_item_focus(&val_focus, true);
                if !suppressed && runtime_focus.effective_activation_mode_peek().is_automatic() {
                    let _ = select_tab_with_dom_edges(
                        &runtime_focus,
                        &val_focus,
                        ChangeContext::new(ChangeReason::Focus, ChangeSource::Keyboard),
                    );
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
                if is_disabled {
                    return;
                }
                let kb_evt: KeyboardEvent = evt.map(|d| KeyboardData::from(d));
                if !kb_evt.default_action_enabled() {
                    return;
                }
                if is_activation_key(&kb_evt.key()) {
                    kb_evt.prevent_default();
                    let _ = select_tab_with_dom_edges(
                        &runtime_key,
                        &val_key,
                        ChangeContext::new(ChangeReason::TabChange, ChangeSource::Keyboard),
                    );
                    return;
                }
                let automatic = runtime_key.effective_activation_mode_peek().is_automatic();
                let rt = runtime_key.clone();
                runtime_key.roving().handle_keydown(
                    Some(&val_key),
                    &kb_evt,
                    Some(|next_val: &str| {
                        if automatic {
                            let _ = select_tab_with_dom_edges(
                                &rt,
                                next_val,
                                ChangeContext::new(ChangeReason::TabChange, ChangeSource::Keyboard),
                            );
                        }
                    }),
                );
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    if !is_disabled {
        push_event_handler(&mut user, "onclick", on_click);
    }
    push_event_handler(&mut user, "onkeydown", on_key_down);
    push_event_handler(&mut user, "onmounted", on_mounted);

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
