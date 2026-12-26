#[allow(unused_imports)]
use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::shared::{Direction, Orientation};
use monoxus_dom_navigation::navigation_menu::{
    NavigationMenu, NavigationMenuActivationMode, NavigationMenuContent,
    NavigationMenuIndicator, NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuRoot,
    NavigationMenuSub, NavigationMenuTrigger, NavigationMenuViewport,
};
use super::fixtures::{NavProbe, NavProbeSnapshot};

#[component]
fn NavViewportSample(
    default_value: Option<String>,
    probe_out: Rc<RefCell<NavProbeSnapshot>>,
) -> Element {
    rsx! {
        NavigationMenuRoot {
            id: "nm-vp-sample",
            default_value: default_value,
            NavigationMenuList {
                id: "nm-vp-list",
                NavigationMenuItem {
                    value: Some("learn".to_string()),
                    NavigationMenuTrigger {
                        id: "nm-vp-trig-learn",
                        "Learn"
                    }
                    NavigationMenuContent {
                        id: "nm-vp-content-learn",
                        NavigationMenuLink {
                            id: "nm-vp-link-docs",
                            href: "/docs",
                            active: true,
                            "Docs"
                        }
                    }
                }
                NavigationMenuItem {
                    value: Some("build".to_string()),
                    NavigationMenuTrigger {
                        id: "nm-vp-trig-build",
                        disabled: true,
                        "Build"
                    }
                    NavigationMenuContent {
                        id: "nm-vp-content-build",
                        NavigationMenuLink {
                            href: "/build",
                            "Build Link"
                        }
                    }
                }
                NavigationMenuIndicator { id: "nm-vp-indicator" }
            }
            NavigationMenuViewport { id: "nm-vp-viewport" }
            NavProbe { out: probe_out }
        }
    }
}

#[test]
fn test_navigation_menu_viewport_mode_and_alias_mount() {
    let probe = Rc::new(RefCell::new(NavProbeSnapshot::default()));
    let mut dom = VirtualDom::new_with_props(
        NavViewportSample,
        NavViewportSampleProps {
            default_value: Some("learn".to_string()),
            probe_out: probe.clone(),
        },
    );
    dom.rebuild_in_place();

    let snap = probe.borrow();
    assert_eq!(snap.value, "learn");
    assert_eq!(snap.previous_value, "");
    assert_eq!(snap.dir, Direction::Ltr);
    assert_eq!(snap.orientation, Orientation::Horizontal);
    assert_eq!(
        snap.activation_mode,
        NavigationMenuActivationMode::Automatic
    );
    assert_eq!(snap.trigger_count, 2);
}

