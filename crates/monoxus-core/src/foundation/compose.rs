use std::rc::Rc;

use dioxus::core::{
    AttributeValue, DynamicNode, Event, IntoAttributeValue, ListenerCallback, VNode, VNodeChild,
};
use dioxus::html::PlatformEventData;
use dioxus::prelude::{Attribute, Element, EventHandler, MountedData};

pub use ui_sdk::foundation::compose::*;

/// Lifecycle events whose chained listeners always execute unconditionally,
/// regardless of `prevent_default()`.
const LIFECYCLE_EVENTS: &[&str] = &["onmounted", "onresize", "onvisible"];

/// Configuration controlling invariant attributes and non-cancelable bookkeeping
/// events in [`merge_props_with_config`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MergePropsConfig<'a> {
    /// Un-namespaced attribute names where `base` wins over `user`
    /// (e.g., `["aria-expanded", "aria-controls", "data-state"]`).
    pub invariant_attrs: &'a [&'a str],
    /// Event attribute names (e.g., `"onpointermove"`) where `base` listeners
    /// still execute even if `user` called `evt.prevent_default()`.
    ///
    /// Lifecycle events (`"onmounted"`, `"onresize"`, `"onvisible"`) always run
    /// all listeners unconditionally without needing to be listed here.
    pub bookkeeping_events: &'a [&'a str],
}

fn should_check_default_prevented(name: &str, config: &MergePropsConfig<'_>) -> bool {
    !LIFECYCLE_EVENTS.contains(&name) && !config.bookkeeping_events.contains(&name)
}

/// Chains two erased Dioxus event listeners so `first` executes before `second`.
///
/// When `check_default_prevented` is `true`, `second` is skipped if `first` called
/// `evt.prevent_default()`. When `false`, `second` runs unconditionally.
pub fn chain_event_listeners(
    first: ListenerCallback,
    second: ListenerCallback,
    check_default_prevented: bool,
) -> ListenerCallback {
    ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
        first.call(evt.clone().into_any());
        if !check_default_prevented || evt.default_action_enabled() {
            second.call(evt.into_any());
        }
    })
    .erase()
}

fn fold_listeners(
    listeners: Vec<ListenerCallback>,
    check_default_prevented: bool,
) -> Option<ListenerCallback> {
    listeners
        .into_iter()
        .reduce(|acc, next| chain_event_listeners(acc, next, check_default_prevented))
}

enum MergedSlot {
    Class,
    Style,
    AriaDescribedBy,
    Listener {
        name: &'static str,
        namespace: Option<&'static str>,
        volatile: bool,
        base: Vec<ListenerCallback>,
        user: Vec<ListenerCallback>,
    },
    Scalar {
        attr: Attribute,
        from_base: bool,
    },
}

/// Merges primitive-owned `base` attributes with consumer `user` attributes using
/// default [`MergePropsConfig`].
pub fn merge_props(base: Vec<Attribute>, user: Vec<Attribute>) -> Vec<Attribute> {
    merge_props_with_config(base, user, MergePropsConfig::default())
}

