#![allow(unused_imports)]

use crate::common;
use dioxus::prelude::*;
use monoxus::foundation::{compose::FloatingContentChildProps, shared::ScopeHandle};
use monoxus_dom_select::combobox::{COMBOBOX_PARTS, Combobox, ComboboxArrow, ComboboxAutoHighlight, ComboboxPopup, ComboboxPositioner, ComboboxEmpty, ComboboxFilterMode, ComboboxGroup, ComboboxGroupLabel, ComboboxInput, ComboboxInputAttrs, ComboboxItem, ComboboxItemAttrs, ComboboxItemData, ComboboxMode, ComboboxNavKey, ComboboxOptionRegistry, ComboboxPart, ComboboxPortal, ComboboxRelationships, ComboboxRoot, ComboboxScrollAlignment, ComboboxSeparator, ComboboxTrigger, ComboboxList, apply_multiple_toggle, apply_single_toggle, resolve_input_keydown};

use super::fixtures::send_backspace_and_pump;

#[cfg(feature = "native")]
#[test]
fn fm_ovl_3_combobox_content_inside_dialog_preserves_dialog_open() {
    use common::native_fixture::*;
    use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogPortal, DialogRoot};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn ComboboxInDialogScenario() -> Element {
        let mut dlg_open = use_signal(|| true);
        let mut selected = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                span { id: "fm3-cbx-val", "{selected().unwrap_or_else(|| \"none\".to_string())}" }
                DialogRoot {
                    id: Some("fm3-cbx-dlg".to_string()),
                    open: Some(dlg_open()),
                    on_open_change: move |next| dlg_open.set(next),
                    DialogPortal {
                        DialogPopup {
                            id: Some("fm3-cbx-dlg-content".to_string()),
                            style: Some("width: 400px; height: 280px; padding: 16px; background: white;".to_string()),
                            ComboboxRoot {
                                id: Some("fm3-cbx-in-dlg".to_string()),
                                value: Some(selected()),
                                on_value_change: move |v| selected.set(v),
                                ComboboxInput {
                                    id: Some("fm3-cbx-input".to_string()),
                                    style: Some("width: 180px; height: 32px;".to_string()),
                                }
                                ComboboxTrigger {
                                    id: Some("fm3-cbx-trig".to_string()),
                                    style: Some("width: 32px; height: 32px;".to_string()),
                                    "v"
                                }
                                ComboboxPortal {
                                    ComboboxPositioner {
                            id: Some("p1-popup-positioner".to_string()),
                            ComboboxPopup {
                                        id: Some("fm3-cbx-content".to_string()),
                                        style: Some("width: 180px; background: white;".to_string()),
                                        ComboboxList {
                                            ComboboxItem {
                                                id: Some("fm3-cbx-opt-a".to_string()),
                                                value: "alpha".to_string(),
                                                style: Some("height: 28px;".to_string()),
                                                "Alpha"
                                            }
                                        }
                                    } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ComboboxInDialogScenario);
    assert!(harness.query("#fm3-cbx-dlg-content").is_some());

    click_and_pump(&mut harness, "#fm3-cbx-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm3-cbx-content").is_some());

    click_and_pump(&mut harness, "#fm3-cbx-opt-a");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#fm3-cbx-dlg-content").is_some());
    assert_eq!(harness.text_content("#fm3-cbx-val"), "alpha");
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_6_combobox_presence_retains_dom_during_exit_and_defers_complete() {
    use std::{cell::RefCell, rc::Rc};

    use common::native_fixture::*;
    use monoxus_dom_select::combobox::{ComboboxContext, ComboboxRuntime};
    use monoxus::foundation::overlay::PresenceState;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[derive(Clone, PartialEq)]
    struct CbxExitSlot(Rc<RefCell<Option<ComboboxRuntime>>>);

    #[component]
    fn CbxExitProbe(slot: CbxExitSlot) -> Element {
        let ctx = use_context::<ComboboxContext>();
        *slot.0.borrow_mut() = Some(ctx.runtime.clone());
        rsx! {}
    }

    let rt_slot = CbxExitSlot(Rc::new(RefCell::new(None)));

    #[component]
    fn ComboboxPresenceExitScenario(slot: CbxExitSlot) -> Element {
        let mut open_events = use_signal(Vec::<bool>::new);
        let mut complete_events = use_signal(Vec::<bool>::new);

        let open_log = format!("{:?}", open_events.read());
        let complete_log = format!("{:?}", complete_events.read());

        rsx! {
            div { style: "padding: 24px;",
                span { id: "fm6p-open-log", "{open_log}" }
                span { id: "fm6p-complete-log", "{complete_log}" }
                ComboboxRoot {
                    id: Some("fm6p-cbx".to_string()),
                    default_open: true,
                    on_open_change: move |open| open_events.write().push(open),
                    on_open_change_complete: move |open| complete_events.write().push(open),
                    ComboboxInput {
                        id: Some("fm6p-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxPopup {
                        id: Some("fm6p-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("fm6p-opt-a".to_string()),
                                value: "a".to_string(),
                                "Alpha"
                            }
                        }
                    }
                    CbxExitProbe { slot }
                }
            }
        }
    }

    let mut harness = mount_native_scenario_with_props(
        ComboboxPresenceExitScenario,
        ComboboxPresenceExitScenarioProps {
            slot: rt_slot.clone(),
        },
    );

    assert!(harness.query("#fm6p-content").is_some());
    assert_eq!(
        harness.attr("#fm6p-content", "data-state").as_deref(),
        Some("open")
    );

    // Focus input, then close menu synchronously via runtime:
    // DOM stays retained in `PresenceState::Suspended` with `data-state="closed"` & `pointer-events: none`
    // while `on_open_change(false)` fires immediately and `on_open_change_complete(false)` defers (`B10`, `FM-OVL-6`).
    click_and_pump(&mut harness, "#fm6p-input");
    let rt = rt_slot.0.borrow().clone().expect("combobox runtime");
    rt.close_menu();
    assert!(!rt.is_open());
    assert_eq!(rt.presence_state(), PresenceState::Suspended);
    assert!(rt.should_render_content());
    assert_native_focus_id(&harness, "#fm6p-input");

    // Re-render while still Suspended (without advancing fallback animation completion).
    {
        use blitz_dom::Document as _;
        harness.doc.poll(None);
        let t = harness.time();
        let mut doc = harness.doc.inner_mut();
        let ts = (doc.time_origin() + std::time::Duration::from_secs_f64(t.max(0.0)))
            .max(doc.frame_time());
        doc.resolve_frame(ts);
    }
    assert!(harness.query("#fm6p-content").is_some());
    assert_eq!(
        harness.attr("#fm6p-content", "data-state").as_deref(),
        Some("closed")
    );
    let closed_style = harness.attr("#fm6p-content", "style").unwrap_or_default();
    assert!(
        closed_style.contains("pointer-events: none;"),
        "expected pointer-events: none during Suspended exit, got {closed_style}"
    );
    assert_eq!(harness.text_content("#fm6p-open-log"), "[false]");
    assert_eq!(harness.text_content("#fm6p-complete-log"), "[]");

    // Completing exit unmounts DOM and fires `on_open_change_complete(false)`.
    assert!(rt.finish_active_exit());
    drain_polls_and_resolve(&mut harness);
    assert_eq!(rt.presence_state(), PresenceState::Unmounted);
    assert!(harness.query("#fm6p-content").is_none());
    assert_eq!(harness.text_content("#fm6p-complete-log"), "[false]");
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_7_combobox_arrow_emits_attrs_and_registers_arrow_id() {
    use std::{cell::RefCell, rc::Rc};

    use common::native_fixture::*;
    use monoxus_dom_select::combobox::ComboboxContext;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[derive(Clone, PartialEq)]
    struct ArrowIdSlot(Rc<RefCell<Option<String>>>);

    #[component]
    fn CbxArrowProbe(slot: ArrowIdSlot) -> Element {
        let ctx = use_context::<ComboboxContext>();
        *slot.0.borrow_mut() = ctx.runtime.arrow_id();
        rsx! {}
    }

    let arrow_slot = ArrowIdSlot(Rc::new(RefCell::new(None)));

    #[component]
    fn ComboboxArrowScenario(slot: ArrowIdSlot) -> Element {
        rsx! {
            div { style: "padding: 40px;",
                ComboboxRoot {
                    id: Some("fm7-cbx".to_string()),
                    default_open: true,
                    ComboboxInput {
                        id: Some("fm7-cbx-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxPortal {
                        ComboboxPositioner {
                            id: Some("p1-popup-positioner".to_string()),
                            ComboboxPopup {
                            id: Some("fm7-cbx-content".to_string()),
                            style: Some("width: 180px; background: white;".to_string()),
                            ComboboxArrow {
                                id: Some("fm7-cbx-arrow-el".to_string()),
                            }
                            ComboboxList {
                                ComboboxItem {
                                    value: "a".to_string(),
                                    "Alpha"
                                }
                            }
                        } }
                    }
                    CbxArrowProbe { slot }
                }
            }
        }
    }

    let mut harness = mount_native_scenario_with_props(
        ComboboxArrowScenario,
        ComboboxArrowScenarioProps {
            slot: arrow_slot.clone(),
        },
    );
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#fm7-cbx-arrow-el").is_some());
    assert_eq!(
        harness
            .attr("#fm7-cbx-arrow-el", "data-combobox-arrow")
            .as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm7-cbx-arrow-el", "data-state").as_deref(),
        Some("open")
    );
    assert!(harness.attr("#fm7-cbx-arrow-el", "data-side").is_some());
    assert!(harness.attr("#fm7-cbx-arrow-el", "data-align").is_some());
    assert_eq!(arrow_slot.0.borrow().as_deref(), Some("fm7-cbx-arrow-el"));
}

#[cfg(feature = "native")]
#[test]
fn fm_w1_guard_combobox_trigger_ime_and_custom_id_single_lifo_entry() {
    use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
    use monoxus::foundation::overlay::{active_overlay_layers_snapshot, unregister_active_overlay_layer};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for layer in active_overlay_layers_snapshot() {
        unregister_active_overlay_layer(&layer);
    }

    #[component]
    fn ComboboxImeAndLifoScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("w1-cbx-lifo".to_string()),
                    ComboboxInput {
                        id: Some("w1-cbx-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("w1-cbx-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPortal {
                        ComboboxPositioner {
                            id: Some("p1-popup-positioner".to_string()),
                            ComboboxPopup {
                            id: Some("w1-custom-cbx-lifo-content".to_string()),
                            style: Some("width: 180px; background: white;".to_string()),
                            ComboboxList {
                                ComboboxItem {
                                    id: Some("w1-cbx-opt-a".to_string()),
                                    value: "a".to_string(),
                                    "Alpha"
                                }
                            }
                        } }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(ComboboxImeAndLifoScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // M-1: IME composing Enter and Space on ComboboxTrigger must NOT open combobox
    focus_node(&mut harness, "#w1-cbx-trig");
    for (key, code) in [
        (Key::Named(NamedKey::Enter), Code::Enter),
        (Key::Character(" ".to_string()), Code::Space),
    ] {
        let down = BlitzKeyEvent {
            key: key.clone(),
            code,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: true,
            state: KeyState::Pressed,
            text: None,
        };
        let up = BlitzKeyEvent {
            key,
            code,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: true,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyDown(down)));
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up)));
        drain_polls_and_resolve(&mut harness);
        advance_frame_and_pump(&mut harness, 0.02);
        assert_eq!(
            harness.attr("#w1-cbx-trig", "aria-expanded").as_deref(),
            Some("false"),
            "M-1: IME composing key on ComboboxTrigger must NOT open combobox"
        );
    }

    // M-6: Opening with custom ComboboxPopup, ComboboxPositioner id must produce exactly 1 LIFO entry (no default id leak)
    click_and_pump(&mut harness, "#w1-cbx-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w1-custom-cbx-lifo-content").is_some());
    let layers = active_overlay_layers_snapshot();
    assert_eq!(
        layers,
        vec!["w1-custom-cbx-lifo-content".to_string()],
        "M-6: ACTIVE_OVERLAY_LAYERS must contain exactly 1 entry for custom ComboboxPopup, ComboboxPositioner id, got: {layers:?}"
    );

    // Closing removes the custom LIFO entry cleanly
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(
        active_overlay_layers_snapshot().is_empty(),
        "M-6: closing Combobox must leave ACTIVE_OVERLAY_LAYERS empty, got: {:?}",
        active_overlay_layers_snapshot()
    );
}


#[cfg(feature = "native")]
#[test]
fn p1_combobox_input_click_opens_repeat_stays_open_and_opt_out_stays_closed() {
    use common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn InputClickOpenScenario() -> Element {
        rsx! {
            div { style: "padding: 16px; display: flex; flex-direction: column; gap: 16px;",
                ComboboxRoot {
                    id: Some("p1-click-default".to_string()),
                    ComboboxInput {
                        id: Some("p1-click-default-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxPopup {
                        id: Some("p1-click-default-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("p1-click-opt-a".to_string()),
                                value: "a".to_string(),
                                "Alpha"
                            }
                        }
                    }
                }
                ComboboxRoot {
                    id: Some("p1-click-disabled".to_string()),
                    open_on_input_click: false,
                    ComboboxInput {
                        id: Some("p1-click-disabled-input".to_string()),
                        style: Some("width: 180px; height: 32px;".to_string()),
                    }
                    ComboboxPopup {
                        id: Some("p1-click-disabled-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("p1-click-dis-opt-a".to_string()),
                                value: "a".to_string(),
                                "Alpha"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(InputClickOpenScenario);

    // Focus alone (Tab/programmatic) must keep default combobox closed
    focus_node(&mut harness, "#p1-click-default-input");
    assert_eq!(
        harness
            .attr("#p1-click-default-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );

    // First click on ComboboxInput opens when closed (open_on_input_click: true default)
    click_and_pump(&mut harness, "#p1-click-default-input");
    assert_eq!(
        harness
            .attr("#p1-click-default-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert!(harness.query("#p1-click-default-content").is_some());

    // Repeat click on ComboboxInput keeps popup open (never toggles closed)
    click_and_pump(&mut harness, "#p1-click-default-input");
    assert_eq!(
        harness
            .attr("#p1-click-default-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert!(harness.query("#p1-click-default-content").is_some());

    // Explicit open_on_input_click: false keeps popup closed on click
    click_and_pump(&mut harness, "#p1-click-disabled-input");
    assert_eq!(
        harness
            .attr("#p1-click-disabled-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert!(harness.query("#p1-click-disabled-content").is_none());
}

#[cfg(feature = "native")]
#[test]
fn p1_combobox_popup_anchor_fallback_no_inline_min_width_and_rtl_dir() {
    use common::native_fixture::*;
    use monoxus::foundation::shared::{Direction, DirectionProvider};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn PopupAndRtlScenario() -> Element {
        rsx! {
            DirectionProvider {
                dir: Direction::Rtl,
                div { style: "padding: 40px;",
                    ComboboxRoot {
                        id: Some("p1-popup-cbx".to_string()),
                        ComboboxTrigger {
                            id: Some("p1-popup-trigger".to_string()),
                            style: Some("box-sizing: border-box; width: 140px; height: 32px;".to_string()),
                            "Select"
                        }
                        ComboboxPositioner {
                            id: Some("p1-popup-positioner".to_string()),
                            ComboboxPopup {
                            id: Some("p1-popup-content".to_string()),
                            style: Some("width: 220px; background: white;".to_string()),
                            ComboboxInput {
                                id: Some("p1-popup-inner-input".to_string()),
                                style: Some("width: 180px; height: 28px;".to_string()),
                            }
                            ComboboxList {
                                ComboboxItem {
                                    id: Some("p1-popup-opt-a".to_string()),
                                    value: "a".to_string(),
                                    "Alpha"
                                }
                            }
                        } }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(PopupAndRtlScenario);
    click_and_pump(&mut harness, "#p1-popup-trigger");
    advance_frame_and_pump(&mut harness, 0.02);

    assert!(harness.query("#p1-popup-content").is_some());
    assert_eq!(
        harness.attr("#p1-popup-content", "dir").as_deref(),
        Some("rtl"),
        "ComboboxPopup, ComboboxPositioner must inherit dir='rtl' from DirectionProvider"
    );

    let content_style = harness
        .attr("#p1-popup-content", "style")
        .unwrap_or_default();
    assert!(
        !content_style.contains("min-width:"),
        "same_width=false must not emit inline min-width on ComboboxPopup, ComboboxPositioner, got: {content_style}"
    );
    let pos_style = harness
        .attr("#p1-popup-positioner", "style")
        .unwrap_or_default();
    assert!(
        pos_style.contains("--anchor-width: 140px;")
            || pos_style.contains("--monoxus-combobox-anchor-width: 140px;"),
        "combobox-popup positioner must anchor to trigger_id (140px), not inner input (180px); got: {pos_style}"
    );
}
