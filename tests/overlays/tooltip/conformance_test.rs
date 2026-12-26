//! Archetype 2 (Overlay) conformance tests for `Tooltip`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};
use monoxus::{Dialog, Tooltip};

use crate::common::conformance::overlay::{
    OverlayControlledSpec, OverlayNestedSpec, OverlayPlacementSpec, OverlayPresenceSpec,
    OverlaySpec, declare_overlay_conformance_tests,
};
use crate::common::native_fixture::*;

fn tooltip_placement_app() -> Element {
    rsx! {
        div {
            style: "position: relative; width: 800px; height: 600px;",
            Tooltip {
                id: Some("tt-place".to_string()),
                delay_duration: Some(0),
                Tooltip::Trigger {
                    id: Some("tt-place-trigger".to_string()),
                    style: Some("position: fixed; right: 8px; bottom: 8px; width: 80px; height: 28px;".to_string()),
                    "Hover"
                }
                Tooltip::Portal {
                    Tooltip::Positioner {
                        id: Some("tt-place-pos".to_string()),
                        side: PlacementSide::Bottom,
                        align: PlacementAlign::Start,
                        avoid_collisions: true,
                        Tooltip::Popup {
                            id: Some("tt-place-popup".to_string()),
                            style: Some("width: 220px; height: 60px;".to_string()),
                            "Tooltip Hint"
                        }
                    }
                }
            }
        }
    }
}

fn tooltip_nested_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Dialog {
                id: Some("tt-outer".to_string()),
                Dialog::Trigger {
                    id: Some("tt-outer-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Outer"
                }
                Dialog::Portal {
                    Dialog::Popup {
                        id: Some("tt-outer-popup".to_string()),
                        style: Some("width: 280px; height: 180px;".to_string()),
                        Dialog::Title { "Outer Dialog" }
                        Tooltip {
                            id: Some("tt-inner".to_string()),
                            delay_duration: Some(0),
                            Tooltip::Trigger {
                                id: Some("tt-inner-trigger".to_string()),
                                style: Some("width: 120px; height: 32px;".to_string()),
                                "Hover Tooltip"
                            }
                            Tooltip::Portal {
                                Tooltip::Positioner {
                                    id: Some("tt-inner-pos".to_string()),
                                    style: Some("z-index: 60;".to_string()),
                                    Tooltip::Popup {
                                        id: Some("tt-inner-popup".to_string()),
                                        style: Some("width: 160px; height: 40px;".to_string()),
                                        "Inner Tooltip"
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

fn tooltip_force_mount_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Tooltip {
                id: Some("tt-fm".to_string()),
                delay_duration: Some(0),
                Tooltip::Trigger {
                    id: Some("tt-fm-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Hover FM"
                }
                Tooltip::Portal {
                    force_mount: true,
                    Tooltip::Positioner {
                        force_mount: true,
                        Tooltip::Popup {
                            id: Some("tt-fm-popup".to_string()),
                            force_mount: true,
                            "Force Mounted Tooltip"
                        }
                    }
                }
            }
        }
    }
}

fn tooltip_presence_app() -> Element {
    rsx! {
        style {
            "@keyframes tt-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
             #tt-pres-popup[data-ending-style] {{ animation: tt-exit-fade 0.2s linear forwards; }}"
        }
        div {
            style: "padding: 40px;",
            Tooltip {
                id: Some("tt-pres".to_string()),
                delay_duration: Some(0),
                Tooltip::Trigger {
                    id: Some("tt-pres-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Hover Presence"
                }
                Tooltip::Portal {
                    Tooltip::Positioner {
                        Tooltip::Popup {
                            id: Some("tt-pres-popup".to_string()),
                            style: Some("width: 160px; height: 40px;".to_string()),
                            "Presence Tooltip"
                        }
                    }
                }
            }
        }
    }
}

fn tooltip_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "tt-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "tt-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "tt-ctrl-count", "{changes}" }
            Tooltip {
                id: Some("tt-ctrl".to_string()),
                delay_duration: Some(0),
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                Tooltip::Trigger {
                    style: Some("width: 120px; height: 28px;".to_string()),
                    "Controlled"
                }
                Tooltip::Portal {
                    Tooltip::Positioner {
                        Tooltip::Popup {
                            id: Some("tt-ctrl-popup".to_string()),
                            "Controlled Tooltip"
                        }
                    }
                }
            }
            Tooltip {
                id: Some("tt-unctrl".to_string()),
                delay_duration: Some(0),
                default_open: false,
                Tooltip::Trigger {
                    id: Some("tt-unctrl-trigger".to_string()),
                    style: Some("width: 120px; height: 28px;".to_string()),
                    "Uncontrolled"
                }
                Tooltip::Portal {
                    Tooltip::Positioner {
                        Tooltip::Popup {
                            id: Some("tt-unctrl-popup".to_string()),
                            "Uncontrolled Tooltip"
                        }
                    }
                }
            }
        }
    }
}

fn open_place(h: &mut Harness<DioxusDocument>) { hover_and_pump(h, "#tt-place-trigger"); }
fn open_outer(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#tt-outer-trigger"); }
fn open_inner(h: &mut Harness<DioxusDocument>) { hover_and_pump(h, "#tt-inner-trigger"); }
fn open_fm(h: &mut Harness<DioxusDocument>) { hover_and_pump(h, "#tt-fm-trigger"); }
fn open_pres_no_tick(h: &mut Harness<DioxusDocument>) { hover_without_frame_tick(h, "#tt-pres-trigger"); }
fn close_pres_esc(h: &mut Harness<DioxusDocument>) {
    send_key_and_pump(h, Key::Named(NamedKey::Escape), Code::Escape);
}
fn open_unctrl(h: &mut Harness<DioxusDocument>) { hover_and_pump(h, "#tt-unctrl-trigger"); }

fn tooltip_spec() -> OverlaySpec {
    OverlaySpec {
        component: "tooltip",
        placement: Some(OverlayPlacementSpec {
            app: tooltip_placement_app,
            open: open_place,
            trigger_sel: "#tt-place-trigger",
            positioner_sel: "#tt-place-pos",
            popup_sel: "#tt-place-popup",
            expected_flipped_side: "top",
        }),
        nested: OverlayNestedSpec {
            app: tooltip_nested_app,
            open_outer,
            open_inner,
            outer_popup_sel: "#tt-outer-popup",
            inner_popup_sel: "#tt-inner-popup",
            inner_consumer_z_index: Some(("tt-inner-pos", "60")),
        },
        modal: None,
        presence: OverlayPresenceSpec {
            force_mount_app: tooltip_force_mount_app,
            force_mount_open: open_fm,
            force_mount_popup_sel: "#tt-fm-popup",
            presence_app: tooltip_presence_app,
            open_without_tick: open_pres_no_tick,
            close_without_settle: close_pres_esc,
            presence_popup_sel: "#tt-pres-popup",
            exit_settle_secs: 0.25,
        },
        controlled: OverlayControlledSpec {
            app: tooltip_controlled_app,
            controlled_popup_sel: "#tt-ctrl-popup",
            controlled_open_btn: "#tt-ctrl-open",
            controlled_close_btn: "#tt-ctrl-close",
            controlled_change_count_sel: "#tt-ctrl-count",
            uncontrolled_popup_sel: "#tt-unctrl-popup",
            open_uncontrolled: open_unctrl,
        },
    }
}

declare_overlay_conformance_tests!(tooltip_spec, exempt: [A2_MODAL_SHIELD_FOCUS_RETURN]);
