use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt},
    overlay::{PresenceOptions, use_presence_with_options},
};

use super::TabsContext;

#[derive(Clone, PartialEq, Props)]
pub struct TabsPanelProps {
    #[props(into)]
    pub value: String,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub tabindex: Option<i32>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn TabsPanel(props: TabsPanelProps) -> Element {
    render_panel(
        props.value,
        props.keep_mounted,
        props.force_mount,
        props.id,
        props.class,
        props.style,
        props.tabindex,
        props.child,
        props.attributes,
        props.children,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_panel(
    value: String,
    keep_mounted: bool,
    force_mount: bool,
    id: Option<String>,
    class: Option<String>,
    style: Option<String>,
    tabindex: Option<i32>,
    child: Option<Callback<Vec<Attribute>, Element>>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<TabsContext>();
    let effective_keep = keep_mounted || force_mount;
    let is_active = ctx.runtime.active_value() == value;

    let mut last_order_val: CopyValue<Option<String>> = use_hook(|| CopyValue::new(None));
    let prev_order = last_order_val.try_read().ok().and_then(|g| g.clone());
    if prev_order.as_deref() != Some(value.as_str()) {
        if let Some(prev) = prev_order.as_deref() {
            ctx.runtime.unregister_panel_order(prev);
        }
        let _ = ctx.runtime.register_panel_order(&value);
        last_order_val.set(Some(value.clone()));
    }

    let content_attrs = ctx.runtime.content(&value);
    let content_id = id.unwrap_or_else(|| content_attrs.id().to_string());
    let labelledby = ctx.runtime.trigger_element_id(&value);

    // Presence with `defer_ending_state: false` matches Base UI `TabsPanel.tsx:50`:
    // keeps exiting panel mounted while CSS transitions run, settles non-animated panels
    // within 1 frame so `aria-controls` cleans up cleanly, and never emits conditional
    // `#5810` inline mount-guard styles.
    let presence = use_presence_with_options(
        is_active,
        &content_id,
        PresenceOptions::default()
            .with_retain_mount(true)
            .with_keep_mounted(effective_keep)
            .with_defer_ending_state(false),
        None,
    );
    let should_render = presence.should_render();
    let is_hidden = !should_render || presence.is_hidden();
    let register_mounted = should_render && (!presence.is_hidden() || effective_keep);

    let mut last_registered_val: CopyValue<Option<String>> = use_hook(|| CopyValue::new(None));
    let prev_registered = last_registered_val.try_read().ok().and_then(|g| g.clone());
    if register_mounted {
        if let Some(prev) = prev_registered.as_deref()
            && prev != value.as_str()
        {
            ctx.runtime.unregister_content_id(prev);
            ctx.runtime.unregister_content_mounted(prev);
        }
        ctx.runtime.register_content_id(&value, &content_id);
        ctx.runtime.register_content_mounted(&value);
        if prev_registered.as_deref() != Some(value.as_str()) {
            last_registered_val.set(Some(value.clone()));
        }
    } else {
        if let Some(prev) = prev_registered.as_deref() {
            ctx.runtime.unregister_content_id(prev);
            ctx.runtime.unregister_content_mounted(prev);
            last_registered_val.set(None);
        }
        ctx.runtime.unregister_content_id(&value);
        ctx.runtime.unregister_content_mounted(&value);
    }

    let drop_runtime = ctx.runtime.clone();
    use_drop(move || {
        if let Some(prev) = last_registered_val.try_read().ok().and_then(|g| g.clone()) {
            drop_runtime.unregister_content_id(&prev);
            drop_runtime.unregister_content_mounted(&prev);
        }
        if let Some(prev_ord) = last_order_val.try_read().ok().and_then(|g| g.clone()) {
            drop_runtime.unregister_panel_order(&prev_ord);
        }
    });

    if !should_render {
        return rsx! {};
    }

    let status = presence.transition_status();
    let tab_idx = tabindex.unwrap_or(if is_active { 0 } else { -1 });
    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new("id", content_id, None, false));
    base.push(Attribute::new("role", content_attrs.role(), None, false));
    base.push(Attribute::new("aria-labelledby", labelledby, None, false));
    base.push(Attribute::new(
        "data-state",
        if is_active { "active" } else { "inactive" },
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        content_attrs.data_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-activation-direction",
        content_attrs.data_activation_direction(),
        None,
        false,
    ));
    push_attr_opt(
        &mut base,
        "data-index",
        content_attrs.data_index().map(|i| i.to_string()),
    );
    push_attr_opt(
        &mut base,
        "data-starting-style",
        status.is_starting().then_some(""),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        status.is_ending().then_some(""),
    );
    push_attr_opt(&mut base, "data-hidden", is_hidden.then_some(""));
    base.push(Attribute::new("tabindex", tab_idx.to_string(), None, false));
    if is_hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    if !is_active {
        base.push(Attribute::new("inert", true, None, false));
    }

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
