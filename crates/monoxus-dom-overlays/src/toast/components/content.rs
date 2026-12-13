use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    browser::{ResizeObserverBox, WatcherGuard, start_resize_monitor},
    compose::{collect_user_attrs, merge_props, push_attr_opt},
};
use crate::toast::attrs::ToastContentAttrs;
use crate::toast::components::root::ToastRootContext;

static NEXT_TOAST_CONTENT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Props, Clone, PartialEq)]
pub struct ToastContentProps {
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

/// Content container inside [`crate::toast::ToastRoot`] publishing presence-only
/// `data-expanded` / `data-behind` attributes and owning the `ResizeObserver`
/// height recalculation monitor.
#[component]
pub fn ToastContent(props: ToastContentProps) -> Element {
    let root_ctx = try_use_context::<ToastRootContext>();
    let seq = use_hook(|| NEXT_TOAST_CONTENT_ID.fetch_add(1, Ordering::Relaxed));
    let content_id = props
        .id
        .clone()
        .unwrap_or_else(|| format!("monoxus-toast-content-{seq}"));

    let expanded = root_ctx.map(|ctx| *ctx.expanded.read()).unwrap_or(false);
    let behind = root_ctx
        .and_then(|ctx| *ctx.visible_index.read())
        .is_some_and(|idx| idx > 0);
    let attrs = ToastContentAttrs::new(expanded, behind);

    let mut mount_rev = use_signal(|| 0u64);
    let resize_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    let recalc_cb = root_ctx.map(|ctx| ctx.recalculate_height);

    use_effect(use_reactive((&content_id,), {
        let resize_guard = Rc::clone(&resize_guard);
        move |(id,)| {
            let _ = mount_rev();
            if let Some(recalc) = recalc_cb {
                let next_guard =
                    start_resize_monitor(&id, ResizeObserverBox::BorderBox, move |_size| {
                        recalc.call(());
                    });
                let prev = std::mem::replace(&mut *resize_guard.borrow_mut(), next_guard);
                prev.stop();
            }
        }
    }));

    use_drop({
        let resize_guard = Rc::clone(&resize_guard);
        move || {
            let prev = std::mem::replace(&mut *resize_guard.borrow_mut(), WatcherGuard::noop());
            prev.stop();
        }
    });

    let mut base = Vec::with_capacity(4);
    base.push(Attribute::new("id", content_id, None, false));
    push_attr_opt(&mut base, "data-expanded", attrs.data_expanded);
    push_attr_opt(&mut base, "data-behind", attrs.data_behind);
    base.push(Attribute::new(
        "onmounted",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_evt: Event<PlatformEventData>| {
                let next = (*mount_rev.peek()).wrapping_add(1);
                mount_rev.set(next);
                if let Some(recalc) = recalc_cb {
                    recalc.call(());
                }
            })
            .erase(),
        ),
        None,
        false,
    ));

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