/// Canonical Dioxus 0.8 `Vec<Attribute>` composition layer merging primitive-owned
/// `base` attributes with consumer `user` attributes:
///
/// - Un-namespaced `"class"`: space-joined via [`join_classes`] (`base` first, then `user`).
/// - Un-namespaced `"style"`: semicolon-joined via [`join_styles`] (`base` first, then `user`);
///   preserves `namespace == Some("style")` CSS shorthands (ordered after `"style"`).
/// - Un-namespaced `"aria-describedby"`: deduplicated token union via [`merge_aria_describedby`]
///   (`base` first, then `user`, preserving first-seen order).
/// - `AttributeValue::Listener`: duplicate `(name, namespace)` listeners are chained via
///   [`chain_event_listeners`] with `user` running first and `base` running second (preserving
///   relative order within both `user` and `base`).
/// - Scalar attributes (`yieldToAuthor`): `user` overrides `base` unless the un-namespaced name
///   is listed in `config.invariant_attrs` (in which case `base` wins).
/// - `AttributeValue::None` entries are dropped so `user` never strips `base` attributes.
pub fn merge_props_with_config(
    base: Vec<Attribute>,
    user: Vec<Attribute>,
    config: MergePropsConfig<'_>,
) -> Vec<Attribute> {
    if base.is_empty() && user.is_empty() {
        return Vec::new();
    }

    let mut slots: Vec<MergedSlot> = Vec::with_capacity(base.len() + user.len());
    let mut class_parts: Vec<String> = Vec::new();
    let mut style_parts: Vec<String> = Vec::new();
    let mut describedby_parts: Vec<String> = Vec::new();
    let mut has_class_slot = false;
    let mut has_style_slot = false;
    let mut has_describedby_slot = false;

    for attr in base {
        if matches!(attr.value, AttributeValue::None) {
            continue;
        }

        if attr.namespace.is_none() {
            match (attr.name, attr.value) {
                ("class", AttributeValue::Text(text)) => {
                    class_parts.push(text);
                    if !has_class_slot {
                        slots.push(MergedSlot::Class);
                        has_class_slot = true;
                    }
                    continue;
                }
                ("style", AttributeValue::Text(text)) => {
                    style_parts.push(text);
                    if !has_style_slot {
                        slots.push(MergedSlot::Style);
                        has_style_slot = true;
                    }
                    continue;
                }
                ("aria-describedby", AttributeValue::Text(text)) => {
                    describedby_parts.push(text);
                    if !has_describedby_slot {
                        slots.push(MergedSlot::AriaDescribedBy);
                        has_describedby_slot = true;
                    }
                    continue;
                }
                (name, value) => {
                    push_base_slot(
                        &mut slots,
                        Attribute {
                            name,
                            value,
                            namespace: None,
                            volatile: attr.volatile,
                        },
                    );
                    continue;
                }
            }
        }

        push_base_slot(&mut slots, attr);
    }

    for attr in user {
        if matches!(attr.value, AttributeValue::None) {
            continue;
        }

        if attr.namespace.is_none() {
            match (attr.name, attr.value) {
                ("class", AttributeValue::Text(text)) => {
                    class_parts.push(text);
                    if !has_class_slot {
                        slots.push(MergedSlot::Class);
                        has_class_slot = true;
                    }
                    continue;
                }
                ("style", AttributeValue::Text(text)) => {
                    style_parts.push(text);
                    if !has_style_slot {
                        slots.push(MergedSlot::Style);
                        has_style_slot = true;
                    }
                    continue;
                }
                ("aria-describedby", AttributeValue::Text(text)) => {
                    describedby_parts.push(text);
                    if !has_describedby_slot {
                        slots.push(MergedSlot::AriaDescribedBy);
                        has_describedby_slot = true;
                    }
                    continue;
                }
                (name, value) => {
                    push_user_slot(
                        &mut slots,
                        Attribute {
                            name,
                            value,
                            namespace: None,
                            volatile: attr.volatile,
                        },
                        &config,
                    );
                    continue;
                }
            }
        }

        push_user_slot(&mut slots, attr, &config);
    }

    let mut out = Vec::with_capacity(slots.len());
    let mut style_props: Vec<Attribute> = Vec::new();
    for slot in slots {
        match slot {
            MergedSlot::Class => {
                if let Some(merged) = join_classes(class_parts.iter().map(String::as_str)) {
                    out.push(Attribute::new("class", merged, None, false));
                }
            }
            MergedSlot::Style => {
                if let Some(merged) = join_styles(style_parts.iter().map(String::as_str)) {
                    out.push(Attribute::new("style", merged, None, false));
                }
            }
            MergedSlot::AriaDescribedBy => {
                if let Some(merged) =
                    merge_aria_describedby(describedby_parts.iter().map(|s| Some(s.as_str())))
                {
                    out.push(Attribute::new("aria-describedby", merged, None, false));
                }
            }
            MergedSlot::Listener {
                name,
                namespace,
                volatile,
                base,
                user,
            } => {
                let check_dp = should_check_default_prevented(name, &config);
                let user_cb = fold_listeners(user, check_dp);
                let base_cb = fold_listeners(base, check_dp);
                let combined = match (user_cb, base_cb) {
                    (Some(u), Some(b)) => Some(chain_event_listeners(u, b, check_dp)),
                    (Some(u), None) => Some(u),
                    (None, Some(b)) => Some(b),
                    (None, None) => None,
                };
                if let Some(listener) = combined {
                    out.push(Attribute {
                        name,
                        value: AttributeValue::Listener(listener),
                        namespace,
                        volatile,
                    });
                }
            }
            MergedSlot::Scalar { attr, .. } if attr.namespace == Some("style") => {
                style_props.push(attr);
            }
            MergedSlot::Scalar { attr, .. } => {
                out.push(attr);
            }
        }
    }

    out.extend(style_props);
    out
}

