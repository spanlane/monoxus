use std::borrow::Cow;
use std::rc::Rc;

use dioxus::core::AttributeValue;
use dioxus::prelude::*;
use monoxus_core::field::{try_use_field_context, try_use_field_control_context};
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    browser::{focus_element_by_id, is_element_focused_by_id},
    compose::{
        collect_user_attrs, extract_aria_invalid_and_describedby, merge_props, push_attr_opt,
        push_event_handler, resolve_invalid_and_describedby,
    },
    form::use_form_control_sync_with_epoch,
    shared::{ScopeHandle, use_stable_id},
    state::sync_signal,
};

use super::super::{
    relationships::OtpFieldRelationships,
    runtime::{OtpFieldContext, use_otp_field_runtime_with_details},
    state::sanitize_pin_value,
    types::{
        OptionalOtpFieldPattern, OtpFieldAutoComplete, OtpFieldMode, OtpFieldSnapshot,
        OtpFieldTextAlign, OtpFieldValidationType, resolve_otp_field_pattern_and_mode,
    },
};

fn extract_aria_label_attrs(
    attrs: Vec<Attribute>,
) -> (Option<String>, Option<String>, Vec<Attribute>) {
    let has_target = attrs.iter().any(|attr| {
        attr.namespace.is_none() && matches!(attr.name, "aria-labelledby" | "aria-label")
    });
    if !has_target {
        return (None, None, attrs);
    }

    let mut labelledby: Option<String> = None;
    let mut label: Option<String> = None;
    let mut rest = Vec::with_capacity(attrs.len());
    for attr in attrs {
        if attr.namespace.is_none() && attr.name == "aria-labelledby" {
            match attr.value {
                AttributeValue::Text(text) => {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        labelledby = Some(trimmed.to_owned());
                    }
                }
                AttributeValue::None => {}
                other => rest.push(Attribute {
                    value: other,
                    ..attr
                }),
            }
        } else if attr.namespace.is_none() && attr.name == "aria-label" {
            match attr.value {
                AttributeValue::Text(text) => {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        label = Some(trimmed.to_owned());
                    }
                }
                AttributeValue::None => {}
                other => rest.push(Attribute {
                    value: other,
                    ..attr
                }),
            }
        } else {
            rest.push(attr);
        }
    }
    (labelledby, label, rest)
}

/// Properties for [`OtpFieldRoot`].
#[derive(Clone, PartialEq, Props)]
pub struct OtpFieldRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub input_id: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    #[props(default)]
    pub on_complete: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_complete: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_invalid: Option<EventHandler<String>>,
    #[props(default)]
    pub normalize_value: Option<Callback<String, String>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub paste_transformer: Option<Callback<String, String>>,
    #[props(default = 6)]
    pub max_length: usize,
    #[props(default)]
    pub length: Option<usize>,
    #[props(default)]
    pub validation_type: Option<OtpFieldValidationType>,
    #[props(default, into)]
    pub pattern: OptionalOtpFieldPattern,
    #[props(default)]
    pub text_align: OtpFieldTextAlign,
    #[props(default)]
    pub input_mode: OtpFieldMode,
    #[props(default)]
    pub autocomplete: OtpFieldAutoComplete,
    #[props(default = false)]
    pub mask: bool,
    #[props(default = '•')]
    pub mask_char: char,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub auto_submit: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default, into)]
    pub aria_label: Option<String>,
    #[props(default = false)]
    pub auto_focus: bool,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_children: Option<Callback<OtpFieldSnapshot, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub input_class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Headless single-hidden-`<input>` OTP / PIN input container coordinating value sanitization,
