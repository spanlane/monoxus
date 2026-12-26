use dioxus::prelude::keyboard_types::{Key, Modifiers, NamedKey};
use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::{
    browser::{get_tabbable_candidates, remove_from_tab_order, restore_tab_order},
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    keyboard::{is_escape_key, is_ime_composing_key},
    overlay::{
        OverlayBranchContext, is_overlay_escape_consumed, mark_overlay_escape_consumed,
        use_overlay_branch_provider, use_presence, use_register_parent_overlay_branches,
    },
    roving_focus::key_to_roving_str,
    shared::{
        EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent, PointerDownOutsideEvent,
        use_mount_animation_guard_for_id,
    },
};

use super::super::{
    runtime::{
        ContentDismissConfig, NavigationMenuContext, NavigationMenuInContent,
        NavigationMenuItemContext, NavigationMenuRootDismissContext, ViewportContentData,
        active_element_id, first_data_focused_id, focus_element_reliable, focus_first_candidate_id,
        handle_proxy_focus, is_active_element_inside, is_ignored_arrow_element_by_id,
        map_transition_status,
    },
    state::{is_item_hover_enabled, resolve_content_arrow_target},
    types::{
        NavigationMenuMotion, NavigationMenuOpenChangeReason, NavigationMenuOutsideBehavior,
        NavigationMenuTransitionStatus,
    },
};

#[derive(Clone, PartialEq, Props)]
pub struct NavigationMenuContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_focus_outside: Option<EventHandler<FocusOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    #[props(default)]
    pub escape_keydown_behavior: NavigationMenuOutsideBehavior,
    #[props(default)]
    pub interact_outside_behavior: NavigationMenuOutsideBehavior,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn NavigationMenuContent(props: NavigationMenuContentProps) -> Element {
    let ctx = use_context::<NavigationMenuContext>();
    let mut item_ctx = use_context::<NavigationMenuItemContext>();
    let item_value = item_ctx.value_str();
    let content_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.relationships.content_id(&item_value));

    if item_ctx.content_id.peek().as_deref() != Some(content_id.as_str()) {
        item_ctx.content_id.set(Some(content_id.clone()));
    }
    ctx.register_content_id(&item_value, &content_id);

    let trigger_id = item_ctx.effective_trigger_id(&ctx.relationships);
    let focus_proxy_id = item_ctx.focus_proxy_id.read().clone();
    let has_viewport = ctx.has_viewport();

    let drop_ctx = ctx.clone();
    let drop_val = item_value.clone();
    use_drop(move || {
        drop_ctx.unregister_content_id(&drop_val);
        drop_ctx.unregister_viewport_content(&drop_val);
    });

    let is_open = ctx.current_value() == item_value;
    let effective_keep = props.keep_mounted || props.force_mount;
    let desired_present = effective_keep || is_open;
    let presence = use_presence(desired_present && !has_viewport, &content_id, true, None);

    if has_viewport {
        ctx.register_viewport_content(ViewportContentData {
            value: item_value.clone(),
            content_id: content_id.clone(),
            trigger_id: trigger_id.clone(),
            focus_proxy_id: focus_proxy_id.clone(),
            item_state: item_ctx,
            force_mount: props.force_mount,
            keep_mounted: props.keep_mounted,
            class: props.class.clone(),
            style: props.style.clone(),
            child: props.child,
            on_escape_key_down: props.on_escape_key_down,
            on_pointer_down_outside: props.on_pointer_down_outside,
            on_focus_outside: props.on_focus_outside,
            on_interact_outside: props.on_interact_outside,
            escape_keydown_behavior: props.escape_keydown_behavior,
            interact_outside_behavior: props.interact_outside_behavior,
            on_mounted: props.on_mounted,
            attributes: props.attributes.clone(),
            children: props.children.clone(),
        });
    } else {
        ctx.unregister_viewport_content(&item_value);
    }

    let is_exiting = !is_open && presence.transition_status().is_ending();
    let active = !has_viewport && (desired_present || presence.should_render());

    render_navigation_menu_content_impl(
        &ctx,
        NavigationMenuContentImplSpec {
            active,
            value: item_value,
            content_id,
            trigger_id,
            focus_proxy_id,
            item_state: item_ctx,
            is_open,
            is_exiting,
            keep_mounted: props.keep_mounted,
            inline_mode: true,
            transition_status: map_transition_status(presence.transition_status()),
            data_starting_style: presence.data_starting_style(),
            data_ending_style: presence.data_ending_style(),
            class: props.class,
            style: props.style,
            on_escape_key_down: props.on_escape_key_down,
            on_pointer_down_outside: props.on_pointer_down_outside,
            on_focus_outside: props.on_focus_outside,
            on_interact_outside: props.on_interact_outside,
            escape_keydown_behavior: props.escape_keydown_behavior,
            interact_outside_behavior: props.interact_outside_behavior,
            child: props.child,
            on_mounted: props.on_mounted,
            internal_on_mounted: None,
            attributes: props.attributes,
            children: props.children,
        },
    )
}

