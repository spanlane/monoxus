use dioxus::prelude::*;
use iconoxus::lucide::{Check, ChevronDown, ChevronUp, ChevronsUpDown, X};
use monoxus::{Combobox, ScrollArea, Select};
use storybooxus::storycore::ControlValue;

use super::{body_of, render_code_with_controls, squash};

#[test]
fn select_codegen_matches_rustc_compiled_golden() {
    // 1. select (Default — Hero)
    let _compiled_default: fn() -> Element = || {
        const APPLES: [(&str, &str); 2] = [("gala", "Gala"), ("fuji", "Fuji")];
        rsx! {
            div {
                Select {
                    invalid: true,
                    allow_deselect: true,
                    loop_selection: true,
                    Select::Label { "Apple" }
                    Select::Trigger {
                        Select::Value {
                            placeholder: "Pick one",
                        }
                        Select::Icon {
                            ChevronsUpDown {
                                "aria-hidden": "true",
                            }
                        }
                    }
                    Select::Portal {
                        Select::Positioner {
                            align_item_with_trigger: false,
                            side: Select::Side::Top,
                            align: Select::Align::Start,
                            side_offset: 8.0,
                            align_offset: -4.0,
                            Select::Popup {
                                escape_key_down_behavior: Select::DismissBehavior::Ignore,
                                Select::ScrollUpArrow {
                                    ChevronUp { "aria-hidden": "true", }
                                }
                                Select::List {
                                    for (value, label) in APPLES {
                                        Select::Item {
                                            value: value,
                                            label: label,
                                            Select::ItemIndicator { Check { "aria-hidden": "true", } }
                                            Select::ItemText { "{label}" }
                                        }
                                    }
                                }
                                Select::ScrollDownArrow {
                                    ChevronDown { "aria-hidden": "true", }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let default_select = "div { Select { invalid: true, allow_deselect: true, loop_selection: true, Select::Label { \"Apple\" } Select::Trigger { Select::Value { placeholder: \"Pick one\", } Select::Icon { ChevronsUpDown { \"aria-hidden\": \"true\", } } } Select::Portal { Select::Positioner { align_item_with_trigger: false, side: Select::Side::Top, align: Select::Align::Start, side_offset: 8.0, align_offset: -4.0, Select::Popup { escape_key_down_behavior: Select::DismissBehavior::Ignore, Select::ScrollUpArrow { ChevronUp { \"aria-hidden\": \"true\", } } Select::List { for (value, label) in APPLES { Select::Item { value: value, label: label, Select::ItemIndicator { Check { \"aria-hidden\": \"true\", } } Select::ItemText { \"{label}\" } } } } Select::ScrollDownArrow { ChevronDown { \"aria-hidden\": \"true\", } } } } } } }";
    let generated = render_code_with_controls(
        "select",
        &[
            ("placeholder", ControlValue::Text(String::from("Pick one"))),
            ("invalid", ControlValue::Boolean(true)),
            ("allow_deselect", ControlValue::Boolean(true)),
            ("loop_selection", ControlValue::Boolean(true)),
            ("align_item_with_trigger", ControlValue::Boolean(false)),
            ("side", ControlValue::Choice(String::from("top"))),
            ("align", ControlValue::Choice(String::from("start"))),
            ("side_offset", ControlValue::Float(8.0)),
            ("align_offset", ControlValue::Float(-4.0)),
            (
                "escape_key_down_behavior",
                ControlValue::Choice(String::from("ignore")),
            ),
        ],
        false,
    );
    assert!(
        generated.starts_with(
            "use monoxus::Select;\nuse iconoxus::lucide::{Check, ChevronDown, ChevronUp, ChevronsUpDown};\n\nconst APPLES:"
        ),
        "{generated}"
    );
    assert_eq!(body_of(&generated), squash(default_select));

    let select_default_min = render_code_with_controls("select", &[], false);
    assert!(!select_default_min.contains("DismissBehavior"), "{select_default_min}");
    let select_default_full = render_code_with_controls("select", &[], true);
    assert!(select_default_full.contains("align_offset: 0.0,"), "{select_default_full}");
    assert!(
        select_default_full.contains("escape_key_down_behavior: Select::DismissBehavior::Close,"),
        "{select_default_full}"
    );
    assert!(
        !select_default_full.contains("monoxus::foundation::"),
        "{select_default_full}"
    );

    // 2. select-grouped
    let _compiled_grouped: fn() -> Element = || {
        const FRUITS: [(&str, &str); 1] = [("apple", "Apple")];
        const VEGETABLES: [(&str, &str); 1] = [("broccoli", "Broccoli")];
        rsx! {
            div {
                Select {
                    Select::Label { "Produce" }
                    Select::Trigger {
                        Select::Value { placeholder: "Select produce", }
                        Select::Icon { ChevronsUpDown { "aria-hidden": "true", } }
                    }
                    Select::Portal {
                        Select::Positioner {
                            side_offset: 4.0,
                            Select::Popup {
                                Select::ScrollUpArrow { ChevronUp { "aria-hidden": "true", } }
                                Select::List {
                                    Select::Group {
                                        Select::GroupLabel { "Fruits" }
                                        for (value, label) in FRUITS {
                                            Select::Item { value: value, label: label, Select::ItemIndicator { Check { "aria-hidden": "true", } } Select::ItemText { "{label}" } }
                                        }
                                    }
                                    Select::Separator {}
                                    Select::Group {
                                        Select::GroupLabel { "Vegetables" }
                                        for (value, label) in VEGETABLES {
                                            Select::Item { value: value, label: label, Select::ItemIndicator { Check { "aria-hidden": "true", } } Select::ItemText { "{label}" } }
                                        }
                                    }
                                }
                                Select::ScrollDownArrow { ChevronDown { "aria-hidden": "true", } }
                            }
                        }
                    }
                }
            }
        }
    };
    let grouped = "div { Select { Select::Label { \"Produce\" } Select::Trigger { Select::Value { placeholder: \"Select produce\", } Select::Icon { ChevronsUpDown { \"aria-hidden\": \"true\", } } } Select::Portal { Select::Positioner { side_offset: 4.0, Select::Popup { Select::ScrollUpArrow { ChevronUp { \"aria-hidden\": \"true\", } } Select::List { Select::Group { Select::GroupLabel { \"Fruits\" } for (value, label) in FRUITS { Select::Item { value: value, label: label, Select::ItemIndicator { Check { \"aria-hidden\": \"true\", } } Select::ItemText { \"{label}\" } } } } Select::Separator {} Select::Group { Select::GroupLabel { \"Vegetables\" } for (value, label) in VEGETABLES { Select::Item { value: value, label: label, Select::ItemIndicator { Check { \"aria-hidden\": \"true\", } } Select::ItemText { \"{label}\" } } } } } Select::ScrollDownArrow { ChevronDown { \"aria-hidden\": \"true\", } } } } } } }";
    let generated = render_code_with_controls("select-grouped", &[], false);
    assert!(generated.contains("const FRUITS:"), "{generated}");
    assert!(generated.contains("const VEGETABLES:"), "{generated}");
    assert_eq!(body_of(&generated), squash(grouped));

    // 3. select-multiple
    let _compiled_multiple: fn() -> Element = || {
        const LANGUAGES: [(&str, &str); 2] = [("javascript", "JavaScript"), ("typescript", "TypeScript")];
        rsx! {
            div {
                Select {
                    multiple: true,
                    default_values: vec![
                        String::from("javascript"),
                        String::from("typescript"),
                    ],
                    Select::Label { "Languages" }
                    Select::Trigger {
                        Select::Value { "JavaScript (+1 more)" }
                        Select::Icon { ChevronsUpDown { "aria-hidden": "true", } }
                    }
                    Select::Portal {
                        Select::Positioner {
                            side_offset: 4.0,
                            align_item_with_trigger: false,
                            Select::Popup {
                                for (value, label) in LANGUAGES {
                                    Select::Item { value: value, label: label, Select::ItemIndicator { Check { "aria-hidden": "true", } } Select::ItemText { "{label}" } }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let multiple = "div { Select { multiple: true, default_values: vec![String::from(\"javascript\"), String::from(\"typescript\"),], Select::Label { \"Languages\" } Select::Trigger { Select::Value { \"JavaScript (+1 more)\" } Select::Icon { ChevronsUpDown { \"aria-hidden\": \"true\", } } } Select::Portal { Select::Positioner { side_offset: 4.0, align_item_with_trigger: false, Select::Popup { for (value, label) in LANGUAGES { Select::Item { value: value, label: label, Select::ItemIndicator { Check { \"aria-hidden\": \"true\", } } Select::ItemText { \"{label}\" } } } } } } } }";
    let generated = render_code_with_controls("select-multiple", &[], false);
    assert!(generated.contains("const LANGUAGES:"), "{generated}");
    assert_eq!(body_of(&generated), squash(multiple));

    // 4. select-object-values
    let _compiled_object: fn() -> Element = || {
        const METHODS: [(&str, &str, &str, &str); 1] = [
            ("standard", "Standard", "Delivers in 4-6 business days", "$4.99"),
        ];
        rsx! {
            div {
                Select {
                    default_value: "standard",
                    Select::Label { "Shipping method" }
                    Select::Trigger {
                        Select::Value {
                            span {
                                span { "Standard" }
                                span { "Delivers in 4-6 business days ($4.99)" }
                            }
                        }
                        Select::Icon { ChevronsUpDown { "aria-hidden": "true", } }
                    }
                    Select::Portal {
                        Select::Positioner {
                            side_offset: 4.0,
                            Select::Popup {
                                Select::ScrollUpArrow { ChevronUp { "aria-hidden": "true", } }
                                Select::List {
                                    for (id, name, duration, price) in METHODS {
                                        Select::Item {
                                            value: id,
                                            label: name,
                                            Select::ItemIndicator { Check { "aria-hidden": "true", } }
                                            Select::ItemText {
                                                span { "{name}" }
                                                span { "{duration} ({price})" }
                                            }
                                        }
                                    }
                                }
                                Select::ScrollDownArrow { ChevronDown { "aria-hidden": "true", } }
                            }
                        }
                    }
                }
            }
        }
    };
    let object_values = "div { Select { default_value: \"standard\", Select::Label { \"Shipping method\" } Select::Trigger { Select::Value { span { span { \"Standard\" } span { \"Delivers in 4-6 business days ($4.99)\" } } } Select::Icon { ChevronsUpDown { \"aria-hidden\": \"true\", } } } Select::Portal { Select::Positioner { side_offset: 4.0, Select::Popup { Select::ScrollUpArrow { ChevronUp { \"aria-hidden\": \"true\", } } Select::List { for (id, name, duration, price) in METHODS { Select::Item { value: id, label: name, Select::ItemIndicator { Check { \"aria-hidden\": \"true\", } } Select::ItemText { span { \"{name}\" } span { \"{duration} ({price})\" } } } } } Select::ScrollDownArrow { ChevronDown { \"aria-hidden\": \"true\", } } } } } } }";
    let generated = render_code_with_controls("select-object-values", &[], false);
    assert!(generated.contains("const METHODS:"), "{generated}");
    assert_eq!(body_of(&generated), squash(object_values));
}

#[test]
fn scroll_area_codegen_matches_rustc_compiled_golden() {
    // 1. scroll-area (Default — Hero)
    let default_sa = golden! {
        ScrollArea {
            ScrollArea::Viewport {
                ScrollArea::Content {
                    p {
                        "Vernacular architecture is building done outside any academic tradition, and without professional guidance. It is not a particular architectural movement or style, but rather a broad category, encompassing a wide range and variety of building types, with differing methods of construction, from around the world, both historical and extant and classical and modern. Vernacular architecture constitutes 95% of the world's built environment, as estimated in 1995 by Amos Rapoport, as measured against the small percentage of new buildings every year designed by architects and built by engineers."
                    }
                    p {
                        "This type of architecture usually serves immediate, local needs, is constrained by the materials available in its particular region and reflects local traditions and cultural practices. The study of vernacular architecture does not examine formally schooled architects, but instead that of the design skills and tradition of local builders, who were rarely given any attribution for the work. More recently, vernacular architecture has been examined by designers and the building industry in an effort to be more energy conscious with contemporary design and construction—part of a broader interest in sustainable design."
                    }
                }
            }
            ScrollArea::Scrollbar {
                ScrollArea::Thumb {}
            }
        }
    };
    let generated = render_code_with_controls("scroll-area", &[], false);
    assert!(generated.contains("use monoxus::ScrollArea;"), "{generated}");
    assert_eq!(body_of(&generated), squash(default_sa));

    let configured_sa = golden! {
        ScrollArea {
            r#type: ScrollArea::Type::Hover,
            scroll_hide_delay: 900,
            overflow_edge_threshold: ScrollArea::OverflowEdgeThreshold::all(12.0),
            ScrollArea::Viewport {
                ScrollArea::Content {
                    p {
                        "Vernacular architecture is building done outside any academic tradition, and without professional guidance. It is not a particular architectural movement or style, but rather a broad category, encompassing a wide range and variety of building types, with differing methods of construction, from around the world, both historical and extant and classical and modern. Vernacular architecture constitutes 95% of the world's built environment, as estimated in 1995 by Amos Rapoport, as measured against the small percentage of new buildings every year designed by architects and built by engineers."
                    }
                    p {
                        "This type of architecture usually serves immediate, local needs, is constrained by the materials available in its particular region and reflects local traditions and cultural practices. The study of vernacular architecture does not examine formally schooled architects, but instead that of the design skills and tradition of local builders, who were rarely given any attribution for the work. More recently, vernacular architecture has been examined by designers and the building industry in an effort to be more energy conscious with contemporary design and construction—part of a broader interest in sustainable design."
                    }
                }
            }
            ScrollArea::Scrollbar {
                ScrollArea::Thumb {}
            }
        }
    };
    let generated_cfg = render_code_with_controls(
        "scroll-area",
        &[
            ("scroll_type", ControlValue::Choice(String::from("hover"))),
            ("scroll_hide_delay", ControlValue::Integer(900)),
            ("overflow_edge_threshold", ControlValue::Float(12.0)),
        ],
        false,
    );
    assert_eq!(body_of(&generated_cfg), squash(configured_sa));

    // 2. scroll-area-both (Both scrollbars)
    let _compiled_both: fn() -> Element = || {
        rsx! {
            ScrollArea {
                ScrollArea::Viewport {
                    ScrollArea::Content {
                        ul {
                            for idx in 1..=100 {
                                li {
                                    "{idx}"
                                }
                            }
                        }
                    }
                }
                ScrollArea::Scrollbar {
                    ScrollArea::Thumb {}
                }
                ScrollArea::Scrollbar {
                    orientation: ScrollArea::Orientation::Horizontal,
                    ScrollArea::Thumb {}
                }
                ScrollArea::Corner {}
            }
        }
    };
    let both_sa = "ScrollArea { ScrollArea::Viewport { ScrollArea::Content { ul { for idx in 1..=100 { li { \"{idx}\" } } } } } ScrollArea::Scrollbar { ScrollArea::Thumb {} } ScrollArea::Scrollbar { orientation: ScrollArea::Orientation::Horizontal, ScrollArea::Thumb {} } ScrollArea::Corner {} }";
    let generated_both = render_code_with_controls("scroll-area-both", &[], false);
    assert_eq!(body_of(&generated_both), squash(both_sa));

    // 3. scroll-area-scroll-fade (Gradient scroll fade)
    let fade_sa = golden! {
        ScrollArea {
            ScrollArea::Viewport {
                ScrollArea::Content {
                    p {
                        "Vernacular architecture is building done outside any academic tradition, and without professional guidance. It is not a particular architectural movement or style, but rather a broad category, encompassing a wide range and variety of building types, with differing methods of construction, from around the world, both historical and extant and classical and modern. Vernacular architecture constitutes 95% of the world's built environment, as estimated in 1995 by Amos Rapoport, as measured against the small percentage of new buildings every year designed by architects and built by engineers."
                    }
                    p {
                        "This type of architecture usually serves immediate, local needs, is constrained by the materials available in its particular region and reflects local traditions and cultural practices. The study of vernacular architecture does not examine formally schooled architects, but instead that of the design skills and tradition of local builders, who were rarely given any attribution for the work. More recently, vernacular architecture has been examined by designers and the building industry in an effort to be more energy conscious with contemporary design and construction—part of a broader interest in sustainable design."
                    }
                }
            }
            ScrollArea::Scrollbar {
                ScrollArea::Thumb {}
            }
        }
    };
    let generated_fade = render_code_with_controls("scroll-area-scroll-fade", &[], false);
    assert_eq!(body_of(&generated_fade), squash(fade_sa));
}

#[test]
fn combobox_codegen_matches_rustc_compiled_golden() {
    // 1. combobox (Default — Hero)
    let _compiled_default: fn() -> Element = || {
        rsx! {
            Combobox {
                div {
                    label { r#for: "combobox-hero-input", "Choose a fruit" }
                    Combobox::InputGroup {
                        Combobox::Input {
                            id: "combobox-hero-input",
                            placeholder: "e.g. Apple",
                        }
                        div {
                            Combobox::Clear {
                                "aria-label": "Clear selection",
                                X { "aria-hidden": "true" }
                            }
                            Combobox::Trigger {
                                "aria-label": "Open popup",
                                ChevronDown { "aria-hidden": "true" }
                            }
                        }
                    }
                }
                Combobox::Portal {
                    Combobox::Positioner {
                        side_offset: 4.0,
                        Combobox::Popup {
                            Combobox::Empty {
                                div { "No fruits found." }
                            }
                            Combobox::List {
                                Combobox::Item {
                                    value: "apple",
                                    label: "Apple",
                                    Combobox::ItemIndicator {
                                        Check { "aria-hidden": "true" }
                                    }
                                    span { "Apple" }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let generated = render_code_with_controls("combobox", &[], false);
    assert!(generated.contains("use monoxus::Combobox;"), "{generated}");
    assert!(generated.contains("Choose a fruit"), "{generated}");
    assert!(generated.contains("Combobox::InputGroup"), "{generated}");
    assert!(generated.contains("Combobox::Positioner"), "{generated}");
    assert!(generated.contains("side_offset: 4.0"), "{generated}");
    assert!(generated.contains("Passionfruit"), "{generated}");

    let generated_cfg = render_code_with_controls(
        "combobox",
        &[
            ("disabled", ControlValue::Boolean(true)),
            ("read_only", ControlValue::Boolean(true)),
            ("filter_mode", ControlValue::Choice(String::from("starts-with"))),
            ("auto_highlight", ControlValue::Choice(String::from("always"))),
            ("side", ControlValue::Choice(String::from("top"))),
            ("escape_key_down_behavior", ControlValue::Choice(String::from("ignore"))),
        ],
        false,
    );
    assert!(generated_cfg.contains("disabled: true"), "{generated_cfg}");
    assert!(generated_cfg.contains("read_only: true"), "{generated_cfg}");
    assert!(
        generated_cfg.contains("filter_mode: Combobox::FilterMode::StartsWith"),
        "{generated_cfg}"
    );
    assert!(
        generated_cfg.contains("auto_highlight: Combobox::AutoHighlight::Always"),
        "{generated_cfg}"
    );
    assert!(
        generated_cfg.contains("side: Combobox::Side::Top"),
        "{generated_cfg}"
    );
    assert!(
        generated_cfg.contains("escape_key_down_behavior: Combobox::DismissBehavior::Ignore"),
        "{generated_cfg}"
    );

    // 2. combobox-create-items
    let generated_ci = render_code_with_controls("combobox-create-items", &[], false);
    assert!(generated_ci.contains("Combobox::create_items"), "{generated_ci}");
    assert!(generated_ci.contains("default_value: \"banana\""), "{generated_ci}");

    // 3. combobox-grouped
    let generated_grp = render_code_with_controls("combobox-grouped", &[], false);
    assert!(generated_grp.contains("Combobox::Group"), "{generated_grp}");
    assert!(generated_grp.contains("Combobox::GroupLabel"), "{generated_grp}");
    assert!(generated_grp.contains("Combobox::Collection"), "{generated_grp}");

    // 4. combobox-multiple
    let generated_multi = render_code_with_controls("combobox-multiple", &[], false);
    assert!(generated_multi.contains("multiple: true"), "{generated_multi}");
    assert!(generated_multi.contains("Combobox::Value"), "{generated_multi}");
    assert!(generated_multi.contains("Combobox::Chips"), "{generated_multi}");

    // 5. combobox-async-single & 6. combobox-async-multiple
    let generated_as = render_code_with_controls("combobox-async-single", &[], false);
    assert!(generated_as.contains("should_filter: false"), "{generated_as}");
    assert!(generated_as.contains("Combobox::Status"), "{generated_as}");
    let generated_am = render_code_with_controls("combobox-async-multiple", &[], false);
    assert!(generated_am.contains("multiple: true"), "{generated_am}");
    assert!(generated_am.contains("should_filter: false"), "{generated_am}");
    assert!(generated_am.contains("Combobox::Status"), "{generated_am}");

    // 7. combobox-virtualized
    let _compiled_virt: fn() -> Element = || {
        rsx! {
            Combobox {
                virtualized: true,
                div {
                    label { r#for: "combobox-virtualized-input", "Search 10,000 items" }
                    Combobox::Input {
                        id: "combobox-virtualized-input",
                        placeholder: "e.g. Item 0042",
                    }
                }
                Combobox::Portal {
                    Combobox::Positioner {
                        side_offset: 4.0,
                        Combobox::Popup {
                            Combobox::Empty {
                                div { "No items found." }
                            }
                            Combobox::List {}
                        }
                    }
                }
            }
        }
    };
    let generated_virt = render_code_with_controls("combobox-virtualized", &[], false);
    assert!(generated_virt.contains("virtualized: true"), "{generated_virt}");
    assert!(generated_virt.contains("Search 10,000 items"), "{generated_virt}");
}
