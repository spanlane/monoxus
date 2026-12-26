//! Archetype 2 (Overlay) conformance tests for `PreviewCard`.

use blitz_test_harness::Harness;
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use keyboard_types::{Code, Key, NamedKey};
use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};
use monoxus::{Dialog, PreviewCard};

use crate::common::conformance::overlay::{
    OverlayControlledSpec, OverlayNestedSpec, OverlayPlacementSpec, OverlayPresenceSpec,
    OverlaySpec, declare_overlay_conformance_tests,
};
use crate::common::native_fixture::*;

fn preview_card_placement_app() -> Element {
    rsx! {
        div {
            style: "position: relative; width: 800px; height: 600px;",
            PreviewCard {
                id: Some("pc-place".to_string()),
                open_delay: 0,
                close_delay: 0,
                PreviewCard::Trigger {
                    id: Some("pc-place-trigger".to_string()),
                    href: Some("https://example.com".to_string()),
                    style: Some("position: fixed; right: 8px; bottom: 8px; width: 80px; height: 28px; display: inline-block;".to_string()),
                    "Preview"
                }
                PreviewCard::Portal {
                    PreviewCard::Positioner {
                        id: Some("pc-place-pos".to_string()),
                        side: PlacementSide::Bottom,
                        align: PlacementAlign::Start,
                        avoid_collisions: true,
                        PreviewCard::Popup {
                            id: Some("pc-place-popup".to_string()),
                            style: Some("width: 220px; height: 100px;".to_string()),
                            "Preview Card Body"
                        }
                    }
                }
            }
        }
    }
}

