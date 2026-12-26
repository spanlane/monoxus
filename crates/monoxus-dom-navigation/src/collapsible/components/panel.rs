use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;
use ui_sdk::collapsible::{
    attrs::should_persist_hidden_transition_styles, resolve_collapsible_panel_mount,
};
#[cfg(target_arch = "wasm32")]
use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

use crate::collapsible::attrs::{format_collapsible_css_vars_value, merge_disclosure_styles};
use crate::collapsible::components::CollapsibleContext;
use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_bool_data_attr},
    overlay::{PresenceOptions, TransitionStatus, use_presence_with_options},
    shared::use_disclosure_size,
    state::sync_signal,
};

#[derive(Props, Clone, PartialEq)]
pub struct CollapsiblePanelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub hidden_until_found: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CollapsiblePanel(props: CollapsiblePanelProps) -> Element {
    render_collapsible_panel(
        props.id,
        props.class,
        props.style,
        props.force_mount,
        props.keep_mounted,
        props.hidden_until_found,
        props.child,
        props.attributes,
        props.children,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_collapsible_panel(
    id: Option<String>,
    class: Option<String>,
    style: Option<String>,
    force_mount: bool,
    keep_mounted: bool,
    hidden_until_found: bool,
    child: Option<Callback<Vec<Attribute>, Element>>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<CollapsibleContext>();
    let runtime = ctx.runtime.read();
    let is_open = runtime.is_open();

    let content = runtime.content();
    let content_id = id.clone().unwrap_or_else(|| content.id().to_string());

    let mut published_custom_id: CopyValue<Option<String>> = use_hook(|| CopyValue::new(None));
    {
        let mut cid_sig = ctx.content_id;
        let prev_own = published_custom_id.try_read().ok().and_then(|g| g.clone());
        match id.as_ref() {
            Some(custom_id) => {
                sync_signal(&mut cid_sig, Some(custom_id.clone()));
                if prev_own.as_deref() != Some(custom_id.as_str()) {
                    published_custom_id.set(Some(custom_id.clone()));
                }
            }
            None => {
                if let Some(prev) = prev_own.as_deref()
                    && cid_sig
                        .try_peek()
                        .is_ok_and(|cur| cur.as_deref() == Some(prev))
                {
                    sync_signal(&mut cid_sig, None);
                }
                if prev_own.is_some() {
                    published_custom_id.set(None);
                }
            }
        }
    }

    let presence = use_presence_with_options(
        is_open,
        &content_id,
        PresenceOptions::default()
            .with_retain_mount(true)
            .with_defer_ending_state(true),
        None,
    );
    let disclosure = use_disclosure_size(&content_id, is_open, presence);

    {
        let mut ts_sig = ctx.transition_status;
        sync_signal(&mut ts_sig, presence.transition_status());
    }

    let is_presence_mounted = presence.should_render();
    let (should_render, hidden_attr) = resolve_collapsible_panel_mount(
        is_open,
        is_presence_mounted,
        force_mount,
        keep_mounted,
        hidden_until_found,
    );

    {
        let mut mounted_sig = ctx.content_mounted;
        sync_signal(&mut mounted_sig, should_render);
    }

    #[cfg(target_arch = "wasm32")]
    {
        let mut beforematch_eval: CopyValue<Option<dioxus::document::Eval>> =
            use_hook(|| CopyValue::new(None));
        let listen_active = should_render && hidden_until_found;
        let observed_id = content_id.clone();
        let runtime_sig = ctx.runtime;
        use_effect(use_reactive(
            (&observed_id, &listen_active),
            move |(target_id, active)| {
                if let Some(prev) = beforematch_eval
                    .try_write()
                    .ok()
                    .and_then(|mut slot| slot.take())
                {
                    let _ = prev.send(true);
                }
                if !active {
                    return;
                }
                let Ok(encoded_id) = oxidase::serde_json::to_string(&target_id) else {
                    return;
                };
                let script = format!(
                    r#"(async () => {{
                        if (typeof document === "undefined") return;
                        const el = document.getElementById({encoded_id});
                        if (!el) return;
                        const onBeforeMatch = () => {{
                            el.removeAttribute("data-starting-style");
                            dioxus.send(true);
                        }};
                        el.addEventListener("beforematch", onBeforeMatch);
                        try {{
                            await dioxus.recv();
                        }} finally {{
                            el.removeEventListener("beforematch", onBeforeMatch);
                        }}
                    }})();"#
                );
                let eval_handle = dioxus::document::eval(&script);
                beforematch_eval.set(Some(eval_handle));
                let mut recv_eval = eval_handle;
                let revert_id = target_id.clone();
                spawn(async move {
                    while let Ok(true) = recv_eval.recv::<bool>().await {
                        if let Ok(rt) = runtime_sig.try_peek() {
                            let _ = rt.set_open_with_context(
                                true,
                                ChangeContext::new(
                                    ChangeReason::Programmatic,
                                    ChangeSource::Programmatic,
                                ),
                            );
                        }
                        let _ = oxidase::frame::next_frame().await;
                        if runtime_sig.try_peek().is_ok_and(|rt| !rt.is_open())
                            && let Some(el) = oxidase::dom::Document::current()
                                .and_then(|doc| doc.element_by_id(&revert_id))
                        {
                            el.set_attribute("hidden", "until-found");
                            el.set_attribute("data-starting-style", "");
                        }
                    }
                });
            },
        ));

