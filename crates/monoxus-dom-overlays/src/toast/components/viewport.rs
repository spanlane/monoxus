use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;
use keyboard_types::{Key, NamedKey};

use monoxus_dom_foundation::foundation::{
    browser::{
        FocusOptions, WatcherGuard, focus_element_sync_or_defer, get_element_client_rect,
        spawn_root_task,
    },
    compose::{collect_user_attrs, merge_props, push_attr_opt},
    shared::Direction,
};
use crate::toast::attrs::ToastViewportAttrs;
use crate::toast::components::{
    ToastAction, ToastClose, ToastContent, ToastDescription, ToastPositioner, ToastTitle,
    provider::use_toast_toaster_id, root::ManagedToastRoot,
};
use crate::toast::hotkey::{
    has_prev_focus_for_toaster, is_active_element_focus_visible, restore_prev_focus_for_toaster,
};
use crate::toast::layout::{ToastComputedStyle, ToastRawOffsetEntry, ToastStackLayout};
use crate::toast::runtime::{
    ensure_toast_watcher_for, has_mounted_viewport_for_toaster, is_viewport_id_mounted,
    release_toast_watcher, toast_store_signal, try_toast_store_signal,
};
use crate::toast::types::{
    ToastActionEvent, ToastDirection, ToastId, ToastPhase, ToastPosition, ToastPriority,
    ToastTransitionStatus, ToastType, toast_dom_id,
};

static NEXT_TOAST_VIEWPORT_INSTANCE: AtomicU64 = AtomicU64::new(1);

const FOCUS_GUARD_STYLE: &str = "position: fixed; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; border: 0; outline: 0;";
const VISUALLY_HIDDEN_STYLE: &str = "position: fixed; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; border: 0;";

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
    ///   frontmost height and stacking offsets strictly for that viewport's slice.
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
    let Some(mut store_sig) = try_toast_store_signal(toaster_id.as_deref()) else {
        return;
    };
    if store_sig
        .try_peek()
        .is_ok_and(|s| s.pointer_down_in_viewport)
    {
        let seq = store_sig.peek().pointer_down_seq;
        spawn_root_task(async move {
            let _ = oxidase::frame::next_frame().await;
            if store_sig
                .try_peek()
                .is_ok_and(|s| s.pointer_down_in_viewport && s.pointer_down_seq == seq)
            {
                let _ = store_sig
                    .try_write()
                    .map(|mut s| s.end_viewport_pointer_press(seq));
            }
        });
    }
}

fn point_inside_toast_stack_bounds(
    viewport_id: &str,
    toaster_id: Option<&str>,
    x: f64,
    y: f64,
) -> Option<bool> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut found_rect = false;

    if let Some(vp_rect) = get_element_client_rect(viewport_id)
        && vp_rect.width > 0.0
        && vp_rect.height > 0.0
    {
        min_x = min_x.min(vp_rect.x);
        min_y = min_y.min(vp_rect.y);
        max_x = max_x.max(vp_rect.x + vp_rect.width);
        max_y = max_y.max(vp_rect.y + vp_rect.height);
        found_rect = true;
    }

    if let Some(store_sig) = try_toast_store_signal(toaster_id)
        && let Ok(store) = store_sig.try_peek()
    {
        for item in &store.toasts {
            let dom_id = toast_dom_id(toaster_id, item.id);
            if let Some(r) = get_element_client_rect(&dom_id)
                && r.width > 0.0
                && r.height > 0.0
            {
                min_x = min_x.min(r.x);
                min_y = min_y.min(r.y);
                max_x = max_x.max(r.x + r.width);
                max_y = max_y.max(r.y + r.height);
                found_rect = true;
            }
        }
    }

    if !found_rect {
        return None;
    }

    const MARGIN: f64 = 2.0;
    Some(
        x >= min_x - MARGIN
            && x <= max_x + MARGIN
            && y >= min_y - MARGIN
            && y <= max_y + MARGIN,
    )
}

#[derive(Props, Clone, PartialEq)]
struct ManagedViewportToastProps {
    anchored: bool,
    id: ToastId,
    toaster_id: Option<String>,
    toast_type: ToastType,
    phase: ToastPhase,
    index: usize,
    visible_limit: usize,
    expanded: bool,
    dismissible: bool,
    position: Option<ToastPosition>,
    test_id: Option<String>,
    computed_style: Option<ToastComputedStyle>,
    raw_offset: Option<ToastRawOffsetEntry>,
    content_generation: u64,
    children: Element,
}

