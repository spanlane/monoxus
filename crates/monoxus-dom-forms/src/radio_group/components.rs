use std::borrow::Cow;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_core::field::{try_use_field_context, try_use_field_item_context};
use ui_sdk::kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource};

use monoxus_dom_foundation::agent::{
    ActionDescriptor, AgentHints, AgentSurface, ComponentSnapshot, DispatchExecResult,
    SnapshotValue, SurfaceMetaDefaults, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    browser::focus::use_composite_focus_out,
    compose::{
        MergePropsConfig, collect_user_attrs, extract_aria_invalid_and_describedby, merge_props,
        merge_props_with_config, push_attr_opt, push_event_handler,
        resolve_invalid_and_describedby,
    },
    form::{HiddenFormInput, HiddenInputKind, use_form_control_sync_with_epoch},
    keyboard::{NavKey, is_enter_key, translate_nav_key},
    overlay::use_presence_with_keep_mounted,
    roving_focus::{RovingItemMeta, use_roving_focus_item},
    shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
    state::{ControllableConfig, sync_signal, use_controllable_signal_config},
};

use super::{
    relationships::RadioGroupRelationships,
    runtime::{RadioGroupRuntime, use_radio_group_runtime},
    types::RadioGroupOrientation,
};

#[derive(Clone)]
pub struct RadioGroupContext {
    pub runtime: RadioGroupRuntime,
}

pub fn use_radio_group_context() -> RadioGroupContext {
    use_context::<RadioGroupContext>()
}

