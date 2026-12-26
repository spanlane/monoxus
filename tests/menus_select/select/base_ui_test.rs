#[cfg(feature = "native")]
mod native_base_ui_tests {
    use blitz_traits::events::{BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent, UiEventData};
    use dioxus::prelude::*;
    use dioxus::prelude::keyboard_types::{Code, Key, NamedKey};
    use monoxus::Select;

    use crate::common::native_fixture::{NATIVE_TEST_LOCK, advance_frame_and_pump, click_and_pump, focus_node, mount_native_scenario, send_key_and_pump};

    #[test]
    fn select_base_ui_split_parts_role_transfer_and_backdrop_dismiss() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn SplitPartsWithListScenario() -> Element {
            rsx! {
                div {
                    style: "width: 600px; height: 500px; padding: 120px 40px;",
                    Select {
                        id: Some("w7a-list".to_string()),
                        Select::Label {
                            id: Some("w7a-root-label".to_string()),
                            "Fruit"
                        }
                        Select::Trigger {
                            class: "w7a-trigger",
                            style: "width: 180px; height: 32px;",
                            Select::Value { placeholder: "Pick a fruit" }
                            Select::Icon { class: "w7a-icon" }
                        }
                        Select::Portal {
                            Select::Backdrop {
                                id: Some("w7a-backdrop".to_string()),
                                style: "position: fixed; inset: 0;",
                            }
                            Select::Positioner {
                                id: Some("w7a-positioner".to_string()),
                                align_item_with_trigger: true,
                                Select::Popup {
                                    id: Some("w7a-popup".to_string()),
                                    style: "width: 180px; background: white;",
                                    Select::Arrow {
                                        id: Some("w7a-arrow".to_string()),
                                    }
                                    Select::ScrollUpArrow {
                                        id: Some("w7a-scroll-up".to_string()),
                                        keep_mounted: true,
                                    }
                                    Select::List {
                                        id: Some("w7a-list-el".to_string()),
                                        Select::Group {
                                            id: Some("w7a-group".to_string()),
                                            Select::GroupLabel {
                                                id: Some("w7a-group-label".to_string()),
                                                "Citrus"
                                            }
                                            Select::Item {
                                                value: "orange".to_string(),
                                                label: "Fresh Orange".to_string(),
                                                style: "height: 32px;",
                                                Select::ItemText { "Fresh Orange" }
                                                Select::ItemIndicator {}
                                            }
                                            Select::Item {
                                                value: "lemon".to_string(),
                                                style: "height: 32px;",
                                                Select::ItemText { "Lemon" }
                                                Select::ItemIndicator {}
                                            }
                                        }
                                        Select::Separator {
                                            id: Some("w7a-sep".to_string()),
                                            orientation: Some(Select::Orientation::Horizontal),
                                        }
                                        Select::Group {
                                            id: Some("w7a-group-2".to_string()),
                                            Select::Label {
                                                id: Some("w7a-nested-label".to_string()),
                                                "Berries"
                                            }
                                            Select::Item {
                                                value: "berry".to_string(),
                                                style: "height: 32px;",
                                                Select::ItemText { "Berry" }
                                                Select::ItemIndicator {}
                                            }
                                        }
                                    }
                                    Select::ScrollDownArrow {
                                        id: Some("w7a-scroll-down".to_string()),
                                        keep_mounted: true,
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(SplitPartsWithListScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // Dual-role root Select::Label links aria-labelledby on Trigger, and clicking focuses trigger without opening.
        assert_eq!(
            harness.attr(".w7a-trigger", "aria-labelledby").as_deref(),
            Some("w7a-root-label")
        );
        assert_eq!(
            harness.attr(".w7a-trigger", "data-placeholder").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr(".w7a-icon", "data-popup-open").as_deref(),
            None
        );

        click_and_pump(&mut harness, "#w7a-root-label");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr(".w7a-trigger", "aria-expanded").as_deref(),
            Some("false")
        );

        // Open popup via trigger click
        click_and_pump(&mut harness, ".w7a-trigger");
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);

        assert_eq!(
            harness.attr(".w7a-trigger", "data-popup-open").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr(".w7a-icon", "data-popup-open").as_deref(),
            Some("")
        );
        assert_eq!(
            harness.attr("#w7a-backdrop", "role").as_deref(),
            Some("presentation")
        );
        assert_eq!(
            harness.attr("#w7a-backdrop", "data-open").as_deref(),
            Some("")
        );

        // Role transfer: Popup becomes presentation, List owns listbox
        assert_eq!(
            harness.attr("#w7a-popup", "role").as_deref(),
            Some("presentation")
        );
        assert_eq!(
            harness.attr("#w7a-list-el", "role").as_deref(),
            Some("listbox")
        );

        // ItemAligned active -> data-side="none", Select::Arrow hidden, unprefixed CSS vars present
        assert_eq!(
            harness.attr("#w7a-positioner", "data-side").as_deref(),
            Some("none")
        );
        assert_eq!(
            harness.attr("#w7a-popup", "data-side").as_deref(),
            Some("none")
        );
        assert!(
            harness.query("#w7a-arrow").is_none(),
            "Select::Arrow must not render when align_item_with_trigger is active"
        );
        let pos_style = harness.attr("#w7a-positioner", "style").unwrap_or_default();
        assert!(
            pos_style.contains("--anchor-width:")
                && pos_style.contains("--available-height:")
                && pos_style.contains("--transform-origin:"),
            "Positioner style must emit unprefixed CSS vars: {pos_style}"
        );

        // GroupLabel and nested dual-role Label inside Group
        assert_eq!(
            harness.attr("#w7a-group", "aria-labelledby").as_deref(),
            Some("w7a-group-label")
        );
        assert_eq!(
            harness.attr("#w7a-group-label", "aria-hidden").as_deref(),
            Some("true")
        );
        assert_eq!(
            harness.attr("#w7a-group-2", "aria-labelledby").as_deref(),
            Some("w7a-nested-label")
        );
        assert_eq!(
            harness.attr("#w7a-sep", "data-orientation").as_deref(),
            Some("horizontal")
        );
        assert_eq!(
            harness.attr("#w7a-scroll-up", "data-direction").as_deref(),
            Some("up")
        );
        assert_eq!(
            harness
                .attr("#w7a-scroll-down", "data-direction")
                .as_deref(),
            Some("down")
        );

        // Presence-omitted data-selected and data-highlighted when false
        assert_eq!(
            harness
                .attr("[data-value='orange']", "data-selected")
                .as_deref(),
            None
        );
        assert_eq!(
            harness
                .attr("[data-value='lemon']", "data-highlighted")
                .as_deref(),
            None
        );

        // Select "orange" -> data-placeholder omitted on trigger & value
        click_and_pump(&mut harness, "[data-value='orange']");
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.2);
        assert_eq!(
            harness.attr(".w7a-trigger", "data-placeholder").as_deref(),
            None
        );
        assert_eq!(
            harness
                .attr(".w7a-trigger [id$='-value']", "data-placeholder")
                .as_deref(),
            None
        );

        // Re-open and click Backdrop -> must dismiss!
        click_and_pump(&mut harness, ".w7a-trigger");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr(".w7a-trigger", "aria-expanded").as_deref(),
            Some("true")
        );
        click_and_pump(&mut harness, "#w7a-backdrop");
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.2);
        assert_eq!(
            harness.attr(".w7a-trigger", "aria-expanded").as_deref(),
            Some("false")
        );
    }

    #[test]
    fn select_popup_without_list_arrow_visible_multiple_readonly_and_hover_callbacks() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn PopupWithoutListScenario() -> Element {
            let mut highlighted_log = use_signal(String::new);
            let mut ro_selected = use_signal(|| Some("a".to_string()));
            rsx! {
                div {
                    style: "width: 600px; height: 500px; padding: 60px 40px;",
                    div { id: "hl-log", "{highlighted_log}" }
                    div { id: "ro-val", "{ro_selected().unwrap_or_default()}" }

                    // 1. Multiple + align_item_with_trigger=false + no List + highlight_item_on_hover=false
                    Select {
                        id: Some("w7a-multi".to_string()),
                        multiple: true,
                        highlight_item_on_hover: false,
                        on_item_highlighted: move |v: Option<String>| {
                            highlighted_log.set(v.unwrap_or_else(|| "none".to_string()));
                        },
                        Select::Trigger {
                            class: "w7a-multi-trigger",
                            style: "width: 180px; height: 32px;",
                            Select::Value { placeholder: "Languages" }
                        }
                        Select::Portal {
                            Select::Positioner {
                                id: Some("w7a-multi-pos".to_string()),
                                align_item_with_trigger: false,
                                Select::Popup {
                                    id: Some("w7a-multi-popup".to_string()),
                                    style: "width: 180px; background: white;",
                                    Select::Arrow {
                                        id: Some("w7a-multi-arrow".to_string()),
                                    }
                                    Select::Item {
                                        value: "rust".to_string(),
                                        style: "height: 32px;",
                                        Select::ItemText { "Rust" }
                                    }
                                    Select::Item {
                                        value: "ts".to_string(),
                                        style: "height: 32px;",
                                        Select::ItemText { "TypeScript" }
                                    }
                                }
                            }
                        }
                    }

                    // 2. Read-only select blocks selection
                    Select {
                        id: Some("w7a-ro".to_string()),
                        read_only: true,
                        default_value: Some("a".to_string()),
                        on_value_change: move |v: Option<String>| ro_selected.set(v),
                        Select::Trigger {
                            class: "w7a-ro-trigger",
                            style: "width: 180px; height: 32px; margin-top: 24px;",
                            Select::Value {}
                        }
                        Select::Portal {
                            Select::Positioner {
                                align_item_with_trigger: false,
                                Select::Popup {
                                    id: Some("w7a-ro-popup".to_string()),
                                    style: "width: 180px; background: white;",
                                    Select::Item {
                                        value: "a".to_string(),
                                        style: "height: 32px;",
                                        Select::ItemText { "Option A" }
                                    }
                                    Select::Item {
                                        value: "b".to_string(),
                                        style: "height: 32px;",
                                        Select::ItemText { "Option B" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(PopupWithoutListScenario);
        advance_frame_and_pump(&mut harness, 0.02);

        // Open multi select via keyboard ArrowDown -> highlights first item & fires on_item_highlighted
        focus_node(&mut harness, ".w7a-multi-trigger");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowDown),
            Code::ArrowDown,
        );
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.02);

        // Without Select::List, Popup owns role="listbox" + aria-multiselectable="true"
        assert_eq!(
            harness.attr("#w7a-multi-popup", "role").as_deref(),
            Some("listbox")
        );
        assert_eq!(
            harness
                .attr("#w7a-multi-popup", "aria-multiselectable")
                .as_deref(),
            Some("true")
        );
        // align_item_with_trigger=false -> Arrow renders with data-open
        assert_eq!(
            harness.attr("#w7a-multi-arrow", "data-open").as_deref(),
            Some("")
        );
        assert_eq!(harness.text_content("#hl-log"), "rust");

        // highlight_item_on_hover=false -> hovering "ts" does NOT change highlight
        let ts_rect = harness.layout_rect("[data-value='ts']");
        let px = ts_rect.x + ts_rect.width * 0.5;
        let py = ts_rect.y + ts_rect.height * 0.5;
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(
            BlitzPointerEvent {
                id: BlitzPointerId::MOUSE,
                is_primary: true,
                coords: PointerCoords {
                    page_x: px,
                    page_y: py,
                    screen_x: px,
                    screen_y: py,
                    client_x: px,
                    client_y: py,
                },
                button: MouseEventButton::Main,
                buttons: MouseEventButtons::empty(),
                mods: Default::default(),
                details: PointerDetails::default(),
                element: Default::default(),
                active_pointers: Default::default(),
            },
        )));
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(harness.text_content("#hl-log"), "rust");

        // Close multi select
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
        advance_frame_and_pump(&mut harness, 0.02);
        advance_frame_and_pump(&mut harness, 0.2);

        // Open read-only select and try clicking "b" -> must remain "a"
        assert_eq!(
            harness.attr(".w7a-ro-trigger", "aria-readonly").as_deref(),
            Some("true")
        );
        click_and_pump(&mut harness, ".w7a-ro-trigger");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr("#w7a-ro-popup", "aria-readonly").as_deref(),
            Some("true")
        );
        click_and_pump(&mut harness, "[data-value='b']");
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(harness.text_content("#ro-val"), "a");
    }
}