#[component]
fn ManagedViewportToast(props: ManagedViewportToastProps) -> Element {
    let root = rsx! {
        ManagedToastRoot {
            id: props.id,
            toaster_id: props.toaster_id.clone(),
            toast_type: props.toast_type,
            phase: props.phase,
            index: props.index,
            visible_limit: props.visible_limit,
            expanded: props.expanded,
            dismissible: props.dismissible,
            position: props.position,
            test_id: props.test_id,
            computed_style: props.computed_style,
            raw_offset: props.raw_offset,
            content_generation: props.content_generation,
            {props.children}
        }
    };
    if props.anchored {
        rsx! {
            ToastPositioner {
                toast_id: props.id,
                toaster_id: props.toaster_id,
                {root}
            }
        }
    } else {
        root
    }
}

/// Landmark container (`<div role="region">` by default; `<ol>` inside opt-in
/// `monoxus::compat::toast::SonnerCompat`) mounting and structuring active notifications.
#[component]
pub fn ToastViewport(props: ToastViewportProps) -> Element {
    let sonner_compat = crate::compat::toast::is_sonner_compat_active();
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
            store.interaction_state.touch_active = false;
            store.interaction_state.pointer_active = false;
            if !crate::toast::hotkey::is_focus_within_element(&viewport_id) {
                store.interaction_state.focused = false;
            }
            store.sync_interaction_state();
        }
    });

    let doc_mouseover_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    use_drop({
        let registered_cell = registered_vp_id.clone();
        let tid_cell = registered_tid.clone();
        let initial_vp = viewport_id.clone();
        let doc_mouseover_guard = Rc::clone(&doc_mouseover_guard);
        move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let prev = std::mem::replace(
                    &mut *doc_mouseover_guard.borrow_mut(),
                    WatcherGuard::noop(),
                );
                prev.stop();

                let vp_id = registered_cell.borrow_mut().take().unwrap_or(initial_vp);
                release_toast_watcher(&vp_id);
                if dioxus::core::Runtime::try_current().is_some() {
                    let tid = tid_cell.borrow().clone();
                    let has_peer_viewport = has_mounted_viewport_for_toaster(tid.as_deref());
                    let focus_was_inside = crate::toast::hotkey::is_focus_within_element(&vp_id);
                    if let Some(mut store_sig) = try_toast_store_signal(tid.as_deref()) {
                        let prev_focus_id = if !has_peer_viewport {
                            let mut store = store_sig.write();
                            store.interaction_state.hovered = false;
                            store.interaction_state.focused = false;
                            store.interaction_state.swiping = false;
                            store.interaction_state.touch_active = false;
                            store.interaction_state.pointer_active = false;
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
                            let focus_opts = FocusOptions::with_focus_visible(false, Some(false));
                            if let Some(prev) = prev_focus_id.as_deref()
                                && let Some(el) = doc.element_by_id(prev)
                            {
                                let _ = el.focus_sync_with_options(focus_opts);
                            } else {
                                let _ = doc.blur_active();
                            }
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

    let context_dir = monoxus_dom_foundation::foundation::shared::use_direction_context(props.dir);
    let store_sig = toast_store_signal(resolved_toaster_id.as_deref());
    let store = store_sig.read();
    let is_expanded = store.expanded;
    let is_focused = store.interaction_state.focused;
    let has_active_toasts = store.has_active_toasts();
    let has_dismissing_toasts = store.has_dismissing_toasts();
    let has_prev_focus = has_prev_focus_for_toaster(resolved_toaster_id.as_deref());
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
    let front_toast_height = visible_items
        .first()
        .and_then(|(item, _)| {
            let h = if item.height > 0.0 {
                item.height
            } else {
                store.toast_height(item.id).unwrap_or(0.0)
            };
            (h.is_finite() && h > 0.0).then_some(h)
        });

    let high_priority_toasts: Vec<(ToastId, String, Option<String>)> = if !is_focused {
        visible_items
            .iter()
            .filter(|(item, _)| item.priority == ToastPriority::High)
            .map(|(item, _)| (item.id, item.title.clone(), item.description.clone()))
            .collect()
    } else {
        Vec::new()
    };

    let first_focusable_toast_dom_id: Option<String> = visible_items
        .iter()
        .find(|(item, _)| {
            item.phase == ToastPhase::Active
                && item.transition_status != ToastTransitionStatus::Ending
                && !item.limited
        })
        .map(|(item, _)| toast_dom_id(resolved_toaster_id.as_deref(), item.id));

    let computed_styles = ToastStackLayout::compute(&heights, store.config.gap, is_expanded);
    let raw_offset_inputs: Vec<(f64, bool)> = visible_items
        .iter()
        .map(|(item, _)| {
            let is_ending = item.phase != ToastPhase::Active
                || item.transition_status == ToastTransitionStatus::Ending;
            let h = if item.height > 0.0 {
                item.height
            } else {
                store.toast_height(item.id).unwrap_or(0.0)
            };
            (h, is_ending)
        })
        .collect();
    let raw_offsets: Vec<ToastRawOffsetEntry> =
        ToastStackLayout::compute_raw_offsets(&raw_offset_inputs);

    // Flush deferred mouseleave once dismissing toasts finish exiting.
    use_effect(use_reactive(
        (&has_dismissing_toasts, &resolved_toaster_id),
        move |(dismissing, tid)| {
            if !dismissing
                && let Some(mut sig) = try_toast_store_signal(tid.as_deref())
            {
                let _ = sig.try_write().map(|mut s| s.flush_deferred_hover_leave());
            }
        },
    ));

    // Document pointer-move outside fallback when a hovered toast unmounts under the cursor
    // without dispatching a synthetic `mouseleave` from the viewport.
    use_effect(use_reactive(
        (&is_expanded, &viewport_id, &resolved_toaster_id),
        {
            let guard_cell = Rc::clone(&doc_mouseover_guard);
            move |(expanded, vp_id, tid)| {
                let prev =
                    std::mem::replace(&mut *guard_cell.borrow_mut(), WatcherGuard::noop());
                prev.stop();
                if !expanded {
                    return;
                }
                let runtime = dioxus::core::Runtime::try_current();
                let next_guard = oxidase::dom::observer::observe_pointer_move(move |x, y| {
                    let run = || {
                        let Some(mut sig) = try_toast_store_signal(tid.as_deref()) else {
                            return;
                        };
                        let should_check = sig.try_peek().is_ok_and(|s| {
                            s.interaction_state.hovered
                                && !s.interaction_state.swiping
                                && !s.interaction_state.touch_active
                                && !s.interaction_state.pointer_active
                        });
                        if !should_check {
                            return;
                        }
                        if point_inside_toast_stack_bounds(&vp_id, tid.as_deref(), x, y)
                            == Some(false)
                        {
                            let _ = sig.try_write().map(|mut s| s.handle_viewport_mouse_leave());
                        }
                    };
                    if let Some(ref rt) = runtime {
                        rt.in_scope(dioxus::core::ScopeId::ROOT, run);
                    } else {
                        run();
                    }
                })
                .unwrap_or_else(|_| WatcherGuard::noop());
                *guard_cell.borrow_mut() = next_guard;
            }
        },
    ));

    let content = if let Some(children) = props.children {
        children
    } else {
        rsx! {
            for (idx, (item, _visible)) in visible_items.into_iter().enumerate() {
                ManagedViewportToast {
                    key: "{item.id.0}",
                    anchored: item
                        .meta
                        .positioner_props
                        .as_ref()
                        .and_then(|p| p.anchor.as_deref())
                        .is_some_and(|a| !a.is_empty()),
                    id: item.id,
                    toaster_id: resolved_toaster_id.clone(),
                    toast_type: item.toast_type,
                    phase: item.phase,
                    index: idx,
                    visible_limit: store.config.visible_toasts,
                    expanded: is_expanded,
                    dismissible: item.meta.dismissible != Some(false)
                        && item.toast_type != ToastType::Loading,
                    position: item.meta.position.unwrap_or(effective_position),
                    test_id: item.meta.test_id.clone(),
                    computed_style: computed_styles.get(idx).copied(),
                    raw_offset: raw_offsets.get(idx).copied(),
                    content_generation: item.content_generation,
                    if let Some(ref custom_render) = item.meta.custom_renderer {
                        {custom_render(item.id)}
                    } else if sonner_compat {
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
                                auto_dismiss: true,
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
                                auto_dismiss: true,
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
                                    && item.toast_type != ToastType::Loading,
                            )
                        {
                            ToastClose {
                                toast_id: Some(item.id),
                                toaster_id: resolved_toaster_id.clone(),
                                aria_label: Some(store.config.close_button_aria_label.clone()),
                            }
                        }
                    } else {
                        ToastContent {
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
                                    auto_dismiss: true,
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
                                    auto_dismiss: true,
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
                                        && item.toast_type != ToastType::Loading,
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
        }
    };

    let vp_id_for_focusout = viewport_id.clone();
    let vp_id_for_keydown = viewport_id.clone();
    let tid_for_enter = resolved_toaster_id.clone();
    let tid_for_move = resolved_toaster_id.clone();
    let tid_for_leave = resolved_toaster_id.clone();
    let tid_for_down = resolved_toaster_id.clone();
    let tid_for_up = resolved_toaster_id.clone();
    let tid_for_cancel = resolved_toaster_id.clone();
    let tid_for_focusin = resolved_toaster_id.clone();
    let tid_for_focusout = resolved_toaster_id.clone();
    let tid_for_keydown = resolved_toaster_id.clone();

    let mut base = Vec::with_capacity(24);
    base.push(Attribute::new("id", viewport_id.clone(), None, false));
    push_attr_opt(&mut base, "data-toaster-id", resolved_toaster_id.clone());

    if sonner_compat {
        let compat_attrs = crate::compat::toast::sonner_viewport_attrs(
            &store.config,
            is_expanded,
            dir,
            effective_position,
            front_toast_height,
        );
        base.extend(compat_attrs.to_attributes());
    } else {
        let attrs = ToastViewportAttrs::with_position_and_front_height(
            &store.config,
            is_expanded,
            dir,
            effective_position,
            front_toast_height,
        );
        let base_style = (!attrs.style.is_empty()).then_some(attrs.style);
        base.push(Attribute::new("role", attrs.role, None, false));
        base.push(Attribute::new("tabindex", attrs.tabindex, None, false));
        base.push(Attribute::new("aria-live", attrs.aria_live, None, false));
        base.push(Attribute::new("aria-atomic", attrs.aria_atomic, None, false));
        base.push(Attribute::new(
            "aria-relevant",
            attrs.aria_relevant,
            None,
            false,
        ));
        base.push(Attribute::new("aria-label", attrs.aria_label, None, false));
        base.push(Attribute::new("dir", attrs.dir, None, false));
        push_attr_opt(&mut base, "data-expanded", attrs.data_expanded);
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
    }

    drop(store);

    base.push(Attribute::new(
        "onmouseenter",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                if let Some(mut sig) = try_toast_store_signal(tid_for_enter.as_deref())
                    && sig.try_peek().is_ok_and(|s| s.has_active_toasts())
                {
                    let _ = sig.try_write().map(|mut s| s.set_hovered(true));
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
                if let Some(mut sig) = try_toast_store_signal(tid_for_move.as_deref())
                    && sig
                        .try_peek()
                        .is_ok_and(|s| s.has_active_toasts() && !s.interaction_state.hovered)
                {
                    let _ = sig.try_write().map(|mut s| s.set_hovered(true));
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
                if let Some(mut sig) = try_toast_store_signal(tid_for_leave.as_deref()) {
                    let _ = sig.try_write().map(|mut s| s.handle_viewport_mouse_leave());
                    if sig.try_peek().is_ok_and(|s| {
                        !s.interaction_state.swiping && !s.interaction_state.pointer_active
                    }) {
                        schedule_viewport_pointer_press_release(tid_for_leave.clone());
                    }
                }
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerdown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr = evt.map(|d| PointerData::from(d));
                if ptr.pointer_type() == "touch"
                    && let Some(mut sig) = try_toast_store_signal(tid_for_down.as_deref())
                {
                    let _ = sig.try_write().map(|mut s| s.set_touch_active(true));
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
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr = evt.map(|d| PointerData::from(d));
                if ptr.pointer_type() == "touch"
                    && let Some(mut sig) = try_toast_store_signal(tid_for_up.as_deref())
                {
                    let _ = sig.try_write().map(|mut s| s.set_touch_active(false));
                }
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
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr = evt.map(|d| PointerData::from(d));
                if ptr.pointer_type() == "touch"
                    && let Some(mut sig) = try_toast_store_signal(tid_for_cancel.as_deref())
                {
                    let _ = sig.try_write().map(|mut s| s.set_touch_active(false));
                }
                schedule_viewport_pointer_press_release(tid_for_cancel.clone());
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onkeydown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let kb = evt.map(|d| KeyboardData::from(d));
                if kb.key() == Key::Named(NamedKey::Tab) && kb.modifiers().shift() {
                    let is_vp_active = oxidase::dom::Document::current()
                        .is_some_and(|doc| doc.is_element_active(&vp_id_for_keydown));
                    if is_vp_active && restore_prev_focus_for_toaster(tid_for_keydown.as_deref()) {
                        kb.prevent_default();
                    }
                }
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
                if let Some(mut sig) = try_toast_store_signal(tid_for_focusin.as_deref())
                    && sig.try_peek().is_ok_and(|s| {
                        s.has_active_toasts()
                            && !s.pointer_down_in_viewport
                            && is_active_element_focus_visible()
                    })
                {
                    let _ = sig.try_write().map(|mut s| s.set_focused(true));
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
                spawn_root_task(async move {
                    let _ = futures_util::future::select(
                        Box::pin(oxidase::frame::next_frame()),
                        Box::pin(monoxus_core::toast::clock_delay(
                            monoxus_dom_foundation::foundation::host::dom_host(),
                            std::time::Duration::from_millis(10),
                        )),
                    )
                    .await;
                    if !crate::toast::hotkey::is_focus_within_any_viewport_for_toaster(
                        tid_check.as_deref(),
                        &vp_check,
                    ) && let Some(mut sig) = try_toast_store_signal(tid_check.as_deref())
                    {
                        let _ = sig.try_write().map(|mut s| s.set_focused(false));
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

    let show_focus_guards = has_active_toasts && has_prev_focus;
    let tid_outer_guard = resolved_toaster_id.clone();
    let tid_inner_start_guard = resolved_toaster_id.clone();
    let tid_inner_end_guard = resolved_toaster_id.clone();
    let first_toast_for_guard = first_focusable_toast_dom_id;

    let viewport_el = if let Some(child) = props.child {
        child.call(merged)
    } else if sonner_compat {
        rsx! {
            ol {
                ..merged,
                if show_focus_guards {
                    span {
                        tabindex: "0",
                        role: "button",
                        "aria-hidden": "true",
                        "data-focus-guard": "",
                        style: FOCUS_GUARD_STYLE,
                        onfocus: move |_| {
                            if let Some(ref target_id) = first_toast_for_guard {
                                focus_element_sync_or_defer(
                                    target_id,
                                    FocusOptions::with_focus_visible(true, Some(true)),
                                );
                            } else {
                                let _ = restore_prev_focus_for_toaster(tid_inner_start_guard.as_deref());
                            }
                        },
                    }
                }
                {content}
                if show_focus_guards {
                    span {
                        tabindex: "0",
                        role: "button",
                        "aria-hidden": "true",
                        "data-focus-guard": "",
                        style: FOCUS_GUARD_STYLE,
                        onfocus: move |_| {
                            let _ = restore_prev_focus_for_toaster(tid_inner_end_guard.as_deref());
                        },
                    }
                }
            }
        }
    } else {
        rsx! {
            div {
                ..merged,
                if show_focus_guards {
                    span {
                        tabindex: "0",
                        role: "button",
                        "aria-hidden": "true",
                        "data-focus-guard": "",
                        style: FOCUS_GUARD_STYLE,
                        onfocus: move |_| {
                            if let Some(ref target_id) = first_toast_for_guard {
                                focus_element_sync_or_defer(
                                    target_id,
                                    FocusOptions::with_focus_visible(true, Some(true)),
                                );
                            } else {
                                let _ = restore_prev_focus_for_toaster(tid_inner_start_guard.as_deref());
                            }
                        },
                    }
                }
                {content}
                if show_focus_guards {
                    span {
                        tabindex: "0",
                        role: "button",
                        "aria-hidden": "true",
                        "data-focus-guard": "",
                        style: FOCUS_GUARD_STYLE,
                        onfocus: move |_| {
                            let _ = restore_prev_focus_for_toaster(tid_inner_end_guard.as_deref());
                        },
                    }
                }
            }
        }
    };

    rsx! {
        if show_focus_guards {
            span {
                tabindex: "0",
                role: "button",
                "aria-hidden": "true",
                "data-focus-guard": "",
                style: FOCUS_GUARD_STYLE,
                onfocus: move |_| {
                    let _ = restore_prev_focus_for_toaster(tid_outer_guard.as_deref());
                },
            }
        }
        {viewport_el}
        if !high_priority_toasts.is_empty() {
            div {
                style: VISUALLY_HIDDEN_STYLE,
                "data-toast-high-priority-mirror": "",
                for (tid, title, desc) in high_priority_toasts {
                    div {
                        key: "alert-mirror-{tid.0}",
                        role: "alert",
                        "aria-atomic": "true",
                        if !title.is_empty() {
                            div { "{title}" }
                        }
                        if let Some(ref d) = desc {
                            if !d.is_empty() {
                                div { "{d}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
