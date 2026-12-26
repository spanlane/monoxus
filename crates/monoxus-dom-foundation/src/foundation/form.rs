use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

use dioxus::prelude::*;

pub use ui_sdk::foundation::form::{
    HIDDEN_INPUT_VISUAL_CLAMP_STYLE, HiddenInputConfig, HiddenInputKind, should_render_hidden_input,
};

use super::browser::{
    FocusOptions, WatcherGuard, focus_element_sync_or_defer, probe_element_form_ancestor,
    spawn_root_task, start_form_reset_monitor,
};

pub use super::browser::collect_form_data;

/// Attribute publisher for [`HiddenFormInput`], wrapping `ui_sdk::foundation::form::HiddenInputAttributes`
/// while preserving `from_props(&HiddenFormInputProps)` for existing callers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HiddenInputAttributes(pub ui_sdk::foundation::form::HiddenInputAttributes);

impl Deref for HiddenInputAttributes {
    type Target = ui_sdk::foundation::form::HiddenInputAttributes;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<ui_sdk::foundation::form::HiddenInputAttributes> for HiddenInputAttributes {
    fn from(inner: ui_sdk::foundation::form::HiddenInputAttributes) -> Self {
        Self(inner)
    }
}

impl HiddenInputAttributes {
    /// Derives normalized HTML attributes from [`HiddenInputConfig`].
    pub fn from_config(config: &HiddenInputConfig) -> Self {
        Self(ui_sdk::foundation::form::HiddenInputAttributes::from_config(config))
    }

    /// Derives normalized HTML attributes from [`HiddenFormInputProps`].
    pub fn from_props(props: &HiddenFormInputProps) -> Self {
        Self::from_config(&HiddenInputConfig::from(props))
    }
}

/// Props for a single visually-clamped hidden `<input>` element.
#[derive(Props, Clone, PartialEq)]
pub struct HiddenFormInputProps {
    #[props(default)]
    pub id: Option<String>,
    #[props(default)]
    pub kind: HiddenInputKind,
    #[props(default)]
    pub name: Option<String>,
    #[props(default = String::from("on"))]
    pub value: String,
    #[props(default)]
    pub checked: Option<bool>,
    #[props(default = false)]
    pub indeterminate: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default)]
    pub form: Option<String>,
    #[props(default = Some(String::from("off")))]
    pub autocomplete: Option<String>,
    #[props(default)]
    pub focus_target_id: Option<String>,
    #[props(default = 0)]
    pub reset_epoch: u64,
}

