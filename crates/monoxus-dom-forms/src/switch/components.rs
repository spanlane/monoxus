use std::borrow::Cow;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_core::field::{
    try_use_field_context, try_use_field_control_context, try_use_field_item_context,
};
use ui_sdk::button::ButtonType;
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, extract_aria_invalid_and_describedby, merge_props, push_attr_opt,
        push_event_handler, resolve_invalid_and_describedby,
    },
    form::{HiddenFormInput, HiddenInputKind, use_form_control_sync_with_epoch},
    keyboard::is_activation_key,
    shared::{ScopeHandle, use_stable_id},
    state::{ControllableConfig, sync_signal, use_controllable_signal_config},
};

use super::{
    attrs::{SwitchRootAttributes, SwitchThumbAttributes},
    relationships::SwitchRelationships,
    runtime::{SwitchContext, use_switch_context},
};

/// Props for [`SwitchRoot`].
#[derive(Props, Clone, PartialEq)]
pub struct SwitchRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub checked: Option<bool>,
    #[props(default = false)]
    pub default_checked: bool,
    #[props(default)]
    pub on_checked_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_checked_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default = String::from("on"), into)]
    pub value: String,
    #[props(default, into)]
    pub unchecked_value: Option<String>,
    #[props(default = true)]
    pub native_button: bool,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default)]
    pub r#type: ButtonType,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Headless interactive `<button role="switch">` control element.
