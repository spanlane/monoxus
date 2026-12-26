//! Archetype 2 (Overlay) conformance tests for `AlertDialog`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::{AlertDialog, Dialog};

use crate::common::conformance::overlay::{
    OverlayControlledSpec, OverlayModalSpec, OverlayNestedSpec, OverlayPresenceSpec, OverlaySpec,
    declare_overlay_conformance_tests,
};
use crate::common::native_fixture::*;

fn alert_dialog_nested_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Dialog {
                id: Some("ad-outer".to_string()),
                Dialog::Trigger {
                    id: Some("ad-outer-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Outer"
                }
                Dialog::Portal {
                    Dialog::Popup {
                        id: Some("ad-outer-popup".to_string()),
                        style: Some("width: 280px; height: 180px;".to_string()),
                        Dialog::Title { "Outer Dialog" }
                        AlertDialog {
                            id: Some("ad-inner".to_string()),
                            AlertDialog::Trigger {
                                id: Some("ad-inner-trigger".to_string()),
                                style: Some("width: 120px; height: 32px;".to_string()),
                                "Open Alert"
                            }
                            AlertDialog::Portal {
                                AlertDialog::Popup {
                                    id: Some("ad-inner-popup".to_string()),
                                    style: Some("width: 200px; height: 120px; z-index: 60;".to_string()),
                                    AlertDialog::Title { "Inner Alert" }
                                    AlertDialog::Close { "Cancel" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn alert_dialog_modal_app() -> Element {
    rsx! {
        div {
            id: "ad-outside-sibling",
            style: "width: 120px; height: 32px;",
            "Outside Sibling"
        }
        div {
            style: "padding: 40px;",
            AlertDialog {
                id: Some("ad-modal".to_string()),
                AlertDialog::Trigger {
                    id: Some("ad-modal-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Alert"
                }
                AlertDialog::Portal {
                    AlertDialog::Backdrop {
                        style: Some("position: fixed; inset: 0;".to_string()),
                    }
                    AlertDialog::Popup {
                        id: Some("ad-modal-popup".to_string()),
                        style: Some("position: fixed; left: 200px; top: 150px; width: 240px; height: 140px;".to_string()),
                        AlertDialog::Title { "Confirm Action" }
                        AlertDialog::Close { id: Some("ad-modal-close".to_string()), "Cancel" }
                    }
                }
            }
        }
    }
}

fn alert_dialog_force_mount_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            AlertDialog {
                id: Some("ad-fm".to_string()),
                AlertDialog::Trigger {
                    id: Some("ad-fm-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open FM"
                }
                AlertDialog::Portal {
                    force_mount: true,
                    AlertDialog::Popup {
                        id: Some("ad-fm-popup".to_string()),
                        force_mount: true,
                        AlertDialog::Title { "Force Mounted Alert" }
                    }
                }
            }
        }
    }
}

fn alert_dialog_presence_app() -> Element {
    rsx! {
        style {
            "@keyframes ad-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
             #ad-pres-popup[data-ending-style] {{ animation: ad-exit-fade 0.2s linear forwards; }}"
        }
        div {
            style: "padding: 40px;",
            AlertDialog {
                id: Some("ad-pres".to_string()),
                AlertDialog::Trigger {
                    id: Some("ad-pres-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Presence"
                }
                AlertDialog::Portal {
                    AlertDialog::Popup {
                        id: Some("ad-pres-popup".to_string()),
                        style: Some("width: 220px; height: 120px;".to_string()),
                        AlertDialog::Title { "Presence Alert" }
                    }
                }
            }
        }
    }
}

fn alert_dialog_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "ad-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            span { id: "ad-ctrl-count", "{changes}" }
            AlertDialog {
                id: Some("ad-ctrl".to_string()),
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                AlertDialog::Portal {
                    AlertDialog::Popup {
                        id: Some("ad-ctrl-popup".to_string()),
                        AlertDialog::Title { "Controlled Alert" }
                        button {
                            id: "ad-ctrl-close",
                            style: "width: 80px; height: 24px;",
                            onclick: move |_| open.set(false),
                            "Close"
                        }
                    }
                }
            }
            AlertDialog {
                id: Some("ad-unctrl".to_string()),
                default_open: false,
                AlertDialog::Trigger {
                    id: Some("ad-unctrl-trigger".to_string()),
                    style: Some("width: 120px; height: 28px;".to_string()),
                    "Uncontrolled"
                }
                AlertDialog::Portal {
                    AlertDialog::Popup {
                        id: Some("ad-unctrl-popup".to_string()),
                        AlertDialog::Title { "Uncontrolled Alert" }
                    }
                }
            }
        }
    }
}

fn open_outer(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#ad-outer-trigger"); }
fn open_inner(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#ad-inner-trigger"); }
fn open_modal(h: &mut Harness<DioxusDocument>) {
    focus_node(h, "#ad-modal-trigger");
    click_and_pump(h, "#ad-modal-trigger");
}
fn open_fm(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#ad-fm-trigger"); }
fn open_pres_no_tick(h: &mut Harness<DioxusDocument>) { click_without_frame_tick(h, "#ad-pres-trigger"); }
fn close_pres_esc(h: &mut Harness<DioxusDocument>) {
    send_key_and_pump(h, Key::Named(NamedKey::Escape), Code::Escape);
}
fn open_unctrl(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#ad-unctrl-trigger"); }

fn alert_dialog_spec() -> OverlaySpec {
    OverlaySpec {
        component: "alert_dialog",
        placement: None,
        nested: OverlayNestedSpec {
            app: alert_dialog_nested_app,
            open_outer,
            open_inner,
            outer_popup_sel: "#ad-outer-popup",
            inner_popup_sel: "#ad-inner-popup",
            inner_consumer_z_index: Some(("ad-inner-popup", "60")),
        },
        modal: Some(OverlayModalSpec {
            app: alert_dialog_modal_app,
            open: open_modal,
            popup_sel: "#ad-modal-popup",
            outside_sibling_sel: "#ad-outside-sibling",
            outside_point: (5.0, 5.0),
            dismisses_on_outside_pointer: false,
            focus_return_id: "ad-modal-trigger",
        }),
        presence: OverlayPresenceSpec {
            force_mount_app: alert_dialog_force_mount_app,
            force_mount_open: open_fm,
            force_mount_popup_sel: "#ad-fm-popup",
            presence_app: alert_dialog_presence_app,
            open_without_tick: open_pres_no_tick,
            close_without_settle: close_pres_esc,
            presence_popup_sel: "#ad-pres-popup",
            exit_settle_secs: 0.25,
        },
        controlled: OverlayControlledSpec {
            app: alert_dialog_controlled_app,
            controlled_popup_sel: "#ad-ctrl-popup",
            controlled_open_btn: "#ad-ctrl-open",
            controlled_close_btn: "#ad-ctrl-close",
            controlled_change_count_sel: "#ad-ctrl-count",
            uncontrolled_popup_sel: "#ad-unctrl-popup",
            open_uncontrolled: open_unctrl,
        },
    }
}

declare_overlay_conformance_tests!(alert_dialog_spec, exempt: [A2_PLACEMENT_FLIP_SHIFT]);
