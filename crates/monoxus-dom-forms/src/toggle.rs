use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_core::field::{try_use_field_context, try_use_field_control_context};
use monoxus_core::toggle_group::try_use_toggle_group_context;
use monoxus_core::toolbar::try_use_toolbar_context;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    compose::{
        MergePropsConfig, collect_user_attrs, extract_aria_invalid_and_describedby,
        merge_props_with_config, push_attr_opt, push_event_handler,
        resolve_invalid_and_describedby,
    },
    keyboard::is_activation_key,
    roving_focus::{RovingFocusRuntime, RovingItemMeta},
    shared::use_stable_id,
    state::{ControllableConfig, use_controllable_signal_config},
};

pub use ui_sdk::toggle::{ButtonType, Toggle as ToggleModel, ToggleAttributes};

#[derive(Props, Clone, PartialEq)]
pub struct ToggleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default)]
    pub pressed: Option<bool>,
    #[props(default = false)]
    pub default_pressed: bool,
    #[props(default)]
    pub on_pressed_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_pressed_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default)]
    pub r#type: ButtonType,
    #[props(default = true)]
    pub native_button: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn Toggle(props: ToggleProps) -> Element {
    let field_ctx = try_use_field_context();
    let control_ctx = try_use_field_control_context();
    let group_ctx = try_use_toggle_group_context();
    let toolbar_ctx = try_use_toolbar_context();

    let stable_fallback_val = use_stable_id(None).into_owned();
    let explicit_value = props.value.clone().filter(|v| !v.is_empty());
    let resolved_value = explicit_value
        .clone()
        .unwrap_or_else(|| stable_fallback_val.clone());

    let mut warned_missing_value = use_hook(|| CopyValue::new(false));
    if let Some(ref g) = group_ctx
        && props.value.is_none()
        && g.runtime.is_value_initialized()
        && !*warned_missing_value.read()
    {
        warned_missing_value.set(true);
        #[cfg(debug_assertions)]
        eprintln!(
            "Toggle inside ToggleGroup with initialized value/values should provide a `value` prop."
        );
    }

    let effective_disabled = props.disabled
        || field_ctx.is_some_and(|f| f.is_disabled())
        || group_ctx
            .as_ref()
            .is_some_and(|g| g.runtime.is_effective_disabled(false));

    let explicit_id = props.id.clone().filter(|id| !id.trim().is_empty());
    let resolved_id = if let Some(ref g) = group_ctx {
        Some(
            explicit_id
                .clone()
                .unwrap_or_else(|| g.runtime.state().relationships().item_id(&resolved_value)),
        )
    } else if let Some(ref explicit) = explicit_id {
        if let Some(ctrl_ctx) = control_ctx {
            if !ctrl_ctx.is_explicit_id_locked() {
                ctrl_ctx.sync_control_id(explicit.clone());
            }
        } else if let Some(f_ctx) = field_ctx
            && !f_ctx.is_fieldset()
        {
            f_ctx.set_primary_control_id(Some(explicit.clone()));
        }
        Some(explicit.clone())
    } else if let Some(ctrl_ctx) = control_ctx {
        Some(ctrl_ctx.control_id())
    } else if let Some(f_ctx) = field_ctx
        && !f_ctx.is_fieldset()
    {
        Some(f_ctx.resolved_control_id())
    } else {
        None
    };

    let extracted = extract_aria_invalid_and_describedby(props.attributes);
    let field_describedby = field_ctx.and_then(|f| f.aria_describedby(None));
    let inherited_invalid = group_ctx
        .as_ref()
        .map(|g| g.runtime.is_invalid())
        .or_else(|| field_ctx.map(|f| f.is_invalid()));
    let (effective_invalid, effective_describedby) = resolve_invalid_and_describedby(
        props.invalid,
        extracted.aria_invalid,
        inherited_invalid,
        false,
        props.aria_describedby.as_deref(),
        extracted.aria_describedby.as_deref(),
        field_describedby.as_deref(),
    );

    let pressed_ctl = use_controllable_signal_config(
        ControllableConfig::new(props.pressed, props.default_pressed)
            .with_explicit_default(props.default_pressed)
            .with_on_change(props.on_pressed_change)
            .with_on_change_details(props.on_pressed_change_details)
            .with_component("Toggle")
            .with_prop("pressed"),
    );
    let mut on_pressed_change_slot = use_hook(|| CopyValue::new(props.on_pressed_change));
    on_pressed_change_slot.set(props.on_pressed_change);
    let mut on_pressed_change_details_slot =
        use_hook(|| CopyValue::new(props.on_pressed_change_details));
    on_pressed_change_details_slot.set(props.on_pressed_change_details);

    let is_pressed = if let Some(ref g) = group_ctx {
        g.runtime.is_item_pressed(&resolved_value)
    } else {
        pressed_ctl.get()
    };

    let in_toolbar = toolbar_ctx.is_some();
    let roving_target = group_ctx.as_ref().map(|g| {
        toolbar_ctx
            .as_ref()
            .map(|t| t.runtime.roving)
            .unwrap_or(g.runtime.roving)
    });
    let roving_key = group_ctx.as_ref().map(|g| {
        if in_toolbar {
            format!("tg:{}:{}", g.runtime.root_dom_id.read(), resolved_value)
        } else {
            resolved_value.clone()
        }
    });

    let tracked_roving: Rc<RefCell<Option<(RovingFocusRuntime, String)>>> =
        use_hook(|| Rc::new(RefCell::new(None)));
    if let (Some(roving), Some(key)) = (roving_target, roving_key.as_ref()) {
        let dom_id = resolved_id
            .clone()
            .unwrap_or_else(|| stable_fallback_val.clone());
        let prev = tracked_roving.borrow().clone();
        if let Some((prev_roving, prev_key)) = prev
            && prev_key != *key
        {
            prev_roving.unregister_item(&prev_key);
        }
        roving.register_item(
            key.clone(),
            RovingItemMeta::new(dom_id, !effective_disabled, is_pressed),
        );
        *tracked_roving.borrow_mut() = Some((roving, key.clone()));
    }
    let drop_tracked_roving = Rc::clone(&tracked_roving);
    use_drop(move || {
        if let Some((roving, key)) = drop_tracked_roving.borrow().clone() {
            roving.unregister_item(&key);
        }
    });

    let resolved_tabindex = if let Some(ref g) = group_ctx {
        if let (Some(roving), Some(key)) = (roving_target, roving_key.as_ref())
            && in_toolbar
        {
            Some(roving.tab_index_for(key, !effective_disabled))
        } else {
            Some(
                g.runtime
                    .item_attributes(&resolved_value, resolved_id.clone(), props.disabled)
                    .tabindex,
            )
        }
    } else if !props.native_button {
        Some(if effective_disabled { -1 } else { 0 })
    } else {
        None
    };

    let commit_toggle = {
        let group_ctx = group_ctx.clone();
        let val = resolved_value.clone();
        let roving_key = roving_key.clone();
        Rc::new(move |next_pressed: bool, ctx: ChangeContext| -> bool {
            if effective_disabled {
                return false;
            }
            if let Some(ref g) = group_ctx {
                let ev = ChangeEvent::new(next_pressed, ctx);
                if let Some(details_cb) = on_pressed_change_details_slot
                    .try_read()
                    .ok()
                    .and_then(|s| *s)
                {
                    details_cb.call(ev.clone());
                }
                if ev.is_canceled() {
                    return true;
                }
                if in_toolbar
                    && let (Some(roving), Some(rk)) = (roving_target, roving_key.as_ref())
                {
                    roving.set_current_tab_stop(Some(rk.clone()));
                }
                let outcome = g
                    .runtime
                    .set_item_pressed_with_context(&val, next_pressed, ctx);
                if outcome.is_canceled() {
                    return true;
                }
                if outcome.is_accepted()
                    && let Some(cb) = on_pressed_change_slot.try_read().ok().and_then(|s| *s)
                {
                    cb.call(next_pressed);
                }
                false
            } else {
                pressed_ctl.set_with_context(next_pressed, ctx).is_canceled()
            }
        })
    };

    let agent_label = resolved_id
        .clone()
        .unwrap_or_else(|| String::from("Toggle"));
    let agent_group_dispatch = group_ctx.clone();
    let agent_val_dispatch = resolved_value.clone();
    let agent_commit = Rc::clone(&commit_toggle);
    let agent_group_reader = group_ctx.clone();
    let agent_val_reader = resolved_value.clone();
    use_agent_surface(
        props.agent.as_ref(),
        SurfaceMetaDefaults::new(),
        || {
            AgentSurface::new("toggle", agent_label)
                .with_disabled(effective_disabled)
                .with_snapshot(
                    ComponentSnapshot::new().with_field("pressed", SnapshotValue::Bool(is_pressed)),
                )
                .with_actions(vec![
                    ActionDescriptor::new("toggle", "Toggle pressed state", false),
                    ActionDescriptor::new("set", "Set pressed state", true),
                ])
        },
        || {
            Rc::new(move |dispatch| match dispatch.action.as_str() {
                "toggle" => {
                    let cur = if let Some(ref g) = agent_group_dispatch {
                        g.runtime
                            .values_ctl
                            .peek()
                            .iter()
                            .any(|v| v == &agent_val_dispatch)
                    } else {
                        pressed_ctl.peek()
                    };
                    let next = !cur;
                    let canceled = agent_commit(next, dispatch.ctx);
                    let mut res = DispatchExecResult::ok().with_canceled(canceled);
                    if !canceled {
                        res = res.with_expected("pressed", SnapshotValue::Bool(next));
                    }
                    res
                }
                "set" => {
                    let Some(SnapshotValue::Bool(next)) = dispatch
                        .args
                        .get("pressed")
                        .or_else(|| dispatch.args.get("value"))
                    else {
                        return DispatchExecResult::ok()
                            .with_host_error("missing or invalid boolean argument 'pressed'");
                    };
                    let next = *next;
                    let canceled = agent_commit(next, dispatch.ctx);
                    let mut res = DispatchExecResult::ok().with_canceled(canceled);
                    if !canceled {
                        res = res.with_expected("pressed", SnapshotValue::Bool(next));
                    }
                    res
                }
                other => DispatchExecResult::ok()
                    .with_host_error(format!("unknown toggle action '{other}'")),
            })
        },
        || {
            Rc::new(move || {
                let cur = if let Some(ref g) = agent_group_reader {
                    g.runtime
                        .values_ctl
                        .try_peek_cloned()
                        .unwrap_or_default()
                        .iter()
                        .any(|v| v == &agent_val_reader)
                } else {
                    pressed_ctl.try_peek_cloned().unwrap_or(false)
                };
                ComponentSnapshot::new().with_field("pressed", SnapshotValue::Bool(cur))
            })
        },
    );

    let mut toggle_state = ToggleModel::new()
        .with_pressed(is_pressed)
        .with_disabled(effective_disabled)
        .with_invalid(effective_invalid)
        .with_aria_describedby(effective_describedby)
        .with_button_type(props.r#type)
        .with_native_button(props.native_button)
        .with_tabindex(resolved_tabindex);
    if let Some(id) = resolved_id {
        toggle_state = toggle_state.with_id(id);
    }
    let attrs = toggle_state.attributes();

    let button_type = attrs.button_type();
    let role = attrs.role();
    let native_disabled = attrs.native_disabled();
    let aria_disabled = attrs.aria_disabled();
    let tabindex = attrs.tabindex();
    let mut base = Vec::with_capacity(16);
    push_attr_opt(&mut base, "id", attrs.id);
    push_attr_opt(&mut base, "type", button_type);
    push_attr_opt(&mut base, "role", role);
    if native_disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_attr_opt(&mut base, "aria-disabled", aria_disabled);
    if let Some(ti) = tabindex {
        base.push(Attribute::new("tabindex", ti, None, false));
    }
    base.push(Attribute::new(
        "aria-pressed",
        attrs.aria_pressed,
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-invalid", attrs.aria_invalid);
    push_attr_opt(&mut base, "aria-describedby", attrs.aria_describedby);
    base.push(Attribute::new(
        "data-state",
        attrs.data_state.as_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-pressed", attrs.data_pressed);
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    push_attr_opt(&mut base, "data-invalid", attrs.data_invalid);
    base.push(Attribute::new(
        "data-toggle-root",
        attrs.data_toggle_root,
        None,
        false,
    ));

    {
        let commit_click = Rc::clone(&commit_toggle);
        let group_ctx = group_ctx.clone();
        let val = resolved_value.clone();
        push_event_handler(
            &mut base,
            "onclick",
            Some(EventHandler::new(move |_evt: MouseEvent| {
                if !effective_disabled {
                    let cur = if let Some(ref g) = group_ctx {
                        g.runtime.values_ctl.peek().iter().any(|v| v == &val)
                    } else {
                        pressed_ctl.peek()
                    };
                    let _ = commit_click(
                        !cur,
                        ChangeContext::new(ChangeReason::Toggle, ChangeSource::Mouse),
                    );
                }
            })),
        );
    }

    if group_ctx.is_some() || !props.native_button {
        let commit_key = Rc::clone(&commit_toggle);
        let group_ctx = group_ctx.clone();
        let val = resolved_value.clone();
        let roving_nav = roving_target;
        let roving_key_nav = roving_key.clone();
        push_event_handler(
            &mut base,
            "onkeydown",
            Some(EventHandler::new(move |evt: KeyboardEvent| {
                if effective_disabled {
                    return;
                }
                if is_activation_key(&evt.key()) {
                    evt.prevent_default();
                    let cur = if let Some(ref g) = group_ctx {
                        g.runtime.values_ctl.peek().iter().any(|v| v == &val)
                    } else {
                        pressed_ctl.peek()
                    };
                    let _ = commit_key(
                        !cur,
                        ChangeContext::new(ChangeReason::Toggle, ChangeSource::Keyboard),
                    );
                    return;
                }
                if let (Some(roving), Some(rk)) = (roving_nav, roving_key_nav.as_ref()) {
                    roving.handle_keydown(Some(rk), &evt, None::<fn(&str)>);
                }
            })),
        );
    }

    if let (Some(roving), Some(rk)) = (roving_target, roving_key) {
        push_event_handler(
            &mut base,
            "onfocus",
            Some(EventHandler::new(move |_evt: FocusEvent| {
                roving.handle_item_focus(&rk, !effective_disabled);
            })),
        );
    }

    let mut user = collect_user_attrs(props.class, props.style, extracted.rest);
    if !effective_disabled {
        push_event_handler(&mut user, "onclick", props.on_click);
    }
    push_event_handler(&mut user, "onkeydown", props.on_key_down);
    push_event_handler(&mut user, "onfocus", props.on_focus);
    push_event_handler(&mut user, "onblur", props.on_blur);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &["onfocus"],
        },
    );

    if let Some(child) = props.child {
        return child.call(merged);
    }

    if props.native_button {
        rsx! {
            button {
                ..merged,
                {props.children}
            }
        }
    } else {
        rsx! {
            span {
                ..merged,
                {props.children}
            }
        }
    }
}

pub use Toggle as ToggleRoot;
