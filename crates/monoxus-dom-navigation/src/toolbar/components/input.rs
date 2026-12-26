use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use ui_sdk::toolbar::should_rove_from_input_caret;

use monoxus_dom_foundation::foundation::{
    browser::{get_input_selection_range, select_input_by_id},
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    roving_focus::{RovingItemMeta, use_roving_focus_item},
    shared::use_stable_id,
    state::sync_signal,
};

use crate::toolbar::components::{
    ToolbarRootContext, extract_id_attr, keyboard_key_name, try_use_toolbar_group_context,
};

#[derive(Clone, PartialEq, Props)]
pub struct ToolbarInputProps {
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
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default, into)]
    pub r#type: Option<String>,
    #[props(default)]
    pub on_input: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_change: Option<EventHandler<FormEvent>>,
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
}

#[component]
pub fn ToolbarInput(props: ToolbarInputProps) -> Element {
    let ctx = use_context::<ToolbarRootContext>();
    let group_ctx = try_use_toolbar_group_context();
    let runtime = ctx.runtime;
    let toolbar_state = runtime.state();

    let effective_disabled = runtime.is_disabled()
        || group_ctx.is_some_and(|g| g.is_disabled())
        || props.disabled;
    let is_focusable = !effective_disabled || props.focusable_when_disabled;

    let stable_id = use_stable_id(None);
    let input_id = props
        .id
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| extract_id_attr(&props.attributes))
        .unwrap_or_else(|| toolbar_state.relationships().input_id(&stable_id));
    let roving_key = format!("input:{input_id}");

    let mut tracked_text = use_signal(|| {
        props
            .value
            .clone()
            .or_else(|| props.default_value.clone())
            .unwrap_or_default()
    });
    if let Some(ref controlled_val) = props.value {
        sync_signal(&mut tracked_text, controlled_val.clone());
    }

    use_roving_focus_item(
        runtime.roving,
        &roving_key,
        RovingItemMeta::new(input_id.clone(), is_focusable, false).with_enabled(!effective_disabled),
    );

    let tabindex = runtime.roving.tab_index_for(&roving_key, is_focusable);
    let attrs = toolbar_state.input_attributes(
        input_id.clone(),
        props.r#type.clone(),
        effective_disabled,
        props.focusable_when_disabled,
        tabindex,
    );

    let roving_click = runtime.roving;
    let key_click = roving_key.clone();
    let roving_key_down = runtime.roving;
    let key_roving = roving_key.clone();
    let input_id_key = input_id.clone();
    let orientation = toolbar_state.normalized_orientation();
    let dir = toolbar_state.dir();
    let focusable_when_disabled = props.focusable_when_disabled;
    let roving_focus = runtime.roving;
    let key_focus = roving_key;
    let input_id_focus = input_id;

    let mut base = Vec::with_capacity(18);
    base.push(Attribute::new("id", attrs.id().to_string(), None, false));
    push_attr_opt(&mut base, "type", attrs.input_type().map(str::to_owned));
    if let Some(ref val) = props.value {
        base.push(Attribute::new("value", val.clone(), None, false));
    } else if let Some(ref def_val) = props.default_value {
        base.push(Attribute::new("value", def_val.clone(), None, false));
    }
    push_attr_opt(&mut base, "placeholder", props.placeholder);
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
        "data-toolbar-input",
        attrs.data_toolbar_input(),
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
                if effective_disabled {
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
                if effective_disabled {
                    evt.prevent_default();
                    return;
                }
                roving_click.set_current_tab_stop(Some(key_click.clone()));
            })
            .erase(),
        ),
        None,
        false,
    ));

    base.push(Attribute::new(
        "oninput",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if effective_disabled {
                    evt.prevent_default();
                    return;
                }
                let form_evt: FormEvent = evt.map(|d| FormData::from(d));
                let next = form_evt.value();
                if tracked_text.try_peek().is_ok_and(|cur| *cur != next) {
                    tracked_text.set(next);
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
                let kb_evt: KeyboardEvent = evt.map(|d| KeyboardData::from(d));
                if !kb_evt.default_action_enabled() {
                    return;
                }
                let key_name = keyboard_key_name(&kb_evt.key());
                if effective_disabled {
                    if focusable_when_disabled
                        && should_rove_from_input_caret(
                            orientation,
                            dir,
                            &key_name,
                            kb_evt.modifiers().shift(),
                            true,
                            None,
                            0,
                        )
                    {
                        roving_key_down.handle_keydown(
                            Some(&key_roving),
                            &kb_evt,
                            None::<fn(&str)>,
                        );
                        return;
                    }
                    if !matches!(kb_evt.key(), Key::Named(NamedKey::Tab)) {
                        kb_evt.prevent_default();
                    }
                    return;
                }

                let selection = get_input_selection_range(&input_id_key);
                let utf16_len = tracked_text
                    .try_peek()
                    .map(|s| s.encode_utf16().count())
                    .unwrap_or(0);
                if should_rove_from_input_caret(
                    orientation,
                    dir,
                    &key_name,
                    kb_evt.modifiers().shift(),
                    false,
                    selection,
                    utf16_len,
                ) {
                    roving_key_down.handle_keydown(Some(&key_roving), &kb_evt, None::<fn(&str)>);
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
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                roving_focus.handle_item_focus(&key_focus, is_focusable);
                if !effective_disabled {
                    let _ = select_input_by_id(&input_id_focus);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    if !effective_disabled {
        push_event_handler(&mut user, "oninput", props.on_input);
        push_event_handler(&mut user, "onchange", props.on_change);
        push_event_handler(&mut user, "onclick", props.on_click);
    }
    push_event_handler(&mut user, "onkeydown", props.on_key_down);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        input {
            ..merged,
        }
    }
}
