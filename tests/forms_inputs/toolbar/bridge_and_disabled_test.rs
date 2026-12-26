use monoxus::Toggle;
use dioxus::prelude::*;

use crate::common::native_fixture::*;

#[test]
fn w8c_toolbar_focusable_when_disabled_four_tier_stop_and_cascade() {
    use monoxus::{ToggleGroup, Toolbar};
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ori = Toolbar::Orientation::Horizontal;
    let _dir = Toolbar::Direction::Ltr;

    #[component]
    fn FourTierAndCascadeScenario() -> Element {
        let mut disabled_clicks = use_signal(|| 0usize);
        rsx! {
            div { style: "padding: 16px;",
                Toolbar {
                    id: "w8c-tb-main",
                    Toolbar::Button {
                        id: "w8c-b0-disabled",
                        value: "b0",
                        disabled: true,
                        on_click: move |_| disabled_clicks += 1,
                        style: "width: 80px; height: 28px;",
                        "Disabled 0"
                    }
                    Toolbar::Button {
                        id: "w8c-b1-enabled",
                        value: "b1",
                        style: "width: 80px; height: 28px;",
                        "Enabled 1"
                    }
                    Toolbar::Group {
                        id: "w8c-grp-disabled",
                        disabled: true,
                        Toolbar::Button {
                            id: "w8c-grp-btn",
                            value: "gb",
                            style: "width: 80px; height: 28px;",
                            "Group Btn"
                        }
                        Toolbar::Input {
                            id: "w8c-grp-input",
                            default_value: "abc",
                            style: "width: 80px; height: 28px;",
                        }
                        Toolbar::Link {
                            id: "w8c-grp-link",
                            href: "#never-disabled",
                            style: "width: 80px; height: 28px;",
                            "Link"
                        }
                    }
                }
                Toolbar {
                    id: "w8c-tb-root-disabled",
                    disabled: true,
                    Toolbar::Button {
                        id: "w8c-rd-btn",
                        value: "rdb",
                        style: "width: 80px; height: 28px;",
                        "RD Btn"
                    }
                    ToggleGroup {
                        id: "w8c-rd-tg",
                        Toggle { id: "w8c-rd-tg-1", value: "x", "X" }
                    }
                    Toolbar::Link {
                        id: "w8c-rd-link",
                        href: "#still-enabled",
                        "RD Link"
                    }
                }
                span { id: "w8c-disabled-clicks", "data-clicks": "{disabled_clicks}", "{disabled_clicks}" }
            }
        }
    }

    let mut harness = mount_native_scenario(FourTierAndCascadeScenario);

    // Initial tab stop skips disabled-but-focusable b0 and lands on enabled b1.
    assert_eq!(harness.attr("#w8c-b0-disabled", "tabindex").as_deref(), Some("-1"));
    assert_eq!(harness.attr("#w8c-b1-enabled", "tabindex").as_deref(), Some("0"));
    assert_eq!(harness.attr("#w8c-b0-disabled", "disabled"), None);
    assert_eq!(harness.attr("#w8c-b0-disabled", "aria-disabled").as_deref(), Some("true"));
    assert_eq!(harness.attr("#w8c-b0-disabled", "data-focusable").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8c-b0-disabled", "data-disabled").as_deref(), Some(""));

    // ArrowLeft from b1 lands on b0 AND preserves tabindex="0" on b0.
    focus_node(&mut harness, "#w8c-b1-enabled");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowLeft), Code::ArrowLeft);
    assert_native_focus_id(&harness, "w8c-b0-disabled");
    assert_eq!(harness.attr("#w8c-b0-disabled", "tabindex").as_deref(), Some("0"));

    // Click / Enter on disabled button does NOT fire on_click.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    click_and_pump(&mut harness, "#w8c-b0-disabled");
    assert_eq!(
        harness.attr("#w8c-disabled-clicks", "data-clicks").as_deref(),
        Some("0")
    );

    // Group::disabled cascades to Button & Input, NOT Link.
    assert_eq!(harness.attr("#w8c-grp-disabled", "role").as_deref(), Some("group"));
    assert_eq!(harness.attr("#w8c-grp-disabled", "data-disabled").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8c-grp-btn", "data-disabled").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8c-grp-input", "data-disabled").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8c-grp-link", "data-disabled"), None);

    // Root::disabled cascades to Button & ToggleGroup, NOT Link.
    assert_eq!(harness.attr("#w8c-tb-root-disabled", "data-disabled").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8c-rd-btn", "data-disabled").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8c-rd-tg", "data-disabled").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8c-rd-tg-1", "data-disabled").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8c-rd-link", "data-disabled"), None);
}