pub(crate) struct NavigationMenuContentImplSpec {
    pub active: bool,
    pub value: String,
    pub content_id: String,
    pub trigger_id: String,
    pub focus_proxy_id: String,
    pub item_state: NavigationMenuItemContext,
    pub is_open: bool,
    pub is_exiting: bool,
    pub keep_mounted: bool,
    pub inline_mode: bool,
    pub transition_status: NavigationMenuTransitionStatus,
    pub data_starting_style: Option<&'static str>,
    pub data_ending_style: Option<&'static str>,
    pub class: Option<String>,
    pub style: Option<String>,
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    pub on_focus_outside: Option<EventHandler<FocusOutsideEvent>>,
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
    pub escape_keydown_behavior: NavigationMenuOutsideBehavior,
    pub interact_outside_behavior: NavigationMenuOutsideBehavior,
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    pub internal_on_mounted: Option<EventHandler<MountedEvent>>,
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Plain Rust render helper for `NavigationMenuContent` (both inline and viewport-rendered modes).
pub(crate) fn render_navigation_menu_content_impl(
    ctx: &NavigationMenuContext,
    spec: NavigationMenuContentImplSpec,
) -> Element {
    let parent_root_dismiss = try_consume_context::<NavigationMenuRootDismissContext>();
    let parent_branch = try_consume_context::<OverlayBranchContext>();
    let has_positioner = ctx.has_positioner();
    let guard_style = use_mount_animation_guard_for_id(
        &spec.content_id,
        !has_positioner && spec.active && spec.is_open,
    );
    let mut focus_inside = use_signal(|| false);

    use_context_provider(|| NavigationMenuInContent(true));
    use_context_provider(|| spec.item_state);

    use_register_parent_overlay_branches(
        parent_branch,
        spec.active && spec.is_open,
        vec![spec.content_id.clone()],
    );

    {
        let reg_ctx = ctx.clone();
        let unreg_ctx = ctx.clone();
        let branch_ctx = use_overlay_branch_provider();
        monoxus_dom_foundation::foundation::overlay::bind_overlay_branch_callbacks(
            &branch_ctx,
            move |branch: String| reg_ctx.register_branch(branch),
            move |branch: &str| unreg_ctx.unregister_branch(branch),
        );
    }

    use_hook(|| {
        if ctx.is_root_menu {
            let dismiss_ctx = ctx.clone();
            let content_id_for_dismiss = spec.content_id.clone();
            let trigger_id_for_dismiss = spec.trigger_id.clone();
            let item_for_dismiss = spec.item_state;
            let on_dismiss = Callback::new(move |()| {
                let was_inside = is_active_element_inside(&content_id_for_dismiss);
                item_for_dismiss.on_root_content_close(&dismiss_ctx.relationships);
                dismiss_ctx.on_item_dismiss_with_reason(NavigationMenuOpenChangeReason::LinkPress);
                if was_inside {
                    focus_element_reliable(&trigger_id_for_dismiss);
                }
            });
            provide_context(NavigationMenuRootDismissContext { on_dismiss });
        }
    });

    let mut prev_motion = use_signal(|| None::<NavigationMenuMotion>);
    let motion = if ctx.has_positioner() {
        if prev_motion.peek().is_some() {
            prev_motion.set(None);
        }
        None
    } else if spec.active {
        let next = ctx.motion_for_item(&spec.value, *prev_motion.peek());
        if *prev_motion.peek() != next {
            prev_motion.set(next);
        }
        next
    } else {
        *prev_motion.peek()
    };

    if spec.active && spec.is_open {
        ctx.set_active_content_id(Some(spec.content_id.clone()));
        ctx.set_active_content_config(Some(ContentDismissConfig {
            value: spec.value.clone(),
            content_id: spec.content_id.clone(),
            trigger_id: spec.trigger_id.clone(),
            item_state: Some(spec.item_state),
            escape_keydown_behavior: spec.escape_keydown_behavior,
            interact_outside_behavior: spec.interact_outside_behavior,
            on_escape_key_down: spec.on_escape_key_down,
            on_pointer_down_outside: spec.on_pointer_down_outside,
            on_focus_outside: spec.on_focus_outside,
            on_interact_outside: spec.on_interact_outside,
        }));
    }

    let cid_for_tab_sync = spec.content_id.clone();
    use_effect(use_reactive(
        (&spec.active, &spec.is_open),
        move |(active, open)| {
            if !active {
                return;
            }
            if open {
                restore_tab_order(&cid_for_tab_sync);
            } else {
                remove_from_tab_order(&cid_for_tab_sync);
            }
        },
    ));

    if !spec.active {
        return rsx! {};
    }

    let activation_direction = ctx.current_activation_direction();
    let content_attrs = ctx.content_attributes_with_transition(
        &spec.value,
        spec.is_open,
        spec.is_open || spec.is_exiting,
        *focus_inside.read(),
        spec.transition_status,
        activation_direction,
        motion,
        spec.inline_mode,
        Some(spec.content_id.clone()),
        Some(spec.trigger_id.clone()),
        None,
    );

    let item_open_on_hover = spec.item_state.open_on_hover_opt();
    let on_pointer_enter = {
        let ctx = ctx.clone();
        let is_open = spec.is_open;
        let inline_mode = spec.inline_mode;
        EventHandler::new(move |_: PointerEvent| {
            if inline_mode && is_open {
                ctx.on_content_enter();
            }
        })
    };

    let on_pointer_leave = {
        let ctx = ctx.clone();
        let is_open = spec.is_open;
        let inline_mode = spec.inline_mode;
        EventHandler::new(move |evt: PointerEvent| {
            if !inline_mode || !is_open || evt.pointer_type() != "mouse" {
                return;
            }
            if is_item_hover_enabled(ctx.current_activation_mode(), item_open_on_hover) {
                ctx.on_content_leave(item_open_on_hover);
            }
        })
    };

    let on_focus = {
        let content_id = spec.content_id.clone();
        EventHandler::new(move |_: FocusEvent| {
            if is_active_element_inside(&content_id) {
                focus_inside.set(true);
            }
        })
    };

    let on_blur = {
        let content_id = spec.content_id.clone();
        EventHandler::new(move |_: FocusEvent| {
            if !is_active_element_inside(&content_id) {
                focus_inside.set(false);
            }
        })
    };

    let on_key_down = {
        let ctx = ctx.clone();
        let content_id = spec.content_id.clone();
        let trigger_id = spec.trigger_id.clone();
        let focus_proxy_id = spec.focus_proxy_id.clone();
        let item_state = spec.item_state;
        let escape_behavior = spec.escape_keydown_behavior;
        let on_escape = spec.on_escape_key_down;
        EventHandler::new(move |evt: KeyboardEvent| {
            if is_ime_composing_key(&evt) {
                return;
            }
            let mods = evt.modifiers();
            let is_meta_or_ctrl = mods.contains(Modifiers::ALT)
                || mods.contains(Modifiers::CONTROL)
                || mods.contains(Modifiers::META);

            if is_escape_key(&evt.key()) {
                if !ctx.is_root_menu && parent_root_dismiss.is_none() {
                    if is_overlay_escape_consumed() {
                        return;
                    }
                    let esc_evt = EscapeKeyDownEvent::empty();
                    if let Some(ref handler) = on_escape {
                        handler.call(esc_evt.clone());
                    }
                    mark_overlay_escape_consumed();
                    if escape_behavior.should_close() && !esc_evt.is_default_prevented() {
                        item_state.set_was_escape_close(true);
                        let was_inside = is_active_element_inside(&content_id);
                        ctx.on_item_dismiss_with_reason(NavigationMenuOpenChangeReason::EscapeKey);
                        if was_inside {
                            focus_element_reliable(&trigger_id);
                        }
                        evt.prevent_default();
                        evt.stop_propagation();
                    }
                }
                return;
            }

            if evt.key() == Key::Named(NamedKey::Tab) && !is_meta_or_ctrl {
                let candidates = get_tabbable_candidates(&content_id);
                let focused_id = active_element_id();
                let index = focused_id
                    .as_deref()
                    .and_then(|fid| candidates.iter().position(|c| c == fid));
                let moving_backwards = mods.contains(Modifiers::SHIFT);
                let next_candidates: Vec<String> = if moving_backwards {
                    match index {
                        Some(idx) if idx > 0 => candidates[..idx].iter().rev().cloned().collect(),
                        _ => Vec::new(),
                    }
                } else {
                    match index {
                        Some(idx) if idx + 1 < candidates.len() => candidates[idx + 1..].to_vec(),
                        Some(_) => Vec::new(),
                        None => candidates,
                    }
                };
                if focus_first_candidate_id(&next_candidates) {
                    evt.prevent_default();
                    evt.stop_propagation();
                } else {
                    evt.stop_propagation();
                    handle_proxy_focus(&focus_proxy_id);
                }
                return;
            }

            let focused_id = active_element_id().or_else(|| first_data_focused_id(&content_id));
            if focused_id.as_deref() == Some(trigger_id.as_str()) {
                return;
            }
            if let Some(ref fid) = focused_id
                && is_ignored_arrow_element_by_id(fid)
            {
                return;
            }
            if !is_meta_or_ctrl
                && !mods.contains(Modifiers::SHIFT)
                && let Some(key_str) = key_to_roving_str(&evt.key())
            {
                let candidates = get_tabbable_candidates(&content_id);
                if let Some(next_id) = resolve_content_arrow_target(
                    &candidates,
                    focused_id.as_deref(),
                    key_str,
                    ctx.current_dir(),
                ) {
                    evt.prevent_default();
                    evt.stop_propagation();
                    focus_element_reliable(&next_id);
                }
            }
        })
    };

    let base_style = if !content_attrs.style().is_empty() {
        content_attrs.style().to_owned()
    } else if !spec.inline_mode {
        // Explicitly reset exiting overlay properties (`position: absolute; top: 0; left: 0;`)
        // so Dioxus Web's `style`-attribute preservation (`dioxus-interpreter-js`) cannot leave
        // a re-activated viewport-hosted `NavigationMenuContent` out of flow (`0x0` collapse).
        "position: static; top: auto; left: auto; pointer-events: auto;".to_owned()
    } else if !spec.is_open && ctx.is_root_menu {
        "pointer-events: none;".to_owned()
    } else {
        "pointer-events: auto;".to_owned()
    };

    let hidden_keep_mounted = spec.keep_mounted && !spec.is_open && !spec.is_exiting;
    let starting_attr = spec
        .data_starting_style
        .or_else(|| content_attrs.data_starting_style());
    let ending_attr = spec
        .data_ending_style
        .or_else(|| content_attrs.data_ending_style());

    let mut base = Vec::with_capacity(24);
    base.push(Attribute::new(
        "id",
        content_attrs.id().to_owned(),
        None,
        false,
    ));
    base.push(Attribute::new("style", base_style, None, false));
    if !has_positioner && guard_style.is_some() {
        base.push(Attribute::new(
            "animation-name",
            "none",
            Some("style"),
            false,
        ));
        base.push(Attribute::new(
            "animation-duration",
            "0s",
            Some("style"),
            false,
        ));
        base.push(Attribute::new(
            "transition-duration",
            "0s",
            Some("style"),
            false,
        ));
    }
    base.push(Attribute::new(
        "aria-labelledby",
        content_attrs.aria_labelledby().to_owned(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-state",
        content_attrs.data_state().as_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-open", content_attrs.data_open());
    push_attr_opt(&mut base, "data-closed", content_attrs.data_closed());
    base.push(Attribute::new(
        "data-orientation",
        content_attrs.data_orientation(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-motion", content_attrs.data_motion());
    push_attr_opt(
        &mut base,
        "data-activation-direction",
        content_attrs.data_activation_direction(),
    );
    push_attr_opt(&mut base, "data-starting-style", starting_attr);
    push_attr_opt(&mut base, "data-ending-style", ending_attr);
    if content_attrs.is_inert() {
        base.push(Attribute::new("inert", true, None, false));
    }
    if hidden_keep_mounted {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "data-monoxus-navigation-menu-content",
        content_attrs.data_monoxus_navigation_menu_content(),
        None,
        false,
    ));
    push_event_handler::<PointerData>(&mut base, "onpointerenter", Some(on_pointer_enter));
    push_event_handler::<PointerData>(&mut base, "onpointerleave", Some(on_pointer_leave));
    push_event_handler::<FocusData>(&mut base, "onfocus", Some(on_focus));
    push_event_handler::<FocusData>(&mut base, "onblur", Some(on_blur));
    push_event_handler::<KeyboardData>(&mut base, "onkeydown", Some(on_key_down));
    push_event_handler::<MountedData>(&mut base, "onmounted", spec.internal_on_mounted);

    let mut user = collect_user_attrs(spec.class, spec.style, spec.attributes);
    push_event_handler::<MountedData>(&mut user, "onmounted", spec.on_mounted);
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

    if let Some(child) = spec.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {spec.children}
        }
    }
}
