use dioxus::html::input_data::MouseButton;
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use monoxus_core::field::try_use_field_context;

use crate::combobox::runtime::use_combobox_context;
use monoxus_dom_foundation::foundation::{
    compose::{
        collect_user_attrs, extract_aria_invalid_and_describedby, merge_aria_describedby,
        merge_props, push_attr_opt, push_event_handler, resolve_invalid_and_describedby,
    },
    keyboard::is_ime_composing_key,
};

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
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

#[component]
pub fn ComboboxTrigger(props: ComboboxTriggerProps) -> Element {
    let ctx = use_combobox_context();
    let field_ctx = try_use_field_context();
    let id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.runtime.relationships().trigger_id().to_owned());
    ctx.runtime.set_trigger_id(id.clone());
    ctx.runtime.set_trigger_mounted(true);

    {
        let drop_rt = ctx.runtime.clone();
        use_drop(move || {
            drop_rt.set_trigger_mounted(false);
        });
    }

    let extracted = extract_aria_invalid_and_describedby(props.attributes);
    let field_describedby = field_ctx.and_then(|f| f.aria_describedby(None));
    let root_describedby = ctx.runtime.root_aria_describedby();
    let combined_context_describedby =
        merge_aria_describedby([field_describedby.as_deref(), root_describedby.as_deref()]);
    let fallback_invalid = ctx
        .runtime
        .root_invalid_override()
        .or_else(|| field_ctx.map(|f| f.is_invalid()));
    let (effective_invalid, effective_describedby) = resolve_invalid_and_describedby(
        None,
        extracted.aria_invalid,
        fallback_invalid,
        false,
        None,
        extracted.aria_describedby.as_deref(),
        combined_context_describedby.as_deref(),
    );

    let attrs = ctx
        .runtime
        .trigger_attributes(id, props.disabled)
        .with_invalid(effective_invalid)
        .with_aria_describedby(effective_describedby);
    let is_disabled = attrs.is_disabled();
    let is_read_only = attrs.is_read_only();
    let is_inactive = is_disabled || is_read_only;
    let in_content = ctx.runtime.is_input_in_content();
    let label_id = ctx.runtime.label_id();
    let toggled_on_pointer = use_signal(|| false);

    // Prevent mousedown focus transfer so `<input>` never blurs on Web or Blitz Native.
    let on_mouse_down = EventHandler::new(move |evt: MouseEvent| {
        if !is_inactive && !in_content {
            evt.prevent_default();
        }
    });

    let pd_rt = ctx.runtime.clone();
    let mut pd_flag = toggled_on_pointer;
    let on_pointer_down = EventHandler::new(move |evt: PointerEvent| {
        if is_inactive {
            return;
        }
        if evt.pointer_type() == "touch" {
            return;
        }
        if evt.pointer_type() == "mouse"
            && evt
                .trigger_button()
                .is_some_and(|b| b != MouseButton::Primary)
        {
            return;
        }
        if !in_content {
            evt.prevent_default();
        }
        pd_flag.set(true);
        if !in_content {
            pd_rt.focus_input();
        }
        pd_rt.toggle_menu();
    });

    let pu_rt = ctx.runtime.clone();
    let mut pu_flag = toggled_on_pointer;
    let on_pointer_up = EventHandler::new(move |evt: PointerEvent| {
        if is_inactive {
            return;
        }
        if evt.pointer_type() == "touch" {
            pu_flag.set(true);
            if !in_content {
                pu_rt.focus_input();
            }
            pu_rt.toggle_menu();
        }
    });

    let clk_rt = ctx.runtime.clone();
    let mut clk_flag = toggled_on_pointer;
    let on_click = EventHandler::new(move |_evt: MouseEvent| {
        if is_inactive {
            return;
        }
        if *clk_flag.peek() {
            clk_flag.set(false);
            return;
        }
        if !in_content {
            clk_rt.focus_input();
        }
        clk_rt.toggle_menu();
    });

    let key_rt = ctx.runtime.clone();
    let on_key_down = EventHandler::new(move |evt: KeyboardEvent| {
        if is_inactive || is_ime_composing_key(&evt) {
            return;
        }
        match evt.key() {
            Key::Named(NamedKey::Enter) => {
                evt.prevent_default();
                if !in_content {
                    key_rt.focus_input();
                }
                key_rt.toggle_menu();
            }
            Key::Character(ref s) if s == " " => {
                evt.prevent_default();
                if !in_content {
                    key_rt.focus_input();
                }
                key_rt.toggle_menu();
            }
            _ => {}
        }
    });

    let focus_in_rt = ctx.runtime.clone();
    let on_focus_in = EventHandler::new(move |evt: FocusEvent| {
        focus_in_rt.notify_composite_focus_in(evt);
    });
    let focus_out_rt = ctx.runtime.clone();
    let on_focus_out = EventHandler::new(move |evt: FocusEvent| {
        focus_out_rt.notify_composite_focus_out(evt);
    });
    let mount_rt = ctx.runtime.clone();
    let on_mounted = EventHandler::new(move |evt: MountedEvent| {
        mount_rt.capture_trigger_mount(evt.data());
    });

    let id_str = attrs.id().to_owned();
    let aria_haspopup = attrs.aria_haspopup();
    let aria_expanded = attrs.aria_expanded();
    let aria_controls = attrs.aria_controls().map(str::to_owned);
    let aria_invalid = attrs.aria_invalid();
    let aria_describedby = attrs.aria_describedby().map(str::to_owned);
    let aria_required = attrs.aria_required();
    let aria_readonly = attrs.aria_readonly();
    let data_state = attrs.data_state_str();
    let data_open = attrs.data_open();
    let data_closed = attrs.data_closed();
    let data_popup_open = attrs.data_popup_open();
    let data_popup_side = attrs.data_popup_side();
    let data_list_empty = attrs.data_list_empty();
    let data_pressed = attrs.data_pressed();
    let data_placeholder = attrs.data_placeholder();
    let data_disabled = attrs.data_disabled();
    let data_readonly = attrs.data_readonly();
    let data_required = attrs.data_required();
    let data_invalid = attrs.data_invalid();

    let mut base = Vec::with_capacity(32);
    base.push(Attribute::new("id", id_str, None, false));
    base.push(Attribute::new("type", "button", None, false));
    if in_content {
        base.push(Attribute::new("role", "combobox", None, false));
        base.push(Attribute::new("tabindex", "0", None, false));
    } else {
        base.push(Attribute::new("tabindex", "-1", None, false));
    }
    base.push(Attribute::new("aria-haspopup", aria_haspopup, None, false));
    base.push(Attribute::new("aria-expanded", aria_expanded, None, false));
    push_attr_opt(&mut base, "aria-controls", aria_controls);
    push_attr_opt(&mut base, "aria-invalid", aria_invalid);
    push_attr_opt(&mut base, "aria-describedby", aria_describedby);
    push_attr_opt(&mut base, "aria-labelledby", label_id);
    push_attr_opt(&mut base, "aria-required", aria_required);
    push_attr_opt(&mut base, "aria-readonly", aria_readonly);
    if is_disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    base.push(Attribute::new("data-combobox-trigger", "", None, false));
    base.push(Attribute::new("data-state", data_state, None, false));
    push_attr_opt(&mut base, "data-open", data_open);
    push_attr_opt(&mut base, "data-closed", data_closed);
    push_attr_opt(&mut base, "data-popup-open", data_popup_open);
    push_attr_opt(&mut base, "data-popup-side", data_popup_side);
    push_attr_opt(&mut base, "data-list-empty", data_list_empty);
    push_attr_opt(&mut base, "data-pressed", data_pressed);
    push_attr_opt(&mut base, "data-placeholder", data_placeholder);
    push_attr_opt(&mut base, "data-disabled", data_disabled);
    push_attr_opt(&mut base, "data-readonly", data_readonly);
    push_attr_opt(&mut base, "data-required", data_required);
    push_attr_opt(&mut base, "data-invalid", data_invalid);
    if ctx.runtime.is_open() && ctx.runtime.is_modal() {
        base.push(Attribute::new("style", "pointer-events: auto;", None, false));
    }
    push_event_handler(&mut base, "onmousedown", Some(on_mouse_down));
    push_event_handler(&mut base, "onpointerdown", Some(on_pointer_down));
    push_event_handler(&mut base, "onpointerup", Some(on_pointer_up));
    push_event_handler(&mut base, "onclick", Some(on_click));
    push_event_handler(&mut base, "onkeydown", Some(on_key_down));
    push_event_handler(&mut base, "onfocusin", Some(on_focus_in));
    push_event_handler(&mut base, "onfocusout", Some(on_focus_out));
    push_event_handler(&mut base, "onmounted", Some(on_mounted));

    let user = collect_user_attrs(props.class, props.style, extracted.rest);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {props.children}
        }
    }
}
