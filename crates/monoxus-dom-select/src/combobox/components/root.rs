use std::borrow::Cow;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus_core::{combobox::ComboboxRuntimeInit, field::try_use_field_context};
use ui_sdk::agent::{
    ActionDescriptor, ActionDispatch, AgentHints, AgentSurface, ComponentSnapshot, SnapshotValue,
};
use ui_sdk::kernel::ChangeEvent;

use monoxus_dom_foundation::agent::{
    DispatchExecResult, SurfaceMetaDefaults, cancel_current_agent_action, use_agent_surface,
};
use monoxus_dom_foundation::foundation::{
    browser::focus::use_composite_focus_out_tracked,
    form::use_form_control_sync_with_epoch,
    overlay::{ModalLayerConfig, ModalShieldPolicy, use_modal_layer},
    shared::{ScopeHandle, use_direction_context, use_stable_id},
    state::{ControllableConfig, use_controllable_signal_config},
};

use super::hidden_input::ComboboxHiddenInput;
use crate::combobox::{
    relationships::ComboboxRelationships,
    runtime::use_combobox_runtime,
    types::{
        ComboboxAutoHighlight, ComboboxContext, ComboboxFilterMode, ComboboxHighlightDetails,
        ComboboxItemData, ComboboxMode, ComboboxScrollAlignment,
    },
};

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub mode: ComboboxMode,
    #[props(default = false)]
    pub multiple: bool,
    #[props(default)]
    pub value: Option<Option<String>>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<Option<String>>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<Option<String>>>>,
    #[props(default)]
    pub values: Option<Vec<String>>,
    #[props(default)]
    pub default_values: Option<Vec<String>>,
    #[props(default)]
    pub on_values_change: Option<EventHandler<Vec<String>>>,
    #[props(default)]
    pub on_values_change_details: Option<EventHandler<ChangeEvent<Vec<String>>>>,
    #[props(default, into)]
    pub input_value: Option<String>,
    #[props(default, into)]
    pub default_input_value: Option<String>,
    #[props(default)]
    pub on_input_value_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_input_value_change_details: Option<EventHandler<ChangeEvent<String>>>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_item_highlighted: Option<EventHandler<(Option<String>, ComboboxHighlightDetails)>>,
    #[props(default)]
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub invalid: Option<bool>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default = true)]
    pub loop_focus: bool,
    #[props(default = false)]
    pub modal: bool,
    #[props(default = false)]
    pub inline: bool,
    #[props(default = false)]
    pub grid: bool,
    #[props(default)]
    pub limit: Option<usize>,
    #[props(default = false)]
    pub virtualized: bool,
    #[props(default, into)]
    pub auto_complete: Option<String>,
    #[props(default)]
    pub scroll_alignment: ComboboxScrollAlignment,
    #[props(default)]
    pub items: Vec<ComboboxItemData>,
    #[props(default = false)]
    pub allow_deselect: bool,
    #[props(default = true)]
    pub should_filter: bool,
    #[props(default)]
    pub filter_mode: ComboboxFilterMode,
    #[props(default)]
    pub auto_highlight: ComboboxAutoHighlight,
    #[props(default = true)]
    pub highlight_item_on_hover: bool,
    #[props(default = true)]
    pub open_on_input_click: bool,
    #[props(default)]
    pub agent: Option<AgentHints>,
    pub children: Element,
}

