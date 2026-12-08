use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use crate::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt},
    shared::Direction,
};
use crate::toast::attrs::ToastViewportAttrs;
use crate::toast::components::{
    ToastAction, ToastClose, ToastDescription, ToastTitle, provider::use_toast_toaster_id,
    root::ManagedToastRoot,
};
use crate::toast::layout::ToastStackLayout;
use crate::toast::runtime::{
    ensure_toast_watcher_for, has_mounted_viewport_for_toaster, is_viewport_id_mounted,
    release_toast_watcher, toast_store_signal,
};
use crate::toast::types::{ToastActionEvent, ToastDirection, ToastPosition};

static NEXT_TOAST_VIEWPORT_INSTANCE: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy)]
pub(crate) struct ToastViewportContext {
    pub toaster_id: Signal<Option<String>>,
    pub viewport_id: Signal<String>,
}

#[derive(Props, Clone, PartialEq)]
pub struct ToastViewportProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub id: Option<String>,
    /// Optional toaster isolation identifier (`None` inherits from enclosing `ToastProvider`,
    /// or falls back to the default global `TOAST_STORE`).
    #[props(default, into)]
    pub toaster_id: Option<String>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default, into)]
    pub style: Option<String>,
    /// Optional viewport corner filter.
    ///
    /// - `None` (default): renders all toasts in the bound store (single-viewport behavior).
    /// - `Some(pos)`: renders only toasts whose effective position matches `pos`, computing
    ///   `--front-toast-height` and `ToastStackLayout` strictly for that viewport's slice.
    #[props(default)]
    pub position: Option<ToastPosition>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

fn schedule_viewport_pointer_press_release(toaster_id: Option<String>) {
    let mut store_sig = toast_store_signal(toaster_id.as_deref());
    if store_sig.peek().pointer_down_in_viewport {
        let seq = store_sig.peek().pointer_down_seq;
        crate::foundation::browser::spawn_root_task(async move {
            let _ = oxidase::frame::next_frame().await;
            if store_sig.peek().pointer_down_in_viewport && store_sig.peek().pointer_down_seq == seq
            {
                store_sig.write().end_viewport_pointer_press(seq);
            }
        });
    }
}

