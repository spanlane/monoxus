use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    shared::use_stable_id,
    state::{ControllableConfig, sync_signal, use_controllable_signal_config},
};
use crate::menu::{
    CheckedState, MenuCheckboxGroupContext, MenuCheckboxItemAttributes, MenuIndicatorContext,
    MenuItemIndicatorAttributes, MenuItemKind, MenuPart, MenuRootContext, MenuSelectEvent,
    MenuSurfaceContext, OptionalCheckedState,
};

use super::item::{build_leaf_item_handlers, push_leaf_item_handlers, use_menu_item_registration};

#[derive(Props, Clone, PartialEq)]
pub struct MenuCheckboxItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    /// Optional value key when participating in an enclosing `CheckboxGroup` (`3B D-4`).
    #[props(default, into)]
    pub value: Option<String>,
    /// Standalone controlled `CheckedState` (`Unchecked | Checked | Indeterminate`).
    #[props(default, into)]
    pub checked: OptionalCheckedState,
    #[props(default = CheckedState::Unchecked, into)]
    pub default_checked: CheckedState,
    #[props(default)]
    pub on_checked_change: Option<EventHandler<CheckedState>>,
    #[props(default)]
    pub on_checked_change_details: Option<EventHandler<ChangeEvent<CheckedState>>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub label: Option<String>,
    #[props(default, into)]
    pub text_value: Option<String>,
    #[props(default)]
    pub close_on_click: Option<bool>,
    #[props(default)]
    pub close_on_select: Option<bool>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_select: Option<EventHandler<MenuSelectEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Checkbox menu item supporting standalone `CheckedState` (with `Indeterminate`) or `CheckboxGroup` multi-select (`M-8`, `3B D-4`).
