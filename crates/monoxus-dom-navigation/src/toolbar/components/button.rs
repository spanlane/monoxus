use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use ui_sdk::foundation::roving_focus::is_navigation_key_for_orientation;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    roving_focus::{RovingItemMeta, use_roving_focus_item},
    shared::use_stable_id,
};
use crate::toolbar::components::{
    ToolbarRootContext, extract_id_attr, keyboard_key_name, try_use_toolbar_group_context,
};

#[derive(Clone, PartialEq, Props)]
pub struct ToolbarButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = true)]
    pub focusable_when_disabled: bool,
    #[props(default, into)]
    pub value: Option<String>,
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
pub fn ToolbarButton(props: ToolbarButtonProps) -> Element {
    let ctx = use_context::<ToolbarRootContext>();
    let group_ctx = try_use_toolbar_group_context();
    let runtime = ctx.runtime;
    let toolbar_state = runtime.state();

    let effective_disabled = runtime.is_disabled()
        || group_ctx.is_some_and(|g| g.is_disabled())
        || props.disabled;
    let is_focusable = !effective_disabled || props.focusable_when_disabled;

    let stable_id = use_stable_id(None);
    let button_id = props
        .id
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| extract_id_attr(&props.attributes))
        .unwrap_or_else(|| toolbar_state.relationships().button_id(&stable_id));
    let roving_key = props
        .value
        .clone()
        .unwrap_or_else(|| format!("btn:{button_id}"));

    use_roving_focus_item(
        runtime.roving,
        &roving_key,
        RovingItemMeta::new(button_id.clone(), is_focusable, false)
            .with_enabled(!effective_disabled),
    );

    let tabindex = runtime.roving.tab_index_for(&roving_key, is_focusable);
    let attrs = toolbar_state.button_attributes_with_focusable(
        button_id,
        effective_disabled,
        props.focusable_when_disabled,
        tabindex,
    );

    let disabled = effective_disabled;
    let focusable_when_disabled = props.focusable_when_disabled;
    let orientation = toolbar_state.normalized_orientation();
    let roving_key_click = roving_key.clone();
    let roving_for_click = runtime.roving;
    let roving_key_down = roving_key.clone();
    let roving_for_key = runtime.roving;
    let roving_for_focus = runtime.roving;

    let mut base = Vec::with_capacity(15);
    base.push(Attribute::new("id", attrs.id().to_string(), None, false));
    base.push(Attribute::new("type", attrs.button_type(), None, false));
    base.push(Attribute::new(
        "tabindex",
        attrs.tabindex().to_string(),
        None,
        false,
    ));
    if attrs.native_disabled() {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_attr_opt(&mut base, "aria-disabled", attrs.aria_disabled());
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
    push_attr_opt(&mut base, "data-focusable", attrs.data_focusable());
    base.push(Attribute::new(
        "data-orientation",
        attrs.data_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-toolbar-button",
        attrs.data_toolbar_button(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-toolbar-item",
        attrs.data_toolbar_item(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerdown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if disabled {
                    evt.prevent_default();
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
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if disabled {
                    evt.prevent_default();
                    return;
                }
                roving_for_click.set_current_tab_stop(Some(roving_key_click.clone()));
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
                let kb_evt: KeyboardEvent = evt.map(|d| KeyboardData::from(d));
                if !kb_evt.default_action_enabled() {
                    return;
                }
                if disabled {
                    if focusable_when_disabled {
                        let key_name = keyboard_key_name(&kb_evt.key());
                        if is_navigation_key_for_orientation(orientation, &key_name) {
                            roving_for_key.handle_keydown(
                                Some(&roving_key_down),
                                &kb_evt,
                                None::<fn(&str)>,
                            );
                            return;
                        }
                    }
                    if !matches!(kb_evt.key(), Key::Named(NamedKey::Tab)) {
                        kb_evt.prevent_default();
                    }
                    return;
                }
                roving_for_key.handle_keydown(Some(&roving_key_down), &kb_evt, None::<fn(&str)>);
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
                roving_for_focus.handle_item_focus(&roving_key, is_focusable);
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    if !disabled {
        push_event_handler(&mut user, "onclick", props.on_click);
    }
    push_event_handler(&mut user, "onkeydown", props.on_key_down);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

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