fn push_base_slot(slots: &mut Vec<MergedSlot>, attr: Attribute) {
    match attr.value {
        AttributeValue::Listener(listener) => {
            if let Some(MergedSlot::Listener { base, volatile, .. }) = slots.iter_mut().find(|s| {
                matches!(
                    s,
                    MergedSlot::Listener {
                        name,
                        namespace,
                        ..
                    } if *name == attr.name && *namespace == attr.namespace
                )
            }) {
                base.push(listener);
                *volatile |= attr.volatile;
            } else {
                slots.push(MergedSlot::Listener {
                    name: attr.name,
                    namespace: attr.namespace,
                    volatile: attr.volatile,
                    base: vec![listener],
                    user: Vec::new(),
                });
            }
        }
        _ => {
            if let Some(MergedSlot::Scalar {
                attr: existing,
                from_base,
            }) = slots.iter_mut().find(|s| {
                matches!(
                    s,
                    MergedSlot::Scalar { attr: existing, .. }
                        if existing.name == attr.name && existing.namespace == attr.namespace
                )
            }) {
                *existing = attr;
                *from_base = true;
            } else {
                slots.push(MergedSlot::Scalar {
                    attr,
                    from_base: true,
                });
            }
        }
    }
}

fn push_user_slot(slots: &mut Vec<MergedSlot>, attr: Attribute, config: &MergePropsConfig<'_>) {
    match attr.value {
        AttributeValue::Listener(listener) => {
            if let Some(MergedSlot::Listener { user, volatile, .. }) = slots.iter_mut().find(|s| {
                matches!(
                    s,
                    MergedSlot::Listener {
                        name,
                        namespace,
                        ..
                    } if *name == attr.name && *namespace == attr.namespace
                )
            }) {
                user.push(listener);
                *volatile |= attr.volatile;
            } else {
                slots.push(MergedSlot::Listener {
                    name: attr.name,
                    namespace: attr.namespace,
                    volatile: attr.volatile,
                    base: Vec::new(),
                    user: vec![listener],
                });
            }
        }
        _ => {
            let is_invariant =
                attr.namespace.is_none() && config.invariant_attrs.contains(&attr.name);
            if let Some(MergedSlot::Scalar {
                attr: existing,
                from_base,
            }) = slots.iter_mut().find(|s| {
                matches!(
                    s,
                    MergedSlot::Scalar { attr: existing, .. }
                        if existing.name == attr.name && existing.namespace == attr.namespace
                )
            }) {
                if is_invariant && *from_base {
                    return;
                }
                *existing = attr;
                *from_base = false;
            } else {
                slots.push(MergedSlot::Scalar {
                    attr,
                    from_base: false,
                });
            }
        }
    }
}

/// Attaches an optional typed `EventHandler<Event<Data>>` to an attribute list as an
/// erased `ListenerCallback<PlatformEventData>`, avoiding Dioxus 0.8 `E0282` closure
/// inference friction while composing cleanly through [`merge_props`].
pub fn push_event_handler<Data>(
    attrs: &mut Vec<Attribute>,
    name: &'static str,
    handler: Option<EventHandler<Event<Data>>>,
) where
    Data: for<'a> From<&'a PlatformEventData> + 'static,
{
    if let Some(handler) = handler {
        attrs.push(Attribute::new(
            name,
            AttributeValue::Listener(
                ListenerCallback::<PlatformEventData>::new(move |evt| {
                    handler.call(evt.map(|d| Data::from(d)));
                })
                .erase(),
            ),
            None,
            false,
        ));
    }
}