pub fn try_use_radio_group_context() -> Option<RadioGroupContext> {
    try_consume_context::<RadioGroupContext>()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioGroupItemContext {
    pub id: String,
    pub value: String,
    pub disabled: bool,
    pub(crate) disabled_sig: Signal<bool>,
    pub(crate) read_only_sig: Signal<bool>,
    pub(crate) required_sig: Signal<bool>,
}

impl RadioGroupItemContext {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn is_disabled(&self) -> bool {
        *self.disabled_sig.read()
    }

    pub fn is_read_only(&self) -> bool {
        *self.read_only_sig.read()
    }

    pub fn is_required(&self) -> bool {
        *self.required_sig.read()
    }
}

pub fn use_radio_group_item_context() -> RadioGroupItemContext {
    use_context::<RadioGroupItemContext>()
}

pub fn try_use_radio_group_item_context() -> Option<RadioGroupItemContext> {
    try_consume_context::<RadioGroupItemContext>()
}

#[derive(Props, Clone, PartialEq)]
pub struct RadioGroupRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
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
    #[props(default)]
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub orientation: Option<RadioGroupOrientation>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default = Some(String::from("off")), into)]
    pub autocomplete: Option<String>,
    #[props(default, into)]
    pub role: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn RadioGroupRoot(props: RadioGroupRootProps) -> Element {
    let field_ctx = try_use_field_context();
    let effective_name = props
        .name
        .clone()
        .or_else(|| field_ctx.and_then(|f| f.name()));
    let effective_disabled = props.disabled || field_ctx.is_some_and(|f| f.is_disabled());
    let effective_required = props.required || field_ctx.is_some_and(|f| f.is_required());
    let effective_read_only = props.read_only || field_ctx.is_some_and(|f| f.is_read_only());

    let resolved_dir = use_direction_context(props.dir);
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let scope_id = stable_id.into_owned();
    let resolved_id = props.id.clone().unwrap_or_else(|| {
        let scope = ScopeHandle::root("radio-group").child(scope_id.clone());
        RadioGroupRelationships::new(scope).root_id().to_string()
    });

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

    let controlled_val = props.value.clone().map(|v| (!v.is_empty()).then_some(v));
    let default_val = props.default_value.clone().filter(|v| !v.is_empty());
    let prev_controlled_val = use_hook(|| CopyValue::new(controlled_val.clone()));

    let on_value_change_opt = props.on_value_change.map(|cb| {
        EventHandler::new(move |val: Option<String>| {
            if let Some(v) = val
                && !v.is_empty()
            {
                cb.call(v);
            }
        })
    });
    let on_value_change_details_opt = props.on_value_change_details.map(|cb| {
        EventHandler::new(move |ev: ChangeEvent<Option<String>>| {
            let str_val = ev.value().clone().unwrap_or_default();
            let child_ev = ChangeEvent::new(str_val, ev.to_context());
            cb.call(child_ev.clone());
            if child_ev.is_canceled() {
                ev.cancel();
            }
            if child_ev.is_propagation_allowed() {
                ev.allow_propagation();
            }
        })
    });

    let value_ctl = use_controllable_signal_config(
        ControllableConfig::new(controlled_val.clone(), default_val.clone())
            .with_explicit_default(props.default_value.is_some())
            .with_on_change(on_value_change_opt)
            .with_on_change_details(on_value_change_details_opt)
            .with_component("RadioGroupRoot")
            .with_prop("value"),
    );
    let initial_val_for_reset = use_hook(|| {
        controlled_val
            .clone()
            .unwrap_or_else(|| default_val.clone())
    });

    let mut runtime = use_radio_group_runtime(
        value_ctl,
        initial_val_for_reset.clone(),
        props.orientation,
        resolved_dir,
        props.loop_focus,
        effective_disabled,
        effective_required,
        effective_read_only,
        effective_name.clone(),
        props.form.clone(),
        props.autocomplete.clone(),
        scope_id,
        resolved_id.clone(),
        false,
        props.on_value_change,
    );
    sync_signal(&mut runtime.invalid, effective_invalid);

    if value_ctl.is_controlled() {
        let mut prev_slot = prev_controlled_val;
        if prev_slot.try_read().is_ok_and(|p| *p != controlled_val) {
            prev_slot.set(controlled_val.clone());
            runtime
                .roving
                .set_current_tab_stop(controlled_val.flatten());
        }
    }

    let reset_runtime = runtime.clone();
    let reset_initial = initial_val_for_reset;
    let (should_render_hidden, reset_epoch) = use_form_control_sync_with_epoch(
        &resolved_id,
        effective_name.as_deref(),
        props.form.as_deref(),
        move || {
            reset_runtime.reset_to(reset_initial.clone());
        },
    );
    sync_signal(
        &mut runtime.should_render_hidden_inputs,
        should_render_hidden,
    );
    sync_signal(&mut runtime.reset_epoch, reset_epoch);

    use_context_provider(|| RadioGroupContext {
        runtime: runtime.clone(),
    });

    let agent_label = effective_name
        .clone()
        .unwrap_or_else(|| resolved_id.clone());
    let agent_rt_dispatch = runtime.clone();
    let agent_rt_reader = runtime.clone();
    use_agent_surface(
        props.agent.as_ref(),
        SurfaceMetaDefaults::new(),
        || {
            let cur_val = runtime.value.peek().clone();
            let mut snap = ComponentSnapshot::new().with_field(
                "value",
                cur_val.map_or(SnapshotValue::Null, SnapshotValue::Text),
            );
            if effective_read_only {
                snap = snap.with_field("read_only", SnapshotValue::Bool(true));
            }
            let actions = if effective_read_only {
                Vec::new()
            } else {
                vec![
                    ActionDescriptor::new("select", "Select a radio option by value", true),
                    ActionDescriptor::new("set", "Set radio group value", true),
                ]
            };
            AgentSurface::new("radio-group", agent_label)
                .with_disabled(effective_disabled)
                .with_snapshot(snap)
                .with_actions(actions)
        },
        || {
            Rc::new(move |dispatch| {
                if effective_read_only {
                    return DispatchExecResult::ok().with_host_error("radio-group is read-only");
                }
                match dispatch.action.as_str() {
                    "select" | "set" => {
                        let Some(SnapshotValue::Text(val)) = dispatch.args.get("value") else {
                            return DispatchExecResult::ok()
                                .with_host_error("missing or invalid string argument 'value'");
                        };
                        if val.is_empty() {
                            return DispatchExecResult::ok()
                                .with_host_error("argument 'value' must be non-empty");
                        }
                        let outcome = agent_rt_dispatch.check_item_with_context(val, dispatch.ctx);
                        let mut res = DispatchExecResult::ok().with_canceled(outcome.is_canceled());
                        if !outcome.is_canceled() {
                            res = res.with_expected("value", SnapshotValue::text(val.clone()));
                        }
                        res
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unknown radio-group action '{other}'")),
                }
            })
        },
        || {
            Rc::new(move || {
                let cur_val = agent_rt_reader.value_ctl.try_peek_cloned().flatten();
                let mut snap = ComponentSnapshot::new().with_field(
                    "value",
                    cur_val.map_or(SnapshotValue::Null, SnapshotValue::Text),
                );
                if effective_read_only {
                    snap = snap.with_field("read_only", SnapshotValue::Bool(true));
                }
                snap
            })
        },
    );

    let (handle_focus_in, handle_focus_out) =
        use_composite_focus_out(vec![resolved_id.clone()], props.on_focus_out);

    let field_labelledby = field_ctx.and_then(|f| f.aria_labelledby());
    let root_attrs = runtime
        .root_attributes(None)
        .with_invalid(effective_invalid)
        .with_aria_describedby(effective_describedby)
        .with_aria_labelledby(field_labelledby);
    let resolved_role = props
        .role
        .clone()
        .unwrap_or_else(|| root_attrs.role().to_string());

    let mut base = Vec::with_capacity(20);
    base.push(Attribute::new("id", resolved_id, None, false));
    base.push(Attribute::new("role", resolved_role, None, false));
    base.push(Attribute::new("dir", root_attrs.dir, None, false));
    push_attr_opt(&mut base, "aria-orientation", root_attrs.aria_orientation);
    push_attr_opt(&mut base, "aria-required", root_attrs.aria_required);
    push_attr_opt(&mut base, "aria-disabled", root_attrs.aria_disabled);
    push_attr_opt(&mut base, "aria-readonly", root_attrs.aria_readonly);
    push_attr_opt(&mut base, "aria-invalid", root_attrs.aria_invalid);
    push_attr_opt(&mut base, "aria-describedby", root_attrs.aria_describedby);
    push_attr_opt(&mut base, "aria-labelledby", root_attrs.aria_labelledby);
    push_attr_opt(&mut base, "data-orientation", root_attrs.data_orientation);
    push_attr_opt(&mut base, "data-disabled", root_attrs.data_disabled);
    push_attr_opt(&mut base, "data-required", root_attrs.data_required);
    push_attr_opt(&mut base, "data-readonly", root_attrs.data_readonly);
    push_attr_opt(&mut base, "data-invalid", root_attrs.data_invalid);
    base.push(Attribute::new(
        "data-radio-group-root",
        root_attrs.data_radio_group_root,
        None,
        false,
    ));
    push_event_handler(&mut base, "onfocusin", Some(handle_focus_in));
    push_event_handler(&mut base, "onfocusout", Some(handle_focus_out));

    let user = collect_user_attrs(props.class, props.style, extracted.rest);
    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &["onfocusin", "onfocusout"],
        },
    );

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