        use_drop(move || {
            if let Some(prev) = beforematch_eval
                .try_write()
                .ok()
                .and_then(|mut slot| slot.take())
            {
                let _ = prev.send(true);
            }
        });
    }

    use_drop({
        let mut mounted_sig = ctx.content_mounted;
        let mut cid_sig = ctx.content_id;
        let mut ts_sig = ctx.transition_status;
        move || {
            if mounted_sig.try_peek().is_ok_and(|m| *m)
                && let Ok(mut m) = mounted_sig.try_write()
            {
                *m = false;
            }
            if ts_sig.try_peek().is_ok_and(|t| *t != TransitionStatus::None)
                && let Ok(mut t) = ts_sig.try_write()
            {
                *t = TransitionStatus::None;
            }
            if let Some(own_id) = published_custom_id.try_read().ok().and_then(|g| g.clone())
                && cid_sig
                    .try_peek()
                    .is_ok_and(|cur| cur.as_deref() == Some(own_id.as_str()))
            {
                sync_signal(&mut cid_sig, None);
            }
        }
    });

    if !should_render {
        return rsx! {};
    }

    let css_vars = disclosure
        .size_value()
        .map(format_collapsible_css_vars_value);
    let base_style = merge_disclosure_styles(None, disclosure.guard_style(), css_vars.as_deref());

    let mut base = Vec::with_capacity(13);
    base.push(Attribute::new("id", content_id, None, false));
    push_attr_opt(&mut base, "style", base_style);
    push_attr_opt(&mut base, "hidden", hidden_attr);
    base.push(Attribute::new(
        "data-state",
        content.data_state_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-open", content.data_open());
    push_attr_opt(&mut base, "data-closed", content.data_closed());
    push_bool_data_attr(&mut base, "data-disabled", content.is_disabled());
    let data_starting_style = presence.data_starting_style().or_else(|| {
        should_persist_hidden_transition_styles(is_open, is_presence_mounted, hidden_until_found)
            .then_some("")
    });
    push_attr_opt(&mut base, "data-starting-style", data_starting_style);
    push_attr_opt(&mut base, "data-ending-style", presence.data_ending_style());
    base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                disclosure.on_mounted();
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "ontransitionend",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                disclosure.on_motion_end();
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onanimationend",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                disclosure.on_motion_end();
            })
            .erase(),
        ),
        None,
        false,
    ));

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
