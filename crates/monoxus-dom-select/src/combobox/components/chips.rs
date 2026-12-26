use std::borrow::Cow;

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    shared::use_stable_id,
};

use crate::combobox::{
    attrs::{ComboboxChipAttrs, ComboboxChipRemoveAttrs, ComboboxChipsAttrs},
    runtime::{translate_combobox_key, use_combobox_context},
    types::{ComboboxChipNavStep, ComboboxNavKey, resolve_chip_keydown},
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct ComboboxChipContext {
    value: Option<String>,
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxChipsProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn ComboboxChips(props: ComboboxChipsProps) -> Element {
    let ctx = use_combobox_context();
    let chips_id = props
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().chips_id().to_owned());

    ctx.runtime.set_chips_id(Some(chips_id.clone()));
    ctx.runtime.register_dismiss_boundary(chips_id.clone());

    {
        let drop_rt = ctx.runtime.clone();
        let drop_id = chips_id.clone();
        use_drop(move || {
            if drop_rt.chips_id().as_deref() == Some(drop_id.as_str()) {
                drop_rt.set_chips_id(None);
            }
            drop_rt.unregister_dismiss_boundary(&drop_id);
        });
    }

    let is_empty = !ctx.runtime.has_selection();
    let attrs = ComboboxChipsAttrs::new(chips_id, is_empty, ctx.runtime.is_disabled())
        .with_read_only(ctx.runtime.is_read_only());

    let focus_in_rt = ctx.runtime.clone();
    let on_focus_in = EventHandler::new(move |evt: FocusEvent| {
        focus_in_rt.notify_composite_focus_in(evt);
    });
    let focus_out_rt = ctx.runtime.clone();
    let on_focus_out = EventHandler::new(move |evt: FocusEvent| {
        focus_out_rt.notify_composite_focus_out(evt);
    });

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    push_attr_opt(&mut base, "role", attrs.role());
    base.push(Attribute::new("data-combobox-chips", "", None, false));
    push_attr_opt(&mut base, "data-empty", attrs.data_empty());
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly());
    if ctx.runtime.is_open() && ctx.runtime.is_modal() {
        base.push(Attribute::new("style", "pointer-events: auto;", None, false));
    }
    push_event_handler(&mut base, "onfocusin", Some(on_focus_in));
    push_event_handler(&mut base, "onfocusout", Some(on_focus_out));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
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

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxChipProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn ComboboxChip(props: ComboboxChipProps) -> Element {
    let ctx = use_combobox_context();
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned)).into_owned();
    let chip_val = props.value.clone().unwrap_or_else(|| stable_id.clone());

    use_context_provider(|| ComboboxChipContext {
        value: props.value.clone(),
    });

    ctx.runtime.register_chip(chip_val.clone(), stable_id.clone());
    {
        let drop_rt = ctx.runtime.clone();
        let drop_id = stable_id.clone();
        use_drop(move || {
            drop_rt.unregister_chip(&drop_id);
        });
    }

    let is_disabled = ctx.runtime.is_disabled();
    let is_read_only = ctx.runtime.is_read_only();
    let attrs = ComboboxChipAttrs::new(-1, is_disabled).with_read_only(is_read_only);

    let key_rt = ctx.runtime.clone();
    let key_dom_id = stable_id.clone();
    let on_key_down = EventHandler::new(move |evt: KeyboardEvent| {
        if key_rt.is_disabled_untracked() {
            return;
        }
        let Some(nav_key) = translate_combobox_key(&evt.key(), evt.modifiers()) else {
            return;
        };
        let chips = key_rt.chip_entries_untracked();
        let Some(idx) = chips.iter().position(|(_, id)| id == &key_dom_id) else {
            return;
        };

        match nav_key {
            ComboboxNavKey::ArrowDown | ComboboxNavKey::ArrowUp => {
                evt.prevent_default();
                key_rt.focus_input();
                if !key_rt.is_open_untracked() {
                    key_rt.open_menu();
                }
                return;
            }
            ComboboxNavKey::Enter | ComboboxNavKey::Space => {
                evt.prevent_default();
                key_rt.focus_input();
                return;
            }
            _ => {}
        }

        let step = resolve_chip_keydown(
            idx,
            chips.len(),
            nav_key,
            key_rt.direction_untracked(),
            key_rt.is_disabled_untracked(),
            key_rt.is_read_only_untracked(),
        );

        match step {
            ComboboxChipNavStep::None => {}
            ComboboxChipNavStep::FocusChip(target_idx) => {
                evt.prevent_default();
                let _ = key_rt.focus_chip(target_idx);
            }
            ComboboxChipNavStep::FocusInput => {
                evt.prevent_default();
                key_rt.focus_input();
            }
            ComboboxChipNavStep::RemoveAndFocusChip {
                remove_index,
                focus_index,
            } => {
                evt.prevent_default();
                if let Some((val, _)) = chips.get(remove_index) {
                    let removed = key_rt.remove_chip_value(val);
                    if removed {
                        let remaining: Vec<_> = chips
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| *i != remove_index)
                            .map(|(_, entry)| entry.1.clone())
                            .collect();
                        if let Some(target_dom) = remaining.get(focus_index) {
                            monoxus_dom_foundation::foundation::browser::focus_element_sync_or_defer(
                                target_dom,
                                monoxus_dom_foundation::foundation::browser::FocusOptions::new(true),
                            );
                        } else {
                            key_rt.focus_input();
                        }
                    }
                }
            }
            ComboboxChipNavStep::RemoveAndFocusInput { remove_index } => {
                evt.prevent_default();
                if let Some((val, _)) = chips.get(remove_index) {
                    let _ = key_rt.remove_chip_value(val);
                }
                key_rt.focus_input();
            }
        }
    });

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", stable_id, None, false));
    base.push(Attribute::new("tabindex", attrs.tabindex(), None, false));
    base.push(Attribute::new("data-combobox-chip", "", None, false));
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly());
    push_event_handler(&mut base, "onkeydown", Some(on_key_down));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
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

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxChipRemoveProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn ComboboxChipRemove(props: ComboboxChipRemoveProps) -> Element {
    let ctx = use_combobox_context();
    let chip_ctx = try_consume_context::<ComboboxChipContext>();
    let target_value = props.value.or_else(|| chip_ctx.and_then(|c| c.value));

    let is_disabled = props.disabled || ctx.runtime.is_disabled();
    let is_read_only = ctx.runtime.is_read_only();
    let attrs = ComboboxChipRemoveAttrs::new(is_disabled).with_read_only(is_read_only);

    let on_mouse_down = EventHandler::new(move |evt: MouseEvent| {
        evt.prevent_default();
    });

    let clk_rt = ctx.runtime.clone();
    let clk_val = target_value;
    let on_click = EventHandler::new(move |evt: MouseEvent| {
        evt.stop_propagation();
        if is_disabled || is_read_only {
            return;
        }
        if let Some(ref val) = clk_val {
            let _ = clk_rt.remove_chip_value(val);
        }
        clk_rt.focus_input();
    });

    let mut base = Vec::with_capacity(11);
    push_attr_opt(&mut base, "id", props.id);
    base.push(Attribute::new("type", "button", None, false));
    base.push(Attribute::new("tabindex", attrs.tabindex(), None, false));
    base.push(Attribute::new("aria-label", attrs.aria_label(), None, false));
    if is_disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    base.push(Attribute::new("data-combobox-chip-remove", "", None, false));
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly());
    push_event_handler(&mut base, "onmousedown", Some(on_mouse_down));
    push_event_handler(&mut base, "onclick", Some(on_click));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    let has_children = props.children != VNode::empty();
    rsx! {
        button {
            ..merged,
            if has_children {
                {props.children}
            } else {
                "×"
            }
        }
    }
}