fn preview_card_nested_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            Dialog {
                id: Some("pc-outer".to_string()),
                Dialog::Trigger {
                    id: Some("pc-outer-trigger".to_string()),
                    style: Some("width: 120px; height: 32px;".to_string()),
                    "Open Outer"
                }
                Dialog::Portal {
                    Dialog::Popup {
                        id: Some("pc-outer-popup".to_string()),
                        style: Some("width: 280px; height: 180px;".to_string()),
                        Dialog::Title { "Outer Dialog" }
                        PreviewCard {
                            id: Some("pc-inner".to_string()),
                            open_delay: 0,
                            close_delay: 0,
                            PreviewCard::Trigger {
                                id: Some("pc-inner-trigger".to_string()),
                                href: Some("https://example.com".to_string()),
                                style: Some("width: 120px; height: 32px; display: inline-block;".to_string()),
                                "Hover Preview"
                            }
                            PreviewCard::Portal {
                                PreviewCard::Positioner {
                                    id: Some("pc-inner-pos".to_string()),
                                    style: Some("z-index: 60;".to_string()),
                                    PreviewCard::Popup {
                                        id: Some("pc-inner-popup".to_string()),
                                        style: Some("width: 180px; height: 80px;".to_string()),
                                        "Inner Preview"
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

fn preview_card_force_mount_app() -> Element {
    rsx! {
        div {
            style: "padding: 40px;",
            PreviewCard {
                id: Some("pc-fm".to_string()),
                open_delay: 0,
                close_delay: 0,
                PreviewCard::Trigger {
                    id: Some("pc-fm-trigger".to_string()),
                    href: Some("https://example.com".to_string()),
                    style: Some("width: 120px; height: 32px; display: inline-block;".to_string()),
                    "Hover FM"
                }
                PreviewCard::Portal {
                    force_mount: true,
                    PreviewCard::Positioner {
                        force_mount: true,
                        PreviewCard::Popup {
                            id: Some("pc-fm-popup".to_string()),
                            force_mount: true,
                            "Force Mounted Preview"
                        }
                    }
                }
            }
        }
    }
}

fn preview_card_presence_app() -> Element {
    rsx! {
        style {
            "@keyframes pc-exit-fade {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
             #pc-pres-popup[data-ending-style] {{ animation: pc-exit-fade 0.2s linear forwards; }}"
        }
        div {
            style: "padding: 40px;",
            PreviewCard {
                id: Some("pc-pres".to_string()),
                open_delay: 0,
                close_delay: 0,
                PreviewCard::Trigger {
                    id: Some("pc-pres-trigger".to_string()),
                    href: Some("https://example.com".to_string()),
                    style: Some("width: 120px; height: 32px; display: inline-block;".to_string()),
                    "Hover Presence"
                }
                PreviewCard::Portal {
                    PreviewCard::Positioner {
                        PreviewCard::Popup {
                            id: Some("pc-pres-popup".to_string()),
                            style: Some("width: 180px; height: 80px;".to_string()),
                            "Presence Preview"
                        }
                    }
                }
            }
        }
    }
}

fn preview_card_controlled_app() -> Element {
    let mut open = use_signal(|| false);
    let mut changes = use_signal(|| 0usize);
    rsx! {
        div {
            style: "padding: 24px; display: flex; flex-direction: column; gap: 12px;",
            button {
                id: "pc-ctrl-open",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(true),
                "Open"
            }
            button {
                id: "pc-ctrl-close",
                style: "width: 80px; height: 24px;",
                onclick: move |_| open.set(false),
                "Close"
            }
            span { id: "pc-ctrl-count", "{changes}" }
            PreviewCard {
                id: Some("pc-ctrl".to_string()),
                open_delay: 0,
                close_delay: 0,
                open: Some(open()),
                on_open_change: move |next| {
                    changes += 1;
                    open.set(next);
                },
                PreviewCard::Trigger {
                    href: Some("https://example.com".to_string()),
                    style: Some("width: 120px; height: 28px; display: inline-block;".to_string()),
                    "Controlled"
                }
                PreviewCard::Portal {
                    PreviewCard::Positioner {
                        PreviewCard::Popup {
                            id: Some("pc-ctrl-popup".to_string()),
                            "Controlled Preview"
                        }
                    }
                }
            }
            PreviewCard {
                id: Some("pc-unctrl".to_string()),
                open_delay: 0,
                close_delay: 0,
                default_open: false,
                PreviewCard::Trigger {
                    id: Some("pc-unctrl-trigger".to_string()),
                    href: Some("https://example.com".to_string()),
                    style: Some("width: 120px; height: 28px; display: inline-block;".to_string()),
                    "Uncontrolled"
                }
                PreviewCard::Portal {
                    PreviewCard::Positioner {
                        PreviewCard::Popup {
                            id: Some("pc-unctrl-popup".to_string()),
                            "Uncontrolled Preview"
                        }
                    }
                }
            }
        }
    }
}

fn open_place(h: &mut Harness<DioxusDocument>) { hover_and_pump(h, "#pc-place-trigger"); }
fn open_outer(h: &mut Harness<DioxusDocument>) { click_and_pump(h, "#pc-outer-trigger"); }
fn open_inner(h: &mut Harness<DioxusDocument>) { hover_and_pump(h, "#pc-inner-trigger"); }
fn open_fm(h: &mut Harness<DioxusDocument>) { hover_and_pump(h, "#pc-fm-trigger"); }
fn open_pres_no_tick(h: &mut Harness<DioxusDocument>) { hover_without_frame_tick(h, "#pc-pres-trigger"); }
fn close_pres_esc(h: &mut Harness<DioxusDocument>) {
    send_key_and_pump(h, Key::Named(NamedKey::Escape), Code::Escape);
}
fn open_unctrl(h: &mut Harness<DioxusDocument>) { hover_and_pump(h, "#pc-unctrl-trigger"); }

fn preview_card_spec() -> OverlaySpec {
    OverlaySpec {
        component: "preview_card",
        placement: Some(OverlayPlacementSpec {
            app: preview_card_placement_app,
            open: open_place,
            trigger_sel: "#pc-place-trigger",
            positioner_sel: "#pc-place-pos",
            popup_sel: "#pc-place-popup",
            expected_flipped_side: "top",
        }),
        nested: OverlayNestedSpec {
            app: preview_card_nested_app,
            open_outer,
            open_inner,
            outer_popup_sel: "#pc-outer-popup",
            inner_popup_sel: "#pc-inner-popup",
            inner_consumer_z_index: Some(("pc-inner-pos", "60")),
        },
        modal: None,
        presence: OverlayPresenceSpec {
            force_mount_app: preview_card_force_mount_app,
            force_mount_open: open_fm,
            force_mount_popup_sel: "#pc-fm-popup",
            presence_app: preview_card_presence_app,
            open_without_tick: open_pres_no_tick,
            close_without_settle: close_pres_esc,
            presence_popup_sel: "#pc-pres-popup",
            exit_settle_secs: 0.25,
        },
        controlled: OverlayControlledSpec {
            app: preview_card_controlled_app,
            controlled_popup_sel: "#pc-ctrl-popup",
            controlled_open_btn: "#pc-ctrl-open",
            controlled_close_btn: "#pc-ctrl-close",
            controlled_change_count_sel: "#pc-ctrl-count",
            uncontrolled_popup_sel: "#pc-unctrl-popup",
            open_uncontrolled: open_unctrl,
        },
    }
}

declare_overlay_conformance_tests!(preview_card_spec, exempt: [A2_MODAL_SHIELD_FOCUS_RETURN]);
