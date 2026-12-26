use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
#[allow(unused_imports)]
use monoxus::foundation::compose::project_attrs_as_child;
use monoxus::foundation::{compose::Slottable, state::DataState};
use monoxus_dom_forms::toggle::{ButtonType, ToggleModel, ToggleRoot};

#[cfg(feature = "native")]
use crate::common;

#[test]
fn test_toggle_state_pure_matrix() {
    let mut toggle = ToggleModel::new();
    assert!(!toggle.is_pressed());
    assert!(!toggle.is_disabled());
    assert_eq!(toggle.button_type(), ButtonType::Button);

    let attrs = toggle.attributes();
    assert_eq!(attrs.r#type, "button");
    assert_eq!(attrs.aria_pressed, "false");
    assert_eq!(attrs.data_state, DataState::Off);
    assert_eq!(attrs.data_state_str(), "off");
    assert_eq!(attrs.data_disabled, None);
    assert_eq!(attrs.data_toggle_root, "");
    assert!(!attrs.disabled);

    // Toggle on
    toggle.toggle();
    assert!(toggle.is_pressed());
    let on_attrs = toggle.attributes();
    assert_eq!(on_attrs.aria_pressed, "true");
    assert_eq!(on_attrs.data_state, DataState::On);
    assert_eq!(on_attrs.data_state_str(), "on");
    assert_eq!(on_attrs.data_disabled, None);

    // Toggle off
    toggle.toggle();
    assert!(!toggle.is_pressed());
    assert_eq!(toggle.attributes().aria_pressed, "false");

    // Disabled toggle
    let mut disabled_toggle = ToggleModel::new().with_disabled(true);
    assert!(disabled_toggle.is_disabled());
    let dis_attrs = disabled_toggle.attributes();
    assert_eq!(dis_attrs.data_disabled, Some(""));
    assert!(dis_attrs.disabled);

    disabled_toggle.toggle();
    assert!(!disabled_toggle.is_pressed());
}

#[test]
fn test_project_toggle_as_child_projection() {
    let toggle = ToggleModel::new().with_pressed(true);
    let slottable = Slottable::new("Slotted child content");
    let (target, attrs, content) =
        project_attrs_as_child(&toggle.attributes(), "custom-button", slottable);

    assert_eq!(target, "custom-button");
    assert_eq!(content, "Slotted child content");
    assert_eq!(attrs.aria_pressed, "true");
    assert_eq!(attrs.data_state, DataState::On);
    assert_eq!(attrs.data_disabled, None);
}

#[component]
fn UncontrolledToggleApp() -> Element {
    rsx! {
        ToggleRoot {
            id: "uncontrolled-toggle",
            default_pressed: false,
            "Bookmark"
        }
    }
}

#[test]
fn test_uncontrolled_toggle_vdom_mounts() {
    let mut dom = VirtualDom::new(UncontrolledToggleApp);
    dom.rebuild_in_place();
}

#[component]
fn ControlledToggleApp(pressed: Rc<RefCell<bool>>, change_count: Rc<RefCell<u32>>) -> Element {
    let p = *pressed.borrow();
    let change_count = change_count.clone();

    rsx! {
        ToggleRoot {
            id: "controlled-toggle",
            pressed: p,
            on_pressed_change: move |_next: bool| {
                *change_count.borrow_mut() += 1;
            },
            "Controlled"
        }
    }
}

#[test]
fn test_controlled_toggle_vdom() {
    let pressed = Rc::new(RefCell::new(false));
    let change_count = Rc::new(RefCell::new(0));

    let mut dom = VirtualDom::new_with_props(
        ControlledToggleApp,
        ControlledToggleAppProps {
            pressed: pressed.clone(),
            change_count: change_count.clone(),
        },
    );
    dom.rebuild_in_place();
    assert_eq!(*change_count.borrow(), 0);
}

#[component]
fn DisabledToggleApp() -> Element {
    rsx! {
        ToggleRoot {
            id: "disabled-toggle",
            disabled: true,
            "Disabled Item"
        }
    }
}

#[test]
fn test_disabled_toggle_vdom_renders() {
    let mut dom = VirtualDom::new(DisabledToggleApp);
    dom.rebuild_in_place();
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use common::native_fixture::*;

    #[component]
    fn NativeToggleClickApp() -> Element {
        let mut clicks = use_signal(|| 0u32);
        rsx! {
            div {
                id: "click-probe",
                "data-clicks": "{clicks}",
                ToggleRoot {
                    id: "native-toggle",
                    on_click: move |_| {
                        clicks += 1;
                    },
                    "Toggle Me"
                }
            }
        }
    }

    #[test]
    fn test_native_toggle_click_and_disabled() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeToggleClickApp);

        let id = harness.query("#native-toggle").expect("Toggle mounted");
        {
            let base = harness.base();
            let node = base.get_node(id).expect("Node exists");
            assert_eq!(node.attr("aria-pressed".into()), Some("false"));
            assert_eq!(node.attr("data-state".into()), Some("off"));
            assert_eq!(node.attr("data-disabled".into()), None);
        }

        click_and_pump(&mut harness, "#native-toggle");
        let probe_id = harness.node("#click-probe");
        assert_eq!(
            harness
                .base()
                .get_node(probe_id)
                .unwrap()
                .attr("data-clicks".into()),
            Some("1")
        );
        assert_eq!(
            harness
                .base()
                .get_node(id)
                .unwrap()
                .attr("aria-pressed".into()),
            Some("true")
        );
        assert_eq!(
            harness
                .base()
                .get_node(id)
                .unwrap()
                .attr("data-state".into()),
            Some("on")
        );
        assert_eq!(
            harness
                .base()
                .get_node(id)
                .unwrap()
                .attr("data-pressed".into()),
            Some("")
        );
    }

    #[test]
    fn test_native_toggle_inside_toggle_group_multiple_switch_veto_and_toolbar() {
        use keyboard_types::{Code, Key};
        use monoxus::{Toggle, ToggleGroup, Toolbar};
        use ui_sdk::kernel::ChangeEvent;

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(|| {
            let mut multiple = use_signal(|| false);
            let mut veto = use_signal(|| false);
            rsx! {
                div {
                    button {
                        id: "btn-toggle-multiple",
                        onclick: move |_| multiple.set(!multiple()),
                        "Multiple"
                    }
                    button {
                        id: "btn-toggle-veto",
                        onclick: move |_| veto.set(!veto()),
                        "Veto"
                    }
                    ToggleGroup {
                        id: "tg-composed",
                        multiple: multiple(),
                        default_value: "left",
                        Toggle {
                            id: "tg-left",
                            value: "left",
                            "Left"
                        }
                        Toggle {
                            id: "tg-center",
                            value: "center",
                            on_pressed_change_details: move |ev: ChangeEvent<bool>| {
                                if veto() {
                                    ev.cancel();
                                }
                            },
                            "Center"
                        }
                        Toggle {
                            id: "tg-non-native",
                            value: "right",
                            native_button: false,
                            "Right"
                        }
                    }
                    Toolbar {
                        id: "tb-bridge",
                        Toolbar::Group {
                            disabled: true,
                            ToggleGroup {
                                id: "tb-tg",
                                Toggle { id: "tb-t1", value: "bold", "B" }
                            }
                        }
                    }
                }
            }
        });
        advance_frame_and_pump(&mut harness, 0.016);

        // Initial single mode: role="group", data-multiple absent, left pressed
        {
            let base = harness.base();
            let root = base.get_node(harness.node("#tg-composed")).unwrap();
            assert_eq!(root.attr("role".into()), Some("group"));
            assert_eq!(root.attr("data-multiple".into()), None);

            let left = base.get_node(harness.node("#tg-left")).unwrap();
            assert_eq!(left.attr("aria-pressed".into()), Some("true"));
            assert_eq!(left.attr("data-pressed".into()), Some(""));

            let right = base.get_node(harness.node("#tg-non-native")).unwrap();
            assert_eq!(&*right.element_data().unwrap().name.local, "span");

            // Toolbar::Group disabled cascades to Toggle inside ToggleGroup
            let tb_t1 = base.get_node(harness.node("#tb-t1")).unwrap();
            assert_eq!(tb_t1.attr("data-disabled".into()), Some(""));
        }

        // Dynamic switch to multiple=true preserves "left" and sets data-multiple
        click_and_pump(&mut harness, "#btn-toggle-multiple");
        {
            let base = harness.base();
            assert_eq!(
                base.get_node(harness.node("#tg-composed"))
                    .unwrap()
                    .attr("data-multiple".into()),
                Some("")
            );
            assert_eq!(
                base.get_node(harness.node("#tg-left"))
                    .unwrap()
                    .attr("data-pressed".into()),
                Some("")
            );
        }

        // Enable veto -> clicking center is canceled before group commit
        click_and_pump(&mut harness, "#btn-toggle-veto");
        click_and_pump(&mut harness, "#tg-center");
        assert_eq!(
            harness
                .base()
                .get_node(harness.node("#tg-center"))
                .unwrap()
                .attr("aria-pressed".into()),
            Some("false")
        );

        // Disable veto -> clicking center adds it alongside left in multiple mode
        click_and_pump(&mut harness, "#btn-toggle-veto");
        click_and_pump(&mut harness, "#tg-center");
        {
            let base = harness.base();
            assert_eq!(
                base.get_node(harness.node("#tg-left"))
                    .unwrap()
                    .attr("data-pressed".into()),
                Some("")
            );
            assert_eq!(
                base.get_node(harness.node("#tg-center"))
                    .unwrap()
                    .attr("data-pressed".into()),
                Some("")
            );
        }

        // Non-native Toggle inside ToggleGroup activates on Space
        focus_node(&mut harness, "#tg-non-native");
        send_key_and_pump(&mut harness, Key::Character(" ".into()), Code::Space);
        assert_eq!(
            harness
                .base()
                .get_node(harness.node("#tg-non-native"))
                .unwrap()
                .attr("data-pressed".into()),
            Some("")
        );
    }
}