/// Pushes an optional un-namespaced attribute when `Some` and non-`AttributeValue::None`.
pub fn push_attr_opt<V: IntoAttributeValue<M>, M>(
    attrs: &mut Vec<Attribute>,
    name: &'static str,
    value: Option<V>,
) {
    if let Some(value) = value {
        let attr_value = value.into_value();
        if !matches!(attr_value, AttributeValue::None) {
            attrs.push(Attribute {
                name,
                value: attr_value,
                namespace: None,
                volatile: false,
            });
        }
    }
}

/// Generic payload passed to `child: Option<Callback<ChildProps<S>, Element>>` for
/// stateful primitives that expose runtime state alongside merged DOM `props`.
#[derive(Clone, Debug, PartialEq)]
pub struct ChildProps<S = ()> {
    pub props: Vec<Attribute>,
    pub state: S,
}

impl<S> ChildProps<S> {
    #[inline]
    pub fn new(props: Vec<Attribute>, state: S) -> Self {
        Self { props, state }
    }
}

/// Payload passed to `child: Option<Callback<FloatingContentChildProps, Element>>` on
/// two-level floating `*Content` parts (outer positioner wrapper + inner popup surface),
/// preventing floating `translate` vs CSS animation `transform` collisions (`DIV-01`).
#[derive(Clone, Debug, PartialEq)]
pub struct FloatingContentChildProps {
    pub wrapper_props: Vec<Attribute>,
    pub props: Vec<Attribute>,
}

impl FloatingContentChildProps {
    #[inline]
    pub fn new(wrapper_props: Vec<Attribute>, props: Vec<Attribute>) -> Self {
        Self {
            wrapper_props,
            props,
        }
    }
}

/// Combines optional explicit `class`/`style` props with `#[props(extends = GlobalAttributes)]`
/// into a single consumer attribute list ready for [`merge_props`].
pub fn collect_user_attrs(
    class: Option<String>,
    style: Option<String>,
    mut attributes: Vec<Attribute>,
) -> Vec<Attribute> {
    if class.is_none() && style.is_none() {
        return attributes;
    }
    let mut user = Vec::with_capacity(attributes.len() + 2);
    push_attr_opt(&mut user, "class", class);
    push_attr_opt(&mut user, "style", style);
    user.append(&mut attributes);
    user
}

/// Pushes a boolean `data-*` attribute (`""`) when `present` is `true`, omitting it otherwise.
pub fn push_bool_data_attr(attrs: &mut Vec<Attribute>, name: &'static str, present: bool) {
    if present {
        attrs.push(Attribute::new(name, "", None, false));
    }
}

pub type MountedHandle = Rc<MountedData>;

/// Result of splitting and merging consumer `GlobalAttributes` (`class` / `style`) with
/// primitive-owned base classes and inline styles (`Dioxus #3717`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MergedAttributes {
    pub class: Option<String>,
    pub style: Option<String>,
    pub rest: Vec<Attribute>,
}

