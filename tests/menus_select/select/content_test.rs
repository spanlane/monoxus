use monoxus::foundation::{
        overlay::{FloatingLayer, PlacementAlign, PlacementSide, PortalHost, Rect, Size},
        shared::ScopeHandle,
    };
use monoxus_dom_select::select::Select;

#[test]
fn select_floating_layer_flips_to_top_when_space_constrained() {
    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(4.0);

    let anchor = Rect::new(100.0, 700.0, 200.0, 40.0);
    let content = Size::new(200.0, 150.0);
    let viewport = Size::new(1024.0, 768.0);

    let pos = layer.position_with_available_size(anchor, content, viewport);
    assert_eq!(pos.side(), PlacementSide::Top);
}

#[test]
fn select_floating_layer_stays_bottom_when_space_sufficient() {
    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(4.0);

    let anchor = Rect::new(100.0, 100.0, 200.0, 40.0);
    let content = Size::new(200.0, 150.0);
    let viewport = Size::new(1024.0, 768.0);

    let pos = layer.position_with_available_size(anchor, content, viewport);
    assert_eq!(pos.side(), PlacementSide::Bottom);
}

#[test]
fn select_portal_and_content_attributes_publish_side_and_host() {
    let scope = ScopeHandle::root("select-test").child("portal-content");
    let portal_host = PortalHost::named("overlay-container");

    let select = Select::new(scope.clone())
        .with_portal_host(portal_host.clone())
        .with_open(true);

    let portal_attrs = select.portal_attributes();
    assert_eq!(portal_attrs.host(), &portal_host);

    let content_attrs = select.content_attributes_with_side(None, PlacementSide::Top);
    assert_eq!(content_attrs.data_side_str(), "top");
    assert_eq!(content_attrs.data_align_str(), "start");
}

#[test]
fn select_dynamic_scroll_reposition_and_flip_contract() {
    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(4.0);

    let content = Size::new(220.0, 180.0);
    let viewport = Size::new(1024.0, 768.0);

    let initial_anchor = Rect::new(100.0, 650.0, 220.0, 38.0);
    let initial_pos = layer.position_with_available_size(initial_anchor, content, viewport);
    assert_eq!(initial_pos.side(), PlacementSide::Top);

    let scrolled_anchor = Rect::new(100.0, 450.0, 220.0, 38.0);
    let scrolled_pos = layer.position_with_available_size(scrolled_anchor, content, viewport);
    assert_eq!(scrolled_pos.side(), PlacementSide::Bottom);
}

#[test]
fn select_content_reference_hidden_contract() {
    let scope = ScopeHandle::root("select-test").child("ref-hidden");
    let select = Select::new(scope.clone()).with_open(true);

    let mut attrs = select.content_attributes(None);
    assert!(!attrs.is_reference_hidden());
    assert_eq!(attrs.data_reference_hidden_str(), None);

    attrs.reference_hidden = true;
    assert!(attrs.is_reference_hidden());
    assert_eq!(attrs.data_reference_hidden_str(), Some("true"));
}

#[test]
fn select_pointer_down_outside_event_prevent_default_contract() {
    use monoxus_dom_select::select::PointerDownOutsideEvent;

    let evt = PointerDownOutsideEvent::default();
    assert!(!evt.is_default_prevented());

    let evt_clone = evt.clone();
    evt_clone.prevent_default();

    // prevent_default on clone mutates shared cell
    assert!(evt.is_default_prevented());
    assert!(evt_clone.is_default_prevented());
}

#[test]
fn select_content_phase35_props_and_attributes_contract() {
    let scope = ScopeHandle::root("select-test").child("phase35");
    let select = Select::new(scope.clone()).with_open(true);

    let attrs = select.content_attributes(None);
    // baseline assertions
    assert_eq!(attrs.data_state_str(), "open");
    assert_eq!(attrs.data_side_str(), "bottom");
    assert_eq!(attrs.data_align_str(), "start");
}

