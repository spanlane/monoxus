use std::{borrow::Cow, cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    shared::{ScopeHandle, use_stable_id},
    state::sync_signal,
};

use ui_sdk::meter::{MeterRelationships, MeterState};

use super::runtime::{MeterContext, use_meter_context};

fn style_sets_indicator_layout(css: &str) -> bool {
    let lower = css.to_ascii_lowercase();
    lower.contains("transform:") || lower.contains("width:")
}

fn consumer_sets_indicator_layout(style: Option<&str>, attributes: &[Attribute]) -> bool {
    if style.is_some_and(style_sets_indicator_layout) {
        return true;
    }
    attributes.iter().any(|attr| {
        attr.name == "style"
            && matches!(
                &attr.value,
                dioxus::core::AttributeValue::Text(s) if style_sets_indicator_layout(s)
            )
    })
}

/// Properties for the headless Meter root component.
#[derive(Clone, PartialEq, Props)]
pub struct MeterProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = 0.0)]
    pub min: f64,
    #[props(default = 0.0)]
    pub value: f64,
    #[props(default = 100.0)]
    pub max: f64,
    #[props(default)]
    pub get_aria_value_text: Option<Callback<(String, f64), String>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Headless meter root publishing unclamped ARIA/data values and compound Meter context.
#[component]
pub fn MeterRoot(props: MeterProps) -> Element {
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("meter").child(stable_id);
    let mut relationships = MeterRelationships::new(scope);
    if let Some(id) = props.id.as_ref() {
        relationships = relationships.with_root_id(id.clone());
    }

    let state = MeterState::new()
        .with_min(props.min)
        .with_value(props.value)
        .with_max(props.max);

    let custom_valuetext = props
        .get_aria_value_text
        .as_ref()
        .map(|cb| cb.call((state.default_formatted_value(), state.value())));

    let mut state_sig = use_signal(|| state);
    if state_sig.peek().min().to_bits() != state.min().to_bits()
        || state_sig.peek().value().to_bits() != state.value().to_bits()
        || state_sig.peek().max().to_bits() != state.max().to_bits()
    {
        state_sig.set(state);
    }
    let label_id_sig = use_signal(|| None::<String>);
    let mut aria_valuetext_sig = use_signal(|| custom_valuetext.clone());
    sync_signal(&mut aria_valuetext_sig, custom_valuetext);

    let context = use_context_provider(|| {
        MeterContext::new(state_sig, relationships, label_id_sig, aria_valuetext_sig)
    });

    let attrs = context.root_attrs();

    let mut base = Vec::with_capacity(11);
    base.push(Attribute::new(
        "id",
        props.id.unwrap_or(attrs.id),
        None,
        false,
    ));
    base.push(Attribute::new("role", attrs.role, None, false));
    base.push(Attribute::new(
        "aria-valuemin",
        attrs.aria_valuemin,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-valuenow",
        attrs.aria_valuenow,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-valuemax",
        attrs.aria_valuemax,
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-labelledby", attrs.aria_labelledby);
    push_attr_opt(&mut base, "aria-valuetext", attrs.aria_valuetext);
    base.push(Attribute::new("data-min", attrs.data_min, None, false));
    base.push(Attribute::new("data-value", attrs.data_value, None, false));
    base.push(Attribute::new("data-max", attrs.data_max, None, false));
    base.push(Attribute::new(
        "data-meter-root",
        attrs.data_meter_root,
        None,
        false,
    ));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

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

#[derive(Clone, PartialEq, Props)]
pub struct MeterLabelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn MeterLabel(props: MeterLabelProps) -> Element {
    let context = use_meter_context();
    let attrs = context.label_attrs();
    let resolved_id = props.id.unwrap_or(attrs.id);

    let registered_id = use_hook(|| Rc::new(RefCell::new(None::<String>)));
    if registered_id.borrow().as_deref() != Some(resolved_id.as_str()) {
        if let Some(prev) = registered_id.borrow_mut().replace(resolved_id.clone()) {
            context.unregister_label_id(&prev);
        }
        context.register_label_id(resolved_id.clone());
    }
    use_drop({
        let context = context.clone();
        let registered_id = registered_id.clone();
        move || {
            if let Some(prev) = registered_id.borrow_mut().take() {
                context.unregister_label_id(&prev);
            }
        }
    });

    let base = vec![
        Attribute::new("id", resolved_id, None, false),
        Attribute::new("data-meter-label", attrs.data_meter_label, None, false),
    ];

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

    let merged = merge_props(base, user);
    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct MeterTrackProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn MeterTrack(props: MeterTrackProps) -> Element {
    let context = use_meter_context();
    let attrs = context.track_attrs();

    let base = vec![
        Attribute::new("id", props.id.unwrap_or(attrs.id), None, false),
        Attribute::new("data-meter-track", attrs.data_meter_track, None, false),
    ];

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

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

#[derive(Clone, PartialEq, Props)]
pub struct MeterIndicatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn MeterIndicator(props: MeterIndicatorProps) -> Element {
    let context = use_meter_context();
    let attrs = context.indicator_attrs();
    let emit_inline_style =
        !consumer_sets_indicator_layout(props.style.as_deref(), &props.attributes);

    let mut base = Vec::with_capacity(3);
    base.push(Attribute::new(
        "id",
        props.id.unwrap_or_else(|| attrs.id.clone()),
        None,
        false,
    ));
    if emit_inline_style {
        base.push(Attribute::new("style", attrs.dom_inline_style(), None, false));
    }
    base.push(Attribute::new(
        "data-meter-indicator",
        attrs.data_meter_indicator,
        None,
        false,
    ));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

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

#[derive(Clone, PartialEq, Props)]
pub struct MeterValueProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub render: Option<Callback<(String, f64), Element>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn MeterValue(props: MeterValueProps) -> Element {
    let context = use_meter_context();
    let attrs = context.value_attrs();
    let formatted = context.formatted_value();
    let raw_value = context.state().value();

    let base = vec![
        Attribute::new("id", props.id.unwrap_or(attrs.id), None, false),
        Attribute::new("aria-hidden", "true", None, false),
        Attribute::new("data-meter-value", attrs.data_meter_value, None, false),
    ];

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

    let merged = merge_props(base, user);
    if let Some(child) = props.child {
        return child.call(merged);
    }

    let content = if let Some(render) = props.render {
        render.call((formatted, raw_value))
    } else {
        rsx! { {formatted} }
    };

    rsx! {
        span {
            ..merged,
            {content}
        }
    }
}