#[component]
pub fn SwitchRoot(props: SwitchRootProps) -> Element {
    let field_ctx = try_use_field_context();
    let control_ctx = try_use_field_control_context();
    let field_item_ctx = try_use_field_item_context();

    let effective_name = props
        .name
        .clone()
        .or_else(|| field_ctx.and_then(|f| f.name()));
    let effective_disabled = props.disabled
        || field_ctx.is_some_and(|f| f.is_disabled())
        || field_item_ctx.is_some_and(|fi| fi.is_disabled());
    let effective_required = props.required || field_ctx.is_some_and(|f| f.is_required());
    let effective_read_only = props.read_only || field_ctx.is_some_and(|f| f.is_read_only());

    let explicit_id = props.id.clone().filter(|id| !id.trim().is_empty());
    let bound_field_id = if let Some(ref explicit) = explicit_id {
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

    let stable_id = use_stable_id(bound_field_id.clone().map(Cow::Owned));
    let relationships = {
        let scope = ScopeHandle::root("switch").child(stable_id);
        if let Some(ref resolved_explicit_id) = bound_field_id {
            SwitchRelationships::with_explicit_root_id(scope, resolved_explicit_id)
        } else {
            SwitchRelationships::new(scope)
        }
    };

    let root_id = relationships.root_id().to_string();
    let thumb_id = relationships.thumb_id().to_string();

    let extracted = extract_aria_invalid_and_describedby(props.attributes);
    let field_describedby = field_ctx.and_then(|f| f.aria_describedby(None));
    let (effective_invalid, effective_describedby) = resolve_invalid_and_describedby(
        props.invalid,
        extracted.aria_invalid,
        field_ctx.map(|f| f.is_invalid()),
        false,
        props.aria_describedby.as_deref(),
        extracted.aria_describedby.as_deref(),
        field_describedby.as_deref(),
    );

    let checked_ctl = use_controllable_signal_config(
        ControllableConfig::new(props.checked, props.default_checked)
            .with_explicit_default(props.default_checked)
            .with_on_change(props.on_checked_change)
            .with_on_change_details(props.on_checked_change_details)
            .with_component("SwitchRoot")
            .with_prop("checked"),
    );
    let is_checked = checked_ctl.get();

    let initial_checked_for_reset = use_hook(|| props.checked.unwrap_or(props.default_checked));
    let (should_render_input, reset_epoch) = use_form_control_sync_with_epoch(
        &root_id,
        effective_name.as_deref(),
        props.form.as_deref(),
        move || {
            checked_ctl.set_with_context(
                initial_checked_for_reset,
                ChangeContext::new(ChangeReason::Reset, ChangeSource::Programmatic),
            );
        },
    );

    let agent_label = effective_name.clone().unwrap_or_else(|| root_id.clone());
    use_agent_surface(
        props.agent.as_ref(),
        SurfaceMetaDefaults::new(),
        || {
            let mut snap =
                ComponentSnapshot::new().with_field("checked", SnapshotValue::Bool(is_checked));
            if effective_read_only {
                snap = snap.with_field("read_only", SnapshotValue::Bool(true));
            }
            let actions = if effective_read_only {
                Vec::new()
            } else {
                vec![
                    ActionDescriptor::new("toggle", "Toggle switch state", false),
                    ActionDescriptor::new("set", "Set switch checked state", true),
                ]
            };
            AgentSurface::new("switch", agent_label)
                .with_disabled(effective_disabled)
                .with_snapshot(snap)
                .with_actions(actions)
        },
        || {
            Rc::new(move |dispatch| {
                if effective_read_only {
                    return DispatchExecResult::ok().with_host_error("switch is read-only");
                }
                match dispatch.action.as_str() {
                    "toggle" => {
                        let next = !checked_ctl.peek();
                        let outcome = checked_ctl.set_with_context(next, dispatch.ctx);
                        let mut res = DispatchExecResult::ok().with_canceled(outcome.is_canceled());
                        if !outcome.is_canceled() {
                            res = res.with_expected("checked", SnapshotValue::Bool(next));
                        }
                        res
                    }
                    "set" => {
                        let Some(SnapshotValue::Bool(next)) = dispatch
                            .args
                            .get("checked")
                            .or_else(|| dispatch.args.get("value"))
                        else {
                            return DispatchExecResult::ok()
                                .with_host_error("missing or invalid boolean argument 'checked'");
                        };
                        let next = *next;
                        let outcome = checked_ctl.set_with_context(next, dispatch.ctx);
                        let mut res = DispatchExecResult::ok().with_canceled(outcome.is_canceled());
                        if !outcome.is_canceled() {
                            res = res.with_expected("checked", SnapshotValue::Bool(next));
                        }
                        res
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unknown switch action '{other}'")),
                }
            })
        },
        || {
            Rc::new(move || {
                let mut snap = ComponentSnapshot::new().with_field(
                    "checked",
                    SnapshotValue::Bool(checked_ctl.try_peek_cloned().unwrap_or(false)),
                );
                if effective_read_only {
                    snap = snap.with_field("read_only", SnapshotValue::Bool(true));
                }
                snap
            })
        },
    );

    let mut disabled_sig = use_signal(|| effective_disabled);
    sync_signal(&mut disabled_sig, effective_disabled);
    let mut required_sig = use_signal(|| effective_required);
    sync_signal(&mut required_sig, effective_required);
    let mut read_only_sig = use_signal(|| effective_read_only);
    sync_signal(&mut read_only_sig, effective_read_only);
    let mut invalid_sig = use_signal(|| effective_invalid);
    sync_signal(&mut invalid_sig, effective_invalid);

    let context = SwitchContext {
        root_id: root_id.clone(),
        thumb_id: thumb_id.clone(),
        checked: checked_ctl.signal(),
        disabled: disabled_sig,
        required: required_sig,
        read_only: read_only_sig,
        invalid: invalid_sig,
    };
    use_context_provider(|| context);

    let aria_labelledby = control_ctx.and_then(|c| c.mounted_label_id()).or_else(|| {
        field_ctx.and_then(|f| (!f.is_fieldset()).then(|| f.aria_labelledby()).flatten())
    });

    let attrs = SwitchRootAttributes::new(
        Some(root_id.clone()),
        props.r#type.as_str(),
        is_checked,
        effective_disabled,
        effective_required,
        effective_read_only,
    )
    .with_invalid(effective_invalid)
    .with_aria_describedby(effective_describedby)
    .with_aria_labelledby(aria_labelledby)
    .with_native_button(props.native_button);

    let data_state = attrs.data_state_str();
    let button_type = attrs.button_type();
    let aria_disabled = attrs.aria_disabled();
    let tabindex = attrs.tabindex();
    let native_disabled = attrs.native_disabled();
    let mut base = Vec::with_capacity(22);
    push_attr_opt(&mut base, "id", attrs.id);
    push_attr_opt(&mut base, "type", button_type);
    base.push(Attribute::new("role", attrs.role, None, false));
    base.push(Attribute::new(
        "aria-checked",
        attrs.aria_checked,
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-required", attrs.aria_required);
    push_attr_opt(&mut base, "aria-readonly", attrs.aria_readonly);
    push_attr_opt(&mut base, "aria-invalid", attrs.aria_invalid);
    push_attr_opt(&mut base, "aria-describedby", attrs.aria_describedby);
    push_attr_opt(&mut base, "aria-labelledby", attrs.aria_labelledby);
    push_attr_opt(&mut base, "aria-disabled", aria_disabled);
    if let Some(tabindex) = tabindex {
        base.push(Attribute::new("tabindex", tabindex, None, false));
    }
    base.push(Attribute::new("data-state", data_state, None, false));
    push_attr_opt(&mut base, "data-checked", attrs.data_checked);
    push_attr_opt(&mut base, "data-unchecked", attrs.data_unchecked);
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    push_attr_opt(&mut base, "data-required", attrs.data_required);
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly);
    push_attr_opt(&mut base, "data-invalid", attrs.data_invalid);
    base.push(Attribute::new(
        "data-switch-root",
        attrs.data_switch_root,
        None,
        false,
    ));
    if native_disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    if props.native_button {
        base.push(Attribute::new("value", props.value.clone(), None, false));
    }
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |_evt: MouseEvent| {
            if !effective_disabled && !effective_read_only {
                let current = checked_ctl.peek();
                checked_ctl.set_with_context(
                    !current,
                    ChangeContext::new(ChangeReason::Toggle, ChangeSource::Mouse),
                );
            }
        })),
    );
    if !props.native_button {
        push_event_handler(
            &mut base,
            "onkeydown",
            Some(EventHandler::new(move |evt: KeyboardEvent| {
                if is_activation_key(&evt.key()) {
                    evt.prevent_default();
                    if !effective_disabled && !effective_read_only {
                        let current = checked_ctl.peek();
                        checked_ctl.set_with_context(
                            !current,
                            ChangeContext::new(ChangeReason::Toggle, ChangeSource::Keyboard),
                        );
                    }
                }
            })),
        );
    }

    let mut user = collect_user_attrs(props.class, props.style, extracted.rest);
    if !effective_disabled {
        push_event_handler(&mut user, "onclick", props.on_click);
    }
    // Per WAI-ARIA 1.2 Switch Pattern, BOTH Enter AND Space toggle the switch.
    // On native <button>, we do NOT call evt.prevent_default() on Enter or Space so the native
    // <button> synthesizes Click on Enter (KeyDown) and Space (KeyUp) across Web and Blitz Native.
    push_event_handler(&mut user, "onkeydown", props.on_key_down);
    push_event_handler(&mut user, "onblur", props.on_blur);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

    let merged = merge_props(base, user);

    let root_el = if let Some(child) = props.child {
        child.call(merged)
    } else if props.native_button {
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
    };

    let render_unchecked_hidden =
        !is_checked && effective_name.is_some() && props.unchecked_value.is_some();

    rsx! {
        {root_el}
        if should_render_input {
            HiddenFormInput {
                kind: HiddenInputKind::Checkbox,
                name: effective_name.clone(),
                value: props.value.clone(),
                checked: is_checked,
                disabled: effective_disabled,
                required: effective_required,
                read_only: effective_read_only,
                form: props.form.clone(),
                focus_target_id: root_id.clone(),
                reset_epoch: reset_epoch,
            }
        }
        if render_unchecked_hidden {
            input {
                r#type: "hidden",
                name: effective_name.as_deref(),
                value: props.unchecked_value.as_deref().unwrap_or_default(),
                form: props.form.as_deref(),
                disabled: effective_disabled,
            }
        }
    }
}

