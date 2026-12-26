use dioxus::prelude::*;
use monoxus::foundation::compose::{
    MergePropsConfig, merge_props, merge_props_with_config, push_attr_opt, push_bool_data_attr,
    push_event_handler,
};

#[derive(Props, Clone, PartialEq)]
pub(super) struct OuterTriggerProps {
    #[props(default)]
    child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    on_click: Option<EventHandler<MouseEvent>>,
    on_trace: EventHandler<&'static str>,
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    #[props(default)]
    children: Element,
}

#[component]
pub(super) fn OuterTrigger(props: OuterTriggerProps) -> Element {
    let trace = props.on_trace;
    let mut base: Vec<Attribute> = vec![
        Attribute::new("class", "outer-trigger", None, false),
        Attribute::new("style", "--outer: 1", None, false),
        Attribute::new("aria-describedby", "field-desc tip-id", None, false),
        Attribute::new("data-outer-state", "closed", None, false),
    ];
    base = base
        .onclick(move |_evt| trace.call("outer:click"))
        .onmounted(move |_evt| trace.call("outer:mounted"));

    let mut user = props.attributes;
    push_event_handler(&mut user, "onclick", props.on_click);

    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &["data-outer-state"],
            bookkeeping_events: &[],
        },
    );
    if let Some(child) = props.child {
        return child.call(merged);
    }
    rsx! {
        button { ..merged, {props.children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub(super) struct InnerTriggerProps {
    #[props(default)]
    child: Option<Callback<Vec<Attribute>, Element>>,
    on_trace: EventHandler<&'static str>,
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    #[props(default)]
    children: Element,
}

#[component]
pub(super) fn InnerTrigger(props: InnerTriggerProps) -> Element {
    let trace = props.on_trace;
    let mut base: Vec<Attribute> = vec![
        Attribute::new("class", "inner-trigger", None, false),
        Attribute::new("style", "--inner: 2", None, false),
        Attribute::new("aria-describedby", "tip-id dialog-desc", None, false),
        Attribute::new("aria-haspopup", "dialog", None, false),
    ];
    push_bool_data_attr(&mut base, "data-inner-trigger", true);
    base = base
        .onclick(move |_evt| trace.call("inner:click"))
        .onmounted(move |_evt| trace.call("inner:mounted"));

    let merged = merge_props(base, props.attributes);
    if let Some(child) = props.child {
        return child.call(merged);
    }
    rsx! {
        button { ..merged, {props.children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub(super) struct LeafButtonProps {
    #[props(default)]
    on_click: Option<EventHandler<MouseEvent>>,
    on_trace: EventHandler<&'static str>,
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    #[props(default)]
    children: Element,
}

#[component]
pub(super) fn LeafButton(props: LeafButtonProps) -> Element {
    let trace = props.on_trace;
    let mut base: Vec<Attribute> = vec![
        Attribute::new("type", "button", None, false),
        Attribute::new("class", "leaf-btn", None, false),
        Attribute::new(
            "style",
            "--leaf: 3; width: 140px; height: 40px;",
            None,
            false,
        ),
    ];
    push_attr_opt(&mut base, "data-button-root", Some(""));
    base = base
        .onclick(move |_evt| trace.call("leaf:click"))
        .onpointerdown(move |_evt| trace.call("leaf:bookkeeping-pointerdown"))
        .onmounted(move |_evt| trace.call("leaf:mounted"));

    let mut user = props.attributes;
    push_event_handler(&mut user, "onclick", props.on_click);

    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &["onpointerdown"],
        },
    );
    rsx! {
        button { ..merged, {props.children} }
    }
}
