use std::borrow::Cow;

use dioxus::prelude::*;
use ui_sdk::drawer::{DrawerIndentAttributes, DrawerIndentBackgroundAttributes};

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt},
    shared::use_stable_id,
};

use super::super::context::{DrawerProviderContext, try_use_drawer_provider_context};

#[derive(Clone, PartialEq, Props)]
pub struct DrawerProviderProps {
    pub children: Element,
}

/// Coordinates open-drawer presence and visual swipe/height state across sibling
/// [`DrawerIndent`] and [`DrawerIndentBackground`] parts without rendering its own element.
#[component]
pub fn DrawerProvider(props: DrawerProviderProps) -> Element {
    let ctx = DrawerProviderContext::new();
    use_context_provider(|| ctx);

    rsx! {
        {props.children}
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerIndentProps {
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

/// Application surface wrapper consuming [`DrawerProviderContext`] to emit `data-active` /
/// `data-inactive` and synchronize `--drawer-swipe-progress` and `--drawer-height`.
///
/// Renders safely with `data-inactive=""` when no enclosing [`DrawerProvider`] is present.
#[component]
pub fn DrawerIndent(props: DrawerIndentProps) -> Element {
    let DrawerIndentProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let provider = try_use_drawer_provider_context();
    let active = provider.map(|p| p.is_active()).unwrap_or(false);
    let visual = provider
        .map(|p| p.visual_state_store().read_reactive())
        .unwrap_or_default();

    let fallback_id = use_stable_id(id.clone().map(Cow::Owned));
    let indent_id = id.unwrap_or_else(|| format!("drawer-{fallback_id}-indent"));

    let indent_attrs = DrawerIndentAttributes::new(indent_id.clone(), active)
        .with_swipe_progress(visual.swipe_progress)
        .with_drawer_height((visual.frontmost_height > 0.0).then_some(visual.frontmost_height));

    let style_parts: Vec<String> = indent_attrs
        .inline_style_vars()
        .into_iter()
        .map(|(name, val)| format!("{name}: {val};"))
        .collect();
    let base_style = style_parts.join(" ");

    let mut base = Vec::with_capacity(5);
    base.push(Attribute::new("id", indent_id, None, false));
    base.push(Attribute::new("style", base_style, None, false));
    push_attr_opt(&mut base, "data-active", indent_attrs.data_active());
    push_attr_opt(&mut base, "data-inactive", indent_attrs.data_inactive());

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerIndentBackgroundProps {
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
    pub children: Option<Element>,
}

/// Background layer paired with [`DrawerIndent`] emitting `data-active` when any drawer in
/// the nearest [`DrawerProvider`] is open, or `data-inactive` otherwise.
///
/// Renders safely with `data-inactive=""` when no enclosing [`DrawerProvider`] is present.
#[component]
pub fn DrawerIndentBackground(props: DrawerIndentBackgroundProps) -> Element {
    let DrawerIndentBackgroundProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let provider = try_use_drawer_provider_context();
    let active = provider.map(|p| p.is_active()).unwrap_or(false);

    let fallback_id = use_stable_id(id.clone().map(Cow::Owned));
    let bg_id = id.unwrap_or_else(|| format!("drawer-{fallback_id}-indent-background"));

    let bg_attrs = DrawerIndentBackgroundAttributes::new(bg_id.clone(), active);

    let mut base = Vec::with_capacity(4);
    base.push(Attribute::new("id", bg_id, None, false));
    push_attr_opt(&mut base, "data-active", bg_attrs.data_active());
    push_attr_opt(&mut base, "data-inactive", bg_attrs.data_inactive());

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}
