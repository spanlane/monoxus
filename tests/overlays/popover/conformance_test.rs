//! Archetype 2 (Overlay) conformance tests for `Popover`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};
use monoxus::{Dialog, Popover};

use crate::common::conformance::overlay::{
    OverlayControlledSpec, OverlayModalSpec, OverlayNestedSpec, OverlayPlacementSpec,
    OverlayPresenceSpec, OverlaySpec, declare_overlay_conformance_tests,
};
use crate::common::native_fixture::*;

fn popover_placement_app() -> Element {
    rsx! {
        div {
            style: "position: relative; width: 800px; height: 600px;",
            Popover {
                id: Some("pop-place".to_string()),
                Popover::Trigger {
                    id: Some("pop-place-trigger".to_string()),
                    style: Some("position: fixed; right: 8px; bottom: 8px; width: 80px; height: 28px;".to_string()),
                    "Flip"
                }
                Popover::Portal {
                    Popover::Positioner {
                        id: Some("pop-place-pos".to_string()),
                        side: PlacementSide::Bottom,
                        align: PlacementAlign::Start,
                        avoid_collisions: true,
                        Popover::Popup {
                            id: Some("pop-place-popup".to_string()),
                            style: Some("width: 220px; height: 120px;".to_string()),
                            "Floating Popover"
                        }
                    }
                }
            }
        }
    }
}

