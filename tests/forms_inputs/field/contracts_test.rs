use dioxus::prelude::*;
use monoxus_dom_forms::field::{
    Field, FieldControl, FieldControlAttrs, FieldDescription, FieldError,
    FieldLabel, FieldOrientation, FieldRoot,
};


#[test]
fn m2b_core_builders_and_controlled_select_flags_contract() {
    use monoxus::foundation::shared::ScopeHandle;
    use monoxus_dom_forms::otp_field::{OtpFieldDefinition, OtpFieldSelection};
    use monoxus_dom_forms::rating_group::{
        Direction as RatingDirection, Orientation as RatingOrientation, RatingGroupItemAttributes,
        RatingGroupItemState, RatingGroupRootAttributes,
    };
    use monoxus_dom_select::select::{Select, SelectMode};
    use monoxus_dom_forms::slider::{
        Direction as SliderDirection, Orientation as SliderOrientation, SliderRootAttributes,
        SliderThumbAttributes,
    };

    // 1. Select controlled flags & empty values regression guard
    let sel_scope = ScopeHandle::root("m2b-core").child("select");
    let controlled_empty_multi = Select::new(sel_scope.clone())
        .with_mode(SelectMode::Multiple)
        .with_values_controlled(true)
        .with_values(Vec::new())
        .with_default_values(vec!["a".to_string()]);
    assert!(controlled_empty_multi.is_values_controlled());
    assert!(controlled_empty_multi.values().is_empty());
    assert_eq!(controlled_empty_multi.default_values(), &["a"]);
    assert_eq!(
        controlled_empty_multi
            .trigger_attributes()
            .data_placeholder_str(),
        "true"
    );

    let sel_root_inv = controlled_empty_multi.root_attributes().with_invalid(true);
    assert_eq!(sel_root_inv.data_invalid(), Some(""));
    assert_eq!(
        controlled_empty_multi
            .root_attributes()
            .with_invalid(false)
            .data_invalid(),
        None
    );

    let sel_trig_inv = controlled_empty_multi
        .trigger_attributes()
        .with_invalid(true)
        .with_aria_describedby(Some("desc-1 err-1".to_string()))
        .with_aria_labelledby(Some("lbl-1".to_string()));
    assert_eq!(sel_trig_inv.aria_invalid(), Some("true"));
    assert_eq!(sel_trig_inv.data_invalid(), Some(""));
    assert_eq!(sel_trig_inv.aria_describedby(), Some("desc-1 err-1"));
    assert_eq!(sel_trig_inv.aria_labelledby(), Some("lbl-1"));

    // 2. Slider root & thumb additive builders (zero aria-required on role="slider")
    let slider_root = SliderRootAttributes::new(
        "s-root".to_string(),
        SliderOrientation::Horizontal,
        SliderDirection::Ltr,
        false,
    )
    .with_required(true)
    .with_invalid(true)
    .with_aria_describedby(Some("s-desc".to_string()));
    assert_eq!(slider_root.data_required(), Some(""));
    assert_eq!(slider_root.data_invalid(), Some(""));
    assert_eq!(slider_root.aria_describedby(), Some("s-desc"));

    let slider_thumb = SliderThumbAttributes::new(
        "s-thumb".to_string(),
        25.0,
        0.0,
        100.0,
        SliderOrientation::Horizontal,
        SliderDirection::Ltr,
        false,
        false,
        false,
        25.0,
        None,
        None,
        None,
    )
    .with_required(true)
    .with_invalid(true)
    .with_aria_describedby(Some("s-desc".to_string()));
    assert_eq!(slider_thumb.role(), "slider");
    assert_eq!(slider_thumb.aria_invalid(), Some("true"));
    assert_eq!(slider_thumb.data_invalid(), Some(""));
    assert_eq!(slider_thumb.data_required(), Some(""));
    assert_eq!(slider_thumb.aria_describedby(), Some("s-desc"));

    // 3. OtpField definition & attrs
    let pin_scope = ScopeHandle::root("m2b-core").child("pin");
    let pin_def = OtpFieldDefinition::new(pin_scope).with_invalid(true);
    assert!(pin_def.is_invalid());
    assert_eq!(pin_def.root_attributes(None).data_invalid(), Some(""));
    assert_eq!(
        pin_def.cell_attributes(0, None, false).data_invalid(),
        Some("")
    );
    let pin_in = pin_def
        .input_attributes(None, "12", OtpFieldSelection::empty(), None)
        .with_aria_describedby(Some("pin-d".to_string()))
        .with_aria_labelledby(Some("pin-l".to_string()))
        .with_aria_label(Some("OTP".to_string()));
    assert_eq!(pin_in.aria_invalid(), Some("true"));
    assert_eq!(pin_in.data_invalid(), Some(""));
    assert_eq!(pin_in.aria_describedby(), Some("pin-d"));
    assert_eq!(pin_in.aria_labelledby(), Some("pin-l"));
    assert_eq!(pin_in.aria_label(), Some("OTP"));

    // 4. RatingGroup root & item attrs
    let rg_root = RatingGroupRootAttributes::new(
        "rg-root".to_string(),
        3.0,
        0.0,
        5,
        RatingOrientation::Horizontal,
        RatingDirection::Ltr,
        false,
        false,
        true,
        None,
        None,
        None,
    )
    .with_invalid(true)
    .with_aria_describedby(Some("rg-d".to_string()));
    assert_eq!(rg_root.aria_invalid, Some("true"));
    assert_eq!(rg_root.data_invalid, Some(""));
    assert_eq!(rg_root.aria_describedby.as_deref(), Some("rg-d"));

    let rg_item = RatingGroupItemAttributes::new(
        "rg-item-0".to_string(),
        0,
        RatingOrientation::Horizontal,
        false,
        false,
        RatingGroupItemState::Active,
    )
    .with_invalid(true);
    assert_eq!(rg_item.data_invalid, Some(""));
}