/// Landmark container (<ol role="region">) mounting and structuring active notifications.
#[component]
pub fn ToastViewport(props: ToastViewportProps) -> Element {
    let resolved_toaster_id = use_toast_toaster_id(props.toaster_id.as_deref());
    let instance_seq = use_hook(|| NEXT_TOAST_VIEWPORT_INSTANCE.fetch_add(1, Ordering::Relaxed));
    let registered_vp_id = use_hook(|| Rc::new(RefCell::new(None::<String>)));
    let registered_tid = use_hook(|| Rc::new(RefCell::new(resolved_toaster_id.clone())));
    *registered_tid.borrow_mut() = resolved_toaster_id.clone();
    let registered_key =
        use_hook(|| Rc::new(RefCell::new(None::<(Option<String>, Option<ToastPosition>)>)));

    let viewport_id = if let Some(explicit_id) = props.id.clone() {
        explicit_id
    } else {
        let current_key = (resolved_toaster_id.clone(), props.position);
        let reuse = registered_key
            .borrow()
            .as_ref()
            .is_some_and(|k| k == &current_key)
            && registered_vp_id.borrow().is_some();
        if reuse {
            registered_vp_id.borrow().clone().unwrap_or_default()
        } else {
            let base = match (resolved_toaster_id.as_deref(), props.position) {
                (None, None) => "monoxus-toast-viewport".to_string(),
                (None, Some(pos)) => format!("monoxus-toast-viewport-{}", pos.as_str()),
                (Some(tid), None) => format!("monoxus-toast-viewport-{tid}"),
                (Some(tid), Some(pos)) => format!("monoxus-toast-viewport-{tid}-{}", pos.as_str()),
            };
            let candidate = if is_viewport_id_mounted(&base)
                && registered_vp_id.borrow().as_deref() != Some(base.as_str())
            {
                format!("{base}-{instance_seq}")
            } else {
                base
            };
            *registered_key.borrow_mut() = Some(current_key);
            candidate
        }
    };

    let mut toaster_id_sig = use_signal(|| resolved_toaster_id.clone());
    if *toaster_id_sig.peek() != resolved_toaster_id {
        toaster_id_sig.set(resolved_toaster_id.clone());
    }
    let mut viewport_id_sig = use_signal(|| viewport_id.clone());
    if *viewport_id_sig.peek() != viewport_id {
        viewport_id_sig.set(viewport_id.clone());
    }
    use_context_provider(|| ToastViewportContext {
        toaster_id: toaster_id_sig,
        viewport_id: viewport_id_sig,
    });

    use_hook(|| {
        if !has_mounted_viewport_for_toaster(resolved_toaster_id.as_deref()) {
            let mut store_sig = toast_store_signal(resolved_toaster_id.as_deref());
            let mut store = store_sig.write();
            store.interaction_state.hovered = false;
            store.interaction_state.swiping = false;
            if !crate::toast::hotkey::is_focus_within_element(&viewport_id) {
                store.interaction_state.focused = false;
            }
            store.sync_interaction_state();
        }
    });

    use_drop({
        let registered_cell = registered_vp_id.clone();
        let tid_cell = registered_tid.clone();
        let initial_vp = viewport_id.clone();
        move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let vp_id = registered_cell.borrow_mut().take().unwrap_or(initial_vp);
                release_toast_watcher(&vp_id);
                if dioxus::core::Runtime::try_current().is_some() {
                    let tid = tid_cell.borrow().clone();
                    let has_peer_viewport = has_mounted_viewport_for_toaster(tid.as_deref());
                    let focus_was_inside = crate::toast::hotkey::is_focus_within_element(&vp_id);
                    let mut store_sig = toast_store_signal(tid.as_deref());
                    let prev_focus_id = if !has_peer_viewport {
                        let mut store = store_sig.write();
                        store.interaction_state.hovered = false;
                        store.interaction_state.focused = false;
                        store.interaction_state.swiping = false;
                        store.clear_viewport_pointer_press();
                        store.sync_interaction_state();
                        if focus_was_inside {
                            store.last_focused_element_id.take()
                        } else {
                            None
                        }
                    } else if focus_was_inside {
                        let mut store = store_sig.write();
                        store.interaction_state.focused = false;
                        store.sync_interaction_state();
                        store.last_focused_element_id.take()
                    } else {
                        None
                    };
                    if focus_was_inside && let Some(doc) = oxidase::dom::Document::current() {
                        let focus_opts =
                            crate::foundation::browser::FocusOptions::with_focus_visible(
                                false,
                                Some(false),
                            );
                        if let Some(prev) = prev_focus_id.as_deref()
                            && let Some(el) = doc.element_by_id(prev)
                        {
                            let _ = el.focus_sync_with_options(focus_opts);
                        } else {
                            let _ = doc.blur_active();
                        }
                    }
                }
            }));
        }
    });

    ensure_toast_watcher_for(&viewport_id, resolved_toaster_id.as_deref(), props.position);
    let previous_vp_id = {
        let mut cell = registered_vp_id.borrow_mut();
        if cell.as_deref() != Some(viewport_id.as_str()) {
            cell.replace(viewport_id.clone())
        } else {
            None
        }
    };
    if let Some(old_id) = previous_vp_id {
        release_toast_watcher(&old_id);
    }

    let context_dir = crate::foundation::shared::use_direction_context(props.dir);
    let store_sig = toast_store_signal(resolved_toaster_id.as_deref());
    let store = store_sig.read();
    let is_expanded = store.expanded;
    let dir = if props.dir.is_some() {
        context_dir.as_str()
    } else {
        match store.config.dir {
            ToastDirection::Auto => context_dir.as_str(),
            ToastDirection::Ltr => "ltr",
            ToastDirection::Rtl => "rtl",
        }
    };
    let effective_position = props.position.unwrap_or(store.config.position);

    let visible_items = match props.position {
        Some(pos) => store.visible_items_for_position(pos),
        None => store.visible_items(),
    };
    let heights: Vec<f64> = visible_items
        .iter()
        .map(|(item, _)| store.toast_height(item.id).unwrap_or(0.0))
        .collect();
    let front_toast_height = heights.first().copied().filter(|&h| h > 0.0);

    let attrs = ToastViewportAttrs::with_position_and_front_height(
        &store.config,
        is_expanded,
        dir,
        effective_position,
        front_toast_height,
    );

    let computed_styles = ToastStackLayout::compute(&heights, store.config.gap, is_expanded);

    let content = if let Some(children) = props.children {
        children
    } else {
        rsx! {
            for (idx, (item, _visible)) in visible_items.into_iter().enumerate() {
                ManagedToastRoot {
                    key: "{item.id.0}",
                    id: item.id,
                    toaster_id: resolved_toaster_id.clone(),
                    toast_type: item.toast_type,
                    phase: item.phase,
                    index: idx,
                    visible_limit: store.config.visible_toasts,
                    expanded: is_expanded,
                    dismissible: item.meta.dismissible != Some(false)
                        && item.toast_type != crate::toast::types::ToastType::Loading,
                    position: item.meta.position.unwrap_or(effective_position),
                    test_id: item.meta.test_id.clone(),
                    computed_style: computed_styles.get(idx).copied(),
                    content_generation: item.content_generation,
                    if let Some(ref custom_render) = item.meta.custom_renderer {
                        {custom_render(item.id)}
                    } else {
                        ToastTitle {
                            "{item.title}"
                        }
                        if let Some(ref desc) = item.description {
                            ToastDescription {
                                "{desc}"
                            }
                        }
                        if let Some(ref action) = item.meta.action {
                            ToastAction {
                                alt_text: action.alt_text.clone(),
                                toast_id: Some(item.id),
                                toaster_id: resolved_toaster_id.clone(),
                                on_click: action.on_click.map(|cb| {
                                    EventHandler::new(move |evt: MouseEvent| {
                                        let action_evt = ToastActionEvent::new();
                                        cb.call(action_evt.clone());
                                        if action_evt.is_default_prevented() {
                                            evt.prevent_default();
                                        }
                                    })
                                }),
                                "{action.label}"
                            }
                        }
                        if let Some(ref cancel) = item.meta.cancel {
                            ToastAction {
                                alt_text: cancel.alt_text.clone(),
                                toast_id: Some(item.id),
                                toaster_id: resolved_toaster_id.clone(),
                                on_click: cancel.on_click.map(|cb| {
                                    EventHandler::new(move |evt: MouseEvent| {
                                        let action_evt = ToastActionEvent::new();
                                        cb.call(action_evt.clone());
                                        if action_evt.is_default_prevented() {
                                            evt.prevent_default();
                                        }
                                    })
                                }),
                                cancel: true,
                                "{cancel.label}"
                            }
                        }
                        if item.meta.dismissible != Some(false)
                            && item.meta.close_button.unwrap_or(
                                store.config.close_button
                                    && item.toast_type != crate::toast::types::ToastType::Loading,
                            )
                        {
                            ToastClose {
                                toast_id: Some(item.id),
                                toaster_id: resolved_toaster_id.clone(),
                                aria_label: Some(store.config.close_button_aria_label.clone()),
                            }
                        }
                    }
                }
            }
        }
    };

    let vp_id_for_focusout = viewport_id.clone();
    let tid_for_enter = resolved_toaster_id.clone();
    let tid_for_move = resolved_toaster_id.clone();
    let tid_for_leave = resolved_toaster_id.clone();
    let tid_for_up = resolved_toaster_id.clone();
    let tid_for_cancel = resolved_toaster_id.clone();
    let tid_for_focusin = resolved_toaster_id.clone();
    let tid_for_focusout = resolved_toaster_id.clone();
    let base_style = (!attrs.style.is_empty()).then_some(attrs.style);

    let mut base = Vec::with_capacity(20);
    base.push(Attribute::new("id", viewport_id, None, false));
    base.push(Attribute::new("role", attrs.role, None, false));
    base.push(Attribute::new("aria-label", attrs.aria_label, None, false));
    base.push(Attribute::new("tabindex", attrs.tabindex, None, false));
    base.push(Attribute::new("dir", attrs.dir, None, false));
    base.push(Attribute::new("data-sonner-toaster", "true", None, false));
    push_attr_opt(&mut base, "data-toaster-id", resolved_toaster_id);
    base.push(Attribute::new(
        "data-expanded",
        attrs.data_expanded,
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-position",
        attrs.data_position,
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-x-position",
        attrs.data_x_position,
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-y-position",
        attrs.data_y_position,
        None,
        false,
    ));
    push_attr_opt(&mut base, "style", base_style);
    base.push(Attribute::new(
        "onmouseenter",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                let mut sig = toast_store_signal(tid_for_enter.as_deref());
                if sig.peek().has_active_toasts() {
                    sig.write().set_hovered(true);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onmousemove",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                let mut sig = toast_store_signal(tid_for_move.as_deref());
                if sig.peek().has_active_toasts() && !sig.peek().interaction_state.hovered {
                    sig.write().set_hovered(true);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onmouseleave",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                let mut sig = toast_store_signal(tid_for_leave.as_deref());
                sig.write().handle_viewport_mouse_leave();
                if !sig.peek().interaction_state.swiping {
                    schedule_viewport_pointer_press_release(tid_for_leave.clone());
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerup",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                schedule_viewport_pointer_press_release(tid_for_up.clone());
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointercancel",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                schedule_viewport_pointer_press_release(tid_for_cancel.clone());
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onfocusin",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                let mut sig = toast_store_signal(tid_for_focusin.as_deref());
                if sig.peek().has_active_toasts() && !sig.peek().pointer_down_in_viewport {
                    sig.write().set_focused(true);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onfocusout",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                let vp_check = vp_id_for_focusout.clone();
                let tid_check = tid_for_focusout.clone();
                crate::foundation::browser::spawn_root_task(async move {
                    let _ = futures_util::future::select(
                        Box::pin(oxidase::frame::next_frame()),
                        Box::pin(futures_timer::Delay::new(std::time::Duration::from_millis(
                            10,
                        ))),
                    )
                    .await;
                    if !crate::toast::hotkey::is_focus_within_any_viewport_for_toaster(
                        tid_check.as_deref(),
                        &vp_check,
                    ) {
                        toast_store_signal(tid_check.as_deref())
                            .write()
                            .set_focused(false);
                    }
                });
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
        ol {
            ..merged,
            {content}
        }
    }
}