/// Zero-overhead merge of primitive-owned `base_class`/`base_style` with forwarded
/// `#[props(extends = GlobalAttributes)] attributes: Vec<Attribute>` (`Dioxus #3717`).
pub fn merge_global_attributes(
    base_class: Option<&str>,
    base_style: Option<&str>,
    attrs: Vec<Attribute>,
) -> MergedAttributes {
    let has_class_or_style = attrs
        .iter()
        .any(|attr| attr.namespace.is_none() && matches!(attr.name, "class" | "style"));

    if !has_class_or_style {
        return MergedAttributes {
            class: base_class.and_then(|c| join_classes([c])),
            style: base_style.and_then(|s| join_styles([s])),
            rest: attrs,
        };
    }

    let mut class_parts: Vec<String> = Vec::new();
    if let Some(base) = base_class {
        class_parts.push(base.to_owned());
    }
    let mut style_parts: Vec<String> = Vec::new();
    if let Some(base) = base_style {
        style_parts.push(base.to_owned());
    }

    let mut rest = Vec::with_capacity(attrs.len());
    for attr in attrs {
        if attr.namespace.is_none() && attr.name == "class" {
            match attr.value {
                AttributeValue::Text(text) => class_parts.push(text),
                AttributeValue::None => {}
                other => rest.push(Attribute {
                    value: other,
                    ..attr
                }),
            }
        } else if attr.namespace.is_none() && attr.name == "style" {
            match attr.value {
                AttributeValue::Text(text) => style_parts.push(text),
                AttributeValue::None => {}
                other => rest.push(Attribute {
                    value: other,
                    ..attr
                }),
            }
        } else {
            rest.push(attr);
        }
    }

    MergedAttributes {
        class: join_classes(class_parts.iter().map(String::as_str)),
        style: join_styles(style_parts.iter().map(String::as_str)),
        rest,
    }
}

/// Prepends canonical part attribute ahead of forwarded user attributes.
pub fn merge_attributes_with_part(
    custom: Vec<Attribute>,
    part_attr: &'static str,
) -> Vec<Attribute> {
    let mut merged = Vec::with_capacity(custom.len() + 1);
    merged.push(Attribute::new(part_attr, "", None, false));
    merged.extend(custom);
    merged
}

/// Extracted `aria-invalid` and `aria-describedby` values from forwarded `GlobalAttributes`,
/// with the remaining non-extracted attributes preserved in `rest`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtractedAriaAttrs {
    pub aria_invalid: Option<bool>,
    pub aria_describedby: Option<String>,
    pub rest: Vec<Attribute>,
}

/// Merges multiple optional whitespace-separated `aria-describedby` strings into a single
/// space-separated deduplicated token string preserving first-seen order.
/// Returns `None` when no non-empty tokens are present.
pub fn merge_aria_describedby<'a>(
    parts: impl IntoIterator<Item = Option<&'a str>>,
) -> Option<String> {
    let mut tokens: Vec<&'a str> = Vec::new();
    for part in parts.into_iter().flatten() {
        for token in part.split_ascii_whitespace() {
            if !token.is_empty() && !tokens.contains(&token) {
                tokens.push(token);
            }
        }
    }
    (!tokens.is_empty()).then(|| tokens.join(" "))
}

/// Extracts un-namespaced `aria-invalid` and `aria-describedby` entries from forwarded
/// `GlobalAttributes` so primitives can apply unified precedence.
pub fn extract_aria_invalid_and_describedby(attrs: Vec<Attribute>) -> ExtractedAriaAttrs {
    let has_target = attrs.iter().any(|attr| {
        attr.namespace.is_none() && matches!(attr.name, "aria-invalid" | "aria-describedby")
    });

    if !has_target {
        return ExtractedAriaAttrs {
            aria_invalid: None,
            aria_describedby: None,
            rest: attrs,
        };
    }

    let mut aria_invalid: Option<bool> = None;
    let mut describedby_parts: Vec<String> = Vec::new();
    let mut rest = Vec::with_capacity(attrs.len());

    for attr in attrs {
        if attr.namespace.is_none() && attr.name == "aria-invalid" {
            match attr.value {
                AttributeValue::Bool(flag) => aria_invalid = Some(flag),
                AttributeValue::Text(text) => {
                    let trimmed = text.trim();
                    if trimmed.eq_ignore_ascii_case("false") {
                        aria_invalid = Some(false);
                    } else if !trimmed.is_empty() {
                        aria_invalid = Some(true);
                    }
                }
                AttributeValue::None => {}
                other => rest.push(Attribute {
                    value: other,
                    ..attr
                }),
            }
        } else if attr.namespace.is_none() && attr.name == "aria-describedby" {
            match attr.value {
                AttributeValue::Text(text) => describedby_parts.push(text),
                AttributeValue::None => {}
                other => rest.push(Attribute {
                    value: other,
                    ..attr
                }),
            }
        } else {
            rest.push(attr);
        }
    }

    let aria_describedby =
        merge_aria_describedby(describedby_parts.iter().map(|part| Some(part.as_str())));

    ExtractedAriaAttrs {
        aria_invalid,
        aria_describedby,
        rest,
    }
}

