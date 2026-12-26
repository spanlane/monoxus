use std::borrow::Cow;
use std::rc::Rc;

use dioxus::core::AttributeValue;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use monoxus_core::field::{try_use_field_context, try_use_field_control_context};
use ui_sdk::agent::{
    ActionDescriptor, ActionDispatch, AgentHints, AgentSurface, ComponentSnapshot, SnapshotValue,
};
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::agent::{
    DispatchExecResult, SurfaceMetaDefaults, cancel_current_agent_action, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    browser::focus::use_composite_focus_out,
    compose::{
        collect_user_attrs, extract_aria_invalid_and_describedby, merge_props, push_attr_opt,
        push_bool_data_attr, push_event_handler, resolve_invalid_and_describedby,
    },
    shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
    state::{ControllableConfig, use_controllable_signal_config},
};

use super::{
    hidden_input::SelectHiddenInput,
    runtime::use_select_runtime_controllable,
    state::Select,
    types::{SelectContext, SelectItemData, SelectMode},
};

fn extract_aria_labelledby(attrs: Vec<Attribute>) -> (Option<String>, Vec<Attribute>) {
    let has_target = attrs
        .iter()
        .any(|attr| attr.namespace.is_none() && attr.name == "aria-labelledby");
    if !has_target {
        return (None, attrs);
    }
    let mut found: Option<String> = None;
    let mut rest = Vec::with_capacity(attrs.len());
    for attr in attrs {
        if attr.namespace.is_none() && attr.name == "aria-labelledby" {
            match attr.value {
                AttributeValue::Text(text) => {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        found = Some(trimmed.to_owned());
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
    (found, rest)
}

#[derive(Clone, PartialEq, Props)]
pub struct SelectRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub mode: SelectMode,
    #[props(default = false)]
    pub multiple: bool,
    #[props(default = true)]
    pub modal: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default = true)]
    pub highlight_item_on_hover: bool,
    #[props(default)]
    pub on_item_highlighted: Option<EventHandler<Option<String>>>,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub values: Option<Vec<String>>,
    #[props(default)]
    pub default_values: Option<Vec<String>>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_value_change: Option<EventHandler<Option<String>>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<Option<String>>>>,
    #[props(default)]
    pub on_values_change: Option<EventHandler<Vec<String>>>,
    #[props(default)]
    pub on_values_change_details: Option<EventHandler<ChangeEvent<Vec<String>>>>,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    #[props(default = false)]
    pub allow_deselect: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default, into)]
    pub autocomplete: Option<String>,
    #[props(default)]
    pub items: Option<Vec<SelectItemData>>,
    #[props(default = false)]
    pub loop_selection: bool,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[component]