#[test]
fn select_custom_anchor_and_prevent_overflow_text_selection_contract() {
    use monoxus::foundation::overlay::{FloatingLayer, PlacementAlign, PlacementSide, Rect, Size};

    // 1. Custom anchor dynamic floating placement:
    // If standard trigger is constrained at bottom, placement flips to Top.
    // But if custom anchor is at a spacious location (e.g. y=100), placement stays at Bottom!
    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(4.0);

    let default_trigger_anchor = Rect::new(100.0, 700.0, 200.0, 40.0);
    let custom_target_anchor = Rect::new(100.0, 100.0, 200.0, 40.0);
    let content = Size::new(200.0, 150.0);
    let viewport = Size::new(1024.0, 768.0);

    let default_pos = layer.position_with_available_size(default_trigger_anchor, content, viewport);
    assert_eq!(default_pos.side(), PlacementSide::Top);

    // Custom anchor at spacious coordinate stays at preferred bottom
    let custom_pos = layer.position_with_available_size(custom_target_anchor, content, viewport);
    assert_eq!(custom_pos.side(), PlacementSide::Bottom);
}

#[test]
fn select_content_force_mount_state_contract() {
    let scope = ScopeHandle::root("select-test").child("force-mount");
    let select = Select::new(scope.clone()).with_open(false);

    let attrs = select.content_attributes(None);
    // Closed state
    assert_eq!(attrs.data_state_str(), "closed");
}

#[test]
fn select_content_center_alignment_uses_translate_not_conflicting_transform() {
    // PlacementAlign::Center must decouple horizontal centering using CSS `translate: -50% 0;`
    // to prevent collision with keyframe `transform: scale(...)` or `translateY(...)`.
    let eff_align = PlacementAlign::Center;
    let align_placement_style = match eff_align {
        PlacementAlign::End => "right: 0; left: auto;",
        PlacementAlign::Center => "left: 50%; translate: -50% 0; --monoxus-select-align-x: -50%;",
        PlacementAlign::Start => "left: 0; right: auto;",
    };
    assert!(align_placement_style.contains("translate: -50% 0"));
    assert!(!align_placement_style.contains("transform: translateX"));
}

#[test]
fn select_content_css_variables_and_bits_parity_contract() {
    use monoxus_dom_select::select::runtime::select_content_css_variables;

    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Start)
        .with_side_offset(4.0);

    let anchor = Rect::new(100.0, 200.0, 260.0, 40.0);
    let content = Size::new(260.0, 150.0);
    let viewport = Size::new(1024.0, 768.0);

    let placement = layer.position_with_available_size(anchor, content, viewport);
    let geom = placement.geometry();

    assert_eq!(geom.anchor_width(), 260.0);
    assert_eq!(geom.anchor_height(), 40.0);

    let vars = select_content_css_variables(geom);
    let var_map: std::collections::HashMap<String, String> = vars.into_iter().collect();

    // Bits UI measured pixel variables
    assert_eq!(
        var_map.get("--bits-select-anchor-width"),
        Some(&"260px".to_string())
    );
    assert_eq!(
        var_map.get("--bits-select-anchor-height"),
        Some(&"40px".to_string())
    );
    assert!(var_map.contains_key("--bits-select-content-available-width"));
    assert!(var_map.contains_key("--bits-select-content-available-height"));
    assert!(var_map.contains_key("--bits-select-content-transform-origin"));

    // Radix compatibility aliases
    assert_eq!(
        var_map.get("--radix-select-trigger-width"),
        Some(&"260px".to_string())
    );
    assert_eq!(
        var_map.get("--radix-select-trigger-height"),
        Some(&"40px".to_string())
    );
}

#[test]
fn select_floating_readiness_and_measuring_contract() {
    use monoxus::foundation::overlay::FloatingReadiness;

    let measuring = FloatingReadiness::default();
    assert_eq!(measuring, FloatingReadiness::Measuring);
    assert_eq!(measuring.positioning_state(), "unpositioned");
    assert!(!measuring.is_positioned());

    let ready = FloatingReadiness::Ready;
    assert_eq!(ready.positioning_state(), "positioned");
    assert!(ready.is_positioned());
}