/// Extracts un-namespaced `aria-label` and `aria-labelledby` entries from forwarded
/// `GlobalAttributes`.
pub fn extract_aria_label_and_labelledby(
    attrs: Vec<Attribute>,
) -> (Option<String>, Option<String>, Vec<Attribute>) {
    let has_target = attrs.iter().any(|attr| {
        attr.namespace.is_none() && matches!(attr.name, "aria-label" | "aria-labelledby")
    });
    if !has_target {
        return (None, None, attrs);
    }

    let mut aria_label: Option<String> = None;
    let mut aria_labelledby: Option<String> = None;
    let mut rest = Vec::with_capacity(attrs.len());

    for attr in attrs {
        if attr.namespace.is_none() && attr.name == "aria-label" {
            match attr.value {
                AttributeValue::Text(text) => {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        aria_label = Some(trimmed.to_owned());
                    }
                }
                AttributeValue::None => {}
                other => rest.push(Attribute {
                    value: other,
                    ..attr
                }),
            }
        } else if attr.namespace.is_none() && attr.name == "aria-labelledby" {
            match attr.value {
                AttributeValue::Text(text) => {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        aria_labelledby = Some(trimmed.to_owned());
                    }
                }
                AttributeValue::None => {}
                other => rest.push(Attribute {
                    value: other,
                    ..attr
                }),
            }
        } else {
            rest.push(attr);
        }
    }

    (aria_label, aria_labelledby, rest)
}

/// Applies unified form-control ARIA precedence for `invalid` and `aria-describedby`.
pub fn resolve_invalid_and_describedby(
    explicit_invalid: Option<bool>,
    attr_invalid: Option<bool>,
    field_invalid: Option<bool>,
    default_invalid: bool,
    explicit_describedby: Option<&str>,
    attr_describedby: Option<&str>,
    field_describedby: Option<&str>,
) -> (bool, Option<String>) {
    let invalid = explicit_invalid
        .or(attr_invalid)
        .or(field_invalid)
        .unwrap_or(default_invalid);
    let describedby =
        merge_aria_describedby([field_describedby, attr_describedby, explicit_describedby]);
    (invalid, describedby)
}

/// Synchronous fallback text extractor walking static/dynamic VNode children when `text_value` is omitted.
pub fn extract_vnode_text(children: &Element) -> String {
    let Ok(vnode) = children else {
        return String::new();
    };
    let mut buffer = String::new();
    collect_vnode_text(vnode, &mut buffer);
    buffer.trim().to_owned()
}

fn collect_vnode_text(vnode: &VNode, out: &mut String) {
    for child in vnode.children() {
        collect_child_text(child, out);
    }
}

