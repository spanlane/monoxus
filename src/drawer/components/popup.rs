use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use ui_sdk::{
    drawer::{
        DRAWER_CONTENT_DATA_ATTR, DrawerCloseFocusPolicy, DrawerHandleAction,
        DrawerHandleKeyIntent, DrawerOpenChangeReason, DrawerOpenFocusPolicy,
        DrawerSnapPointChangeReason, should_skip_popup_height_update,
    },
    kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource, KeyModifiers, NavKey},
};

use crate::{
    compat::drawer::{
        push_drawer_dim_var, push_drawer_progress_var, push_vaul_drawer_direction_attr,
    },
    foundation::{
        browser::{
            ResizeObserverBox, WatcherGuard, get_viewport_size, start_resize_monitor,
        },
        compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
        keyboard::is_ime_composing_key,
        overlay::{DismissEvent, OverlayBranchContext, use_register_parent_overlay_branches},
        state::{DataState, sync_signal},
    },
};

use super::super::{
    context::{
        DrawerContext, try_use_drawer_portal_context, try_use_drawer_viewport_context,
    },
    gesture::is_composite_key,
    runtime::SwipeReleaseGuardState,
};

fn record_popup_height(
    ctx: DrawerContext,
    measured_height: f64,
    measured_width: f64,
) {
    let rt = ctx.runtime.peek().clone();
    if measured_height.is_finite() && measured_height > 0.0 {
        let prev_height = ctx.popup_height.try_peek().map(|v| *v).unwrap_or(0.0);
        let has_nested = ctx.has_nested_drawer.try_peek().map(|v| *v).unwrap_or(false);
        let frontmost = ctx.frontmost_height.try_peek().map(|v| *v).unwrap_or(0.0);
        if !should_skip_popup_height_update(has_nested, frontmost, prev_height, measured_height) {
            let mut ph_sig = ctx.popup_height;
            sync_signal(&mut ph_sig, measured_height);
        }
    }
    let axis_extent = if rt.direction().is_vertical() {
        measured_height
    } else {
        measured_width
    };
    if axis_extent.is_finite() && axis_extent > 0.0 {
        let has_nested = ctx.has_nested_drawer.try_peek().map(|v| *v).unwrap_or(false);
        if !has_nested || rt.measured_extent_px().is_none() {
            rt.set_measured_extent_px(axis_extent);
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerPopupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    /// Optional focus target override on open (defaults to root `initial_focus`, which defaults to `Popup`).
    #[props(default)]
    pub initial_focus: Option<DrawerOpenFocusPolicy>,
    /// Optional focus return override on close (defaults to root `final_focus`, which defaults to `Trigger`).
    #[props(default)]
    pub final_focus: Option<DrawerCloseFocusPolicy>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Dialog popup container (`<div role="dialog" tabindex="-1">`) inside [`crate::drawer::DrawerViewport`].
///
/// Owns focus scoping (`FocusScope`), modal layer integration (`ModalLayer`), outside/Escape
/// dismissal (`DismissLayer`), `ResizeObserver` `offsetHeight` measurement with height-stretch
/// loop guard, `COMPOSITE_KEYS` bubble stop, and all Base UI `--drawer-*` / `--nested-drawers` vars.
#[component]
pub fn DrawerPopup(props: DrawerPopupProps) -> Element {
    let DrawerPopupProps {
        id,
        class,
        style,
        aria_labelledby,
        aria_describedby,
        force_mount,
        keep_mounted,
        initial_focus,
        final_focus,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<DrawerContext>();
    let portal_ctx = try_use_drawer_portal_context();
    let _viewport_ctx = try_use_drawer_viewport_context();
    let effective_keep =
        keep_mounted || portal_ctx.is_some_and(|p| *p.keep_mounted.read());

    let runtime = ctx.runtime.read().clone();
    runtime.set_popup_keep_mounted(effective_keep);
    runtime.set_open_focus_override(initial_focus);
    runtime.set_close_focus_override(final_focus);

    let should_render = force_mount || effective_keep || runtime.should_render_popup();
    let popup_base = runtime.popup();
    let popup_id = id.unwrap_or_else(|| popup_base.id().to_string());
    let viewport_id = runtime.viewport_element_id();
    let backdrop_id = runtime.backdrop_element_id_reactive();
    let portal_id = runtime.relationships().scope().qualify("portal");

    let latest_pid = use_hook(|| Rc::new(RefCell::new(popup_id.clone())));
    {
        let mut prev = latest_pid.borrow_mut();
        if *prev != popup_id {
            runtime.unregister_popup_id(&prev);
            *prev = popup_id.clone();
        }
    }

    if should_render {
        runtime.register_popup_id(&popup_id);
    } else {
        runtime.unregister_popup_id(&popup_id);
    }

    let is_open = (ctx.open)();
    let parent_branch = use_hook(try_consume_context::<OverlayBranchContext>);
    use_register_parent_overlay_branches(
        parent_branch.clone(),
        is_open,
        vec![popup_id.clone(), viewport_id, backdrop_id, portal_id],
    );

    let resize_guard = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    // Measure `offsetHeight` via ResizeObserver with nested height-stretch loop guard.
    {
        let resize_guard_eff = Rc::clone(&resize_guard);
        use_effect(use_reactive(
            (&should_render, &popup_id),
            move |(rendered, pid)| {
                let prev = std::mem::replace(
                    &mut *resize_guard_eff.borrow_mut(),
                    WatcherGuard::noop(),
                );
                prev.stop();
                if !rendered || pid.is_empty() {
                    let mut ph_sig = ctx.popup_height;
                    sync_signal(&mut ph_sig, 0.0);
                    return;
                }
                if let Some(doc) = oxidase::dom::Document::current()
                    && let Some(el) = doc.element_by_id(&pid)
                    && let Some(rect) = el.offset_rect()
                {
                    record_popup_height(ctx, rect.height, rect.width);
                }
                ctx.runtime.peek().trigger_swipe_open_reapply();
                let pid_cb = pid.clone();
                let next_guard =
                    start_resize_monitor(&pid, ResizeObserverBox::BorderBox, move |size| {
                        let (h, w) = oxidase::dom::Document::current()
                            .and_then(|doc| doc.element_by_id(&pid_cb))
                            .and_then(|el| el.offset_rect())
                            .map(|r| (r.height, r.width))
                            .unwrap_or((size.height, size.width));
                        record_popup_height(ctx, h, w);
                    });
                *resize_guard_eff.borrow_mut() = next_guard;
            },
        ));
    }

    let dismiss_details_handler = use_hook(move || {
        let open_for_dismiss = ctx.open;
        let open_ctl_for_dismiss = ctx.open_ctl;
        let runtime_sig = ctx.runtime;
        EventHandler::new(
            move |(evt, change_evt): (DismissEvent, ChangeEvent<bool>)| {
                let is_currently_open = open_for_dismiss.try_peek().map(|o| *o).unwrap_or(false);
                if !is_currently_open {
                    return;
                }
                let rt_close = runtime_sig.peek().clone();
                // W2-GAP-1: Inline-disarm `AwaitingFreshPress -> Idle` on `PointerDownOutside`
                // BEFORE checking `can_dismiss_with(reason)`. Any `PointerDownOutside` arriving
                // here is already a fresh outside press (oxidase's dismiss watcher swallows
                // opening-press trailing physical clicks), so disarming inline eliminates
                // Blitz Native `HashMap` capture-observer order non-determinism.
                if matches!(evt, DismissEvent::PointerDownOutside)
                    && rt_close.swipe_release_guard_state()
                        == SwipeReleaseGuardState::AwaitingFreshPress
                {
                    rt_close.disarm_swipe_release_guard();
                }
                let reason = match evt {
                    DismissEvent::Escape => DrawerOpenChangeReason::EscapeKey,
                    DismissEvent::FocusOutside => DrawerOpenChangeReason::FocusOut,
                    _ => DrawerOpenChangeReason::OutsidePress,
                };
                if !rt_close.can_dismiss_with(reason) {
                    return;
                }
                let was_pointer = matches!(evt, DismissEvent::PointerDownOutside);
                if was_pointer {
                    rt_close.mark_pointer_dismiss();
                } else {
                    rt_close.clear_pointer_dismiss();
                }
                let outcome = open_ctl_for_dismiss.set_with_event(false, &change_evt);
                if outcome.is_canceled() {
                    rt_close.clear_pointer_dismiss();
                }
            },
        )
    });
    runtime.set_dismiss_details_callback(Some(dismiss_details_handler));

    let pid_for_drop = Rc::clone(&latest_pid);
    let runtime_for_drop = runtime.clone();
    let resize_for_drop = Rc::clone(&resize_guard);
    use_drop(move || {
        let prev_resize = std::mem::replace(
            &mut *resize_for_drop.borrow_mut(),
            WatcherGuard::noop(),
        );
        prev_resize.stop();
        let current_pid = pid_for_drop.borrow().clone();
        runtime_for_drop.set_dismiss_details_callback(None);
        runtime_for_drop.unregister_popup_id(&current_pid);
        runtime_for_drop.set_popup_keep_mounted(false);
    });

    let runtime_for_branch = runtime.clone();
    let parent_for_reg = parent_branch.clone();
    let parent_for_unreg = parent_branch;
    use_context_provider(|| {
        let rt_reg = runtime_for_branch.clone();
        let rt_unreg = runtime_for_branch.clone();
        OverlayBranchContext::new(
            move |branch: String| {
                rt_reg.register_branch(branch.clone());
                if let Some(ref pb) = parent_for_reg {
                    pb.register_branch(branch);
                }
            },
            move |branch: String| {
                rt_unreg.unregister_branch(&branch);
                if let Some(ref pb) = parent_for_unreg {
                    pb.unregister_branch(branch);
                }
            },
        )
    });

    if !should_render {
        return rsx! {};
    }

    let labelledby = aria_labelledby.or_else(|| ctx.title_id.read().clone());
    let describedby = aria_describedby.or_else(|| ctx.description_id.read().clone());
    let is_ending = runtime.is_popup_ending();
    let has_nested_drawer = ctx.own_nesting.has_child_presence_reactive();
    let nested_swiping = ctx.own_nesting.is_child_swiping_reactive();
    let nested_swipe_progress = ctx.own_nesting.max_child_swipe_progress_reactive();
    let own_popup_height = *ctx.popup_height.read();
    let frontmost_height = ctx
        .own_nesting
        .max_child_frontmost_height_reactive()
        .unwrap_or(own_popup_height);

    let swipe_open = runtime.swipe_open_frame_reactive();
    let (swipe_x, swipe_y) = if let Some(frame) = swipe_open {
        (frame.movement_x, frame.movement_y)
    } else {
        runtime.swipe_movement_px()
    };
    let signed_snap_offset = runtime.signed_snap_point_offset_px();
    let frozen_drawer_height =
        (own_popup_height > 0.0 && (has_nested_drawer || is_ending)).then_some(own_popup_height);
    let frontmost_opt = (frontmost_height > 0.0).then_some(frontmost_height);
    let is_dragging = runtime.is_dragging_reactive();

    let popup = popup_base
        .with_swiping(is_dragging || swipe_open.is_some())
        .with_nested_drawer_swiping(nested_swiping)
        .with_swipe_movement(swipe_x, swipe_y)
        .with_snap_point_offset(Some(signed_snap_offset))
        .with_swipe_progress(nested_swipe_progress)
        .with_drawer_height(frozen_drawer_height)
        .with_frontmost_height(frontmost_opt);

    let aria_modal = if popup.aria_modal() { "true" } else { "false" };
    let data_state = popup.data_state().as_str();
    let is_closed_state = *popup.data_state() == DataState::Closed;
    let metrics = runtime.visual_metrics();

    let has_pointer_events = style
        .as_deref()
        .is_some_and(|s| s.contains("pointer-events:"));
    let mut style_parts: Vec<String> = Vec::with_capacity(13);
    if !is_open || is_closed_state {
        style_parts.push(String::from("pointer-events: none;"));
    } else if !has_pointer_events {
        style_parts.push(String::from("pointer-events: auto;"));
    }
    if swipe_open.is_some() {
        style_parts.push(String::from("transition: none;"));
    }
    for (var_name, var_val) in popup.inline_style_vars() {
        style_parts.push(format!("{var_name}: {var_val};"));
    }
    // Compat CSS custom properties strictly isolated in `compat::drawer`.
    push_drawer_progress_var(&mut style_parts, metrics.progress);
    push_drawer_dim_var(&mut style_parts, metrics.dim);
    let base_style = style_parts.join(" ");

    let runtime_for_mount = runtime.clone();
    let runtime_for_key = runtime.clone();
    let pid_for_mount = popup_id.clone();

    let mut base = Vec::with_capacity(30);
    base.push(Attribute::new("id", popup_id, None, false));
    base.push(Attribute::new("dir", ctx.dir.read().as_str(), None, false));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new("role", popup.role(), None, false));
    base.push(Attribute::new(
        "tabindex",
        format!("{}", popup.tabindex()),
        None,
        false,
    ));
    base.push(Attribute::new("aria-modal", aria_modal, None, false));
    push_attr_opt(&mut base, "aria-labelledby", labelledby);
    push_attr_opt(&mut base, "aria-describedby", describedby);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_attr_opt(&mut base, "data-open", popup.data_open());
    push_attr_opt(&mut base, "data-closed", popup.data_closed());
    push_attr_opt(&mut base, "data-starting-style", popup.data_starting_style());
    push_attr_opt(&mut base, "data-ending-style", popup.data_ending_style());
    base.push(Attribute::new(
        "data-swipe-direction",
        popup.data_swipe_direction(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-swipe-axis",
        popup.data_swipe_axis(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-drawer-direction",
        runtime.direction().as_str(),
        None,
        false,
    ));
    push_vaul_drawer_direction_attr(&mut base, runtime.direction());
    base.push(Attribute::new(
        "data-side",
        runtime.direction().as_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-swiping", popup.data_swiping());
    push_attr_opt(&mut base, "data-dragging", is_dragging.then_some(""));
    push_attr_opt(&mut base, "data-swipe-dismiss", popup.data_swipe_dismiss());
    push_attr_opt(&mut base, "data-snap-points", popup.data_snap_points());
    push_attr_opt(&mut base, "data-snap-point", popup.data_snap_point());
    push_attr_opt(&mut base, "data-expanded", popup.data_expanded());
    push_attr_opt(
        &mut base,
        "data-interactive",
        runtime.is_interactive().then_some(""),
    );
    push_attr_opt(&mut base, "data-nested", popup.data_nested());
    push_attr_opt(
        &mut base,
        "data-nested-drawer-open",
        popup.data_nested_drawer_open(),
    );
    push_attr_opt(
        &mut base,
        "data-nested-open",
        popup.data_nested_drawer_open(),
    );
    push_attr_opt(
        &mut base,
        "data-nested-drawer-swiping",
        popup.data_nested_drawer_swiping(),
    );
    if !force_mount && runtime.is_popup_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }

    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            let mounted = evt.data();
            runtime_for_mount.capture_popup(mounted.clone());
            if let Some(doc) = oxidase::dom::Document::current()
                && let Some(el) = doc.element_by_id(&pid_for_mount)
                && let Some(rect) = el.offset_rect()
            {
                record_popup_height(ctx, rect.height, rect.width);
            }
            runtime_for_mount.trigger_swipe_open_reapply();
            let rt = runtime_for_mount.clone();
            spawn(async move {
                if let Ok([width, height]) = get_viewport_size().await {
                    let vp_extent = if rt.direction().is_vertical() {
                        height
                    } else {
                        width
                    };
                    if vp_extent.is_finite() && vp_extent > 0.0 {
                        rt.set_measured_viewport_extent_px(vp_extent);
                    }
                }
                if let Ok(rect) = mounted.get_client_rect().await {
                    record_popup_height(ctx, rect.size.height, rect.size.width);
                    rt.trigger_swipe_open_reapply();
                }
            });
        })),
    );
    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            if is_ime_composing_key(&evt) {
                return;
            }
            if is_composite_key(&evt.key()) {
                evt.stop_propagation();
            }
            if runtime_for_key.handle_tab_keydown(&evt) {
                return;
            }
            let _ = runtime_for_key.handle_escape_keydown(&evt);
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            evt.stop_propagation();
        })),
    );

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
pub struct DrawerContentProps {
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

/// Inner body container (`<div data-drawer-content="">`) inside [`DrawerPopup`].
///
/// Marks the desktop mouse-drag exclusion boundary so text inside `DrawerContent` stays
/// selectable by mouse while `DrawerSwipeHandle` and `DrawerPopup` chrome remain draggable;
/// touch swipes remain active across `DrawerContent` with scroll-edge handoff.
#[component]
pub fn DrawerContent(props: DrawerContentProps) -> Element {
    let DrawerContentProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read();
    let content_id = id.unwrap_or_else(|| runtime.relationships().content_id().to_string());

    let mut base = Vec::with_capacity(3);
    base.push(Attribute::new("id", content_id, None, false));
    base.push(Attribute::new(DRAWER_CONTENT_DATA_ATTR, "", None, false));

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
pub struct DrawerSwipeHandleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    /// When `true`, renders a keyboard-focusable `<button>` that steps snap points on click/arrow keys.
    /// Defaults to `false`, rendering a decorative `<div aria-hidden="true">` drag pill.
    #[props(default = false)]
    pub interactive: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Visual grab bar placed inside [`DrawerPopup`] (as a sibling before [`DrawerContent`]) so
/// desktop mouse drag initiates swipe without triggering `[data-drawer-content]` exclusion.
///
/// Renders `<div aria-hidden="true">` by default, or an accessible snap-stepping `<button>`
/// when `interactive: true` (whose `onkeydown` runs before `DrawerPopup`'s bubble
/// `COMPOSITE_KEYS` stop).
#[component]
pub fn DrawerSwipeHandle(props: DrawerSwipeHandleProps) -> Element {
    let DrawerSwipeHandleProps {
        id,
        class,
        style,
        interactive,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read().clone();
    let handle = runtime.swipe_handle(interactive);
    let handle_id = id.unwrap_or_else(|| handle.id().to_string());
    let is_dragging = runtime.is_dragging_reactive();

    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new("id", handle_id, None, false));
    base.push(Attribute::new("data-drawer-swipe-handle", "", None, false));
    base.push(Attribute::new("data-drawer-handle", "", None, false));
    base.push(Attribute::new(
        "data-drawer-direction",
        runtime.direction().as_str(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-swipe-direction",
        runtime.swipe_direction().swipe_direction_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-snap-point", handle.data_snap_point());
    push_attr_opt(&mut base, "data-expanded", handle.data_expanded());
    push_attr_opt(&mut base, "data-swiping", handle.data_swiping());
    push_attr_opt(&mut base, "data-dragging", is_dragging.then_some(""));

    if interactive {
        let runtime_for_click = runtime.clone();
        let runtime_for_key = runtime;
        let snap_ctl_for_click = ctx.snap_ctl;
        let snap_ctl_for_key = ctx.snap_ctl;

        if let Some(btn_type) = handle.button_type() {
            base.push(Attribute::new("type", btn_type, None, false));
        }
        push_attr_opt(&mut base, "aria-controls", handle.aria_controls());
        push_event_handler(
            &mut base,
            "onclick",
            Some(EventHandler::new(move |evt: MouseEvent| {
                if !evt.default_action_enabled() {
                    return;
                }
                if let Some(next_point) = runtime_for_click.step_handle_action(
                    DrawerHandleAction::Cycle,
                    DrawerSnapPointChangeReason::HandlePress,
                ) {
                    let _ = snap_ctl_for_click.set_with_context(
                        Some(next_point),
                        ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse),
                    );
                }
            })),
        );
        push_event_handler(
            &mut base,
            "onkeydown",
            Some(EventHandler::new(move |evt: KeyboardEvent| {
                if is_ime_composing_key(&evt) {
                    return;
                }
                let nav_key = match evt.key() {
                    Key::Named(NamedKey::ArrowUp) => Some(NavKey::ArrowUp),
                    Key::Named(NamedKey::ArrowDown) => Some(NavKey::ArrowDown),
                    Key::Named(NamedKey::ArrowLeft) => Some(NavKey::ArrowLeft),
                    Key::Named(NamedKey::ArrowRight) => Some(NavKey::ArrowRight),
                    Key::Named(NamedKey::Home) => Some(NavKey::Home),
                    Key::Named(NamedKey::End) => Some(NavKey::End),
                    _ => None,
                };
                let mods = evt.modifiers();
                let key_modifiers = KeyModifiers {
                    shift: mods.shift(),
                    ctrl: mods.ctrl(),
                    alt: mods.alt(),
                    meta: mods.meta(),
                };
                let intent = nav_key
                    .and_then(|key| DrawerHandleKeyIntent::from_nav_key(key, key_modifiers));
                if let Some(intent) = intent
                    && let Some(next_point) = runtime_for_key.step_handle_key(intent)
                {
                    evt.prevent_default();
                    let _ = snap_ctl_for_key.set_with_context(
                        Some(next_point),
                        ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Keyboard),
                    );
                }
            })),
        );
    } else if let Some(aria_hidden) = handle.aria_hidden() {
        base.push(Attribute::new("aria-hidden", aria_hidden, None, false));
    }

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    if interactive {
        rsx! {
            button {
                ..merged,
                {children}
            }
        }
    } else {
        rsx! {
            div {
                ..merged,
                {children}
            }
        }
    }
}