#[component]
pub fn ComboboxRoot(props: ComboboxRootProps) -> Element {
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let scope = use_hook(|| ScopeHandle::root(stable_id.clone()));
    let relationships = use_hook(|| ComboboxRelationships::new(scope.clone()));
    let resolved_dir = use_direction_context(None);

    let field_ctx = try_use_field_context();
    let effective_disabled = props.disabled || field_ctx.is_some_and(|f| f.is_disabled());
    let effective_required = props.required || field_ctx.is_some_and(|f| f.is_required());
    let effective_name = props
        .name
        .clone()
        .or_else(|| field_ctx.and_then(|f| f.name()));
    let effective_invalid = props
        .invalid
        .or_else(|| field_ctx.map(|f| f.is_invalid()))
        .unwrap_or(false);

    // Freeze mount-time reset baselines (`use_hook`) from controlled-or-default.
    let (baseline_value, baseline_values, baseline_input_value) = use_hook(|| {
        let init_val = props
            .value
            .clone()
            .unwrap_or_else(|| props.default_value.clone());
        let init_vals = props
            .values
            .clone()
            .unwrap_or_else(|| props.default_values.clone().unwrap_or_default());
        let init_input = if let Some(ref iv) = props.input_value {
            iv.clone()
        } else if let Some(ref iv) = props.default_input_value {
            iv.clone()
        } else if let Some(ref dv) = init_val {
            props
                .items
                .iter()
                .find(|i| &i.value == dv)
                .map(|i| i.label.clone())
                .unwrap_or_default()
        } else {
            String::new()
        };
        (init_val, init_vals, init_input)
    });

    let open_ctl = use_controllable_signal_config(
        ControllableConfig::new(props.open, props.default_open)
            .with_explicit_default(props.default_open)
            .with_on_change(props.on_open_change)
            .with_on_change_details(props.on_open_change_details)
            .with_component("ComboboxRoot")
            .with_prop("open"),
    );
    let value_ctl = use_controllable_signal_config(
        ControllableConfig::new(props.value.clone(), baseline_value.clone())
            .with_explicit_default(props.default_value.is_some())
            .with_on_change(props.on_value_change)
            .with_on_change_details(props.on_value_change_details)
            .with_component("ComboboxRoot")
            .with_prop("value"),
    );
    let values_ctl = use_controllable_signal_config(
        ControllableConfig::new(props.values, baseline_values.clone())
            .with_explicit_default(props.default_values.is_some())
            .with_on_change(props.on_values_change)
            .with_on_change_details(props.on_values_change_details)
            .with_component("ComboboxRoot")
            .with_prop("values"),
    );
    let input_value_ctl = use_controllable_signal_config(
        ControllableConfig::new(props.input_value.clone(), baseline_input_value.clone())
            .with_explicit_default(props.default_input_value.is_some())
            .with_on_change(props.on_input_value_change)
            .with_on_change_details(props.on_input_value_change_details)
            .with_component("ComboboxRoot")
            .with_prop("input_value"),
    );

    let effective_mode = if props.multiple {
        ComboboxMode::Multiple
    } else {
        props.mode
    };
    let initial_open = props.open.unwrap_or(props.default_open);

    let runtime = use_combobox_runtime(ComboboxRuntimeInit {
        relationships: relationships.clone(),
        mode: effective_mode,
        disabled: effective_disabled,
        read_only: props.read_only,
        required: effective_required,
        invalid: effective_invalid,
        root_invalid_override: props.invalid,
        aria_describedby: props.aria_describedby,
        name: effective_name.clone(),
        form: props.form.clone(),
        direction: resolved_dir,
        loop_focus: props.loop_focus,
        modal: props.modal,
        inline: props.inline,
        grid: props.grid,
        limit: props.limit,
        virtualized: props.virtualized,
        auto_complete: props.auto_complete,
        scroll_alignment: props.scroll_alignment,
        allow_deselect: props.allow_deselect,
        should_filter: props.should_filter,
        filter_mode: props.filter_mode,
        auto_highlight: props.auto_highlight,
        highlight_item_on_hover: props.highlight_item_on_hover,
        open_on_input_click: props.open_on_input_click,
        items: props.items,
        controlled_value: props.value,
        controlled_input_value: props.input_value,
        initial_open,
        baseline_value,
        baseline_values,
        baseline_input_value,
        open_ctl,
        value_ctl,
        values_ctl,
        input_value_ctl,
        on_open_change_complete: props.on_open_change_complete,
        on_item_highlighted: props.on_item_highlighted,
    });

    let composite_focus_ids = runtime.composite_focus_region_ids();
    let (handle_focus_in, handle_focus_out, handle_region_dismiss) =
        use_composite_focus_out_tracked(composite_focus_ids, props.on_focus_out);
    runtime.set_composite_focus_handlers(
        Some(handle_focus_in),
        Some(handle_focus_out),
        Some(handle_region_dismiss),
    );

    // Modal layer + backdrop cutout when `modal == true`.
    let is_open = runtime.is_open();
    let is_modal = runtime.is_modal();
    let is_static = *runtime.state.is_static_content.read() || runtime.is_inline();
    let uses_positioner = runtime.uses_positioner();
    let content_id = runtime.current_content_id();
    let input_id = runtime.current_input_id();
    let trigger_id = runtime.current_trigger_id();
    let positioner_id = runtime
        .positioner_id()
        .unwrap_or_else(|| relationships.positioner_id().to_owned());
    let backdrop_id = runtime
        .backdrop_id()
        .unwrap_or_else(|| relationships.backdrop_id().to_owned());
    let wrapper_id = if uses_positioner {
        positioner_id.clone()
    } else {
        format!("{content_id}-floating-wrapper")
    };
    let portal_id = format!("{content_id}-portal-root");

    let mut modal_keep_ids = if uses_positioner {
        vec![positioner_id, backdrop_id, content_id.clone(), portal_id]
    } else {
        vec![content_id.clone(), wrapper_id, portal_id]
    };
    if !input_id.is_empty() && !modal_keep_ids.contains(&input_id) {
        modal_keep_ids.push(input_id.clone());
    }
    if !trigger_id.is_empty() && !modal_keep_ids.contains(&trigger_id) {
        modal_keep_ids.push(trigger_id);
    }
    for opt_id in [
        runtime.input_group_id(),
        runtime.state.clear_id.read().clone(),
        runtime.chips_id(),
    ]
    .into_iter()
    .flatten()
    {
        if !opt_id.is_empty() && !modal_keep_ids.contains(&opt_id) {
            modal_keep_ids.push(opt_id);
        }
    }
    let modal_cfg = ModalLayerConfig {
        lock_id: format!("combobox-scroll-lock-{content_id}"),
        keep_ids: modal_keep_ids,
        shield_policy: ModalShieldPolicy::None,
        prevent_scroll: is_modal,
        prevent_body_pointer_events: is_modal,
        restore_delay: None,
    };
    let _modal_layer = use_modal_layer(is_open && is_modal && !is_static, modal_cfg);

    let reset_rt = runtime.clone();
    let (_has_form, reset_epoch) = use_form_control_sync_with_epoch(
        &input_id,
        effective_name.as_deref(),
        props.form.as_deref(),
        move || {
            reset_rt.handle_form_reset();
        },
    );
    runtime.set_reset_epoch(reset_epoch);

    use_context_provider(|| ComboboxContext {
        runtime: runtime.clone(),
    });

    let build_combobox_snapshot = {
        let rt = runtime.clone();
        move || {
            let is_open = rt.is_open_untracked();
            let input_val = rt.input_value_untracked();
            let item_list: Vec<String> = rt
                .state
                .registry
                .try_peek()
                .map(|r| r.items().iter().map(|i| i.value.clone()).collect())
                .unwrap_or_default();
            let mut snap = ComponentSnapshot::new()
                .with_field("open", SnapshotValue::Bool(is_open))
                .with_field("input_value", SnapshotValue::Text(input_val))
                .with_items(item_list);
            match rt.mode_untracked() {
                ComboboxMode::Single => {
                    let cur = rt.value_untracked();
                    snap = snap.with_field(
                        "value",
                        cur.map(SnapshotValue::Text).unwrap_or(SnapshotValue::Null),
                    );
                }
                ComboboxMode::Multiple => {
                    let cur = rt.values_untracked();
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
        .or_else(|| props.id.clone())
        .unwrap_or_else(|| String::from("Combobox"));
    let agent_rt = runtime.clone();
    let reader_snap = build_combobox_snapshot.clone();
    use_agent_surface(
        props.agent.as_ref(),
        SurfaceMetaDefaults::new(),
        move || {
            AgentSurface::new("combobox", agent_label)
                .with_disabled(effective_disabled)
                .with_snapshot(build_combobox_snapshot())
                .with_actions(vec![
                    ActionDescriptor::new("open", "Open combobox popup", false),
                    ActionDescriptor::new("close", "Close combobox popup", false),
                    ActionDescriptor::new("select", "Select an option", true),
                    ActionDescriptor::new("input", "Update combobox input text", true),
                    ActionDescriptor::new("clear", "Clear selection and input", false),
                ])
        },
        move || {
            Rc::new(
                move |dispatch: &ActionDispatch| match dispatch.action.as_str() {
                    "open" => {
                        let outcome = agent_rt.set_open_with_context(true, dispatch.ctx);
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            DispatchExecResult::ok()
                        }
                    }
                    "close" => {
                        let outcome = agent_rt.set_open_with_context(false, dispatch.ctx);
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            DispatchExecResult::ok()
                        }
                    }
                    "select" => {
                        let Some(SnapshotValue::Text(v)) = dispatch.args.get("value") else {
                            return DispatchExecResult::ok()
                                .with_host_error("missing or invalid `value` argument");
                        };
                        let outcome = agent_rt.select_item_with_context(v, dispatch.ctx);
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            DispatchExecResult::ok()
                        }
                    }
                    "input" => {
                        let Some(SnapshotValue::Text(v)) = dispatch.args.get("value") else {
                            return DispatchExecResult::ok()
                                .with_host_error("missing or invalid `value` argument");
                        };
                        let outcome =
                            agent_rt.set_input_value_with_context(v.clone(), true, dispatch.ctx);
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            agent_rt.record_query_input_change();
                            agent_rt.bump_pending_input_reconcile();
                            DispatchExecResult::ok()
                        }
                    }
                    "clear" => {
                        let outcome = match agent_rt.mode_untracked() {
                            ComboboxMode::Single => {
                                agent_rt.set_value_with_context(None, dispatch.ctx)
                            }
                            ComboboxMode::Multiple => {
                                agent_rt.set_values_with_context(Vec::new(), dispatch.ctx)
                            }
                        };
                        if outcome.is_canceled() {
                            cancel_current_agent_action();
                            DispatchExecResult::ok().with_canceled(true)
                        } else {
                            let _ = agent_rt.set_input_value_with_context(
                                String::new(),
                                true,
                                dispatch.ctx,
                            );
                            agent_rt.record_query_input_change();
                            agent_rt.bump_pending_input_reconcile();
                            DispatchExecResult::ok()
                        }
                    }
                    other => DispatchExecResult::ok()
                        .with_host_error(format!("unsupported combobox action: {other}")),
                },
            )
        },
        move || Rc::new(reader_snap),
    );

    let has_name = effective_name.as_deref().is_some_and(|n| !n.is_empty());

    rsx! {
        {props.children}
        if has_name {
            ComboboxHiddenInput {}
        }
    }
}

pub use ComboboxRoot as Combobox;