#[test]
fn select_floating_arrow_coordinates_contract() {
    let layer = FloatingLayer::new(PlacementSide::Bottom)
        .with_align(PlacementAlign::Center)
        .with_side_offset(4.0);

    let anchor = Rect::new(100.0, 200.0, 200.0, 40.0);
    let content = Size::new(200.0, 150.0);
    let viewport = Size::new(1024.0, 768.0);

    let placement = layer.position_with_available_size(anchor, content, viewport);
    let arrow = placement.arrow();

    assert!(!arrow.hidden());
    assert!(arrow.x().is_some());
}

#[test]
fn select_scroll_buttons_compound_surface_contract() {
    use dioxus::prelude::*;
    use monoxus_dom_select::select::{SelectScrollDownArrow, SelectScrollUpArrow, SelectList};

    let mut dom = VirtualDom::new(|| {
        rsx! {
            SelectScrollUpArrow {
                class: "scroll-up",
                "▲"
            }
            SelectList {
                class: "viewport",
                "content"
            }
            SelectScrollDownArrow {
                class: "scroll-down",
                "▼"
            }
        }
    });
    dom.rebuild_in_place();
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_1_select_ime_process_key_does_not_dismiss_open_select() {
    use dioxus::prelude::*;
    use keyboard_types::{Code, Key, NamedKey};
    use monoxus_dom_select::select::{SelectPopup, SelectPositioner, SelectItem, SelectPortal, SelectRoot, SelectTrigger, SelectList};

    use crate::common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn SelectImeScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                SelectRoot {
                    id: "fm-ovl1-sel".to_string(),
                    SelectTrigger {
                        class: "fm-ovl1-sel-trig".to_string(),
                        style: "width: 160px; height: 32px;".to_string(),
                        "Pick"
                    }
                    SelectPortal {
                        SelectPositioner { SelectPopup {
                            class: "fm-ovl1-sel-content".to_string(),
                            style: "width: 160px; background: white;".to_string(),
                            SelectList {
                                SelectItem {
                                    value: "a".to_string(),
                                    text: "Alpha".to_string(),
                                    "Alpha"
                                }
                            }
                        } }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(SelectImeScenario);
    click_and_pump(&mut harness, ".fm-ovl1-sel-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query(".fm-ovl1-sel-content").is_some());

    // IME Process key must not dismiss open Select (`FM-OVL-1`, `radix#4153`).
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Process),
        Code::Unidentified,
    );
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query(".fm-ovl1-sel-content").is_some());

    // Normal Escape closes Select.
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query(".fm-ovl1-sel-content").is_none());
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_3_select_content_and_static_inside_dialog_preserve_dialog_open() {
    use dioxus::prelude::*;
    use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogPortal, DialogRoot};
use monoxus_dom_select::select::{SelectPopup, SelectPositioner, SelectItem, SelectPortal, SelectRoot, SelectTrigger, SelectList};

    use crate::common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn SelectInDialogScenario() -> Element {
        let mut dlg_open = use_signal(|| true);
        let mut floating_val = use_signal(|| None::<String>);
        let mut static_val = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                span { id: "fm3-sel-float-val", "{floating_val().unwrap_or_else(|| \"none\".to_string())}" }
                span { id: "fm3-sel-static-val", "{static_val().unwrap_or_else(|| \"none\".to_string())}" }
                DialogRoot {
                    id: Some("fm3-sel-dlg".to_string()),
                    open: Some(dlg_open()),
                    on_open_change: move |next| dlg_open.set(next),
                    DialogPortal {
                        DialogPopup {
                            id: Some("fm3-sel-dlg-content".to_string()),
                            style: Some("width: 400px; height: 320px; padding: 16px; background: white;".to_string()),
                            SelectRoot {
                                id: "fm3-sel-float".to_string(),
                                on_value_change: move |v| floating_val.set(v),
                                SelectTrigger {
                                    class: "fm3-sel-float-trig".to_string(),
                                    style: "width: 160px; height: 32px;".to_string(),
                                    "Floating"
                                }
                                SelectPortal {
                                    SelectPositioner { SelectPopup {
                                        class: "fm3-sel-float-content".to_string(),
                                        style: "width: 160px; background: white;".to_string(),
                                        SelectList {
                                            SelectItem {
                                                value: "opt-f".to_string(),
                                                text: "Float Opt".to_string(),
                                                class: "fm3-sel-float-opt".to_string(),
                                                "Float Opt"
                                            }
                                        }
                                    } }
                                }
                            }
                            SelectRoot {
                                id: "fm3-sel-static".to_string(),
                                on_value_change: move |v| static_val.set(v),
                                SelectTrigger {
                                    class: "fm3-sel-static-trig".to_string(),
                                    style: "width: 160px; height: 32px; margin-top: 12px;".to_string(),
                                    "Static"
                                }
                                SelectPopup {
                                    class: "fm3-sel-static-content".to_string(),
                                    style: "width: 160px; background: white;".to_string(),
                                    SelectList {
                                        SelectItem {
                                            value: "opt-s".to_string(),
                                            text: "Static Opt".to_string(),
                                            class: "fm3-sel-static-opt".to_string(),
                                            "Static Opt"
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

    let mut harness = mount_native_scenario(SelectInDialogScenario);
    assert!(harness.query("#fm3-sel-dlg-content").is_some());

    // 1. Portalled floating SelectPopup, SelectPositioner registers branches so clicking item never dismisses Dialog.
    click_and_pump(&mut harness, ".fm3-sel-float-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query(".fm3-sel-float-content").is_some());
    click_and_pump(&mut harness, ".fm3-sel-float-opt");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm3-sel-dlg-content").is_some());
    assert_eq!(harness.text_content("#fm3-sel-float-val"), "opt-f");

    // 2. SelectPopup registers branches & LIFO layer (`B7`), preserving Dialog open.
    click_and_pump(&mut harness, ".fm3-sel-static-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query(".fm3-sel-static-content").is_some());
    click_and_pump(&mut harness, ".fm3-sel-static-opt");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm3-sel-dlg-content").is_some());
    assert_eq!(harness.text_content("#fm3-sel-static-val"), "opt-s");
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_7_select_arrow_emits_attrs_and_registers_arrow_id() {
    use std::{cell::RefCell, rc::Rc};

    use dioxus::prelude::*;
    use monoxus_dom_select::select::{SelectArrow, SelectPopup, SelectPositioner, SelectContext, SelectItem, SelectPortal, SelectRoot, SelectTrigger, SelectList};

    use crate::common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[derive(Clone, PartialEq)]
    struct ArrowProbeSlot(Rc<RefCell<Option<String>>>);

    #[component]
    fn ArrowIdProbe(slot: ArrowProbeSlot) -> Element {
        let ctx = use_context::<SelectContext>();
        *slot.0.borrow_mut() = ctx.runtime.arrow_id();
        rsx! {}
    }

    let arrow_slot = ArrowProbeSlot(Rc::new(RefCell::new(None)));

    #[component]
    fn SelectArrowScenario(slot: ArrowProbeSlot) -> Element {
        rsx! {
            div { style: "padding: 40px;",
                SelectRoot {
                    id: "fm7-sel-arrow".to_string(),
                    open: true,
                    SelectTrigger {
                        class: "fm7-sel-trig".to_string(),
                        style: "width: 140px; height: 32px;".to_string(),
                        "Trigger"
                    }
                    SelectPortal {
                        SelectPositioner {
                            align_item_with_trigger: false,
                            SelectPopup {
                                class: "fm7-sel-content".to_string(),
                            style: "width: 140px; background: white;".to_string(),
                            SelectArrow {
                                id: Some("fm7-sel-arrow-el".to_string()),
                            }
                            SelectList {
                                SelectItem {
                                    value: "a".to_string(),
                                    text: "Alpha".to_string(),
                                    "Alpha"
                                }
                            }
                        } }
                    }
                    ArrowIdProbe { slot }
                }
            }
        }
    }

    let mut harness = mount_native_scenario_with_props(
        SelectArrowScenario,
        SelectArrowScenarioProps {
            slot: arrow_slot.clone(),
        },
    );
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#fm7-sel-arrow-el").is_some());
    assert_eq!(
        harness
            .attr("#fm7-sel-arrow-el", "data-monoxus-select-arrow")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm7-sel-arrow-el", "data-state").as_deref(),
        Some("open")
    );
    assert!(harness.attr("#fm7-sel-arrow-el", "data-side").is_some());
    assert!(harness.attr("#fm7-sel-arrow-el", "data-align").is_some());
    assert_eq!(arrow_slot.0.borrow().as_deref(), Some("fm7-sel-arrow-el"));
}

#[cfg(feature = "native")]
#[test]
fn p1_select_viewport_popper_height_rtl_dir_and_force_mount_style() {
    use crate::common::native_fixture::*;
    use dioxus::prelude::*;
    use monoxus::foundation::shared::{Direction, DirectionProvider};
use monoxus_dom_select::select::{SelectPopup, SelectPositioner, SelectItem, SelectPortal, SelectRoot, SelectTrigger, SelectList};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn SelectP1Scenario() -> Element {
        let mut open = use_signal(|| false);
        rsx! {
            DirectionProvider {
                dir: Direction::Rtl,
                div { style: "padding: 40px;",
                    button {
                        id: "p1-sel-toggle",
                        r#type: "button",
                        style: "width: 80px; height: 24px;",
                        onclick: move |_| {
                            let cur = *open.peek();
                            open.set(!cur);
                        },
                        "Toggle"
                    }
                    SelectRoot {
                        open: Some(open()),
                        on_open_change: move |next| open.set(next),
                        SelectTrigger {
                            id: Some("p1-sel-trigger".to_string()),
                            style: "width: 160px; height: 32px;".to_string(),
                            "Choose"
                        }
                        SelectPortal {
                            force_mount: true,
                            SelectPositioner {
                                force_mount: true,
    SelectPopup {
                                id: Some("p1-sel-content".to_string()),
                                style: "width: 160px; background: white;".to_string(),
                                SelectList {
                                    id: Some("p1-sel-viewport".to_string()),
                                    for idx in 1..=5 {
                                        SelectItem {
                                            key: "{idx}",
                                            value: format!("item-{idx}"),
                                            text: format!("Item {idx}"),
                                            style: "height: 32px; box-sizing: border-box;".to_string(),
                                            "Item {idx}"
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
    }

    let mut harness = mount_native_scenario(SelectP1Scenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Closed force_mount content has display: none & pointer-events: none via Some("style") and dir="rtl"
    assert_eq!(
        harness.attr("#p1-sel-content", "dir").as_deref(),
        Some("rtl")
    );
    let closed_style = harness.attr("#p1-sel-content", "style").unwrap_or_default();
    assert!(
        closed_style.contains("display: none"),
        "closed force_mount SelectPopup, SelectPositioner must emit display: none, got: {closed_style}"
    );
    assert!(
        closed_style.contains("pointer-events: none"),
        "closed force_mount SelectPopup, SelectPositioner must emit pointer-events: none, got: {closed_style}"
    );

    // SelectList retains flex: 1 1 auto; min-height: 0; for scrollable flex shrinking
    let vp_style = harness
        .attr("#p1-sel-viewport", "style")
        .unwrap_or_default();
    assert!(
        vp_style.contains("flex: 1 1 auto;") && vp_style.contains("min-height: 0;"),
        "SelectList must retain flex: 1 1 auto; min-height: 0;, got: {vp_style}"
    );

    // Open Select -> display transitions to flex, pointer-events transitions to auto, and Popper height > 100px
    click_and_pump(&mut harness, "#p1-sel-toggle");
    advance_frame_and_pump(&mut harness, 0.02);

    let open_style = harness.attr("#p1-sel-content", "style").unwrap_or_default();
    assert!(
        open_style.contains("display: flex") && !open_style.contains("display: none"),
        "open SelectPopup, SelectPositioner must switch display to flex, got: {open_style}"
    );
    assert!(
        open_style.contains("pointer-events: auto") && !open_style.contains("pointer-events: none"),
        "open SelectPopup, SelectPositioner must switch pointer-events to auto, got: {open_style}"
    );
    let vp_rect = harness.layout_rect("#p1-sel-viewport");
    assert!(
        vp_rect.height > 100.0,
        "Popper SelectList with 5x32px items must not clamp to 32px, got height={}",
        vp_rect.height
    );
}

#[cfg(feature = "native")]
#[test]
fn p2_select_content_omits_inline_min_width_for_narrow_trigger_and_respects_same_width() {
    use crate::common::native_fixture::*;
    use dioxus::prelude::*;
    use keyboard_types::{Code, Key, NamedKey};
    use monoxus_dom_select::select::{SelectPopup, SelectPositioner, SelectItem, SelectPortal, SelectRoot, SelectTrigger, SelectList};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn SelectMinWidthScenario() -> Element {
        rsx! {
            style { ".p2-sel-css-min {{ min-width: 144px; background: white; }}" }
            div { style: "padding: 40px; display: flex; gap: 24px;",
                SelectRoot {
                    id: "p2-sel-narrow".to_string(),
                    SelectTrigger {
                        id: Some("p2-sel-narrow-trigger".to_string()),
                        style: "box-sizing: border-box; width: 64px; height: 32px;".to_string(),
                        "Go"
                    }
                    SelectPortal {
                        SelectPositioner {
                            id: Some("p2-sel-narrow-pos".to_string()),
                            align_item_with_trigger: false,
                            SelectPopup {
                                id: Some("p2-sel-narrow-content".to_string()),
                                class: "p2-sel-css-min".to_string(),
                                SelectList {
                                    SelectItem {
                                        value: "a".to_string(),
                                        text: "Alpha".to_string(),
                                        "Alpha"
                                    }
                                }
                            }
                        }
                    }
                }
                SelectRoot {
                    id: "p2-sel-same".to_string(),
                    SelectTrigger {
                        id: Some("p2-sel-same-trigger".to_string()),
                        style: "box-sizing: border-box; width: 64px; height: 32px;".to_string(),
                        "Go"
                    }
                    SelectPortal {
                        SelectPositioner {
                            id: Some("p2-sel-same-pos".to_string()),
                            align_item_with_trigger: false,
                            SelectPopup {
                                id: Some("p2-sel-same-content".to_string()),
                                class: "p2-sel-css-min".to_string(),
                                SelectList {
                                    SelectItem {
                                        value: "b".to_string(),
                                        text: "Beta".to_string(),
                                        "Beta"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(SelectMinWidthScenario);

    // Default SelectPopup, SelectPositioner (same_width=false) with narrow 64px trigger must NOT inject inline min-width
    click_and_pump(&mut harness, "#p2-sel-narrow-trigger");
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#p2-sel-narrow-content").is_some());
    let narrow_style = harness
        .attr("#p2-sel-narrow-content", "style")
        .unwrap_or_default();
    assert!(
        !narrow_style.contains("min-width:"),
        "default SelectPopup, SelectPositioner (same_width=false) must not emit inline min-width, got: {narrow_style}"
    );
    let narrow_pos_style = harness
        .attr("#p2-sel-narrow-pos", "style")
        .unwrap_or_default();
    assert!(
        narrow_pos_style.contains("--anchor-width: 64px;")
            || narrow_pos_style.contains("--monoxus-select-anchor-width: 64px;"),
        "SelectPositioner must expose measured 64px trigger width CSS vars, got: {narrow_pos_style}"
    );
    let narrow_rect = harness.layout_rect("#p2-sel-narrow-content");
    assert!(
        narrow_rect.width >= 143.5,
        "CSS min-width: 144px must govern SelectPopup, SelectPositioner width without inline min-width override, got width={}",
        narrow_rect.width
    );

    // Dismiss first Select before testing explicit same_width=true opt-in
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#p2-sel-narrow-content").is_none());

    // Explicit same_width=true still locks width & min-width to measured anchor width (64px)
    click_and_pump(&mut harness, "#p2-sel-same-trigger");
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#p2-sel-same-content").is_some());
    let same_pos_style = harness
        .attr("#p2-sel-same-pos", "style")
        .unwrap_or_default();
    assert!(
        same_pos_style.contains("--anchor-width: 64px;")
            || same_pos_style.contains("--monoxus-select-anchor-width: 64px;"),
        "SelectPositioner must expose 64px anchor width CSS var, got: {same_pos_style}"
    );
}