#[test]
fn m3a_core_builders_combobox_date_field_and_range_field_contract() {
    use monoxus_dom_select::combobox::{ComboboxInputAttrs, ComboboxTriggerAttrs};
    use monoxus_dom_datetime::date_field::DateFieldInputAttrs;
    use monoxus_dom_datetime::date_range_field::DateRangeFieldRootAttrs;
    use monoxus::foundation::date_time::field_policy::FieldRangeRole;
    use monoxus::foundation::shared::Direction;

    let cbx_in = ComboboxInputAttrs::new("cbx-in", Some("cbx-ct".into()), true, None, false)
        .with_invalid(true)
        .with_aria_describedby(Some("d1 e1".into()))
        .with_required(true);
    assert_eq!(cbx_in.aria_invalid(), Some("true"));
    assert_eq!(cbx_in.data_invalid(), Some(""));
    assert_eq!(cbx_in.aria_describedby(), Some("d1 e1"));
    assert_eq!(cbx_in.aria_required(), Some("true"));

    let cbx_in_valid = cbx_in.clone().with_invalid(false).with_required(false);
    assert_eq!(cbx_in_valid.aria_invalid(), None);
    assert_eq!(cbx_in_valid.data_invalid(), None);
    assert_eq!(cbx_in_valid.aria_required(), None);

    let cbx_trig = ComboboxTriggerAttrs::new("cbx-tr", Some("cbx-ct".into()), false, false)
        .with_invalid(true)
        .with_aria_describedby(Some("d1 e1".into()))
        .with_required(true);
    assert_eq!(cbx_trig.aria_invalid(), Some("true"));
    assert_eq!(cbx_trig.data_invalid(), Some(""));
    assert_eq!(cbx_trig.aria_describedby(), Some("d1 e1"));
    assert_eq!(cbx_trig.aria_required(), Some("true"));

    let df_in = DateFieldInputAttrs::new(
        "df-in".into(),
        FieldRangeRole::Standalone,
        Some("df-lbl".into()),
        None,
        Direction::Ltr,
        true,
        false,
    )
    .with_aria_describedby(Some("df-desc df-err".into()));
    assert_eq!(df_in.aria_invalid, Some("true"));
    assert_eq!(df_in.data_invalid, Some(""));
    assert_eq!(df_in.aria_describedby.as_deref(), Some("df-desc df-err"));

    let drf_root = DateRangeFieldRootAttrs::new(
        "drf-root".into(),
        "drf-lbl".into(),
        Direction::Ltr,
        true,
        false,
    )
    .with_aria_describedby(Some("drf-desc drf-err".into()));
    assert_eq!(drf_root.aria_invalid, Some("true"));
    assert_eq!(drf_root.data_invalid, Some(""));
    assert_eq!(
        drf_root.aria_describedby.as_deref(),
        Some("drf-desc drf-err")
    );
}

#[test]
fn field_root_and_field_alias_mount_in_vdom() {
    #[component]
    fn App() -> Element {
        rsx! {
            Field {
                id: "email-field",
                name: "email",
                orientation: FieldOrientation::Vertical,
                invalid: true,
                required: true,
                FieldLabel { "Email" }
                FieldControl {
                    child: move |ctrl: monoxus::foundation::compose::ChildProps<FieldControlAttrs>| rsx! {
                        input {
                            ..ctrl.props,
                        }
                    }
                }
                FieldDescription { "We will never share your email." }
                FieldError {
                    errors: vec![
                        String::from("Email is required"),
                        String::from("Email is required"),
                        String::from("Must contain @"),
                    ],
                }
            }
        }
    }

    let mut dom = VirtualDom::new(App);
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
}

#[test]
fn field_optional_handler_toggle_never_panics_dioxus_5894() {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    #[derive(Props, Clone)]
    struct ToggleProps {
        attach_slot: Rc<RefCell<Option<Signal<bool>>>>,
        render_count: Rc<Cell<usize>>,
    }
    impl PartialEq for ToggleProps {
        fn eq(&self, _other: &Self) -> bool {
            true
        }
    }

    #[component]
    fn ToggleHarness(props: ToggleProps) -> Element {
        let attach = use_signal(|| true);
        *props.attach_slot.borrow_mut() = Some(attach);
        props.render_count.set(props.render_count.get() + 1);
        rsx! {
            FieldRoot {
                id: "toggle-root",
                on_mounted: if attach() {
                    Some(EventHandler::new(|_| {}))
                } else {
                    None
                },
                FieldLabel {
                    id: "toggle-label",
                    on_click: if attach() {
                        Some(EventHandler::new(|_| {}))
                    } else {
                        None
                    },
                    on_mouse_down: if attach() {
                        Some(EventHandler::new(|_| {}))
                    } else {
                        None
                    },
                    "Toggle"
                }
            }
        }
    }

    let attach_slot = Rc::new(RefCell::new(None::<Signal<bool>>));
    let render_count = Rc::new(Cell::new(0_usize));
    let mut dom = VirtualDom::new_with_props(
        ToggleHarness,
        ToggleProps {
            attach_slot: Rc::clone(&attach_slot),
            render_count: Rc::clone(&render_count),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(render_count.get(), 1);

    // Flip true -> false -> true across renders to genuinely exercise Dioxus #5894 safety.
    let mut sig = attach_slot.borrow().expect("attach signal initialized");
    dom.in_scope(dioxus::core::ScopeId::ROOT, || sig.set(false));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(render_count.get(), 2);

    dom.in_scope(dioxus::core::ScopeId::ROOT, || sig.set(true));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(render_count.get(), 3);
}