pub use SwitchRoot as Switch;

/// Props for [`SwitchThumb`].
#[derive(Props, Clone, PartialEq)]
pub struct SwitchThumbProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Permanently mounted slider thumb rendered inside [`SwitchRoot`].
#[component]
pub fn SwitchThumb(props: SwitchThumbProps) -> Element {
    let ctx = use_switch_context();
    let thumb_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.thumb_id().to_string());

    let attrs = SwitchThumbAttributes::new(
        Some(thumb_id),
        ctx.is_checked(),
        ctx.is_disabled(),
        ctx.is_required(),
        ctx.is_read_only(),
    )
    .with_invalid(ctx.is_invalid());

    let data_state = attrs.data_state_str();
    let mut base = Vec::with_capacity(10);
    push_attr_opt(&mut base, "id", attrs.id);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_attr_opt(&mut base, "data-checked", attrs.data_checked);
    push_attr_opt(&mut base, "data-unchecked", attrs.data_unchecked);
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    push_attr_opt(&mut base, "data-required", attrs.data_required);
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly);
    push_attr_opt(&mut base, "data-invalid", attrs.data_invalid);
    base.push(Attribute::new(
        "data-switch-thumb",
        attrs.data_switch_thumb,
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
        span {
            ..merged,
            {props.children}
        }
    }
}