/// selection mirroring into [`crate::otp_field::OtpFieldCell`] parts, paste transformation, and
/// `<form>` submission/reset sync.
#[component]
pub fn OtpFieldRoot(props: OtpFieldRootProps) -> Element {
    let field_ctx = try_use_field_context();
    let control_ctx = try_use_field_control_context();

    let effective_name = props
        .name
        .clone()
        .or_else(|| field_ctx.and_then(|f| f.name()));
    let effective_disabled = props.disabled || field_ctx.is_some_and(|f| f.is_disabled());
    let effective_read_only = props.read_only || field_ctx.is_some_and(|f| f.is_read_only());
    let effective_required = props.required || field_ctx.is_some_and(|f| f.is_required());

    let extracted = extract_aria_invalid_and_describedby(props.attributes);
    let (attr_labelledby, attr_label, rest_attrs) = extract_aria_label_attrs(extracted.rest);

    let field_describedby = field_ctx.and_then(|f| f.aria_describedby(None));
    let field_labelledby = if let Some(ctrl_ctx) = control_ctx {
        ctrl_ctx.mounted_label_id().or_else(|| {
            field_ctx
                .filter(|f| !f.is_fieldset())
                .and_then(|f| f.aria_labelledby())
        })
    } else {
        field_ctx.and_then(|f| f.aria_labelledby())
    };
    let (effective_invalid, effective_describedby) = resolve_invalid_and_describedby(
        props.invalid,
        extracted.aria_invalid,
        field_ctx.map(|f| f.is_invalid()),
        false,
        props.aria_describedby.as_deref(),
        extracted.aria_describedby.as_deref(),
        field_describedby.as_deref(),
    );
    let effective_labelledby = props
        .aria_labelledby
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or(attr_labelledby)
        .or(field_labelledby);
    let effective_label = props
        .aria_label
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or(attr_label);

    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let scope_id = stable_id.into_owned();
    let scope = use_hook(|| ScopeHandle::root("otp-field").child(scope_id.clone()));
    let initial_rels = use_hook(|| OtpFieldRelationships::new(scope));
    let resolved_root_id = props
        .id
        .clone()
        .unwrap_or_else(|| initial_rels.root_id().to_string());

    let explicit_input_id = props.input_id.clone().filter(|id| !id.trim().is_empty());
    let resolved_input_id = if let Some(ref explicit) = explicit_input_id {
        if let Some(ctrl_ctx) = control_ctx {
            if !ctrl_ctx.is_explicit_id_locked() {
                ctrl_ctx.sync_control_id(explicit.clone());
            }
        } else if let Some(f_ctx) = field_ctx
            && !f_ctx.is_fieldset()
        {
            f_ctx.set_primary_control_id(Some(explicit.clone()));
        }
        explicit.clone()
    } else if let Some(ctrl_ctx) = control_ctx {
        ctrl_ctx.control_id()
    } else if let Some(f_ctx) = field_ctx
        && !f_ctx.is_fieldset()
    {
        f_ctx.resolved_control_id()
    } else {
        initial_rels.input_id().to_string()
    };

    let effective_max_length = props.length.unwrap_or(props.max_length).max(1);
    let (effective_pattern, effective_vt, effective_input_mode) =
        resolve_otp_field_pattern_and_mode(
            props.pattern.clone().into_option(),
            props.validation_type,
            props.input_mode,
        );
    let initial_value_for_reset = use_hook(|| {
        sanitize_pin_value(
            props
                .value
                .as_deref()
                .or(props.default_value.as_deref())
                .unwrap_or(""),
            effective_max_length,
            &effective_pattern,
        )
    });

    let mut runtime = use_otp_field_runtime_with_details(
        props.value.clone(),
        props.default_value.clone(),
        effective_max_length,
        effective_pattern,
        props.paste_transformer,
        props.on_value_change,
        props.on_value_change_details,
        props.on_complete,
        props.text_align,
        effective_input_mode,
        props.autocomplete,
        props.mask,
        props.mask_char,
        effective_disabled,
        effective_read_only,
        effective_required,
        props.auto_focus,
        props.placeholder.clone(),
        effective_name.clone(),
        props.form.clone(),
        scope_id,
        resolved_root_id.clone(),
        resolved_input_id.clone(),
    );
    runtime.normalize_value.set(props.normalize_value);
    runtime.on_value_complete.set(props.on_value_complete);
    runtime.on_value_invalid.set(props.on_value_invalid);
    sync_signal(&mut runtime.validation_type, Some(effective_vt));
    sync_signal(&mut runtime.auto_submit, props.auto_submit);
    sync_signal(&mut runtime.invalid, effective_invalid);
    sync_signal(&mut runtime.aria_describedby, effective_describedby);
    sync_signal(&mut runtime.aria_labelledby, effective_labelledby);
    sync_signal(&mut runtime.aria_label, effective_label.clone());

    let agent_label = effective_label
        .clone()
        .or_else(|| effective_name.clone())
        .unwrap_or_else(|| resolved_root_id.clone());
    let agent_rt_surface = runtime.clone();
    let agent_rt_dispatch = runtime.clone();
    let agent_rt_reader = runtime.clone();
    use_agent_surface(
        props.agent.as_ref(),
        SurfaceMetaDefaults::new().with_secret(true),
        || {
            let mut snap = ComponentSnapshot::new()
                .with_field(
                    "value",
                    SnapshotValue::text(agent_rt_surface.value.peek().clone()),
                )
                .with_field(
                    "max_length",
                    SnapshotValue::Int(effective_max_length as i64),
                );
            if effective_read_only {
                snap = snap.with_field("read_only", SnapshotValue::Bool(true));
            }
            let actions = if effective_read_only {
                Vec::new()
            } else {
                vec![
                    ActionDescriptor::new("set", "Set PIN input value", true),
                    ActionDescriptor::new("clear", "Clear PIN input value", false),
                ]
            };
            AgentSurface::new("otp-field", agent_label)
                .with_disabled(effective_disabled)
                .with_snapshot(snap)
                .with_actions(actions)
        },
        || {
            Rc::new(move |dispatch| {
                if effective_read_only {
                    return DispatchExecResult::ok().with_host_error("otp-field is read-only");
                }
                let mut rt = agent_rt_dispatch.clone();
                match dispatch.action.as_str() {
                    "set" => {
                        let Some(SnapshotValue::Text(raw)) = dispatch.args.get("value") else {
                            return DispatchExecResult::ok()
                                .with_host_error("missing or invalid string argument 'value'");
                        };
                        let max_len = *rt.max_length.peek();
                        let pat = rt.pattern.borrow().clone();
                        let sanitized = sanitize_pin_value(raw, max_len, &pat);
                        let outcome = rt.commit_value_with_context(sanitized, dispatch.ctx);
                        DispatchExecResult::ok().with_canceled(outcome.is_canceled())
                    }
                    "clear" => {
                        let outcome = rt.commit_value_with_context(String::new(), dispatch.ctx);
                        DispatchExecResult::ok().with_canceled(outcome.is_canceled())
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unknown otp-field action '{other}'")),
                }
            })
        },
        || {
            Rc::new(move || {
                let mut snap = ComponentSnapshot::new()
                    .with_field(
                        "value",
                        SnapshotValue::text(
                            agent_rt_reader
                                .value_ctl
                                .try_peek_cloned()
                                .unwrap_or_default(),
                        ),
                    )
                    .with_field(
                        "max_length",
                        SnapshotValue::Int(*agent_rt_reader.max_length.peek() as i64),
                    );
                if effective_read_only {
                    snap = snap.with_field("read_only", SnapshotValue::Bool(true));
                }
                snap
            })
        },
    );

    let mut on_focus_slot = use_hook(|| CopyValue::new(props.on_focus));
    on_focus_slot.set(props.on_focus);
    let mut on_blur_slot = use_hook(|| CopyValue::new(props.on_blur));
    on_blur_slot.set(props.on_blur);

    // Controlled edge-transition `on_complete` observer (runs post-render).
    use_effect({
        let runtime = runtime.clone();
        move || {
            let current = (runtime.value)();
            let max_len = (runtime.max_length)();
            runtime.check_and_fire_on_complete(&current, max_len);
        }
    });

    // Optional autofocus on mount when enabled.
    let did_autofocus = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(false)));
    use_effect({
        let input_id = resolved_input_id.clone();
        let auto_focus = props.auto_focus;
        let disabled = effective_disabled;
        let did_autofocus = std::rc::Rc::clone(&did_autofocus);
        move || {
            if auto_focus && !disabled && !did_autofocus.get() {
                did_autofocus.set(true);
                if !is_element_focused_by_id(&input_id) {
                    focus_element_by_id(&input_id);
                }
            }
        }
    });

    let mut reset_runtime = runtime.clone();
    let reset_initial = initial_value_for_reset;
    let (_should_render_hidden, reset_epoch) = use_form_control_sync_with_epoch(
        &resolved_input_id,
        effective_name.as_deref(),
        props.form.as_deref(),
        move || {
            reset_runtime.reset_to(&reset_initial);
        },
    );

    use_context_provider(|| OtpFieldContext {
        runtime: runtime.clone(),
    });

    let snapshot = runtime.snapshot();
    let root_attrs = runtime.root_attributes(Some(resolved_root_id));
    let input_attrs = runtime.input_attributes();

    let body = if let Some(ref render_children) = props.render_children {
        render_children.call(snapshot)
    } else {
        props.children
    };

    let input_class = props
        .input_class
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let overlay_input = rsx! {
        for epoch in [reset_epoch] {
            input {
                key: "{epoch}",
                id: "{input_attrs.id}",
                class: input_class,
                r#type: "{input_attrs.r#type}",
                autocomplete: "{input_attrs.autocomplete}",
                inputmode: "{input_attrs.inputmode}",
                pattern: input_attrs.pattern,
                maxlength: "{input_attrs.maxlength}",
                value: "{input_attrs.value}",
                placeholder: input_attrs.placeholder.as_deref(),
                disabled: input_attrs.disabled,
                readonly: input_attrs.readonly,
                required: input_attrs.required,
                autofocus: input_attrs.autofocus,
                name: input_attrs.name.as_deref(),
                form: input_attrs.form.as_deref(),
                aria_invalid: input_attrs.aria_invalid,
                aria_describedby: input_attrs.aria_describedby.as_deref(),
                aria_labelledby: input_attrs.aria_labelledby.as_deref(),
                aria_label: input_attrs.aria_label.as_deref(),
                style: "{input_attrs.style}",
                "data-invalid": input_attrs.data_invalid,
                "data-monoxus-otp-field-input": "{input_attrs.data_monoxus_otp_field_input}",
                "data-otp-field-input-mss": input_attrs.data_otp_field_input_mss.as_deref(),
                "data-otp-field-input-mse": input_attrs.data_otp_field_input_mse.as_deref(),
                onfocus: {
                    let mut runtime = runtime.clone();
                    move |evt: FocusEvent| {
                        runtime.handle_focus();
                        if let Some(handler) = on_focus_slot.try_read().ok().and_then(|s| *s) {
                            handler.call(evt);
                        }
                    }
                },
                onblur: {
                    let mut runtime = runtime.clone();
                    move |evt: FocusEvent| {
                        runtime.handle_blur();
                        if let Some(handler) = on_blur_slot.try_read().ok().and_then(|s| *s) {
                            handler.call(evt);
                        }
                    }
                },
                onmouseenter: {
                    let mut runtime = runtime.clone();
                    move |_| runtime.is_hovering.set(true)
                },
                onmouseleave: {
                    let mut runtime = runtime.clone();
                    move |_| runtime.is_hovering.set(false)
                },
                onkeydown: {
                    let mut runtime = runtime.clone();
                    move |evt: KeyboardEvent| {
                        let mods = evt.modifiers();
                        let ctrl_or_meta = mods.contains(Modifiers::CONTROL) || mods.contains(Modifiers::META);
                        let shift = mods.contains(Modifiers::SHIFT);
                        if runtime.handle_keydown(&evt.key(), ctrl_or_meta, shift, evt.data().is_composing()) {
                            evt.prevent_default();
                        }
                    }
                },
                onkeyup: {
                    let mut runtime = runtime.clone();
                    move |_| runtime.sync_selection_from_dom()
                },
                onpointerdown: {
                    let mut runtime = runtime.clone();
                    let input_id = input_attrs.id.clone();
                    move |evt: PointerEvent| {
                        let coords = evt.data().client_coordinates();
                        if runtime.handle_pointer_down(coords.x, coords.y) {
                            evt.prevent_default();
                            if !is_element_focused_by_id(&input_id) {
                                focus_element_by_id(&input_id);
                            }
                        }
                    }
                },
                onpointermove: {
                    let mut runtime = runtime.clone();
                    move |evt: PointerEvent| {
                        let coords = evt.data().client_coordinates();
                        let buttons_held = !evt.data().held_buttons().is_empty();
                        if runtime.handle_pointer_move(coords.x, coords.y, buttons_held) {
                            evt.prevent_default();
                        }
                    }
                },
                onpointerup: {
                    let mut runtime = runtime.clone();
                    move |evt: PointerEvent| {
                        let coords = evt.data().client_coordinates();
                        runtime.handle_pointer_up(coords.x, coords.y);
                    }
                },
                onpaste: {
                    let mut runtime = runtime.clone();
                    move |evt: ClipboardEvent| {
                        if let Some(text) = evt.data().data_transfer().get_as_text() {
                            evt.prevent_default();
                            runtime.handle_paste(&text);
                        }
                    }
                },
                oninput: {
                    let mut runtime = runtime.clone();
                    move |evt: FormEvent| runtime.handle_input(evt.value())
                },
            }
        }
    };

    let mut base = Vec::with_capacity(11);
    base.push(Attribute::new("id", root_attrs.id, None, false));
    if !root_attrs.style.is_empty() {
        base.push(Attribute::new("style", root_attrs.style, None, false));
    }
    push_attr_opt(&mut base, "aria-disabled", root_attrs.aria_disabled);
    push_attr_opt(&mut base, "data-disabled", root_attrs.data_disabled);
    push_attr_opt(&mut base, "data-invalid", root_attrs.data_invalid);
    push_attr_opt(&mut base, "data-complete", root_attrs.data_complete);
    push_attr_opt(&mut base, "data-focused", root_attrs.data_focused);
    push_attr_opt(&mut base, "data-filled", root_attrs.data_filled);
    push_attr_opt(&mut base, "data-readonly", root_attrs.data_readonly);
    push_attr_opt(&mut base, "data-required", root_attrs.data_required);
    base.push(Attribute::new(
        "data-monoxus-otp-field-root",
        root_attrs.data_monoxus_otp_field_root,
        None,
        false,
    ));

    let mut user = collect_user_attrs(props.class, props.style, rest_attrs);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return rsx! {
            {child.call(merged)}
            {overlay_input}
        };
    }

    rsx! {
        div {
            ..merged,
            {body}
            {overlay_input}
        }
    }
}

pub use OtpFieldRoot as OtpField;