#[test]
fn w8c_toolbar_toggle_group_bridge_two_sibling_groups_single_tab_stop() {
    use monoxus::{ToggleGroup, Toolbar};
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn SiblingToggleGroupsScenario() -> Element {
        rsx! {
            div { style: "padding: 16px;",
                Toolbar {
                    id: "w8c-tg-tb",
                    ToggleGroup {
                        id: "w8c-tg-1",
                        r#type: ToggleGroup::Mode::Multiple,
                        Toggle { id: "w8c-tg1-a", value: "a", style: "width: 40px; height: 28px;", "A1" }
                        Toggle { id: "w8c-tg1-b", value: "b", style: "width: 40px; height: 28px;", "B1" }
                    }
                    ToggleGroup {
                        id: "w8c-tg-2",
                        r#type: ToggleGroup::Mode::Single,
                        Toggle { id: "w8c-tg2-a", value: "a", style: "width: 40px; height: 28px;", "A2" }
                        Toggle { id: "w8c-tg2-b", value: "b", style: "width: 40px; height: 28px;", "B2" }
                    }
                    Toolbar::Button {
                        id: "w8c-tg-end-btn",
                        value: "end",
                        style: "width: 60px; height: 28px;",
                        "End"
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(SiblingToggleGroupsScenario);

    // Exactly ONE item across the entire toolbar has tabindex="0".
    let ids = [
        "#w8c-tg1-a",
        "#w8c-tg1-b",
        "#w8c-tg2-a",
        "#w8c-tg2-b",
        "#w8c-tg-end-btn",
    ];
    let zero_count = ids
        .iter()
        .filter(|id| harness.attr(id, "tabindex").as_deref() == Some("0"))
        .count();
    assert_eq!(zero_count, 1, "Toolbar + ToggleGroups must have exactly one tabindex=0 stop");

    // ArrowRight traverses seamlessly from tg1 -> tg2 -> Toolbar::Button without key collision.
    focus_node(&mut harness, "#w8c-tg1-a");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
    assert_native_focus_id(&harness, "w8c-tg1-b");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
    assert_native_focus_id(&harness, "w8c-tg2-a");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
    assert_native_focus_id(&harness, "w8c-tg2-b");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
    assert_native_focus_id(&harness, "w8c-tg-end-btn");
}

#[test]
fn w8c_toolbar_button_child_select_trigger_shared_id_and_disabled_block() {
    use monoxus::{Select, Toolbar};
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ToolbarSelectComposeScenario() -> Element {
        rsx! {
            div { style: "padding: 16px;",
                Toolbar {
                    id: "w8c-sel-tb",
                    Select {
                        default_value: "sans",
                        Toolbar::Button {
                            id: "w8c-sel-disabled-btn",
                            disabled: true,
                            child: move |attrs: Vec<Attribute>| rsx! {
                                Select::Trigger {
                                    style: "width: 100px; height: 28px;",
                                    attributes: attrs,
                                    Select::Value { placeholder: "Font" }
                                }
                            },
                        }
                        Select::Portal {
                            Select::Positioner {
                                Select::Popup {
                                    id: "w8c-sel-disabled-popup",
                                    Select::Item { value: "sans", "Sans" }
                                    Select::Item { value: "serif", "Serif" }
                                }
                            }
                        }
                    }
                    Select {
                        default_value: "sans",
                        Toolbar::Button {
                            id: "w8c-sel-enabled-btn",
                            child: move |attrs: Vec<Attribute>| rsx! {
                                Select::Trigger {
                                    style: "width: 100px; height: 28px;",
                                    attributes: attrs,
                                    Select::Value { placeholder: "Font" }
                                }
                            },
                        }
                        Select::Portal {
                            Select::Positioner {
                                Select::Popup {
                                    id: "w8c-sel-enabled-popup",
                                    Select::Item { id: "w8c-sel-opt-sans", value: "sans", "Sans" }
                                    Select::Item { id: "w8c-sel-opt-serif", value: "serif", "Serif" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ToolbarSelectComposeScenario);

    // Disabled composed Select::Trigger keeps shared id, aria-disabled, data-focusable, and blocks open.
    assert!(harness.query("#w8c-sel-disabled-btn").is_some());
    assert_eq!(harness.attr("#w8c-sel-disabled-btn", "aria-disabled").as_deref(), Some("true"));
    assert_eq!(harness.attr("#w8c-sel-disabled-btn", "data-focusable").as_deref(), Some(""));
    assert_eq!(harness.attr("#w8c-sel-enabled-btn", "tabindex").as_deref(), Some("0"));

    click_and_pump(&mut harness, "#w8c-sel-disabled-btn");
    assert!(
        harness.query("#w8c-sel-disabled-popup").is_none(),
        "Disabled Toolbar::Button wrapping Select::Trigger must block pointer open"
    );

    focus_node(&mut harness, "#w8c-sel-enabled-btn");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowLeft), Code::ArrowLeft);
    assert_native_focus_id(&harness, "w8c-sel-disabled-btn");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowDown), Code::ArrowDown);
    assert!(
        harness.query("#w8c-sel-disabled-popup").is_none(),
        "Disabled Toolbar::Button wrapping Select::Trigger must block keyboard open"
    );

    // Enabled composed Select::Trigger opens, selects option, and returns focus to #w8c-sel-enabled-btn.
    click_and_pump(&mut harness, "#w8c-sel-enabled-btn");
    advance_frame_and_pump(&mut harness, 0.04);
    assert!(harness.query("#w8c-sel-enabled-popup").is_some());
    click_and_pump(&mut harness, "#w8c-sel-opt-serif");
    advance_frame_and_pump(&mut harness, 0.04);
    assert_native_focus_id(&harness, "w8c-sel-enabled-btn");
}

#[test]
fn w8c_toolbar_input_disabled_roving_bypass() {
    use monoxus::Toolbar;
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ToolbarInputRovingScenario() -> Element {
        rsx! {
            div { style: "padding: 16px;",
                Toolbar {
                    id: "w8c-inp-tb",
                    Toolbar::Button { id: "w8c-inp-prev", value: "prev", style: "width: 60px; height: 28px;", "Prev" }
                    Toolbar::Input {
                        id: "w8c-inp-disabled",
                        disabled: true,
                        default_value: "hello",
                        style: "width: 100px; height: 28px;",
                    }
                    Toolbar::Button { id: "w8c-inp-next", value: "next", style: "width: 60px; height: 28px;", "Next" }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ToolbarInputRovingScenario);
    focus_node(&mut harness, "#w8c-inp-prev");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
    assert_native_focus_id(&harness, "w8c-inp-disabled");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowRight), Code::ArrowRight);
    assert_native_focus_id(&harness, "w8c-inp-next");
}