pub use RadioGroupRoot as RadioGroup;

#[derive(Props, Clone, PartialEq)]
pub struct RadioGroupItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(into)]
    pub value: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default = false)]
    pub required: bool,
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
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn RadioGroupItem(props: RadioGroupItemProps) -> Element {
    let group_ctx = use_radio_group_context();
    let field_item_ctx = try_use_field_item_context();
    let runtime = group_ctx.runtime.clone();

    let item_id = props
        .id
        .clone()
        .unwrap_or_else(|| runtime.state().relationships().item_id(&props.value));
    let hidden_input_id = runtime
        .state()
        .relationships()
        .hidden_input_id(&props.value);
    let item_disabled_flag = props.disabled || field_item_ctx.is_some_and(|fi| fi.is_disabled());
    let effective_disabled = runtime.is_item_disabled(item_disabled_flag);
    let effective_read_only = runtime.is_item_read_only(props.read_only);
    let effective_required = runtime.is_item_required(props.required);
    let is_checked = runtime.is_item_checked(&props.value);

    use_roving_focus_item(
        runtime.roving,
        &props.value,
        RovingItemMeta::new(item_id.clone(), !effective_disabled, is_checked),
    );

    let mut item_disabled_sig = use_signal(|| effective_disabled);
    sync_signal(&mut item_disabled_sig, effective_disabled);
    let mut item_read_only_sig = use_signal(|| props.read_only);
    sync_signal(&mut item_read_only_sig, props.read_only);
    let mut item_required_sig = use_signal(|| props.required);
    sync_signal(&mut item_required_sig, props.required);

    use_context_provider(|| RadioGroupItemContext {
        id: item_id.clone(),
        value: props.value.clone(),
        disabled: effective_disabled,
        disabled_sig: item_disabled_sig,
        read_only_sig: item_read_only_sig,
        required_sig: item_required_sig,
    });

    let item_attrs = runtime
        .item_attributes_with_options(
            &props.value,
            Some(item_id.clone()),
            item_disabled_flag,
            props.read_only,
            props.required,
            props.native_button,
        )
        .with_invalid(runtime.is_invalid());

    let button_type = item_attrs.button_type();
    let aria_disabled = item_attrs.aria_disabled();
    let native_disabled = item_attrs.native_disabled();
    let mut base = Vec::with_capacity(22);
    base.push(Attribute::new("id", item_attrs.id, None, false));
    push_attr_opt(&mut base, "type", button_type);
    base.push(Attribute::new("role", item_attrs.role, None, false));
    base.push(Attribute::new(
        "aria-checked",
        item_attrs.aria_checked,
        None,
        false,
    ));
    push_attr_opt(&mut base, "aria-readonly", item_attrs.aria_readonly);
    push_attr_opt(&mut base, "aria-disabled", aria_disabled);
    base.push(Attribute::new("tabindex", item_attrs.tabindex, None, false));
    if native_disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    base.push(Attribute::new(
        "data-state",
        item_attrs.data_state.as_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-checked", item_attrs.data_checked);
    push_attr_opt(&mut base, "data-unchecked", item_attrs.data_unchecked);
    push_attr_opt(&mut base, "data-disabled", item_attrs.data_disabled);
    push_attr_opt(&mut base, "data-required", item_attrs.data_required);
    push_attr_opt(&mut base, "data-readonly", item_attrs.data_readonly);
    push_attr_opt(&mut base, "data-invalid", item_attrs.data_invalid);
    push_attr_opt(&mut base, "data-orientation", item_attrs.data_orientation);
    base.push(Attribute::new(
        "data-value",
        item_attrs.data_value,
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-radio-group-item",
        item_attrs.data_radio_group_item,
        None,
        false,
    ));

    {
        let runtime = runtime.clone();
        let val = props.value.clone();
        push_event_handler(
            &mut base,
            "onclick",
            Some(EventHandler::new(move |_evt: MouseEvent| {
                if !effective_disabled && !effective_read_only {
                    runtime.check_item_with_context(
                        &val,
                        ChangeContext::new(ChangeReason::Selection, ChangeSource::Mouse),
                    );
                }
            })),
        );
    }
    {
        let runtime = runtime.clone();
        let val = props.value.clone();
        let native_button = props.native_button;
        push_event_handler(
            &mut base,
            "onkeydown",
            Some(EventHandler::new(move |evt: KeyboardEvent| {
                if effective_disabled {
                    return;
                }
                if is_enter_key(&evt.key()) {
                    // RG-5: Enter suppression on RadioGroupItem
                    evt.prevent_default();
                    return;
                }
                if !native_button && matches!(translate_nav_key(&evt.key()), Some(NavKey::Space)) {
                    evt.prevent_default();
                    if !effective_read_only {
                        runtime.check_item_with_context(
                            &val,
                            ChangeContext::new(ChangeReason::Selection, ChangeSource::Keyboard),
                        );
                    }
                    return;
                }
                // RG-3, D-5: Directional roving navigation with immediate auto-selection
                let on_focused = if !effective_read_only {
                    let rt = runtime.clone();
                    Some(move |next_key: &str| {
                        rt.check_item_with_context(
                            next_key,
                            ChangeContext::new(ChangeReason::Navigation, ChangeSource::Keyboard),
                        );
                    })
                } else {
                    None
                };
                runtime.roving.handle_keydown(Some(&val), &evt, on_focused);
            })),
        );
    }
    {
        let runtime = runtime.clone();
        let val = props.value.clone();
        push_event_handler(
            &mut base,
            "onfocus",
            Some(EventHandler::new(move |_evt: FocusEvent| {
                // RG-4: Tab / pointer / programmatic focus updates current_tab_stop WITHOUT auto-selecting
                runtime.roving.handle_item_focus(&val, !effective_disabled);
            })),
        );
    }

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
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

    let should_render_hidden = (runtime.should_render_hidden_inputs)();
    let reset_epoch = (runtime.reset_epoch)();
    let group_name = (runtime.name)();
    let group_form = (runtime.form)();
    let group_autocomplete = (runtime.autocomplete)();

    let item_el = if let Some(child) = props.child {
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

    rsx! {
        {item_el}
        if should_render_hidden {
            HiddenFormInput {
                id: hidden_input_id,
                kind: HiddenInputKind::Radio,
                name: group_name,
                value: props.value.clone(),
                checked: is_checked,
                disabled: effective_disabled,
                required: effective_required,
                read_only: effective_read_only,
                form: group_form,
                autocomplete: group_autocomplete,
                focus_target_id: item_id,
                reset_epoch: reset_epoch,
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct RadioGroupIndicatorProps {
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
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn RadioGroupIndicator(props: RadioGroupIndicatorProps) -> Element {
    let group_ctx = use_radio_group_context();
    let item_ctx = use_radio_group_item_context();

    let is_checked = group_ctx.runtime.is_item_checked(&item_ctx.value);
    let keep = props.keep_mounted || props.force_mount;
    let base_attrs = group_ctx.runtime.indicator_attributes_with_options(
        &item_ctx.value,
        props.id.clone(),
        item_ctx.is_disabled(),
        item_ctx.is_read_only(),
        item_ctx.is_required(),
    );

    let presence = use_presence_with_keep_mounted(is_checked, &base_attrs.id, true, keep, None);

    if !presence.should_render() {
        return rsx! {};
    }

    let attrs = base_attrs
        .with_starting_style(presence.data_starting_style().is_some())
        .with_ending_style(presence.data_ending_style().is_some());

    let base_style = attrs.style();
    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new("id", attrs.id, None, false));
    if !base_style.is_empty() {
        base.push(Attribute::new("style", base_style, None, false));
    }
    base.push(Attribute::new(
        "data-state",
        attrs.data_state.as_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-checked", attrs.data_checked);
    push_attr_opt(&mut base, "data-unchecked", attrs.data_unchecked);
    push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    push_attr_opt(&mut base, "data-required", attrs.data_required);
    push_attr_opt(&mut base, "data-readonly", attrs.data_readonly);
    push_attr_opt(&mut base, "data-invalid", attrs.data_invalid);
    push_attr_opt(&mut base, "data-starting-style", attrs.data_starting_style);
    push_attr_opt(&mut base, "data-ending-style", attrs.data_ending_style);
    push_attr_opt(&mut base, "data-orientation", attrs.data_orientation);
    base.push(Attribute::new(
        "data-radio-group-indicator",
        attrs.data_radio_group_indicator,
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