impl From<&HiddenFormInputProps> for HiddenInputConfig {
    fn from(props: &HiddenFormInputProps) -> Self {
        Self {
            id: props.id.clone(),
            kind: props.kind,
            name: props.name.clone(),
            value: props.value.clone(),
            checked: props.checked,
            disabled: props.disabled,
            required: props.required,
            read_only: props.read_only,
            form: props.form.clone(),
            autocomplete: props.autocomplete.clone(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn encode_js_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Renders a single visually-clamped `<input>` sibling for native `<form>` `FormData`
/// serialization, constraint validation, and focus forwarding.
#[component]
pub fn HiddenFormInput(props: HiddenFormInputProps) -> Element {
    let attrs = HiddenInputAttributes::from_props(&props);
    let focus_target = props.focus_target_id.clone().filter(|id| !id.is_empty());

    let input_id_for_effect = attrs.id.clone();
    let indeterminate = props.indeterminate;
    let reset_epoch = props.reset_epoch;
    use_effect(use_reactive(
        (&input_id_for_effect, &indeterminate, &reset_epoch),
        move |(id_opt, indet, _epoch)| {
            #[cfg(target_arch = "wasm32")]
            if let Some(id) = id_opt.filter(|s| !s.is_empty()) {
                let js_id = encode_js_string(&id);
                let val = if indet { "true" } else { "false" };
                let script = format!(
                    r#"(function(){{ var el = document.getElementById({js_id}); if (el) {{ el.indeterminate = {val}; }} }})();"#,
                );
                let _ = dioxus::document::eval(&script);
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (id_opt, indet);
            }
        },
    ));

    let data_indeterminate = if cfg!(not(target_arch = "wasm32")) && props.indeterminate {
        Some("")
    } else {
        None
    };

    let on_focus = move |_evt: FocusEvent| {
        if let Some(ref target_id) = focus_target {
            focus_element_sync_or_defer(target_id, FocusOptions::new(false));
        }
    };

    if let Some(is_checked) = attrs.checked {
        rsx! {
            for epoch in [props.reset_epoch] {
                input {
                    key: "{epoch}",
                    id: attrs.id.as_deref(),
                    r#type: attrs.r#type,
                    name: attrs.name.as_deref(),
                    value: "{attrs.value}",
                    checked: is_checked,
                    "data-indeterminate": data_indeterminate,
                    disabled: attrs.disabled,
                    required: attrs.required,
                    readonly: attrs.read_only,
                    form: attrs.form.as_deref(),
                    autocomplete: attrs.autocomplete.as_deref(),
                    "aria-hidden": attrs.aria_hidden,
                    tabindex: attrs.tabindex,
                    style: attrs.style,
                    onfocus: on_focus.clone(),
                }
            }
        }
    } else {
        rsx! {
            for epoch in [props.reset_epoch] {
                input {
                    key: "{epoch}",
                    id: attrs.id.as_deref(),
                    r#type: attrs.r#type,
                    name: attrs.name.as_deref(),
                    value: "{attrs.value}",
                    "data-indeterminate": data_indeterminate,
                    disabled: attrs.disabled,
                    required: attrs.required,
                    readonly: attrs.read_only,
                    form: attrs.form.as_deref(),
                    autocomplete: attrs.autocomplete.as_deref(),
                    "aria-hidden": attrs.aria_hidden,
                    tabindex: attrs.tabindex,
                    style: attrs.style,
                    onfocus: on_focus.clone(),
                }
            }
        }
    }
}

/// Props for rendering a keyed list of hidden `<input type="hidden">` elements
/// for multi-value controls (e.g., multi-thumb `slider`, multi-select `select`/`combobox`).
#[derive(Props, Clone, PartialEq)]
pub struct HiddenFormInputsProps {
    #[props(default)]
    pub name: Option<String>,
    #[props(default)]
    pub values: Vec<String>,
    /// When `true` and `values` is empty, renders a single empty `<input type="hidden" value="">`
    /// placeholder matching the `bits-ui` empty-multiple `Select` contract (`B12`).
    #[props(default = false)]
    pub emit_empty_placeholder: bool,
    #[props(default = false)]
    pub indeterminate: bool,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default)]
    pub form: Option<String>,
    #[props(default = Some(String::from("off")))]
    pub autocomplete: Option<String>,
    #[props(default)]
    pub focus_target_id: Option<String>,
    #[props(default = 0)]
    pub reset_epoch: u64,
}

/// Renders zero or more visually-clamped `<input type="hidden">` siblings for multi-value form controls.
#[component]
pub fn HiddenFormInputs(props: HiddenFormInputsProps) -> Element {
    if props.values.is_empty() {
        if !props.emit_empty_placeholder {
            return rsx! {};
        }
        return rsx! {
            HiddenFormInput {
                key: "{props.reset_epoch}-empty",
                reset_epoch: props.reset_epoch,
                kind: HiddenInputKind::Hidden,
                name: props.name.clone(),
                value: String::new(),
                disabled: props.disabled,
                required: props.required,
                read_only: props.read_only,
                form: props.form.clone(),
                autocomplete: props.autocomplete.clone(),
                focus_target_id: props.focus_target_id.clone(),
            }
        };
    }

    rsx! {
        for (idx, val) in props.values.iter().enumerate() {
            HiddenFormInput {
                key: "{props.reset_epoch}-{idx}-{val}",
                reset_epoch: props.reset_epoch,
                kind: HiddenInputKind::Hidden,
                name: props.name.clone(),
                value: val.clone(),
                disabled: props.disabled,
                required: props.required,
                read_only: props.read_only,
                form: props.form.clone(),
                autocomplete: props.autocomplete.clone(),
                focus_target_id: props.focus_target_id.clone(),
            }
        }
    }
}

fn bind_form_reset_watcher(
    watcher_ref: &Rc<RefCell<Option<WatcherGuard>>>,
    cb_ref: &Rc<RefCell<Box<dyn FnMut()>>>,
    mut epoch_sig: Signal<u64>,
    element_id: &str,
    form_id: Option<&str>,
) {
    if let Some(prev) = watcher_ref.borrow_mut().take() {
        prev.stop();
    }
    let cb_handle = Rc::clone(cb_ref);
    let guard = start_form_reset_monitor(element_id, form_id, move || {
        let next_epoch = epoch_sig.peek().wrapping_add(1);
        epoch_sig.set(next_epoch);
        if let Ok(mut cb) = cb_handle.try_borrow_mut() {
            cb();
        }
    });
    *watcher_ref.borrow_mut() = Some(guard);
}

/// Tracks whether `control_id` participates in a `<form>` (via `name`, explicit `form`, or a live
/// `<form>` ancestor) and subscribes to `<form>` reset events with automatic `use_drop` cleanup.
///
/// Returns `(should_render_hidden_input, reset_epoch)`, where `reset_epoch` increments on every
/// native `<form>` reset so callers can key [`HiddenFormInput`] and force a clean DOM `<input>`
/// remount even when component checked/value state was already at its default prior to reset.
pub fn use_form_control_sync_with_epoch(
    control_id: &str,
    name: Option<&str>,
    form: Option<&str>,
    on_reset: impl FnMut() + 'static,
) -> (bool, u64) {
    let reset_cb: Rc<RefCell<Box<dyn FnMut()>>> =
        use_hook(|| Rc::new(RefCell::new(Box::new(|| {}) as Box<dyn FnMut()>)));
    *reset_cb.borrow_mut() = Box::new(on_reset);

    let mut has_ancestor = use_signal(|| false);
    let reset_epoch = use_signal(|| 0_u64);
    let watcher_slot: Rc<RefCell<Option<WatcherGuard>>> = use_hook(|| Rc::new(RefCell::new(None)));
    let probe_task_slot: Rc<RefCell<Option<dioxus::core::Task>>> =
        use_hook(|| Rc::new(RefCell::new(None)));

    let cid_owned = control_id.to_string();
    let form_owned = form.filter(|f| !f.is_empty()).map(str::to_owned);
    let effect_watcher = Rc::clone(&watcher_slot);
    let effect_probe = Rc::clone(&probe_task_slot);
    let effect_cb = Rc::clone(&reset_cb);

    use_effect(use_reactive(
        (&cid_owned, &form_owned),
        move |(cid, explicit_form)| {
            if let Some(task) = effect_probe.borrow_mut().take() {
                task.cancel();
            }
            if let Some(prev) = effect_watcher.borrow_mut().take() {
                prev.stop();
            }

            if cid.is_empty() {
                if *has_ancestor.peek() {
                    has_ancestor.set(false);
                }
                return;
            }

            match probe_element_form_ancestor(&cid) {
                Some(ancestor_detected) => {
                    if *has_ancestor.peek() != ancestor_detected {
                        has_ancestor.set(ancestor_detected);
                    }
                    if explicit_form.is_some() || ancestor_detected {
                        bind_form_reset_watcher(
                            &effect_watcher,
                            &effect_cb,
                            reset_epoch,
                            &cid,
                            explicit_form.as_deref(),
                        );
                    }
                }
                None => {
                    if explicit_form.is_some() {
                        bind_form_reset_watcher(
                            &effect_watcher,
                            &effect_cb,
                            reset_epoch,
                            &cid,
                            explicit_form.as_deref(),
                        );
                    }
                    let task_watcher = Rc::clone(&effect_watcher);
                    let task_cb = Rc::clone(&effect_cb);
                    let mut task_has_ancestor = has_ancestor;
                    let task_epoch = reset_epoch;
                    let task_cid = cid.clone();
                    let task_form = explicit_form.clone();
                    let task = spawn_root_task(async move {
                        for _ in 0..5 {
                            let _ = oxidase::frame::next_frame().await;
                            if let Some(ancestor_detected) = probe_element_form_ancestor(&task_cid)
                            {
                                if *task_has_ancestor.peek() != ancestor_detected {
                                    task_has_ancestor.set(ancestor_detected);
                                }
                                if task_form.is_some() || ancestor_detected {
                                    bind_form_reset_watcher(
                                        &task_watcher,
                                        &task_cb,
                                        task_epoch,
                                        &task_cid,
                                        task_form.as_deref(),
                                    );
                                }
                                break;
                            }
                        }
                    });
                    *effect_probe.borrow_mut() = Some(task);
                }
            }
        },
    ));

    let drop_watcher = Rc::clone(&watcher_slot);
    let drop_probe = Rc::clone(&probe_task_slot);
    use_drop(move || {
        if let Some(task) = drop_probe.borrow_mut().take() {
            task.cancel();
        }
        if let Some(guard) = drop_watcher.borrow_mut().take() {
            guard.stop();
        }
    });

    (
        should_render_hidden_input(name, form, *has_ancestor.read()),
        *reset_epoch.read(),
    )
}

/// Tracks whether `control_id` participates in a `<form>` (via `name`, explicit `form`, or a live
/// `<form>` ancestor) and subscribes to `<form>` reset events with automatic `use_drop` cleanup.
///
/// Returns `true` when the caller should render [`HiddenFormInput`].
pub fn use_form_control_sync(
    control_id: &str,
    name: Option<&str>,
    form: Option<&str>,
    on_reset: impl FnMut() + 'static,
) -> bool {
    use_form_control_sync_with_epoch(control_id, name, form, on_reset).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_input_kind_tokens_and_checked_flag() {
        assert_eq!(HiddenInputKind::Checkbox.as_str(), "checkbox");
        assert!(HiddenInputKind::Checkbox.uses_checked_state());

        assert_eq!(HiddenInputKind::Radio.as_str(), "radio");
        assert!(HiddenInputKind::Radio.uses_checked_state());

        assert_eq!(HiddenInputKind::Hidden.as_str(), "hidden");
        assert!(!HiddenInputKind::Hidden.uses_checked_state());

        assert_eq!(HiddenInputKind::Text.as_str(), "text");
        assert!(!HiddenInputKind::Text.uses_checked_state());
    }

    #[test]
    fn hidden_input_attributes_checkbox_and_radio_include_checked() {
        let cb_props = HiddenFormInputProps {
            id: Some("cb-hidden".to_string()),
            kind: HiddenInputKind::Checkbox,
            name: Some("terms".to_string()),
            value: "accepted".to_string(),
            checked: Some(true),
            indeterminate: false,
            disabled: false,
            required: true,
            read_only: false,
            form: Some("signup-form".to_string()),
            autocomplete: Some("off".to_string()),
            focus_target_id: Some("cb-trigger".to_string()),
            reset_epoch: 0,
        };

        let attrs = HiddenInputAttributes::from_props(&cb_props);
        assert_eq!(attrs.id.as_deref(), Some("cb-hidden"));
        assert_eq!(attrs.r#type, "checkbox");
        assert_eq!(attrs.name.as_deref(), Some("terms"));
        assert_eq!(attrs.value, "accepted");
        assert_eq!(attrs.checked, Some(true));
        assert!(!attrs.disabled);
        assert!(attrs.required);
        assert!(!attrs.read_only);
        assert_eq!(attrs.form.as_deref(), Some("signup-form"));
        assert_eq!(attrs.autocomplete.as_deref(), Some("off"));
        assert_eq!(attrs.aria_hidden, "true");
        assert_eq!(attrs.tabindex, -1);
        assert_eq!(attrs.style, HIDDEN_INPUT_VISUAL_CLAMP_STYLE);

        let indet_props = HiddenFormInputProps {
            checked: None,
            ..cb_props
        };
        assert_eq!(
            HiddenInputAttributes::from_props(&indet_props).checked,
            Some(false)
        );
    }

    #[test]
    fn hidden_input_attributes_hidden_and_text_omit_checked_and_empty_strings() {
        let hidden_props = HiddenFormInputProps {
            id: Some(String::new()),
            kind: HiddenInputKind::Hidden,
            name: Some(String::new()),
            value: "42".to_string(),
            checked: Some(true),
            indeterminate: false,
            disabled: true,
            required: false,
            read_only: true,
            form: Some(String::new()),
            autocomplete: Some(String::new()),
            focus_target_id: None,
            reset_epoch: 0,
        };

        let attrs = HiddenInputAttributes::from_props(&hidden_props);
        assert_eq!(attrs.id, None);
        assert_eq!(attrs.r#type, "hidden");
        assert_eq!(attrs.name, None);
        assert_eq!(attrs.value, "42");
        assert_eq!(attrs.checked, None);
        assert!(attrs.disabled);
        assert!(attrs.read_only);
        assert_eq!(attrs.form, None);
        assert_eq!(attrs.autocomplete, None);
    }

    #[test]
    fn should_render_hidden_input_truth_table() {
        assert!(!should_render_hidden_input(None, None, false));
        assert!(!should_render_hidden_input(Some(""), Some(""), false));
        assert!(should_render_hidden_input(Some("opt"), None, false));
        assert!(should_render_hidden_input(None, Some("checkout"), false));
        assert!(should_render_hidden_input(None, None, true));
    }
}