fn popover_nested_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Dialog {
                id: Some("pop-outer".to_string()),
                Dialog::Trigger {
                    id: Some("pop-outer-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Outer"
                }
                Dialog::Portal {
                    Dialog::Popup {
                        id: Some("pop-outer-popup".to_string()),
                        style: Some("width: 280px; height: 180px;".to_string()),
                        Dialog::Title { "Outer Dialog" }
                        Popover {
                            id: Some("pop-inner".to_string()),
                            Popover::Trigger {
                                id: Some("pop-inner-trigger".to_string()),
                                style: Some("width: 120px; height: 32px;".to_string()),
                                "Open Popover"
                            }
                            Popover::Portal {
                                Popover::Positioner {
                                    id: Some("pop-inner-pos".to_string()),
                                    style: Some("z-index: 60;".to_string()),
                                    Popover::Popup {
                                        id: Some("pop-inner-popup".to_string()),
                                        style: Some("width: 180px; height: 90px;".to_string()),
                                        "Inner Popover"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn popover_modal_app() -> Element {
    rsx! {
        div {
            id: "pop-outside-sibling",
            style: "width: 120px; height: 32px;",
            "Outside Sibling"
        }
        div {
            style: "padding: 40px;",
            Popover {
                id: Some("pop-modal".to_string()),
                modal: Popover::ModalMode::True,
                Popover::Trigger {
                    id: Some("pop-modal-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Modal Popover"
                }
                Popover::Portal {
                    Popover::Positioner {
                        Popover::Popup {
                            id: Some("pop-modal-popup".to_string()),
                            style: Some("width: 220px; height: 120px;".to_string()),
                            "Modal Popover"
                        }
                    }
                }
            }
        }
    }
}

fn popover_force_mount_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Popover {
                id: Some("pop-fm".to_string()),
                Popover::Trigger {
                    id: Some("pop-fm-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open FM"
                }
                Popover::Portal {
                    force_mount: true,
                    Popover::Positioner {
                        force_mount: true,
                        Popover::Popup {
                            id: Some("pop-fm-popup".to_string()),
                            force_mount: true,
                            "Force Mounted Popover"
                        }
                    }
                }
            }
        }
    }
}

fn popover_presence_app() -> Element {
    rsx! {
        style {
            "@keyframes pop-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
             #pop-pres-popup[data-ending-style] {{ animation: pop-exit-fade 0.2s linear forwards; }}"
        }
        div {
            style: "padding: 40px;",
            Popover {
                id: Some("pop-pres".to_string()),
                Popover::Trigger {
                    id: Some("pop-pres-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Presence"
                }
                Popover::Portal {
                    Popover::Positioner {
                        Popover::Popup {
                            id: Some("pop-pres-popup".to_string()),
                            style: Some("width: 200px; height: 100px;".to_string()),
                            "Presence Popover"
                        }
                    }
                }
            }
        }
    }
}

fn popover_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "pop-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "pop-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "pop-ctrl-count", "{changes}" }
            Popover {
                id: Some("pop-ctrl".to_string()),
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                Popover::Trigger {
                    style: Some("width: 120px; height: 28px;".to_string()),
                    "Controlled"
                }
                Popover::Portal {
                    Popover::Positioner {
                        Popover::Popup {
                            id: Some("pop-ctrl-popup".to_string()),
                            "Controlled Popover"
                        }
                    }
                }
            }
            Popover {
                id: Some("pop-unctrl".to_string()),
                default_open: false,
                Popover::Trigger {
                    id: Some("pop-unctrl-trigger".to_string()),
                    style: Some("width: 120px; height: 28px;".to_string()),
                    "Uncontrolled"
                }
                Popover::Portal {
                    Popover::Positioner {
                        Popover::Popup {
                            id: Some("pop-unctrl-popup".to_string()),
                            "Uncontrolled Popover"
                        }
                    }
                }
            }
        }
    }
}

fn open_place(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#pop-place-trigger"); }
fn open_outer(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#pop-outer-trigger"); }
fn open_inner(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#pop-inner-trigger"); }
fn open_modal(h: &mut Harness<DioxusDocument>) {
    focus_node(h, "#pop-modal-trigger");
    click_and_pump(h, "#pop-modal-trigger");
}
fn open_fm(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#pop-fm-trigger"); }
fn open_pres_no_tick(h: &mut Harness<DioxusDocument>) { click_without_frame_tick(h, "#pop-pres-trigger"); }
fn close_pres_esc(h: &mut Harness<DioxusDocument>) {
    send_key_and_pump(h, Key::Named(NamedKey::Escape), Code::Escape);
}
fn open_unctrl(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#pop-unctrl-trigger"); }

fn popover_spec() -> OverlaySpec {
    OverlaySpec {
        component: "popover",
        placement: Some(OverlayPlacementSpec {
            app: popover_placement_app,
            open: open_place,
            trigger_sel: "#pop-place-trigger",
            positioner_sel: "#pop-place-pos",
            popup_sel: "#pop-place-popup",
            expected_flipped_side: "top",
        }),
        nested: OverlayNestedSpec {
            app: popover_nested_app,
            open_outer,
            open_inner,
            outer_popup_sel: "#pop-outer-popup",
            inner_popup_sel: "#pop-inner-popup",
            inner_consumer_z_index: Some(("pop-inner-pos", "60")),
        },
        modal: Some(OverlayModalSpec {
            app: popover_modal_app,
            open: open_modal,
            popup_sel: "#pop-modal-popup",
            outside_sibling_sel: "#pop-outside-sibling",
            outside_point: (5.0, 5.0),
            dismisses_on_outside_pointer: true,
            focus_return_id: "pop-modal-trigger",
        }),
        presence: OverlayPresenceSpec {
            force_mount_app: popover_force_mount_app,
            force_mount_open: open_fm,
            force_mount_popup_sel: "#pop-fm-popup",
            presence_app: popover_presence_app,
            open_without_tick: open_pres_no_tick,
            close_without_settle: close_pres_esc,
            presence_popup_sel: "#pop-pres-popup",
            exit_settle_secs: 0.25,
        },
        controlled: OverlayControlledSpec {
            app: popover_controlled_app,
            controlled_popup_sel: "#pop-ctrl-popup",
            controlled_open_btn: "#pop-ctrl-open",
            controlled_close_btn: "#pop-ctrl-close",
            controlled_change_count_sel: "#pop-ctrl-count",
            uncontrolled_popup_sel: "#pop-unctrl-popup",
            open_uncontrolled: open_unctrl,
        },
    }
}

declare_overlay_conformance_tests!(popover_spec);
