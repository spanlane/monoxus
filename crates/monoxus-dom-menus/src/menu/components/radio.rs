use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    shared::use_stable_id,
    state::{ControllableConfig, sync_signal, use_controllable_signal_config},
};
use crate::menu::{
    CheckedState, MenuGroupAttributes, MenuGroupContext, MenuIndicatorContext,
    MenuItemIndicatorAttributes, MenuItemKind, MenuPart, MenuRadioGroupContext,
    MenuRadioItemAttributes, MenuRootContext, MenuSelectEvent, MenuSurfaceContext,
};

use super::item::{build_leaf_item_handlers, push_leaf_item_handlers, use_menu_item_registration};

#[derive(Props, Clone, PartialEq)]
pub struct MenuRadioGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Exclusive single-selection radio group inside a menu (`M-9`).
#[component]
pub fn MenuRadioGroup(props: MenuRadioGroupProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let base_id = use_stable_id(None);
    let id = props.id.unwrap_or_else(|| format!("{base_id}-radio-group"));
    let default_heading_id = format!("{base_id}-heading");
    let heading_id = use_signal(|| None);

    use_context_provider(|| MenuGroupContext {
        group_id: id.clone(),
        heading_id,
        default_heading_id,
    });

    let has_explicit_default = props.default_value.is_some();
    let value_state = use_controllable_signal_config(
        ControllableConfig::new(props.value, props.default_value.unwrap_or_default())
            .with_explicit_default(has_explicit_default)
            .with_on_change(props.on_value_change)
            .with_on_change_details(props.on_value_change_details)
            .with_component("MenuRadioGroup")
            .with_prop("value"),
    );

    let mut disabled_sig = use_signal(|| props.disabled);
    sync_signal(&mut disabled_sig, props.disabled);

    let select_disabled = disabled_sig;
    use_context_provider(|| MenuRadioGroupContext {
        value: value_state.signal(),
        disabled: disabled_sig,
        on_select_value: Rc::new(move |next_val: &str| {
            if select_disabled.try_read().map(|g| *g).unwrap_or(false) {
                return;
            }
            value_state.set(next_val.to_owned());
        }),
    });

    let effective_labelledby = props.aria_labelledby.or_else(|| heading_id.read().clone());

    let attrs = MenuGroupAttributes::new(
        id,
        effective_labelledby,
        root.variant,
        MenuPart::RadioGroup,
    );
    let part_attr = MenuPart::RadioGroup.static_data_attr_name(root.variant);

    let mut base = Vec::with_capacity(5);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new("role", attrs.role, None, false));
    push_attr_opt(&mut base, "aria-labelledby", attrs.aria_labelledby);
    if props.disabled {
        base.push(Attribute::new("data-disabled", "", None, false));
    }
    base.push(Attribute::new(part_attr, "", None, false));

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
pub struct MenuRadioItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(into)]
    pub value: String,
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

/// Exclusive selection radio item inside [`MenuRadioGroup`] (`role="menuitemradio"`, `M-9`).
#[component]
pub fn MenuRadioItem(props: MenuRadioItemProps) -> Element {
    let root = use_context::<MenuRootContext>();
    let surface_ctx = use_context::<MenuSurfaceContext>();
    let surface = surface_ctx.surface;
    let radio_group = use_context::<MenuRadioGroupContext>();
    let id = use_stable_id(props.id.map(Into::into)).into_owned();

    let checked = *radio_group.value.read() == props.value;
    let effective_disabled =
        props.disabled || *radio_group.disabled.read() || *surface.disabled.read();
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
        MenuItemKind::RadioItem,
    );

    let highlighted = !effective_disabled
        && surface.current_highlighted_id().as_deref() == Some(id.as_str());

    let checked_state = CheckedState::from(checked);
    let mut indicator_checked = use_signal(|| checked_state);
    let mut indicator_disabled = use_signal(|| effective_disabled);
    let mut indicator_highlighted = use_signal(|| highlighted);
    sync_signal(&mut indicator_checked, checked_state);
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
    let attrs = MenuRadioItemAttributes::from_parts(
        id.clone(),
        checked,
        effective_disabled,
        highlighted,
        root.variant,
    )
    .with_orientation(orientation);
    let part_attr = MenuPart::RadioItem.static_data_attr_name(root.variant);
    let data_state_str = attrs.data_state.as_str();

    let on_select = props.on_select;
    let item_value = props.value.clone();
    let rg_select = radio_group.on_select_value.clone();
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
            (rg_select)(&item_value);
        }),
    );

    let data_checked = attrs.data_checked();
    let data_unchecked = attrs.data_unchecked();

    let mut base = Vec::with_capacity(19);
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
    base.push(Attribute::new("data-value", props.value, None, false));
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
pub struct MenuRadioItemIndicatorProps {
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

/// Indicator rendered inside [`MenuRadioItem`] when selected or `keep_mounted`/`force_mount` is set.
#[component]
pub fn MenuRadioItemIndicator(props: MenuRadioItemIndicatorProps) -> Element {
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

    let part_attr = MenuPart::RadioItemIndicator.static_data_attr_name(root.variant);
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
