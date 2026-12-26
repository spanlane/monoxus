use dioxus::prelude::*;
use monoxus_core::field::try_use_field_context;

use monoxus_dom_foundation::foundation::{
    browser::{FocusOptions, focus_element_sync_or_defer},
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
};

use crate::combobox::{
    attrs::{
        ComboboxClearAttrs, ComboboxIconAttrs, ComboboxInputGroupAttrs, ComboboxLabelAttrs,
        ComboboxRowAttrs, ComboboxStatusAttrs,
    },
    runtime::use_combobox_context,
    types::ComboboxRowContext,
};

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxInputGroupProps {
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
pub fn ComboboxInputGroup(props: ComboboxInputGroupProps) -> Element {
    let ctx = use_combobox_context();
    let field_ctx = try_use_field_context();
    let group_id = props
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().input_group_id().to_owned());

    ctx.runtime.set_input_group_id(Some(group_id.clone()));
    {
        let drop_rt = ctx.runtime.clone();
        let drop_id = group_id.clone();
        use_drop(move || {
            if drop_rt.input_group_id_untracked().as_deref() == Some(drop_id.as_str()) {
                drop_rt.set_input_group_id(None);
            }
        });
    }

    let is_open = ctx.runtime.is_open();
    let is_invalid = ctx.runtime.is_invalid() || field_ctx.is_some_and(|f| f.is_invalid());
    let attrs = ComboboxInputGroupAttrs::new(group_id, is_open, ctx.runtime.is_disabled())
        .with_read_only(ctx.runtime.is_read_only())
        .with_invalid(is_invalid)
        .with_required(ctx.runtime.is_required())
        .with_list_empty(ctx.runtime.is_empty())
        .with_popup_side(is_open.then(|| ctx.runtime.side()));

    let mount_rt = ctx.runtime.clone();
    let on_mounted = EventHandler::new(move |evt: MountedEvent| {
        mount_rt.capture_input_group_mount(evt.data());
    });

    let mut base = Vec::with_capacity(16);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new("data-combobox-input-group", "", None, false));
    base.push(Attribute::new("data-state", attrs.data_state_str(), None, false));
    push_attr_opt(&mut base, "data-open", attrs.data_open());
    push_attr_opt(&mut base, "data-closed", attrs.data_closed());
    push_attr_opt(&mut base, "data-popup-open", attrs.data_popup_open());
    push_attr_opt(&mut base, "data-popup-side", attrs.data_popup_side());
    push_attr_opt(&mut base, "data-list-empty", attrs.data_list_empty());
    if !ctx.runtime.has_selection() {
        base.push(Attribute::new("data-placeholder", "", None, false));
    }
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly());
    push_attr_opt(&mut base, "data-invalid", attrs.data_invalid());
    push_attr_opt(&mut base, "data-required", attrs.data_required());
    if is_open && ctx.runtime.is_modal() {
        base.push(Attribute::new("style", "pointer-events: auto;", None, false));
    }
    push_event_handler(&mut base, "onmounted", Some(on_mounted));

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
pub struct ComboboxClearProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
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
pub fn ComboboxClear(props: ComboboxClearProps) -> Element {
    let ctx = use_combobox_context();
    let clear_id = props
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().clear_id().to_owned());

    ctx.runtime.set_clear_id(Some(clear_id.clone()));
    {
        let drop_rt = ctx.runtime.clone();
        let drop_id = clear_id.clone();
        use_drop(move || {
            if drop_rt.state.clear_id.try_peek().ok().and_then(|g| g.clone()).as_deref()
                == Some(drop_id.as_str())
            {
                drop_rt.set_clear_id(None);
            }
        });
    }

    let is_visible = ctx.runtime.has_selection() || !ctx.runtime.input_value().is_empty();
    if !is_visible && !props.keep_mounted {
        return rsx! {};
    }

    let is_disabled = props.disabled || ctx.runtime.is_disabled();
    let is_read_only = ctx.runtime.is_read_only();
    let attrs = ComboboxClearAttrs::new(clear_id, ctx.runtime.is_open(), is_disabled)
        .with_read_only(is_read_only);

    let on_mouse_down = EventHandler::new(move |evt: MouseEvent| {
        evt.prevent_default();
    });

    let clk_rt = ctx.runtime.clone();
    let on_click = EventHandler::new(move |evt: MouseEvent| {
        evt.stop_propagation();
        if is_disabled || is_read_only {
            return;
        }
        clk_rt.clear_selection();
        clk_rt.focus_input();
    });

    let mut base = Vec::with_capacity(16);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    base.push(Attribute::new("type", "button", None, false));
    base.push(Attribute::new("tabindex", "-1", None, false));
    base.push(Attribute::new("aria-label", attrs.aria_label(), None, false));
    if is_disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    if !is_visible {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("data-combobox-clear", "", None, false));
    push_attr_opt(&mut base, "data-open", attrs.data_open());
    push_attr_opt(&mut base, "data-closed", attrs.data_closed());
    push_attr_opt(&mut base, "data-popup-open", attrs.data_popup_open());
    if is_visible {
        base.push(Attribute::new("data-visible", "", None, false));
    }
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly());
    push_attr_opt(
        &mut base,
        "data-starting-style",
        ctx.runtime.data_starting_style(),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        ctx.runtime.data_ending_style(),
    );
    if ctx.runtime.is_open() && ctx.runtime.is_modal() {
        base.push(Attribute::new("style", "pointer-events: auto;", None, false));
    }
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

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxValueProps {
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default)]
    pub render_children: Option<Callback<Vec<String>, Element>>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn ComboboxValue(props: ComboboxValueProps) -> Element {
    let ctx = use_combobox_context();
    let selected = ctx.runtime.selected_values();

    if let Some(render_children) = props.render_children {
        return render_children.call(selected);
    }

    if props.children != VNode::empty() {
        return props.children;
    }

    if !selected.is_empty() {
        let labels: Vec<String> = selected
            .iter()
            .map(|v| ctx.runtime.label_for_value(v))
            .collect();
        let text = labels.join(", ");
        return rsx! { {text} };
    }

    if let Some(placeholder) = props.placeholder {
        return rsx! { {placeholder} };
    }

    rsx! {}
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxIconProps {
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
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn ComboboxIcon(props: ComboboxIconProps) -> Element {
    let ctx = use_combobox_context();
    let attrs = ComboboxIconAttrs::new(ctx.runtime.is_open());

    let mut base = Vec::with_capacity(6);
    push_attr_opt(&mut base, "id", props.id);
    base.push(Attribute::new("aria-hidden", attrs.aria_hidden(), None, false));
    base.push(Attribute::new("data-combobox-icon", "", None, false));
    push_attr_opt(&mut base, "data-open", attrs.data_open());
    push_attr_opt(&mut base, "data-closed", attrs.data_closed());
    push_attr_opt(&mut base, "data-popup-open", attrs.data_popup_open());

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    let has_children = props.children != VNode::empty();
    rsx! {
        span {
            ..merged,
            if has_children {
                {props.children}
            } else {
                "▼"
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxLabelProps {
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
pub fn ComboboxLabel(props: ComboboxLabelProps) -> Element {
    let ctx = use_combobox_context();
    let label_id = props
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().label_id().to_owned());

    ctx.runtime.set_label_id(Some(label_id.clone()));
    {
        let drop_rt = ctx.runtime.clone();
        let drop_id = label_id.clone();
        use_drop(move || {
            if drop_rt.label_id().as_deref() == Some(drop_id.as_str()) {
                drop_rt.set_label_id(None);
            }
        });
    }

    let target_id = if ctx.runtime.is_input_in_content() {
        ctx.runtime.current_trigger_id()
    } else {
        ctx.runtime.current_input_id()
    };
    let attrs = ComboboxLabelAttrs::new(label_id, Some(target_id.clone()), ctx.runtime.is_disabled())
        .with_read_only(ctx.runtime.is_read_only())
        .with_required(ctx.runtime.is_required())
        .with_invalid(ctx.runtime.is_invalid());

    let click_rt = ctx.runtime.clone();
    let on_click = EventHandler::new(move |_evt: MouseEvent| {
        if click_rt.is_disabled_untracked() {
            return;
        }
        if click_rt.is_input_in_content_untracked() {
            let tid = click_rt.current_trigger_id_untracked();
            focus_element_sync_or_defer(&tid, FocusOptions::new(true));
        } else {
            click_rt.focus_input();
        }
    });

    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new("id", attrs.id().to_owned(), None, false));
    push_attr_opt(&mut base, "for", attrs.html_for().map(str::to_owned));
    base.push(Attribute::new("data-combobox-label", "", None, false));
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly());
    push_attr_opt(&mut base, "data-required", attrs.data_required());
    push_attr_opt(&mut base, "data-invalid", attrs.data_invalid());
    push_event_handler(&mut base, "onclick", Some(on_click));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        label {
            ..merged,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxStatusProps {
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
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn ComboboxStatus(props: ComboboxStatusProps) -> Element {
    let ctx = use_combobox_context();
    let status_id = props
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ctx.runtime.relationships().status_id().to_owned());
    let attrs = ComboboxStatusAttrs::new(status_id);

    let base = vec![
        Attribute::new("id", attrs.id().to_owned(), None, false),
        Attribute::new("role", attrs.role(), None, false),
        Attribute::new("aria-live", attrs.aria_live(), None, false),
        Attribute::new("aria-atomic", attrs.aria_atomic(), None, false),
        Attribute::new("data-combobox-status", "", None, false),
    ];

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
pub struct ComboboxCollectionProps {
    pub children: Element,
}

#[component]
pub fn ComboboxCollection(props: ComboboxCollectionProps) -> Element {
    props.children
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxRowProps {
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
pub fn ComboboxRow(props: ComboboxRowProps) -> Element {
    use_context_provider(|| ComboboxRowContext);
    let attrs = ComboboxRowAttrs::new();

    let mut base = Vec::with_capacity(3);
    push_attr_opt(&mut base, "id", props.id);
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new("data-combobox-row", "", None, false));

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
