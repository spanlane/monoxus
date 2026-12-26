use iconoxus::lucide::{TextAlignCenter, TextAlignEnd, TextAlignStart};
use monoxus::{Toggle, ToggleGroup};

rsx! {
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
}