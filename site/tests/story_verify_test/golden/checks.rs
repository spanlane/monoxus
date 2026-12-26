use dioxus::prelude::*;
use iconoxus::lucide::{Check, Minus};
use monoxus::{Checkbox, RadioGroup, Switch};
use storybooxus::storycore::ControlValue;

use super::{body_of, preamble_of, render_code_with_controls, squash};

#[test]
fn checkbox_codegen_matches_rustc_compiled_golden() {
    let default_cb = golden! {
        label {
            Checkbox {
                default_checked: Checkbox::CheckedState::Checked,
                Checkbox::Indicator {
                    Check {}
                }
            }
            "Enable notifications"
        }
    };
    let generated_default = render_code_with_controls("checkbox", &[], false);
    assert!(generated_default.contains("use iconoxus::lucide::Check;"));
    assert!(generated_default.contains("use monoxus::Checkbox;"));
    assert_eq!(body_of(&generated_default), squash(default_cb));

    let customized_cb = golden! {
        label {
            Checkbox {
                default_checked: Checkbox::CheckedState::Checked,
                disabled: true,
                indeterminate: true,
                Checkbox::Indicator {
                    keep_mounted: true,
                    Check {}
                }
            }
            "Accept terms"
        }
    };
    let generated_custom = render_code_with_controls(
        "checkbox",
        &[
            ("label", ControlValue::Text("Accept terms".into())),
            ("disabled", ControlValue::Boolean(true)),
            ("indeterminate", ControlValue::Boolean(true)),
            ("keep_mounted", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert_eq!(body_of(&generated_custom), squash(customized_cb));

    // checkbox-group (with preamble const APPLES)
    let _compiled_group: fn() -> Element = || {
        const APPLES: [(&str, &str); 3] = [
            ("fuji-apple", "Fuji"),
            ("gala-apple", "Gala"),
            ("granny-smith-apple", "Granny Smith"),
        ];
        rsx! {
            Checkbox::Group {
                default_values: vec!["fuji-apple".to_string()],
                Checkbox::GroupLabel {
                    "Apples"
                }
                for (val, text) in APPLES {
                    label {
                        Checkbox {
                            value: val,
                            Checkbox::Indicator {
                                Check {}
                            }
                        }
                        "{text}"
                    }
                }
            }
        }
    };
    let generated_group = render_code_with_controls("checkbox-group", &[], false);
    assert!(preamble_of(&generated_group).contains("constAPPLES"));
    assert!(body_of(&generated_group).contains("Checkbox::Group"));
    assert!(body_of(&generated_group).contains("Checkbox::GroupLabel"));

    // checkbox-parent (with preamble signal + all_values)
    let _compiled_parent: fn() -> Element = || {
        const APPLES: [(&str, &str); 3] = [
            ("fuji-apple", "Fuji"),
            ("gala-apple", "Gala"),
            ("granny-smith-apple", "Granny Smith"),
        ];
        let mut selected = use_signal(Vec::<String>::new);
        let all_apples: Vec<String> = APPLES.iter().map(|(val, _)| (*val).to_string()).collect();
        rsx! {
            Checkbox::Group {
                values: selected(),
                all_values: all_apples,
                on_values_change: move |next| selected.set(next),
                label {
                    Checkbox {
                        parent: true,
                        Checkbox::Indicator {
                            if !selected().is_empty() && selected().len() < APPLES.len() {
                                Minus {}
                            } else {
                                Check {}
                            }
                        }
                    }
                    "Apples"
                }
                div {
                    for (val, text) in APPLES {
                        label {
                            Checkbox {
                                value: val,
                                Checkbox::Indicator {
                                    Check {}
                                }
                            }
                            "{text}"
                        }
                    }
                }
            }
        }
    };
    let generated_parent = render_code_with_controls("checkbox-parent", &[], false);
    assert!(generated_parent.contains("use monoxus::Checkbox;"));
    assert!(preamble_of(&generated_parent).contains("all_apples"));
    assert!(body_of(&generated_parent).contains("parent:true"));

    // checkbox-nested-parent
    let generated_nested = render_code_with_controls("checkbox-nested-parent", &[], false);
    assert!(generated_nested.contains("use monoxus::Checkbox;"));
    assert!(preamble_of(&generated_nested).contains("USER_MANAGEMENT_PERMISSIONS"));
    assert!(body_of(&generated_nested).contains("UserPermissions"));
    assert!(body_of(&generated_nested).contains("ManageUsers"));
}

#[test]
fn radio_group_and_switch_codegen_match_rustc_compiled_golden() {
    // radio-group
    let _compiled_radio: fn() -> Element = || {
        const APPLES: [(&str, &str); 3] = [
            ("fuji-apple", "Fuji"),
            ("gala-apple", "Gala"),
            ("granny-smith-apple", "Granny Smith"),
        ];
        rsx! {
            RadioGroup {
                default_value: "fuji-apple",
                "aria-labelledby": "best-apple-caption",
                div {
                    id: "best-apple-caption",
                    "Best apple"
                }
                for (val, text) in APPLES {
                    label {
                        RadioGroup::Item {
                            value: val,
                            RadioGroup::Indicator {}
                        }
                        "{text}"
                    }
                }
            }
        }
    };
    let generated_radio = render_code_with_controls("radio-group", &[], false);
    assert!(generated_radio.contains("use monoxus::RadioGroup;"));
    assert!(preamble_of(&generated_radio).contains("constAPPLES"));
    assert!(body_of(&generated_radio).contains("RadioGroup::Item"));

    // switch
    let default_switch = golden! {
        label {
            Switch {
                default_checked: true,
                Switch::Thumb {}
            }
            "Notifications"
        }
    };
    let generated_switch = render_code_with_controls("switch", &[], false);
    assert!(generated_switch.contains("use monoxus::Switch;"));
    assert_eq!(body_of(&generated_switch), squash(default_switch));

    let custom_switch = golden! {
        label {
            Switch {
                default_checked: true,
                disabled: true,
                invalid: true,
                Switch::Thumb {}
            }
            "Dark mode"
        }
    };
    let generated_switch_custom = render_code_with_controls(
        "switch",
        &[
            ("label", ControlValue::Text("Dark mode".into())),
            ("disabled", ControlValue::Boolean(true)),
            ("invalid", ControlValue::Boolean(true)),
        ],
        false,
    );
    assert_eq!(body_of(&generated_switch_custom), squash(custom_switch));
}