pub fn SelectRoot(props: SelectRootProps) -> Element {
    let SelectRootProps {
        id,
        mode,
        multiple,
        modal,
        read_only,
        highlight_item_on_hover,
        on_item_highlighted,
        value,
        default_value,
        values,
        default_values,
        open,
        default_open,
        on_value_change,
        on_value_change_details,
        on_values_change,
        on_values_change_details,
        on_open_change,
        on_open_change_details,
        on_open_change_complete,
        on_focus_out,
        allow_deselect,
        disabled,
        required,
        invalid,
        name,
        form,
        autocomplete,
        items,
        loop_selection,
        dir,
        agent,
        children,
    } = props;

    let field_ctx = try_use_field_context();
    let effective_mode = if multiple { SelectMode::Multiple } else { mode };
    let effective_name = name.clone().or_else(|| field_ctx.and_then(|f| f.name()));
    let effective_disabled = disabled || field_ctx.is_some_and(|f| f.is_disabled());
    let effective_required = required || field_ctx.is_some_and(|f| f.is_required());
    let effective_read_only = read_only || field_ctx.is_some_and(|f| f.is_read_only());

    let root_invalid_override = invalid;
    let effective_root_invalid = root_invalid_override
        .or_else(|| field_ctx.map(|f| f.is_invalid()))
        .unwrap_or(false);

    let value_ctl = use_controllable_signal_config(
        ControllableConfig::new(value.clone().map(Some), default_value.clone())
            .with_explicit_default(default_value.is_some())
            .with_on_change(on_value_change)
            .with_on_change_details(on_value_change_details)
            .with_component("SelectRoot")
            .with_prop("value"),
    );
    let values_ctl = use_controllable_signal_config(
        ControllableConfig::new(values.clone(), default_values.clone().unwrap_or_default())
            .with_explicit_default(default_values.is_some())
            .with_on_change(on_values_change)
            .with_on_change_details(on_values_change_details)
            .with_component("SelectRoot")
            .with_prop("values"),
    );
    let open_ctl = use_controllable_signal_config(
        ControllableConfig::new(open, default_open)
            .with_explicit_default(default_open)
            .with_on_change(on_open_change)
            .with_on_change_details(on_open_change_details)
            .with_component("SelectRoot")
            .with_prop("open"),
    );

    let scope_id = use_stable_id(id.clone().map(Cow::Owned));
    let is_value_controlled = value.is_some();
    let is_values_controlled = values.is_some();
    let current_val = value_ctl.get();
    let current_vals = values_ctl.get();
    let current_open = open_ctl.get();

    let mut select_def = Select::new(ScopeHandle::root("select").child(scope_id))
        .with_mode(effective_mode)
        .with_allow_deselect(allow_deselect)
        .with_value_controlled(is_value_controlled)
        .with_values_controlled(is_values_controlled)
        .with_value(current_val)
        .with_default_value(default_value)
        .with_values(current_vals)
        .with_open(current_open)
        .with_disabled(effective_disabled)
        .with_required(effective_required)
        .with_loop(loop_selection);

    if let Some(dvals) = default_values {
        select_def = select_def.with_default_values(dvals);
    }
    if let Some(n) = effective_name.clone() {
        select_def = select_def.with_name(n);
    }
    if let Some(f) = form.clone() {
        select_def = select_def.with_form(f);
    }
    if let Some(ac) = autocomplete.clone() {
        select_def = select_def.with_autocomplete(ac);
    }
    if let Some(it) = items {
        select_def = select_def.with_items(it);
    }

    let resolved_dir = use_direction_context(dir);
    let runtime = use_select_runtime_controllable(
        select_def,
        value_ctl,
        values_ctl,
        open_ctl,
        on_open_change_complete,
        resolved_dir,
    );
    runtime.set_root_invalid_override(root_invalid_override);
    runtime.set_invalid(effective_root_invalid);
    runtime.set_modal(modal);
    runtime.set_read_only(effective_read_only);
    runtime.set_highlight_item_on_hover(highlight_item_on_hover);
    runtime.set_on_item_highlighted(on_item_highlighted);

    let (handle_focus_in, handle_focus_out) = use_composite_focus_out(
        vec![runtime.current_trigger_id(), runtime.current_content_id()],
        on_focus_out,
    );
    runtime.set_composite_focus_handlers(Some(handle_focus_in), Some(handle_focus_out));

    use_context_provider(|| SelectContext {
        runtime: runtime.clone(),
        name: effective_name.clone(),
    });

    let build_select_snapshot = {
        let rt = runtime.clone();
        move || {
            let is_open = rt.state.open.try_peek().map(|g| *g).unwrap_or(false);
            let item_list: Vec<String> = rt
                .state
                .items
                .try_peek()
                .map(|g| g.iter().map(|i| i.value.clone()).collect())
                .unwrap_or_default();
            let mut snap = ComponentSnapshot::new()
                .with_field("open", SnapshotValue::Bool(is_open))
                .with_field("read_only", SnapshotValue::Bool(effective_read_only))
                .with_items(item_list);
            match effective_mode {
                SelectMode::Single => {
                    let cur = rt.state.value.try_peek().ok().and_then(|g| g.clone());
                    snap = snap.with_field(
                        "value",
                        cur.map(SnapshotValue::Text).unwrap_or(SnapshotValue::Null),
                    );
                }
                SelectMode::Multiple => {
                    let cur = rt
                        .state
                        .values
                        .try_peek()
                        .map(|g| g.clone())
                        .unwrap_or_default();
                    snap = snap.with_field(
                        "values",
                        SnapshotValue::List(cur.into_iter().map(SnapshotValue::Text).collect()),
                    );
                }
            }
            snap
        }
    };

    let agent_label = effective_name
        .clone()
        .or_else(|| id.clone())
        .unwrap_or_else(|| String::from("Select"));
    let agent_rt = runtime.clone();
    let reader_snap = build_select_snapshot;
    use_agent_surface(
        agent.as_ref(),
        SurfaceMetaDefaults::new(),
        move || {
            let mut actions = vec![
                ActionDescriptor::new("open", "Open select popup", false),
                ActionDescriptor::new("close", "Close select popup", false),
            ];
            if !effective_read_only {
                actions.push(ActionDescriptor::new("select", "Select an option", true));
                actions.push(ActionDescriptor::new("set", "Set selected value", true));
                actions.push(ActionDescriptor::new("clear", "Clear selection", false));
            }
            AgentSurface::new("select", agent_label)
                .with_disabled(effective_disabled)
                .with_snapshot(build_select_snapshot())
                .with_actions(actions)
        },
        move || {
            Rc::new(
                move |dispatch: &ActionDispatch| match dispatch.action.as_str() {
                    "open" => {
                        let outcome = agent_rt.open_dropdown_with_context(dispatch.ctx);
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            DispatchExecResult::ok()
                        }
                    }
                    "close" => {
                        let outcome = agent_rt.close_dropdown_with_context(true, dispatch.ctx);
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            DispatchExecResult::ok()
                        }
                    }
                    "select" | "set" => {
                        if effective_read_only {
                            return DispatchExecResult::ok().with_host_error("select is read-only");
                        }
                        let outcome = match dispatch.args.get("value") {
                            Some(SnapshotValue::Text(v)) => {
                                if dispatch.action == "set" && effective_mode == SelectMode::Single {
                                    agent_rt.propose_single_value_with_context(
                                        Some(v.clone()),
                                        dispatch.ctx,
                                    )
                                } else {
                                    agent_rt.select_item_with_context(v, dispatch.ctx)
                                }
                            }
                            Some(SnapshotValue::Null) => match effective_mode {
                                SelectMode::Single => {
                                    agent_rt.propose_single_value_with_context(None, dispatch.ctx)
                                }
                                SelectMode::Multiple => agent_rt
                                    .propose_multiple_values_with_context(Vec::new(), dispatch.ctx),
                            },
                            Some(SnapshotValue::List(list)) => {
                                let vals: Vec<String> = list
                                    .iter()
                                    .filter_map(|v| match v {
                                        SnapshotValue::Text(s) => Some(s.clone()),
                                        _ => None,
                                    })
                                    .collect();
                                agent_rt.propose_multiple_values_with_context(vals, dispatch.ctx)
                            }
                            _ => {
                                return DispatchExecResult::ok()
                                    .with_host_error("missing or invalid `value` argument");
                            }
                        };
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            DispatchExecResult::ok()
                        }
                    }
                    "clear" => {
                        if effective_read_only {
                            return DispatchExecResult::ok().with_host_error("select is read-only");
                        }
                        let outcome = match effective_mode {
                            SelectMode::Single => {
                                agent_rt.propose_single_value_with_context(None, dispatch.ctx)
                            }
                            SelectMode::Multiple => agent_rt
                                .propose_multiple_values_with_context(Vec::new(), dispatch.ctx),
                        };
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            DispatchExecResult::ok()
                        }
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unsupported select action: {other}")),
                },
            )
        },
        move || Rc::new(reader_snap),
    );

    let eff_req = runtime.select().is_required() || effective_required;
    let eff_form = form.or_else(|| runtime.select().form().map(str::to_owned));
    let eff_auto = autocomplete.or_else(|| runtime.select().autocomplete().map(str::to_owned));

    rsx! {
        {children}
        if let Some(input_name) = effective_name.or_else(|| runtime.select().name().map(str::to_owned)) {
            SelectHiddenInput {
                name: input_name,
                value: runtime.value(),
                values: if runtime.select().is_multiple() { Some(runtime.values()) } else { None },
                disabled: runtime.is_disabled() || effective_disabled,
                required: eff_req,
                read_only: effective_read_only,
                form: eff_form,
                autocomplete: eff_auto,
                focus_target_id: Some(runtime.current_trigger_id()),
                reset_epoch: runtime.reset_epoch(),
            }
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct SelectTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn SelectTrigger(props: SelectTriggerProps) -> Element {
    let SelectTriggerProps {
        id,
        disabled,
        invalid,
        aria_describedby,
        aria_labelledby,
        on_blur,
        on_focus,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let ctx = use_context::<SelectContext>();
    let field_ctx = try_use_field_context();
    let control_ctx = try_use_field_control_context();

    let attr_explicit_id = attributes.iter().find_map(|attr| {
        if attr.namespace.is_none() && attr.name == "id" {
            match &attr.value {
                AttributeValue::Text(text) if !text.trim().is_empty() => Some(text.clone()),
                _ => None,
            }
        } else {
            None
        }
    });
    let explicit_id = id.filter(|s| !s.trim().is_empty()).or(attr_explicit_id);
    let resolved_trigger_id = if let Some(ref explicit) = explicit_id {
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
        ctx.runtime.default_trigger_id()
    };

    ctx.runtime.set_trigger_id(resolved_trigger_id.clone());
    let mut owned_trigger_id = use_hook(|| CopyValue::new(resolved_trigger_id.clone()));
    if owned_trigger_id
        .try_read()
        .is_ok_and(|cur| *cur != resolved_trigger_id)
    {
        owned_trigger_id.set(resolved_trigger_id.clone());
    }
    let drop_runtime = ctx.runtime.clone();
    use_drop(move || {
        let default_id = drop_runtime.default_trigger_id();
        if let Ok(owned) = owned_trigger_id.try_read()
            && drop_runtime
                .state
                .trigger_id
                .try_peek()
                .is_ok_and(|cur| *cur == *owned)
        {
            drop_runtime.set_trigger_id(default_id);
        }
    });

    let extracted = extract_aria_invalid_and_describedby(attributes);
    let (attr_labelledby, rest_attrs) = extract_aria_labelledby(extracted.rest);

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
    let field_read_only = ctx.runtime.is_read_only() || field_ctx.is_some_and(|f| f.is_read_only());

    let fallback_invalid = ctx
        .runtime
        .root_invalid_override()
        .or_else(|| field_ctx.map(|f| f.is_invalid()));
    let (effective_invalid, effective_describedby) = resolve_invalid_and_describedby(
        invalid,
        extracted.aria_invalid,
        fallback_invalid,
        false,
        aria_describedby.as_deref(),
        extracted.aria_describedby.as_deref(),
        field_describedby.as_deref(),
    );
    let effective_labelledby = aria_labelledby
        .filter(|s| !s.trim().is_empty())
        .or(attr_labelledby)
        .or_else(|| ctx.runtime.trigger_label_id())
        .or(field_labelledby);

    let mut on_blur_slot = use_hook(|| CopyValue::new(on_blur));
    on_blur_slot.set(on_blur);
    let mut on_focus_slot = use_hook(|| CopyValue::new(on_focus));
    on_focus_slot.set(on_focus);

    let attrs = ctx
        .runtime
        .trigger_attributes()
        .with_invalid(effective_invalid)
        .with_aria_describedby(effective_describedby)
        .with_aria_labelledby(effective_labelledby);

    let is_dis = disabled || attrs.is_disabled();
    let trigger_id = attrs.id().to_owned();
    let role_str = attrs.role();
    let aria_haspopup = attrs.aria_haspopup();
    let aria_expanded = attrs.aria_expanded();
    let aria_controls = attrs.aria_controls().map(str::to_owned);
    let aria_required = attrs.aria_required();
    let aria_invalid = attrs.aria_invalid();
    let aria_describedby_val = attrs.aria_describedby().map(str::to_owned);
    let aria_labelledby_val = attrs.aria_labelledby().map(str::to_owned);
    let data_state_str = attrs.data_state_str();
    let data_invalid = attrs.data_invalid();
    let data_placeholder_attr = attrs.data_placeholder_attr();
    let data_popup_open = attrs.data_popup_open();
    let data_popup_side = attrs.data_popup_side();
    let data_pressed = attrs.data_pressed();
    let data_required = attrs.data_required();
    let tabindex_str = if is_dis { "-1" } else { "0" };

    let mut base = Vec::with_capacity(28);
    base.push(Attribute::new("type", "button", None, false));
    base.push(Attribute::new("id", trigger_id, None, false));
    base.push(Attribute::new("role", role_str, None, false));
    base.push(Attribute::new("aria-haspopup", aria_haspopup, None, false));
    base.push(Attribute::new("aria-expanded", aria_expanded, None, false));
    push_attr_opt(&mut base, "aria-controls", aria_controls);
    push_attr_opt(&mut base, "aria-disabled", is_dis.then_some("true"));
    push_attr_opt(&mut base, "aria-required", aria_required);
    push_attr_opt(&mut base, "aria-invalid", aria_invalid);
    push_attr_opt(
        &mut base,
        "aria-readonly",
        field_read_only.then_some("true"),
    );
    push_attr_opt(&mut base, "aria-describedby", aria_describedby_val);
    push_attr_opt(&mut base, "aria-labelledby", aria_labelledby_val);
    base.push(Attribute::new("tabindex", tabindex_str, None, false));
    if is_dis {
        base.push(Attribute::new("disabled", true, None, false));
    }
    base.push(Attribute::new("data-state", data_state_str, None, false));
    push_attr_opt(&mut base, "data-popup-open", data_popup_open);
    push_attr_opt(&mut base, "data-popup-side", data_popup_side);
    push_attr_opt(&mut base, "data-pressed", data_pressed);
    push_bool_data_attr(&mut base, "data-disabled", is_dis);
    push_attr_opt(&mut base, "data-invalid", data_invalid);
    push_attr_opt(&mut base, "data-required", data_required);
    push_bool_data_attr(&mut base, "data-readonly", field_read_only);
    push_attr_opt(&mut base, "data-placeholder", data_placeholder_attr);
    if ctx.runtime.is_open() && ctx.runtime.is_modal() {
        base.push(Attribute::new("style", "pointer-events: auto;", None, false));
    }

    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new({
            let runtime = ctx.runtime.clone();
            move |evt: PointerEvent| {
                if is_dis {
                    return;
                }
                let is_touch = evt.pointer_type() == "touch";
                runtime.set_last_open_was_touch(is_touch);
                if runtime.is_open() {
                    runtime.set_trigger_opened_on_pointer_down(false);
                    runtime.clear_trigger_pointer_down_pos();
                    runtime.mark_pointer_dismiss();
                    return;
                }
                let is_primary_mouse = evt.pointer_type() == "mouse"
                    && evt
                        .trigger_button()
                        .is_none_or(|b| b == MouseButton::Primary)
                    && !evt.modifiers().ctrl();
                if is_primary_mouse {
                    evt.prevent_default();
                    let coords = evt.client_coordinates();
                    runtime.set_trigger_opened_on_pointer_down(true);
                    runtime.set_trigger_pointer_down_pos(Some((coords.x, coords.y)));
                    if !runtime.is_open() {
                        runtime.mark_trigger_open();
                    }
                    runtime.open_dropdown();
                } else {
                    runtime.set_trigger_opened_on_pointer_down(false);
                    runtime.clear_trigger_pointer_down_pos();
                }
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onpointerup",
        Some(EventHandler::new({
            let runtime = ctx.runtime.clone();
            move |evt: PointerEvent| {
                if is_dis || runtime.trigger_pointer_down_pos_untracked().is_none() {
                    return;
                }
                let coords = evt.client_coordinates();
                let exceeded = runtime.trigger_drag_exceeds_threshold(coords.x, coords.y);
                runtime.clear_trigger_pointer_down_pos();
                if exceeded && runtime.is_open() {
                    runtime.mark_pointer_dismiss();
                    runtime.close_dropdown();
                }
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new({
            let runtime = ctx.runtime.clone();
            move |_evt: MouseEvent| {
                if is_dis {
                    return;
                }
                if runtime.take_trigger_opened_on_pointer_down() {
                    runtime.clear_trigger_pointer_down_pos();
                    return;
                }
                if !runtime.is_open() {
                    runtime.mark_trigger_open();
                }
                runtime.toggle_open();
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new({
            let runtime = ctx.runtime.clone();
            move |evt: KeyboardEvent| {
                if !is_dis {
                    runtime.handle_trigger_keydown(&evt);
                }
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onfocus",
        Some(EventHandler::new(move |evt: FocusEvent| {
            if let Some(handler) = on_focus_slot.try_read().ok().and_then(|s| *s) {
                handler.call(evt);
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onblur",
        Some(EventHandler::new(move |evt: FocusEvent| {
            if let Some(handler) = on_blur_slot.try_read().ok().and_then(|s| *s) {
                handler.call(evt);
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onfocusin",
        Some(EventHandler::new({
            let runtime = ctx.runtime.clone();
            move |evt: FocusEvent| {
                runtime.notify_composite_focus_in(evt);
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onfocusout",
        Some(EventHandler::new({
            let runtime = ctx.runtime.clone();
            move |evt: FocusEvent| {
                runtime.notify_composite_focus_out(evt);
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new({
            let runtime = ctx.runtime.clone();
            move |evt: MountedEvent| {
                runtime.capture_trigger_mount(evt.data());
            }
        })),
    );

    let user = collect_user_attrs(class, style, rest_attrs);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}

pub fn humanize_label(val: &str) -> String {
    if val.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = val
        .split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            if let Some(first) = chars.next() {
                format!("{}{}", first.to_uppercase(), chars.as_str())
            } else {
                String::new()
            }
        })
        .collect();

    if parts.is_empty() {
        val.to_string()
    } else {
        parts.join(" ")
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct SelectValueProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn SelectValue(props: SelectValueProps) -> Element {
    let SelectValueProps {
        id,
        placeholder,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let ctx = use_context::<SelectContext>();

    let text_content = match ctx.runtime.select().mode() {
        SelectMode::Single => {
            let current_val = ctx.runtime.value();
            if let Some(v) =
                super::state::effective_selected_value(SelectMode::Single, current_val.as_deref(), &[])
            {
                ctx.runtime
                    .item_label(&v)
                    .filter(|l| !l.is_empty() && l != &v)
                    .unwrap_or_else(|| humanize_label(&v))
            } else {
                String::new()
            }
        }
        SelectMode::Multiple => {
            let vals = ctx.runtime.values();
            if super::state::is_placeholder_value(SelectMode::Multiple, None, &vals) {
                String::new()
            } else {
                vals.iter()
                    .filter(|v| !v.is_empty())
                    .map(|v| {
                        ctx.runtime
                            .item_label(v)
                            .filter(|l| !l.is_empty() && l != v)
                            .unwrap_or_else(|| humanize_label(v))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        }
    };

    let is_empty = text_content.is_empty();
    let display_text = if is_empty {
        placeholder.unwrap_or_default()
    } else {
        text_content
    };

    let resolved_value_id = id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("{}-value", ctx.runtime.relationships().root_id()));
    ctx.runtime.set_value_id(Some(resolved_value_id.clone()));
    let mut owned_value_id = use_hook(|| CopyValue::new(resolved_value_id.clone()));
    if owned_value_id
        .try_read()
        .is_ok_and(|cur| *cur != resolved_value_id)
    {
        owned_value_id.set(resolved_value_id.clone());
    }
    let drop_val_rt = ctx.runtime.clone();
    use_drop(move || {
        if let Ok(owned) = owned_value_id.try_read()
            && drop_val_rt
                .state
                .value_id
                .try_peek()
                .is_ok_and(|cur| cur.as_deref() == Some(owned.as_str()))
        {
            drop_val_rt.set_value_id(None);
        }
    });

    let mut base = Vec::with_capacity(2);
    base.push(Attribute::new("id", resolved_value_id, None, false));
    push_attr_opt(&mut base, "data-placeholder", is_empty.then_some("true"));

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    if let Some(c) = children {
        return rsx! {
            span {
                ..merged,
                {c}
            }
        };
    }

    rsx! {
        span {
            ..merged,
            "{display_text}"
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct SelectIconProps {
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
    pub children: Option<Element>,
}

#[component]
pub fn SelectIcon(props: SelectIconProps) -> Element {
    let SelectIconProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let select_ctx = try_use_context::<SelectContext>();
    let is_open = select_ctx.is_some_and(|ctx| ctx.runtime.is_open());
    let mut base = Vec::with_capacity(3);
    push_attr_opt(&mut base, "id", id);
    base.push(Attribute::new("aria-hidden", "true", None, false));
    push_bool_data_attr(&mut base, "data-popup-open", is_open);

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    if let Some(c) = children {
        return rsx! {
            span {
                ..merged,
                {c}
            }
        };
    }

    rsx! {
        span {
            ..merged,
            "▼"
        }
    }
}
