#![allow(dead_code, unused_imports)]

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus::foundation::shared::Direction;
use monoxus_dom_menus::menu::*;
use monoxus_dom_menus::menubar::{Menubar, MenubarRoot, MenubarRuntimeContext};

#[derive(Clone, Default, PartialEq)]
pub(super) struct MenubarProbeSnapshot {
    pub(super) active_value: Option<String>,
    pub(super) menu_count: usize,
}

#[component]
pub(super) fn MenubarProbe(out: Rc<RefCell<MenubarProbeSnapshot>>) -> Element {
    let runtime = use_context::<MenubarRuntimeContext>();
    *out.borrow_mut() = MenubarProbeSnapshot {
        active_value: runtime.active_value(),
        menu_count: runtime.state.read().menus().len(),
    };
    rsx! {}
}


#[cfg(feature = "native")]
#[component]
pub(super) fn NativeMenubarScenario() -> Element {
    let mut active_val = use_signal(String::new);

    rsx! {
        div {
            style: "padding: 24px;",
            MenubarRoot {
                id: "mb-root",
                on_value_change: move |v| active_val.set(v),
                style: "display: flex; gap: 8px;",
                MenuRoot {
                    MenuTrigger {
                        id: "mb-trig-file",
                        style: "box-sizing: border-box; width: 60px; height: 28px;",
                        "File"
                    }
                    MenuPortal {
                        MenuPositioner { MenuPopup {
                            id: "mb-content-file",
                            style: "width: 160px; padding: 4px; background: white;",
                            MenuItem { id: "mb-file-new", "New Tab" }
                            MenuSubmenuRoot {
                                MenuSubmenuTrigger {
                                    id: "mb-file-share",
                                    "Share"
                                }
                                MenuPortal {
                                    MenuPositioner { MenuPopup {
                                        id: "mb-file-share-sub",
                                        style: "width: 130px; padding: 4px; background: white;",
                                        MenuItem { id: "mb-share-email", "Email" }
                                    } }
                                }
                            }
                            MenuItem { id: "mb-file-print", "Print" }
                        } }
                    }
                }
                MenuRoot {
                    MenuTrigger {
                        id: "mb-trig-edit",
                        disabled: true,
                        style: "width: 60px; height: 28px;",
                        "Edit"
                    }
                    MenuPortal {
                        MenuPositioner { MenuPopup {
                            id: "mb-content-edit",
                            MenuItem { "Undo" }
                        } }
                    }
                }
                MenuRoot {
                    MenuTrigger {
                        id: "mb-trig-view",
                        style: "box-sizing: border-box; width: 60px; height: 28px;",
                        "View"
                    }
                    MenuPortal {
                        MenuPositioner { MenuPopup {
                            id: "mb-content-view",
                            style: "width: 160px; padding: 4px; background: white;",
                            MenuItem { id: "mb-view-zoom", "Zoom In" }
                            MenuItem { id: "mb-view-reset", "Reset Zoom" }
                        } }
                    }
                }
            }
            button {
                id: "mb-outside-btn",
                r#type: "button",
                style: "margin-top: 120px;",
                "Outside"
            }
            div {
                id: "mb-probe",
                "data-active": "{active_val}",
            }
        }
    }
}
