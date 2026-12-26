use std::borrow::Cow;

use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    shared::{ScopeHandle, use_stable_id},
    state::use_controllable_signal,
};

use super::{
    relationships::AvatarRelationships,
    runtime::{
        AvatarContext, AvatarImageProbe, use_avatar_context, use_avatar_fallback_delay,
        watch_avatar_image,
    },
    types::AvatarImageLoadingStatus,
};

#[derive(Props, Clone, PartialEq)]
pub struct AvatarRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub loading_status: Option<AvatarImageLoadingStatus>,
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
pub fn AvatarRoot(props: AvatarRootProps) -> Element {
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("avatar").child(stable_id);
    let relationships = AvatarRelationships::new(&scope);

    let status_ctl = use_controllable_signal(
        props.loading_status,
        AvatarImageLoadingStatus::default(),
        None,
    );
    let image_count = use_signal(|| 0);

    let context = use_context_provider(|| AvatarContext {
        status_ctl,
        relationships,
        image_count,
    });

    let attrs = context.root_attributes();

    let base = vec![
        Attribute::new(
            "id",
            props
                .id
                .unwrap_or_else(|| context.relationships.root_id().to_string()),
            None,
            false,
        ),
        Attribute::new("data-status", attrs.data_status, None, false),
        Attribute::new("data-avatar-root", attrs.data_avatar_root, None, false),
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

pub use AvatarRoot as Avatar;

#[derive(Props, Clone, PartialEq)]
pub struct AvatarImageProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub src: Option<String>,
    #[props(default, into)]
    pub alt: Option<String>,
    #[props(default, into)]
    pub crossorigin: Option<String>,
    #[props(default, into)]
    pub referrerpolicy: Option<String>,
    #[props(default)]
    pub on_loading_status_change: Option<EventHandler<AvatarImageLoadingStatus>>,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn AvatarImage(props: AvatarImageProps) -> Element {
    let context = use_avatar_context();
    let mut probe = AvatarImageProbe::new();
    let alive = probe.alive();
    let mut watcher_slot = probe.watcher_slot();
    let src = props.src.clone();
    let options_crossorigin = props.crossorigin.clone();
    let options_referrerpolicy = props.referrerpolicy.clone();
    let mut callback_slot = use_hook(|| CopyValue::new(props.on_loading_status_change));
    callback_slot.set(props.on_loading_status_change);
    let context_for_effect = context.clone();
    let mut last_request = use_signal(|| None::<(Option<String>, Option<String>, Option<String>)>);

    use_hook({
        let context = context.clone();
        move || {
            context.register_image();
        }
    });
    use_drop({
        let cleanup_context = context.clone();
        move || {
            alive.set(false);
            cleanup_context.unregister_image();
            if let Ok(mut slot) = watcher_slot.try_write()
                && let Some(watcher) = slot.take()
            {
                watcher.stop();
            }
        }
    });

    use_effect(use_reactive(
        (&src, &options_crossorigin, &options_referrerpolicy),
        move |(src, crossorigin, referrerpolicy)| {
            let request = (src.clone(), crossorigin.clone(), referrerpolicy.clone());
            if last_request.peek().as_ref() == Some(&request) {
                return;
            }
            last_request.set(Some(request));
            let generation = probe.begin_generation();
            probe.replace_watcher(None);
            let publish_context = context_for_effect.clone();
            let probe_for_callback = probe.clone();
            let owns = probe.owns_generation(generation);

            let Some(src) = src.filter(|value| !value.is_empty()) else {
                if probe_for_callback
                    .transition(generation, AvatarImageLoadingStatus::Error)
                    .is_some()
                {
                    publish_context.publish(AvatarImageLoadingStatus::Error);
                    if let Some(handler) = callback_slot.try_read().ok().and_then(|s| *s) {
                        handler.call(AvatarImageLoadingStatus::Error);
                    }
                }
                return;
            };

            let watched_context = publish_context.clone();
            let watched_probe = probe_for_callback.clone();
            let watcher = match watch_avatar_image(
                &src,
                oxidase::dom::observer::ImageLoadOptions {
                    crossorigin,
                    referrerpolicy,
                },
                generation,
                probe.alive(),
                owns,
                move |generation, status| {
                    if watched_probe.transition(generation, status).is_some() {
                        watched_context.publish(status);
                        if let Some(handler) = callback_slot.try_read().ok().and_then(|s| *s) {
                            handler.call(status);
                        }
                    }
                },
            ) {
                Ok(watcher) => Some(watcher),
                Err(error) => {
                    #[cfg(debug_assertions)]
                    eprintln!("monoxus::AvatarImage: unable to watch {src:?}: {error}");
                    if probe_for_callback
                        .transition(generation, AvatarImageLoadingStatus::Error)
                        .is_some()
                    {
                        publish_context.publish(AvatarImageLoadingStatus::Error);
                        if let Some(handler) = callback_slot.try_read().ok().and_then(|s| *s) {
                            handler.call(AvatarImageLoadingStatus::Error);
                        }
                    }
                    None
                }
            };
            probe.replace_watcher(watcher);
        },
    ));

    let attrs = context.image_attributes_with_keep_mounted(props.keep_mounted);
    if !props.keep_mounted {
        if !attrs.data_status.eq("loaded") {
            return rsx! {};
        }
        if props.src.as_deref().is_none_or(str::is_empty) {
            return rsx! {};
        }
    }

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new(
        "id",
        props
            .id
            .unwrap_or_else(|| context.relationships.image_id().to_string()),
        None,
        false,
    ));
    push_attr_opt(&mut base, "src", props.src.filter(|value| !value.is_empty()));
    push_attr_opt(&mut base, "alt", props.alt);
    push_attr_opt(&mut base, "crossorigin", props.crossorigin);
    push_attr_opt(&mut base, "referrerpolicy", props.referrerpolicy);
    base.push(Attribute::new(
        "data-status",
        attrs.data_status,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-loading", attrs.data_loading);
    push_attr_opt(&mut base, "data-error", attrs.data_error);
    push_attr_opt(&mut base, "aria-hidden", attrs.aria_hidden);
    base.push(Attribute::new(
        "data-avatar-image",
        attrs.data_avatar_image,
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
        img {
            ..merged,
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct AvatarFallbackProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub delay_ms: Option<u64>,
    #[props(default)]
    pub delay: Option<u64>,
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
pub fn AvatarFallback(props: AvatarFallbackProps) -> Element {
    let context = use_avatar_context();
    let status = context.status();
    let effective_delay = props.delay.or(props.delay_ms);

    if !use_avatar_fallback_delay(status, effective_delay) {
        return rsx! {};
    }

    let attrs = context.fallback_attributes();

    let base = vec![
        Attribute::new(
            "id",
            props
                .id
                .unwrap_or_else(|| context.relationships.fallback_id().to_string()),
            None,
            false,
        ),
        Attribute::new("data-status", attrs.data_status, None, false),
        Attribute::new(
            "data-avatar-fallback",
            attrs.data_avatar_fallback,
            None,
            false,
        ),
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

pub use AvatarFallback as Fallback;
pub use AvatarImage as Image;