#[component]
pub fn MenuCheckboxItem(props: MenuCheckboxItemProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let surface_ctx = use_context::<MenuSurfaceContext>();
    let surface = surface_ctx.surface;
    let group_ctx = try_use_context::<MenuCheckboxGroupContext>();
    let id = use_stable_id(props.id.map(Into::into)).into_owned();

    let is_group_member = group_ctx.is_some() && props.value.is_some();
    let local_checked = use_controllable_signal_config(
        ControllableConfig::new(props.checked.into_option(), props.default_checked)
            .with_explicit_default(props.default_checked != CheckedState::Unchecked)
            .with_on_change(props.on_checked_change)
            .with_on_change_details(props.on_checked_change_details)
            .with_component("MenuCheckboxItem")
            .with_prop("checked"),
    );

    let current_checked = if is_group_member {
        let group = group_ctx.as_ref().unwrap();
        let val = props.value.as_deref().unwrap_or_default();
        if group.value.read().iter().any(|entry| entry == val) {
            CheckedState::Checked
        } else {
            CheckedState::Unchecked
        }
    } else {
        local_checked.get()
    };

    let effective_disabled = props.disabled
        || *surface.disabled.read()
        || group_ctx.as_ref().is_some_and(|g| *g.disabled.read());
    let effective_close = props
        .close_on_click
        .or(props.close_on_select)
        .unwrap_or(false);
    let effective_label = props.label.or(props.text_value);

    use_menu_item_registration(
        &surface,
        &id,
        effective_label,
        &props.children,
        effective_disabled,
        MenuItemKind::CheckboxItem,
    );

    let highlighted = !effective_disabled
        && surface.current_highlighted_id().as_deref() == Some(id.as_str());

    let mut indicator_checked = use_signal(|| current_checked);
    let mut indicator_disabled = use_signal(|| effective_disabled);
    let mut indicator_highlighted = use_signal(|| highlighted);
    sync_signal(&mut indicator_checked, current_checked);
    sync_signal(&mut indicator_disabled, effective_disabled);
    sync_signal(&mut indicator_highlighted, highlighted);
    use_context_provider(|| MenuIndicatorContext {
        checked: indicator_checked,
        disabled: indicator_disabled,
        highlighted: indicator_highlighted,
    });

    let orientation = surface
        .orientation
        .try_read()
        .ok()
        .and_then(|g| *g)
        .unwrap_or_else(|| root.orientation());
    let attrs = MenuCheckboxItemAttributes::from_parts(
        id.clone(),
        current_checked,
        effective_disabled,
        highlighted,
        root.variant,
    )
    .with_orientation(orientation);
    let part_attr = MenuPart::CheckboxItem.static_data_attr_name(root.variant);
    let data_state_str = attrs.data_state.as_str();

    let on_select = props.on_select;
    let group_for_activate = group_ctx.clone();
    let item_value = props.value.clone();
    let handlers = build_leaf_item_handlers(
        id,
        effective_disabled,
        effective_close,
        root,
        surface,
        Rc::new(move |select_evt| {
            if let Some(cb) = on_select.as_ref() {
                cb.call(select_evt.clone());
            }
            if is_group_member {
                if let (Some(g), Some(v)) = (group_for_activate.as_ref(), item_value.as_deref()) {
                    (g.on_toggle)(v);
                }
            } else {
                let next = local_checked.try_peek_cloned().unwrap_or_default().toggle();
                local_checked.set(next);
            }
        }),
    );

    let data_checked = attrs.data_checked();
    let data_unchecked = attrs.data_unchecked();

    let mut base = Vec::with_capacity(18);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new("role", attrs.role, None, false));
    base.push(Attribute::new("tabindex", attrs.tabindex, None, false));
    base.push(Attribute::new(
        "aria-checked",
        attrs.aria_checked,
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-disabled", attrs.aria_disabled);
    base.push(Attribute::new("data-state", data_state_str, None, false));
    push_attr_opt(&mut base, "data-checked", data_checked);
    push_attr_opt(&mut base, "data-unchecked", data_unchecked);
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    push_attr_opt(&mut base, "data-highlighted", attrs.data_highlighted);
    base.push(Attribute::new(
        "data-orientation",
        attrs.data_orientation,
        None,
        false,
    ));
    base.push(Attribute::new(part_attr, "", None, false));
    push_leaf_item_handlers(&mut base, handlers);

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    if !effective_disabled {
        push_event_handler::<MouseData>(&mut user, "onclick", props.on_click);
    }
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
pub struct MenuCheckboxItemIndicatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Indicator rendered inside [`MenuCheckboxItem`] when checked/indeterminate or `keep_mounted`/`force_mount` is set.
#[component]
pub fn MenuCheckboxItemIndicator(props: MenuCheckboxItemIndicatorProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let (checked, disabled, highlighted) = try_use_context::<MenuIndicatorContext>()
        .map(|ctx| (*ctx.checked.read(), *ctx.disabled.read(), *ctx.highlighted.read()))
        .unwrap_or((CheckedState::Unchecked, false, false));
    let id = use_stable_id(props.id.map(Into::into)).into_owned();

    let attrs = MenuItemIndicatorAttributes::from_parts(
        id,
        checked,
        disabled,
        props.keep_mounted || props.force_mount,
        root.variant,
    )
    .with_highlighted(highlighted);

    if !attrs.visible {
        return rsx! {};
    }

    let part_attr = MenuPart::CheckboxItemIndicator.static_data_attr_name(root.variant);
    let data_state_str = attrs.data_state.as_str();

    let data_checked = attrs.data_checked();
    let data_unchecked = attrs.data_unchecked();
    let data_highlighted = attrs.data_highlighted();
    let data_disabled = attrs.data_disabled();

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new("aria-hidden", "true", None, false));
    base.push(Attribute::new("data-state", data_state_str, None, false));
    push_attr_opt(&mut base, "data-checked", data_checked);
    push_attr_opt(&mut base, "data-unchecked", data_unchecked);
    push_attr_opt(&mut base, "data-highlighted", data_highlighted);
    push_attr_opt(&mut base, "data-disabled", data_disabled);
    base.push(Attribute::new(part_attr, "", None, false));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        span {
            ..merged,
            if let Some(children) = props.children {
                {children}
            }
        }
    }
}
