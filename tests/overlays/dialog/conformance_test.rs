//! Archetype 2 (Overlay) conformance tests for `Dialog`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::Dialog;

use crate::common::conformance::overlay::{
    OverlayControlledSpec, OverlayModalSpec, OverlayNestedSpec, OverlayPresenceSpec, OverlaySpec,
    declare_overlay_conformance_tests,
};
use crate::common::native_fixture::*;

fn dialog_nested_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Dialog {
                id: Some("dlg-outer".to_string()),
                Dialog::Trigger {
                    id: Some("dlg-outer-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Outer"
                }
                Dialog::Portal {
                    Dialog::Popup {
                        id: Some("dlg-outer-popup".to_string()),
                        style: Some("width: 280px; height: 180px;".to_string()),
                        Dialog::Title { "Outer Dialog" }
                        Dialog {
                            id: Some("dlg-inner".to_string()),
                            Dialog::Trigger {
                                id: Some("dlg-inner-trigger".to_string()),
                                style: Some("width: 120px; height: 32px;".to_string()),
                                "Open Inner"
                            }
                            Dialog::Portal {
                                Dialog::Popup {
                                    id: Some("dlg-inner-popup".to_string()),
                                    style: Some("width: 200px; height: 120px; z-index: 60;".to_string()),
                                    Dialog::Title { "Inner Dialog" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn dialog_modal_app() -> Element {
    rsx! {
        div {
            id: "dlg-outside-sibling",
            style: "width: 120px; height: 32px;",
            "Outside Sibling"
        }
        div {
            style: "padding: 40px;",
            Dialog {
                id: Some("dlg-modal".to_string()),
                Dialog::Trigger {
                    id: Some("dlg-modal-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Modal"
                }
                Dialog::Portal {
                    Dialog::Backdrop {
                        style: Some("position: fixed; inset: 0;".to_string()),
                    }
                    Dialog::Popup {
                        id: Some("dlg-modal-popup".to_string()),
                        style: Some("position: fixed; left: 200px; top: 150px; width: 240px; height: 140px;".to_string()),
                        Dialog::Title { "Modal Dialog" }
                        Dialog::Close { id: Some("dlg-modal-close".to_string()), "Close" }
                    }
                }
            }
        }
    }
}

fn dialog_force_mount_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Dialog {
                id: Some("dlg-fm".to_string()),
                Dialog::Trigger {
                    id: Some("dlg-fm-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open FM"
                }
                Dialog::Portal {
                    force_mount: true,
                    Dialog::Popup {
                        id: Some("dlg-fm-popup".to_string()),
                        force_mount: true,
                        Dialog::Title { "Force Mounted" }
                    }
                }
            }
        }
    }
}

fn dialog_presence_app() -> Element {
    rsx! {
        style {
            "@keyframes dlg-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
             #dlg-pres-popup[data-ending-style] {{ animation: dlg-exit-fade 0.2s linear forwards; }}"
        }
        div {
            style: "padding: 40px;",
            Dialog {
                id: Some("dlg-pres".to_string()),
                Dialog::Trigger {
                    id: Some("dlg-pres-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Presence"
                }
                Dialog::Portal {
                    Dialog::Popup {
                        id: Some("dlg-pres-popup".to_string()),
                        style: Some("width: 220px; height: 120px;".to_string()),
                        Dialog::Title { "Presence Dialog" }
                    }
                }
            }
        }
    }
}

fn dialog_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "dlg-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "dlg-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "dlg-ctrl-count", "{changes}" }
            Dialog {
                id: Some("dlg-ctrl".to_string()),
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                Dialog::Portal {
                    Dialog::Popup {
                        id: Some("dlg-ctrl-popup".to_string()),
                        Dialog::Title { "Controlled" }
                    }
                }
            }
            Dialog {
                id: Some("dlg-unctrl".to_string()),
                default_open: false,
                Dialog::Trigger {
                    id: Some("dlg-unctrl-trigger".to_string()),
                    style: Some("width: 120px; height: 28px;".to_string()),
                    "Uncontrolled"
                }
                Dialog::Portal {
                    Dialog::Popup {
                        id: Some("dlg-unctrl-popup".to_string()),
                        Dialog::Title { "Uncontrolled" }
                    }
                }
            }
        }
    }
}

fn open_outer(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#dlg-outer-trigger"); }
fn open_inner(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#dlg-inner-trigger"); }
fn open_modal(h: &mut Harness<DioxusDocument>) {
    focus_node(h, "#dlg-modal-trigger");
    click_and_pump(h, "#dlg-modal-trigger");
}
fn open_fm(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#dlg-fm-trigger"); }
fn open_pres_no_tick(h: &mut Harness<DioxusDocument>) { click_without_frame_tick(h, "#dlg-pres-trigger"); }
fn close_pres_esc(h: &mut Harness<DioxusDocument>) {
    send_key_and_pump(h, Key::Named(NamedKey::Escape), Code::Escape);
}
fn open_unctrl(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#dlg-unctrl-trigger"); }

fn dialog_spec() -> OverlaySpec {
    OverlaySpec {
        component: "dialog",
        placement: None,
        nested: OverlayNestedSpec {
            app: dialog_nested_app,
            open_outer,
            open_inner,
            outer_popup_sel: "#dlg-outer-popup",
            inner_popup_sel: "#dlg-inner-popup",
            inner_consumer_z_index: Some(("dlg-inner-popup", "60")),
        },
        modal: Some(OverlayModalSpec {
            app: dialog_modal_app,
            open: open_modal,
            popup_sel: "#dlg-modal-popup",
            outside_sibling_sel: "#dlg-outside-sibling",
            outside_point: (5.0, 5.0),
            dismisses_on_outside_pointer: true,
            focus_return_id: "dlg-modal-trigger",
        }),
        presence: OverlayPresenceSpec {
            force_mount_app: dialog_force_mount_app,
            force_mount_open: open_fm,
            force_mount_popup_sel: "#dlg-fm-popup",
            presence_app: dialog_presence_app,
            open_without_tick: open_pres_no_tick,
            close_without_settle: close_pres_esc,
            presence_popup_sel: "#dlg-pres-popup",
            exit_settle_secs: 0.25,
        },
        controlled: OverlayControlledSpec {
            app: dialog_controlled_app,
            controlled_popup_sel: "#dlg-ctrl-popup",
            controlled_open_btn: "#dlg-ctrl-open",
            controlled_close_btn: "#dlg-ctrl-close",
            controlled_change_count_sel: "#dlg-ctrl-count",
            uncontrolled_popup_sel: "#dlg-unctrl-popup",
            open_uncontrolled: open_unctrl,
        },
    }
}

declare_overlay_conformance_tests!(dialog_spec, exempt: [A2_PLACEMENT_FLIP_SHIFT]);