fn collect_child_text(child: VNodeChild<'_>, out: &mut String) {
    match child {
        VNodeChild::Text(static_text) => {
            out.push_str(static_text.text());
        }
        VNodeChild::Element(static_el) => {
            for grand in static_el.children() {
                collect_child_text(grand, out);
            }
        }
        VNodeChild::Dynamic(anchor) => {
            for slot in anchor.nodes() {
                match &*slot {
                    DynamicNode::Text(vtext) => {
                        out.push_str(&vtext.value);
                    }
                    DynamicNode::Fragment(nodes) => {
                        for nested in nodes {
                            collect_vnode_text(nested, out);
                        }
                    }
                    DynamicNode::Component(_) => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::core::AttributeValue;
    use dioxus::prelude::Attribute;

    use super::{
        MergePropsConfig, extract_aria_invalid_and_describedby, extract_aria_label_and_labelledby,
        merge_aria_describedby, merge_attributes_with_part, merge_global_attributes, merge_props,
        merge_props_with_config, resolve_invalid_and_describedby,
    };

    #[test]
    fn merge_global_attributes_fast_path_preserves_rest_and_normalizes_base() {
        let attrs = vec![
            Attribute::new("data-testid", "trigger", None, false),
            Attribute::new("color", "blue", Some("style"), false),
        ];
        let ptr_before = attrs.as_ptr();
        let merged = merge_global_attributes(Some("  base-cls  "), Some(" --x: 1px; "), attrs);
        assert_eq!(merged.class.as_deref(), Some("base-cls"));
        assert_eq!(merged.style.as_deref(), Some("--x: 1px;"));
        assert_eq!(merged.rest.len(), 2);
        assert_eq!(merged.rest.as_ptr(), ptr_before);
    }

    #[test]
    fn merge_props_joins_class_style_describedby_and_respects_invariants() {
        let base = vec![
            Attribute::new("class", "base", None, false),
            Attribute::new("style", "color: red", None, false),
            Attribute::new("aria-describedby", "a b", None, false),
            Attribute::new("data-state", "open", None, false),
            Attribute::new("padding", "4px", Some("style"), false),
        ];
        let user = vec![
            Attribute::new("class", "user", None, false),
            Attribute::new("style", "opacity: 1", None, false),
            Attribute::new("aria-describedby", "b c", None, false),
            Attribute::new("data-state", "closed", None, false),
            Attribute::new("id", "custom", None, false),
        ];

        let merged = merge_props_with_config(
            base,
            user,
            MergePropsConfig {
                invariant_attrs: &["data-state"],
                bookkeeping_events: &[],
            },
        );
        let find = |name: &str| {
            merged
                .iter()
                .find(|a| a.namespace.is_none() && a.name == name)
                .map(|a| &a.value)
        };
        assert_eq!(find("class"), Some(&AttributeValue::Text("base user".into())));
        assert_eq!(
            find("aria-describedby"),
            Some(&AttributeValue::Text("a b c".into()))
        );
        assert_eq!(
            find("data-state"),
            Some(&AttributeValue::Text("open".into()))
        );
        assert_eq!(find("id"), Some(&AttributeValue::Text("custom".into())));
        assert_eq!(merged.last().and_then(|a| a.namespace), Some("style"));

        let simple = merge_props(vec![], vec![Attribute::new("role", "button", None, false)]);
        assert_eq!(simple.len(), 1);
    }

    #[test]
    fn aria_extraction_and_part_helpers_work() {
        let with_part = merge_attributes_with_part(vec![], "data-part");
        assert_eq!(with_part.len(), 1);
        assert_eq!(with_part[0].name, "data-part");

        let extracted = extract_aria_invalid_and_describedby(vec![
            Attribute::new("aria-invalid", "true", None, false),
            Attribute::new("aria-describedby", "d1 d2", None, false),
            Attribute::new("aria-describedby", "d2 d3", None, false),
            Attribute::new("id", "x", None, false),
        ]);
        assert_eq!(extracted.aria_invalid, Some(true));
        assert_eq!(extracted.aria_describedby.as_deref(), Some("d1 d2 d3"));
        assert_eq!(extracted.rest.len(), 1);

        let (invalid, desc) = resolve_invalid_and_describedby(
            None,
            extracted.aria_invalid,
            Some(false),
            false,
            Some("d4"),
            extracted.aria_describedby.as_deref(),
            Some("d0"),
        );
        assert!(invalid);
        assert_eq!(desc.as_deref(), Some("d0 d1 d2 d3 d4"));
        assert_eq!(merge_aria_describedby([None, Some("   ")]), None);

        let (label, labelledby, rest) = extract_aria_label_and_labelledby(vec![
            Attribute::new("aria-label", "  Save ", None, false),
            Attribute::new("aria-labelledby", "lbl-1", None, false),
        ]);
        assert_eq!(label.as_deref(), Some("Save"));
        assert_eq!(labelledby.as_deref(), Some("lbl-1"));
        assert!(rest.is_empty());
    }
}
