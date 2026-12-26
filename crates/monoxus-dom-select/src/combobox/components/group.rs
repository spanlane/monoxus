use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt},
    shared::{Orientation, use_stable_id},
};

use crate::combobox::{
    attrs::{ComboboxGroupAttrs, ComboboxGroupLabelAttrs},
    runtime::use_combobox_context,
    types::ComboboxGroupContext,
};

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub group_key: Option<String>,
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
pub fn ComboboxGroup(props: ComboboxGroupProps) -> Element {
    let ctx = use_combobox_context();
    let fallback_key = use_stable_id(props.group_key.clone().map(Cow::Owned));
    let group_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.runtime.relationships().group_id(fallback_key.as_ref()));
    let heading_id = use_signal(|| None::<String>);

    use_context_provider(|| ComboboxGroupContext {
        group_id: group_id.clone(),
        heading_id,
    });

    let is_empty = ctx.runtime.group_is_empty(&group_id);
    let attrs = ComboboxGroupAttrs::new(group_id, heading_id.read().clone()).with_empty(is_empty);
    let id_str = attrs.id().to_owned();
    let role_str = attrs.role();
    let aria_labelledby = attrs.aria_labelledby().map(str::to_owned);
    let data_empty = attrs.data_empty();

    let mut base = Vec::with_capacity(7);
    base.push(Attribute::new("id", id_str, None, false));
    base.push(Attribute::new("role", role_str, None, false));
    push_attr_opt(&mut base, "aria-labelledby", aria_labelledby);
    base.push(Attribute::new("data-combobox-group", "", None, false));
    push_attr_opt(&mut base, "data-empty", data_empty);
    if is_empty {
        base.push(Attribute::new("hidden", true, None, false));
        base.push(Attribute::new("display", "none", Some("style"), false));
    }

    let user = if is_empty {
        let mut filtered = collect_user_attrs(props.class, None, props.attributes);
        filtered.retain(|a| !(a.namespace.is_none() && a.name == "style"));
        filtered
    } else {
        collect_user_attrs(props.class, props.style, props.attributes)
    };
    let mut merged = merge_props(base, user);
    if let Some(first_ns) = merged.iter().position(|a| a.namespace == Some("style"))
        && let Some(style_pos) = merged
            .iter()
            .position(|a| a.namespace.is_none() && a.name == "style")
        && style_pos > first_ns
    {
        let style_attr = merged.remove(style_pos);
        merged.insert(first_ns, style_attr);
    }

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
pub struct ComboboxGroupLabelProps {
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
pub fn ComboboxGroupLabel(props: ComboboxGroupLabelProps) -> Element {
    let group_ctx = try_consume_context::<ComboboxGroupContext>();
    let stable_label = use_stable_id(props.id.clone().map(Cow::Owned));
    let label_id = props.id.clone().unwrap_or_else(|| {
        if let Some(ref g) = group_ctx {
            format!("{}-label", g.group_id)
        } else {
            stable_label.into_owned()
        }
    });

    let tracked_label_id: Rc<RefCell<String>> =
        use_hook(|| Rc::new(RefCell::new(label_id.clone())));
    if *tracked_label_id.borrow() != label_id {
        *tracked_label_id.borrow_mut() = label_id.clone();
    }

    if let Some(mut g) = group_ctx.clone()
        && g.heading_id.try_peek().ok().as_deref() != Some(&Some(label_id.clone()))
    {
        let _ = g
            .heading_id
            .try_write()
            .map(|mut w| *w = Some(label_id.clone()));
    }

    {
        let g = group_ctx;
        let tracked = Rc::clone(&tracked_label_id);
        use_drop(move || {
            let lid = tracked.borrow().clone();
            if let Some(mut group) = g
                && let Ok(mut w) = group.heading_id.try_write()
                && w.as_deref() == Some(&lid)
            {
                *w = None;
            }
        });
    }

    let attrs = ComboboxGroupLabelAttrs::new(label_id);

    let base = vec![
        Attribute::new("id", attrs.id().to_owned(), None, false),
        Attribute::new("role", attrs.role(), None, false),
        Attribute::new("data-combobox-group-label", "", None, false),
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
pub struct ComboboxSeparatorProps {
    #[props(default)]
    pub orientation: Option<Orientation>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn ComboboxSeparator(props: ComboboxSeparatorProps) -> Element {
    let orientation_str = match props.orientation.unwrap_or(Orientation::Horizontal) {
        Orientation::Vertical => "vertical",
        Orientation::Horizontal | Orientation::Both => "horizontal",
    };

    let base = vec![
        Attribute::new("role", "separator", None, false),
        Attribute::new("aria-orientation", orientation_str, None, false),
        Attribute::new("data-orientation", orientation_str, None, false),
        Attribute::new("data-combobox-separator", "", None, false),
    ];

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
        }
    }
}
