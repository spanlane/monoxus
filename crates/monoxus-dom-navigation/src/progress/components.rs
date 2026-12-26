use std::{borrow::Cow, cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    shared::{ScopeHandle, use_stable_id},
    state::sync_signal,
};

use super::{
    runtime::{ProgressContext, use_progress_context, use_progress_runtime},
    state::Progress as ProgressDefinition,
};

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

#[derive(Props, Clone, PartialEq)]
pub struct ProgressRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub value: Option<f64>,
    #[props(default = 0.0)]
    pub min: f64,
    #[props(default = 100.0)]
    pub max: f64,
    #[props(default)]
    pub get_value_label: Option<Callback<(f64, f64), String>>,
    #[props(default = false)]
    pub loaded_state_alias: bool,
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
pub fn ProgressRoot(props: ProgressRootProps) -> Element {
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("progress").child(stable_id);
    let mut progress = ProgressDefinition::with_range(scope, props.value, props.min, props.max);
    if let Some(id) = props.id.as_ref() {
        progress = progress.with_root_id(id);
    }
    let runtime = use_progress_runtime(progress.clone(), props.loaded_state_alias);
    runtime.report_diagnostics();

    let mut runtime_sig = use_signal(|| runtime.clone());
    sync_signal(&mut runtime_sig, runtime.clone());
    let label_id_sig = use_signal(|| None::<String>);
    let has_track_sig = use_signal(|| false);
    use_context_provider(|| ProgressContext::new(runtime_sig, label_id_sig, has_track_sig));

    let value_label = progress
        .value()
        .zip(props.get_value_label.as_ref())
        .map(|(value, callback)| callback.call((value, progress.max())));
    let attrs = runtime
        .root(value_label)
        .with_aria_labelledby(label_id_sig.read().clone());

    let mut base = Vec::with_capacity(15);
    base.push(Attribute::new("id", attrs.id, None, false));
    base.push(Attribute::new("role", attrs.role, None, false));
    base.push(Attribute::new(
        "aria-valuemin",
        attrs.aria_valuemin,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-valuemax",
        attrs.aria_valuemax,
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-valuenow", attrs.aria_valuenow);
    push_attr_opt(&mut base, "aria-valuetext", attrs.aria_valuetext);
    push_attr_opt(&mut base, "aria-labelledby", attrs.aria_labelledby);
    base.push(Attribute::new("data-state", attrs.data_state, None, false));
    push_attr_opt(&mut base, "data-value", attrs.data_value);
    base.push(Attribute::new("data-max", attrs.data_max, None, false));
    base.push(Attribute::new("data-min", attrs.data_min, None, false));
    push_attr_opt(&mut base, "data-indeterminate", attrs.data_indeterminate);
    push_attr_opt(&mut base, "data-progressing", attrs.data_progressing);
    push_attr_opt(&mut base, "data-complete", attrs.data_complete);
    base.push(Attribute::new(
        "data-progress-root",
        attrs.data_progress_root,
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

pub use ProgressRoot as Progress;

#[derive(Props, Clone, PartialEq)]
pub struct ProgressTrackProps {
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
pub fn ProgressTrack(props: ProgressTrackProps) -> Element {
    let context = use_progress_context();
    use_hook({
        let mut has_track = context.has_track;
        move || {
            if let Ok(mut slot) = has_track.try_write() {
                *slot = true;
            }
        }
    });
    use_drop({
        let mut has_track = context.has_track;
        move || {
            if let Ok(mut slot) = has_track.try_write() {
                *slot = false;
            }
        }
    });

    let attrs = context.track_attrs();
    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new(
        "id",
        props.id.unwrap_or(attrs.id),
        None,
        false,
    ));
    base.push(Attribute::new("data-state", attrs.data_state, None, false));
    push_attr_opt(&mut base, "data-value", attrs.data_value);
    base.push(Attribute::new("data-max", attrs.data_max, None, false));
    base.push(Attribute::new("data-min", attrs.data_min, None, false));
    push_attr_opt(&mut base, "data-indeterminate", attrs.data_indeterminate);
    push_attr_opt(&mut base, "data-progressing", attrs.data_progressing);
    push_attr_opt(&mut base, "data-complete", attrs.data_complete);
    base.push(Attribute::new(
        "data-progress-track",
        attrs.data_progress_track,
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

#[derive(Props, Clone, PartialEq)]
pub struct ProgressIndicatorProps {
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
pub fn ProgressIndicator(props: ProgressIndicatorProps) -> Element {
    let context = use_progress_context();
    let runtime = context.runtime();
    let mut attrs = runtime.indicator();
    if let Some(id) = props.id {
        attrs.id = id;
    }

    let emit_inline_style =
        !consumer_sets_indicator_layout(props.style.as_deref(), &props.attributes);
    let inline_style = if emit_inline_style {
        attrs.dom_inline_style()
    } else {
        None
    };

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new("id", attrs.id, None, false));
    push_attr_opt(&mut base, "style", inline_style);
    base.push(Attribute::new("data-state", attrs.data_state, None, false));
    push_attr_opt(&mut base, "data-value", attrs.data_value);
    base.push(Attribute::new("data-max", attrs.data_max, None, false));
    base.push(Attribute::new("data-min", attrs.data_min, None, false));
    push_attr_opt(&mut base, "data-indeterminate", attrs.data_indeterminate);
    push_attr_opt(&mut base, "data-progressing", attrs.data_progressing);
    push_attr_opt(&mut base, "data-complete", attrs.data_complete);
    base.push(Attribute::new(
        "data-progress-indicator",
        attrs.data_progress_indicator,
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

#[derive(Props, Clone, PartialEq)]
pub struct ProgressLabelProps {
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
pub fn ProgressLabel(props: ProgressLabelProps) -> Element {
    let context = use_progress_context();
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

    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new("id", resolved_id, None, false));
    base.push(Attribute::new("data-state", attrs.data_state, None, false));
    push_attr_opt(&mut base, "data-value", attrs.data_value);
    base.push(Attribute::new("data-max", attrs.data_max, None, false));
    base.push(Attribute::new("data-min", attrs.data_min, None, false));
    push_attr_opt(&mut base, "data-indeterminate", attrs.data_indeterminate);
    push_attr_opt(&mut base, "data-progressing", attrs.data_progressing);
    push_attr_opt(&mut base, "data-complete", attrs.data_complete);
    base.push(Attribute::new(
        "data-progress-label",
        attrs.data_progress_label,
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
        span {
            ..merged,
            {props.children}
        }
    }
}

#[allow(clippy::type_complexity)]
#[derive(Props, Clone, PartialEq)]
pub struct ProgressValueProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub render: Option<Callback<(Option<String>, Option<f64>), Element>>,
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
pub fn ProgressValue(props: ProgressValueProps) -> Element {
    let context = use_progress_context();
    let runtime = context.runtime();
    let attrs = context.value_attrs();
    let formatted = context.formatted_value();
    let raw_value = runtime.progress().value();

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new(
        "id",
        props.id.unwrap_or(attrs.id),
        None,
        false,
    ));
    base.push(Attribute::new("aria-hidden", "true", None, false));
    base.push(Attribute::new("data-state", attrs.data_state, None, false));
    push_attr_opt(&mut base, "data-value", attrs.data_value);
    base.push(Attribute::new("data-max", attrs.data_max, None, false));
    base.push(Attribute::new("data-min", attrs.data_min, None, false));
    push_attr_opt(&mut base, "data-indeterminate", attrs.data_indeterminate);
    push_attr_opt(&mut base, "data-progressing", attrs.data_progressing);
    push_attr_opt(&mut base, "data-complete", attrs.data_complete);
    base.push(Attribute::new(
        "data-progress-value",
        attrs.data_progress_value,
        None,
        false,
    ));

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

    let merged = merge_props(base, user);
    if let Some(child) = props.child {
        return child.call(merged);
    }

    let content = if let Some(render) = props.render {
        render.call((formatted, raw_value))
    } else if let Some(text) = formatted {
        rsx! { {text} }
    } else {
        rsx! {}
    };

    rsx! {
        span {
            ..merged,
            {content}
        }
    }
}

pub use ProgressIndicator as Indicator;
pub use ProgressLabel as Label;
pub use ProgressTrack as Track;
pub use ProgressValue as Value;
