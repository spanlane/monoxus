#![allow(dead_code, unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::shared::{Direction, Orientation};
use monoxus_dom_navigation::navigation_menu::{
    NavigationMenu, NavigationMenuActivationMode, NavigationMenuArrow, NavigationMenuBackdrop,
    NavigationMenuChangeEventDetails, NavigationMenuContent, NavigationMenuIcon,
    NavigationMenuIndicator, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuLinkSelectEvent, NavigationMenuList, NavigationMenuOpenChangeReason,
    NavigationMenuPopup, NavigationMenuPortal, NavigationMenuPositioner, NavigationMenuRoot,
    NavigationMenuSub, NavigationMenuTrigger, NavigationMenuViewport, PlacementAlign,
    PlacementSide,
};

#[derive(Clone, Default, PartialEq)]
pub(super) struct NavProbeSnapshot {
    pub(super) value: String,
    pub(super) previous_value: String,
    pub(super) has_viewport: bool,
    pub(super) dir: Direction,
    pub(super) orientation: Orientation,
    pub(super) activation_mode: NavigationMenuActivationMode,
    pub(super) trigger_count: usize,
}

#[component]
pub(super) fn NavProbe(out: Rc<RefCell<NavProbeSnapshot>>) -> Element {
    let ctx = use_context::<monoxus_dom_navigation::navigation_menu::NavigationMenuContext>();
    *out.borrow_mut() = NavProbeSnapshot {
        value: ctx.current_value(),
        previous_value: ctx.previous_value_str(),
        has_viewport: ctx.has_viewport(),
        dir: ctx.current_dir(),
        orientation: ctx.current_orientation(),
        activation_mode: ctx.current_activation_mode(),
        trigger_count: ctx.triggers.read().len(),
    };
    rsx! {}
}


#[cfg(feature = "native")]
#[component]
pub(super) fn NativeNavMenuViewportScenario() -> Element {
    let prevent_close_next = use_signal(|| false);
    let mut p_flag = prevent_close_next;
    rsx! {
        div {
            style: "padding: 20px;",
            button {
                id: "nm-prev-btn",
                r#type: "button",
                "Prev"
            }
            NavigationMenuRoot {
                id: "native-nm",
                delay_duration: 60,
                skip_delay_duration: 160,
                NavigationMenuList {
                    id: "native-nm-list",
                    style: "display: flex; flex-direction: row; gap: 12px; list-style: none; padding: 0; margin: 0;",
                    NavigationMenuItem {
                        value: Some("one".to_string()),
                        NavigationMenuTrigger {
                            id: "trig-one",
                            style: "box-sizing: border-box; width: 100px; height: 32px;",
                            "One"
                        }
                        NavigationMenuContent {
                            id: "content-one",
                            style: "width: 240px; height: 120px; padding: 8px;",
                            NavigationMenuLink {
                                id: "link-one-a",
                                href: "#one-a",
                                style: "display: inline-block; width: 70px; height: 24px;",
                                active: true,
                                close_on_click: true,
                                "One A"
                            }
                            button {
                                id: "btn-one-b",
                                r#type: "button",
                                "One B"
                            }
                            NavigationMenuLink {
                                id: "link-one-prevent",
                                href: "#keep-open",
                                style: "display: inline-block; width: 90px; height: 24px;",
                                close_on_click: true,
                                on_select: move |evt: NavigationMenuLinkSelectEvent| {
                                    if *p_flag.peek() {
                                        evt.prevent_default();
                                    }
                                },
                                "Prevent Link"
                            }
                        }
                    }
                    NavigationMenuItem {
                        value: Some("two".to_string()),
                        NavigationMenuTrigger {
                            id: "trig-two",
                            style: "box-sizing: border-box; width: 140px; height: 32px;",
                            "Two"
                        }
                        NavigationMenuContent {
                            id: "content-two",
                            style: "width: 320px; height: 180px; padding: 8px;",
                            NavigationMenuLink {
                                id: "link-two-a",
                                href: "#two-a",
                                style: "display: inline-block; width: 70px; height: 24px;",
                                "Two A"
                            }
                            input { id: "input-two", r#type: "text" }
                            NavigationMenuLink {
                                id: "link-two-b",
                                href: "#two-b",
                                style: "display: inline-block; width: 70px; height: 24px;",
                                "Two B"
                            }
                        }
                    }
                    NavigationMenuItem {
                        value: Some("disabled-item".to_string()),
                        NavigationMenuTrigger {
                            id: "trig-disabled",
                            disabled: true,
                            style: "width: 80px; height: 32px;",
                            "Disabled"
                        }
                    }
                    NavigationMenuItem {
                        value: Some("direct-link-item".to_string()),
                        NavigationMenuLink {
                            id: "direct-list-link",
                            href: "#docs",
                            style: "display: inline-block; width: 80px; height: 32px;",
                            "Direct"
                        }
                    }
                    NavigationMenuIndicator { id: "native-nm-indicator" }
                }
                NavigationMenuViewport {
                    id: "native-nm-viewport",
                    style: "margin-top: 8px;",
                }
            }
            button {
                id: "nm-next-btn",
                r#type: "button",
                "Next"
            }
            button {
                id: "nm-toggle-prevent",
                r#type: "button",
                onclick: move |_| {
                    let cur = *p_flag.peek();
                    p_flag.set(!cur);
                },
                "Toggle Prevent"
            }
        }
    }
}
