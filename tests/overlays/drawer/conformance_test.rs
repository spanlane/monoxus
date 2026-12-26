//! Archetype 2 (Overlay) conformance tests for `Drawer`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::Drawer;

use crate::common::conformance::overlay::{
    OverlayControlledSpec, OverlayModalSpec, OverlayNestedSpec, OverlayPresenceSpec, OverlaySpec,
    declare_overlay_conformance_tests,
};
use crate::common::native_fixture::*;

fn drawer_nested_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Drawer {
                id: Some("drw-outer".to_string()),
                Drawer::Trigger {
                    id: Some("drw-outer-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Outer"
                }
                Drawer::Portal {
                    Drawer::Popup {
                        id: Some("drw-outer-popup".to_string()),
                        style: Some("width: 280px; height: 180px;".to_string()),
                        Drawer::Title { "Outer Drawer" }
                        Drawer {
                            id: Some("drw-inner".to_string()),
                            Drawer::Trigger {
                                id: Some("drw-inner-trigger".to_string()),
                                style: Some("width: 120px; height: 32px;".to_string()),
                                "Open Inner"
                            }
                            Drawer::Portal {
                                Drawer::Popup {
                                    id: Some("drw-inner-popup".to_string()),
                                    style: Some("width: 200px; height: 120px; z-index: 60;".to_string()),
                                    Drawer::Title { "Inner Drawer" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn drawer_modal_app() -> Element {
    rsx! {
        div {
            id: "drw-outside-sibling",
            style: "width: 120px; height: 32px;",
            "Outside Sibling"
        }
        div {
            style: "padding: 40px;",
            Drawer {
                id: Some("drw-modal".to_string()),
                Drawer::Trigger {
                    id: Some("drw-modal-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Drawer"
                }
                Drawer::Portal {
                    Drawer::Backdrop {
                        style: Some("position: fixed; inset: 0;".to_string()),
                    }
                    Drawer::Popup {
                        id: Some("drw-modal-popup".to_string()),
                        style: Some("position: fixed; left: 200px; top: 150px; width: 240px; height: 140px;".to_string()),
                        Drawer::Title { "Modal Drawer" }
                    }
                }
            }
        }
    }
}

fn drawer_force_mount_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Drawer {
                id: Some("drw-fm".to_string()),
                Drawer::Trigger {
                    id: Some("drw-fm-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open FM"
                }
                Drawer::Portal {
                    force_mount: true,
                    Drawer::Popup {
                        id: Some("drw-fm-popup".to_string()),
                        force_mount: true,
                        Drawer::Title { "Force Mounted Drawer" }
                    }
                }
            }
        }
    }
}

fn drawer_presence_app() -> Element {
    rsx! {
        style {
            "@keyframes drw-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
             #drw-pres-popup[data-ending-style] {{ animation: drw-exit-fade 0.2s linear forwards; }}"
        }
        div {
            style: "padding: 40px;",
            Drawer {
                id: Some("drw-pres".to_string()),
                Drawer::Trigger {
                    id: Some("drw-pres-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Presence"
                }
                Drawer::Portal {
                    Drawer::Popup {
                        id: Some("drw-pres-popup".to_string()),
                        style: Some("width: 220px; height: 120px;".to_string()),
                        Drawer::Title { "Presence Drawer" }
                    }
                }
            }
        }
    }
}

fn drawer_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "drw-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "drw-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "drw-ctrl-count", "{changes}" }
            Drawer {
                id: Some("drw-ctrl".to_string()),
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                Drawer::Portal {
                    Drawer::Popup {
                        id: Some("drw-ctrl-popup".to_string()),
                        Drawer::Title { "Controlled Drawer" }
                    }
                }
            }
            Drawer {
                id: Some("drw-unctrl".to_string()),
                default_open: false,
                Drawer::Trigger {
                    id: Some("drw-unctrl-trigger".to_string()),
                    style: Some("width: 120px; height: 28px;".to_string()),
                    "Uncontrolled"
                }
                Drawer::Portal {
                    Drawer::Popup {
                        id: Some("drw-unctrl-popup".to_string()),
                        Drawer::Title { "Uncontrolled Drawer" }
                    }
                }
            }
        }
    }
}

fn open_outer(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#drw-outer-trigger"); }
fn open_inner(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#drw-inner-trigger"); }
fn open_modal(h: &mut Harness<DioxusDocument>) {
    focus_node(h, "#drw-modal-trigger");
    click_and_pump(h, "#drw-modal-trigger");
}
fn open_fm(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#drw-fm-trigger"); }
fn open_pres_no_tick(h: &mut Harness<DioxusDocument>) { click_without_frame_tick(h, "#drw-pres-trigger"); }
fn close_pres_esc(h: &mut Harness<DioxusDocument>) {
    send_key_and_pump(h, Key::Named(NamedKey::Escape), Code::Escape);
}
fn open_unctrl(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#drw-unctrl-trigger"); }

fn drawer_spec() -> OverlaySpec {
    OverlaySpec {
        component: "drawer",
        placement: None,
        nested: OverlayNestedSpec {
            app: drawer_nested_app,
            open_outer,
            open_inner,
            outer_popup_sel: "#drw-outer-popup",
            inner_popup_sel: "#drw-inner-popup",
            inner_consumer_z_index: Some(("drw-inner-popup", "60")),
        },
        modal: Some(OverlayModalSpec {
            app: drawer_modal_app,
            open: open_modal,
            popup_sel: "#drw-modal-popup",
            outside_sibling_sel: "#drw-outside-sibling",
            outside_point: (5.0, 5.0),
            dismisses_on_outside_pointer: true,
            focus_return_id: "drw-modal-trigger",
        }),
        presence: OverlayPresenceSpec {
            force_mount_app: drawer_force_mount_app,
            force_mount_open: open_fm,
            force_mount_popup_sel: "#drw-fm-popup",
            presence_app: drawer_presence_app,
            open_without_tick: open_pres_no_tick,
            close_without_settle: close_pres_esc,
            presence_popup_sel: "#drw-pres-popup",
            exit_settle_secs: 0.25,
        },
        controlled: OverlayControlledSpec {
            app: drawer_controlled_app,
            controlled_popup_sel: "#drw-ctrl-popup",
            controlled_open_btn: "#drw-ctrl-open",
            controlled_close_btn: "#drw-ctrl-close",
            controlled_change_count_sel: "#drw-ctrl-count",
            uncontrolled_popup_sel: "#drw-unctrl-popup",
            open_uncontrolled: open_unctrl,
        },
    }
}

declare_overlay_conformance_tests!(drawer_spec, exempt: [A2_PLACEMENT_FLIP_SHIFT]);