#[component]
fn NavInlineAndControlledSample(
    controlled_out: Rc<RefCell<Option<Signal<String>>>>,
    probe_out: Rc<RefCell<NavProbeSnapshot>>,
    changes_out: Rc<RefCell<Vec<String>>>,
) -> Element {
    let mut val = use_signal(|| "one".to_string());
    *controlled_out.borrow_mut() = Some(val);
    let changes = changes_out.clone();

    rsx! {
        NavigationMenu {
            id: "nm-inline-root",
            value: Some(val()),
            orientation: Orientation::Vertical,
            dir: Direction::Rtl,
            activation_mode: NavigationMenuActivationMode::Manual,
            on_value_change: move |next: String| {
                val.set(next.clone());
                changes.borrow_mut().push(next);
            },
            NavigationMenuList {
                NavigationMenuItem {
                    value: Some("one".to_string()),
                    NavigationMenuTrigger {
                        id: "nm-inline-trig-1",
                        "One"
                    }
                    NavigationMenuContent {
                        id: "nm-inline-content-1",
                        force_mount: true,
                        NavigationMenuSub {
                            id: "nm-sub",
                            default_value: Some("sub-a".to_string()),
                            NavigationMenuList {
                                NavigationMenuItem {
                                    value: Some("sub-a".to_string()),
                                    NavigationMenuTrigger { "Sub A" }
                                    NavigationMenuContent {
                                        NavigationMenuLink { href: "#sub-a", "Sub A Link" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            NavProbe { out: probe_out }
        }
    }
}

#[test]
fn test_navigation_menu_inline_controlled_and_nested_sub() {
    let controlled = Rc::new(RefCell::new(None::<Signal<String>>));
    let probe = Rc::new(RefCell::new(NavProbeSnapshot::default()));
    let changes = Rc::new(RefCell::new(Vec::new()));

    let mut dom = VirtualDom::new_with_props(
        NavInlineAndControlledSample,
        NavInlineAndControlledSampleProps {
            controlled_out: controlled.clone(),
            probe_out: probe.clone(),
            changes_out: changes.clone(),
        },
    );
    dom.rebuild_in_place();

    {
        let snap = probe.borrow();
        assert_eq!(snap.value, "one");
        assert!(!snap.has_viewport);
        assert_eq!(snap.dir, Direction::Rtl);
        assert_eq!(snap.orientation, Orientation::Vertical);
        assert_eq!(snap.activation_mode, NavigationMenuActivationMode::Manual);
    }

    let mut sig = controlled.borrow().unwrap();
    sig.set(String::new());
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let snap2 = probe.borrow();
    assert_eq!(snap2.value, "");
    assert_eq!(snap2.previous_value, "one");
}

#[component]
fn NavAsChildSample() -> Element {
    rsx! {
        NavigationMenuRoot {
            id: "nm-as-child",
            default_value: Some("a".to_string()),
            child: move |props: Vec<Attribute>| rsx! {
                article {
                    "data-custom-root": "true",
                    ..props,
                    NavigationMenuList {
                        NavigationMenuItem {
                            value: Some("a".to_string()),
                            NavigationMenuTrigger {
                                child: move |trig_props: Vec<Attribute>| rsx! {
                                    button {
                                        r#type: "button",
                                        "data-custom-trigger": "true",
                                        ..trig_props,
                                        "A"
                                    }
                                },
                            }
                            NavigationMenuContent {
                                child: move |content_props: Vec<Attribute>| rsx! {
                                    section {
                                        "data-custom-content": "true",
                                        ..content_props,
                                        NavigationMenuLink { href: "#a", "Link A" }
                                    }
                                },
                            }
                        }
                    }
                }
            },
        }
    }
}

#[test]
fn test_navigation_menu_as_child_renders_cleanly() {
    let mut dom = VirtualDom::new(NavAsChildSample);
    dom.rebuild_in_place();
}


#[cfg(feature = "native")]
mod native_tests {
    use super::super::fixtures::NativeNavMenuViewportScenario;
    use crate::common::native_fixture::*;
    

    #[test]
    fn native_navigation_menu_aria_controls_disabled_and_viewport_sizing_indicator() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeNavMenuViewportScenario);

        // Closed state: aria-controls omitted, aria-expanded="false", data-disabled omitted on enabled and "" on disabled
        assert_eq!(
            harness.attr("#native-nm", "aria-label").as_deref(),
            Some("Main")
        );
        assert_eq!(
            harness.attr("#trig-one", "aria-expanded").as_deref(),
            Some("false")
        );
        assert_eq!(harness.attr("#trig-one", "aria-controls"), None);
        assert_eq!(harness.attr("#trig-one", "data-disabled"), None);
        assert_eq!(
            harness.attr("#trig-disabled", "data-disabled").as_deref(),
            Some("")
        );
        assert!(harness.query("#native-nm-viewport").is_none());
        assert!(harness.query("#native-nm-indicator").is_none());

        // Click trig-one -> opens viewport, sets aria-controls to mounted content-one, sizes viewport & positions indicator
        click_and_pump(&mut harness, "#trig-one");
        advance_frame_and_pump(&mut harness, 0.02);

        assert_eq!(
            harness.attr("#trig-one", "aria-expanded").as_deref(),
            Some("true")
        );
        let controls_id = harness
            .attr("#trig-one", "aria-controls")
            .expect("open trigger must expose aria-controls");
        assert_eq!(controls_id, "content-one");
        assert!(harness.query("#content-one").is_some());
        assert!(harness.query("#native-nm-viewport").is_some());

        // content-one has width: 240px; height: 120px; padding: 8px; (content-box -> 256px x 136px offset_rect)
        let vp_style = harness
            .attr("#native-nm-viewport", "style")
            .unwrap_or_default();
        assert!(
            vp_style.contains("--monoxus-navigation-menu-viewport-width: 256px;"),
            "vp_style={vp_style}"
        );
        assert!(
            vp_style.contains("--radix-navigation-menu-viewport-height: 136px;"),
            "vp_style={vp_style}"
        );

        assert!(harness.query("#native-nm-indicator").is_some());
        assert_eq!(
            harness
                .attr("#native-nm-indicator", "data-state")
                .as_deref(),
            Some("visible")
        );
        let ind_style = harness
            .attr("#native-nm-indicator", "style")
            .unwrap_or_default();
        assert!(ind_style.contains("width: 100px;"), "ind_style={ind_style}");
        assert!(
            ind_style.contains("--radix-navigation-menu-indicator-translate-x:"),
            "ind_style={ind_style}"
        );

        // Initial open must omit data-motion
        assert_eq!(harness.attr("#content-one", "data-motion"), None);
        assert_eq!(
            harness.attr("#link-one-a", "aria-current").as_deref(),
            Some("page")
        );
        assert_eq!(
            harness.attr("#link-one-a", "data-active").as_deref(),
            Some("")
        );

        // Switch to trig-two -> indicator tracks offset 112px (100px + 12px gap) and width 140px
        click_and_pump(&mut harness, "#trig-two");
        advance_frame_and_pump(&mut harness, 0.02);
        let ind_style_two = harness
            .attr("#native-nm-indicator", "style")
            .unwrap_or_default();
        assert!(
            ind_style_two.contains("width: 140px;"),
            "ind_style_two={ind_style_two}"
        );
        assert!(
            ind_style_two.contains("--radix-navigation-menu-indicator-translate-x: 112px;"),
            "ind_style_two={ind_style_two}"
        );
    }

}
