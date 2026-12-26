use dioxus::prelude::*;
use iconoxus::lucide::{Bold, Heart, Italic, TextAlignCenter, TextAlignEnd, TextAlignStart, Underline};
use monoxus::{Toggle, ToggleGroup};
use storybooxus::storycore::ControlValue;

use super::{body_of, render_code_with_controls, squash};

#[test]
fn toggle_and_toggle_group_codegen_match_rustc_compiled_golden() {
    let default_toggle = golden! {
        Toggle {
            "aria-label": "Favorite",
            Heart {}
        }
    };
    let generated_toggle = render_code_with_controls("toggle", &[], false);
    assert!(generated_toggle.contains("use iconoxus::lucide::Heart;"));
    assert!(generated_toggle.contains("use monoxus::Toggle;"));
    assert_eq!(body_of(&generated_toggle), squash(default_toggle));

    let disabled_toggle = golden! {
        Toggle {
            "aria-label": "Favorite",
            disabled: true,
            Heart {}
        }
    };
    let generated_disabled_toggle = render_code_with_controls(
        "toggle",
        &[("disabled", ControlValue::Boolean(true))],
        false,
    );
    assert_eq!(body_of(&generated_disabled_toggle), squash(disabled_toggle));

    let default_group = golden! {
        ToggleGroup {
            "aria-label": "Text alignment",
            default_value: "left",
            Toggle {
                value: "left",
                "aria-label": "Align left",
                TextAlignStart {}
            }
            Toggle {
                value: "center",
                "aria-label": "Align center",
                TextAlignCenter {}
            }
            Toggle {
                value: "right",
                "aria-label": "Align right",
                TextAlignEnd {}
            }
        }
    };
    let generated_group = render_code_with_controls("toggle-group", &[], false);
    assert!(
        generated_group
            .contains("use iconoxus::lucide::{TextAlignCenter, TextAlignEnd, TextAlignStart};")
    );
    assert!(generated_group.contains("use monoxus::{Toggle, ToggleGroup};"));
    assert_eq!(body_of(&generated_group), squash(default_group));

    let multi_group = golden! {
        ToggleGroup {
            "aria-label": "Text formatting options",
            multiple: true,
            default_values: vec!["bold".to_string(), "italic".to_string()],
            Toggle {
                value: "bold",
                "aria-label": "Bold",
                Bold {}
            }
            Toggle {
                value: "italic",
                "aria-label": "Italic",
                Italic {}
            }
            Toggle {
                value: "underline",
                "aria-label": "Underline",
                Underline {}
            }
        }
    };
    let generated_multi = render_code_with_controls("toggle-group-multiple", &[], false);
    assert!(generated_multi.contains("use iconoxus::lucide::{Bold, Italic, Underline};"));
    assert!(generated_multi.contains("use monoxus::{Toggle, ToggleGroup};"));
    assert_eq!(body_of(&generated_multi), squash(multi_group));
}
