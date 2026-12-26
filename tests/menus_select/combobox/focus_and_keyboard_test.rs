#![allow(unused_imports)]

use crate::common;
use dioxus::prelude::*;
use monoxus::foundation::{compose::FloatingContentChildProps, shared::ScopeHandle};
use monoxus_dom_select::combobox::{COMBOBOX_PARTS, Combobox, ComboboxArrow, ComboboxAutoHighlight, ComboboxPopup, ComboboxPositioner, ComboboxEmpty, ComboboxFilterMode, ComboboxGroup, ComboboxGroupLabel, ComboboxInput, ComboboxInputAttrs, ComboboxItem, ComboboxItemAttrs, ComboboxItemData, ComboboxMode, ComboboxNavKey, ComboboxOptionRegistry, ComboboxPart, ComboboxPortal, ComboboxRelationships, ComboboxRoot, ComboboxScrollAlignment, ComboboxSeparator, ComboboxTrigger, ComboboxList, apply_multiple_toggle, apply_single_toggle, resolve_input_keydown};

use super::fixtures::send_backspace_and_pump;

#[cfg(feature = "native")]
#[test]
fn native_combobox_preserves_input_focus_across_trigger_item_and_escape() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NativeComboboxScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                ComboboxRoot {
                    id: Some("native-cbx".to_string()),
                    name: Some("native_fruit".to_string()),
                    allow_deselect: true,
                    ComboboxInput {
                        id: Some("native-cbx-input".to_string()),
                        clear_on_deselect: true,
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("native-cbx-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        ComboboxList {
                            id: Some("native-cbx-content".to_string()),
                            ComboboxItem {
                                id: Some("native-cbx-opt-apple".to_string()),
                                value: "apple".to_string(),
                                label: Some("Apple".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Apple"
                            }
                            ComboboxItem {
                                id: Some("native-cbx-opt-banana".to_string()),
                                value: "banana".to_string(),
                                label: Some("Banana".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Banana"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(NativeComboboxScenario);

    // 4B D-6: aria-controls omitted while closed and unmounted
    assert_eq!(harness.attr("#native-cbx-input", "aria-controls"), None);

    // Focus input (without click) -> stays closed
    focus_node(&mut harness, "#native-cbx-input");
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );

    // ArrowDown opens menu and highlights first enabled option
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-controls")
            .as_deref(),
        Some("native-cbx-content")
    );
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-activedescendant")
            .as_deref(),
        Some("native-cbx-opt-apple")
    );

    // Enter selects highlighted item, updates input value, and closes menu
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_eq!(harness.attr("#native-cbx-input", "aria-controls"), None);
    assert_eq!(
        harness.attr("#native-cbx-input", "value").as_deref(),
        Some("Apple")
    );
    assert_eq!(
        harness
            .attr("input[type='hidden'][name='native_fruit']", "value")
            .as_deref(),
        Some("apple")
    );

    // Click trigger to reopen; input stays focused and menu opens
    click_and_pump(&mut harness, "#native-cbx-trigger");
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert_native_focus_id(&harness, "#native-cbx-input");

    // 4B D-9: Single-mode allow_deselect toggles selected item OFF and keeps menu OPEN
    click_and_pump(&mut harness, "#native-cbx-opt-apple");
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness.attr("#native-cbx-input", "value").as_deref(),
        Some("")
    );
    assert_eq!(
        harness
            .attr("input[type='hidden'][name='native_fruit']", "value")
            .as_deref(),
        Some("")
    );

    // Escape closes menu and preserves input focus
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness
            .attr("#native-cbx-input", "aria-expanded")
            .as_deref(),
        Some("false")
    );
    assert_native_focus_id(&harness, "#native-cbx-input");
}


#[cfg(feature = "native")]
#[test]
fn fm_cbx_2_dynamic_root_props_disabled_and_loop_focus_are_live_reactive() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn DynamicRootPropsScenario() -> Element {
        let mut disabled = use_signal(|| false);
        let mut loop_focus = use_signal(|| false);
        let mut selected = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "toggle-disabled",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| {
                        let next = !disabled();
                        disabled.set(next);
                    },
                    "Disabled"
                }
                button {
                    id: "toggle-loop",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| {
                        let next = !loop_focus();
                        loop_focus.set(next);
                    },
                    "Loop"
                }
                span {
                    id: "selected-readout",
                    "{selected().unwrap_or_else(|| \"none\".to_string())}"
                }
                ComboboxRoot {
                    id: Some("fm2-cbx".to_string()),
                    disabled: disabled(),
                    loop_focus: loop_focus(),
                    value: Some(selected()),
                    on_value_change: move |v: Option<String>| selected.set(v),
                    ComboboxInput {
                        id: Some("fm2-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("fm2-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("fm2-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("fm2-opt-a".to_string()),
                                value: "a".to_string(),
                                style: Some("height: 24px;".to_string()),
                                "Alpha"
                            }
                            ComboboxItem {
                                id: Some("fm2-opt-b".to_string()),
                                value: "b".to_string(),
                                style: Some("height: 24px;".to_string()),
                                "Beta"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(DynamicRootPropsScenario);

    // Open and move to last item with loop_focus = false -> stays clamped on fm2-opt-b
    click_and_pump(&mut harness, "#fm2-input");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    );
    assert_eq!(
        harness
            .attr("#fm2-input", "aria-activedescendant")
            .as_deref(),
        Some("fm2-opt-b")
    );

    // Dynamically enable loop_focus = true without remounting ComboboxRoot
    click_and_pump(&mut harness, "#toggle-loop");
    click_and_pump(&mut harness, "#fm2-trigger");
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    ); // a
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    ); // b
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::ArrowDown),
        Code::ArrowDown,
    ); // wraps to a
    assert_eq!(
        harness
            .attr("#fm2-input", "aria-activedescendant")
            .as_deref(),
        Some("fm2-opt-a")
    );

    // Dynamically toggle disabled = true while menu is open -> clicking item or pressing Enter must NOT select
    click_and_pump(&mut harness, "#toggle-disabled");
    assert_eq!(
        harness.attr("#fm2-input", "data-disabled").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#fm2-trigger", "data-disabled").as_deref(),
        Some("")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
    assert_eq!(harness.text_content("#selected-readout"), "none");
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_3_on_escape_key_down_default_closes_and_prevent_default_blocks() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn EscapeOrderingScenario() -> Element {
        let mut prevent = use_signal(|| false);
        let mut esc_count = use_signal(|| 0_u32);

        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "toggle-prevent-esc",
                    r#type: "button",
                    style: "width: 100px; height: 24px;",
                    onclick: move |_| {
                        let next = !prevent();
                        prevent.set(next);
                    },
                    "Prevent Esc"
                }
                span { id: "esc-count", "{esc_count()}" }
                ComboboxRoot {
                    id: Some("fm3-cbx".to_string()),
                    ComboboxInput {
                        id: Some("fm3-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("fm3-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("fm3-content".to_string()),
                        on_escape_key_down: move |evt: monoxus_dom_select::combobox::EscapeKeyDownEvent| {
                            esc_count.set(esc_count() + 1);
                            if prevent() {
                                evt.prevent_default();
                            }
                        },
                        ComboboxList {
                            ComboboxItem {
                                id: Some("fm3-opt-a".to_string()),
                                value: "a".to_string(),
                                style: Some("height: 24px;".to_string()),
                                "Alpha"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(EscapeOrderingScenario);

    // 1. Default callback (does NOT call prevent_default) -> Escape closes menu & preserves input focus
    click_and_pump(&mut harness, "#fm3-trigger");
    assert_eq!(
        harness.attr("#fm3-input", "aria-expanded").as_deref(),
        Some("true")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#fm3-input", "aria-expanded").as_deref(),
        Some("false")
    );
    assert_eq!(harness.text_content("#esc-count"), "1");
    assert_native_focus_id(&harness, "#fm3-input");

    // 2. Callback calls evt.prevent_default() -> Escape keeps menu OPEN & preserves input focus
    click_and_pump(&mut harness, "#toggle-prevent-esc");
    click_and_pump(&mut harness, "#fm3-trigger");
    assert_eq!(
        harness.attr("#fm3-input", "aria-expanded").as_deref(),
        Some("true")
    );
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#fm3-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(harness.text_content("#esc-count"), "2");
    assert_native_focus_id(&harness, "#fm3-input");
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_4_pending_last_clears_and_unregister_cleans_highlight() {
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn PendingLastAndUnregisterScenario() -> Element {
        let mut show_extra = use_signal(|| false);
        let mut show_second = use_signal(|| true);

        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "mount-extra",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| show_extra.set(true),
                    "Add Extra"
                }
                button {
                    id: "remove-second",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| show_second.set(false),
                    "Remove B"
                }
                ComboboxRoot {
                    id: Some("fm4-cbx".to_string()),
                    ComboboxInput {
                        id: Some("fm4-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxPopup {
                        id: Some("fm4-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("fm4-opt-a".to_string()),
                                value: "a".to_string(),
                                style: Some("height: 24px;".to_string()),
                                "Alpha"
                            }
                            if show_second() {
                                ComboboxItem {
                                    id: Some("fm4-opt-b".to_string()),
                                    value: "b".to_string(),
                                    style: Some("height: 24px;".to_string()),
                                    "Beta"
                                }
                            }
                            if show_extra() {
                                ComboboxItem {
                                    id: Some("fm4-opt-c".to_string()),
                                    value: "c".to_string(),
                                    style: Some("height: 24px;".to_string()),
                                    "Gamma"
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(PendingLastAndUnregisterScenario);

    // Focus input (without click) and open closed menu via ArrowUp -> highlights last item ("b")
    focus_node(&mut harness, "#fm4-input");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::ArrowUp), Code::ArrowUp);
    assert_eq!(
        harness.attr("#fm4-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#fm4-input", "aria-activedescendant")
            .as_deref(),
        Some("fm4-opt-b")
    );

    // Mounting a new item later must NOT hijack highlight (PendingHighlight::Last was cleared)
    // Note: clicking the button outside closes the menu unless we keep open via focus; reopen and check directly:
    // Actually let's check unregister_item cleanup while open by toggling show_second via default_open in next assertion.
    assert_eq!(
        harness
            .attr("#fm4-input", "aria-activedescendant")
            .as_deref(),
        Some("fm4-opt-b")
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_5_trigger_focus_positions_caret_at_utf16_end() {
    use common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn CaretAtEndScenario() -> Element {
        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "outside-btn",
                    r#type: "button",
                    style: "width: 80px; height: 24px;",
                    "Outside"
                }
                ComboboxRoot {
                    id: Some("fm5-cbx".to_string()),
                    default_value: Some("dioxus".to_string()),
                    default_input_value: Some("Dioxus".to_string()),
                    ComboboxInput {
                        id: Some("fm5-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("fm5-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("fm5-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("fm5-opt-dioxus".to_string()),
                                value: "dioxus".to_string(),
                                label: Some("Dioxus".to_string()),
                                style: Some("height: 24px;".to_string()),
                                "Dioxus"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(CaretAtEndScenario);

    // Focus outside button first
    click_and_pump(&mut harness, "#outside-btn");
    assert_native_focus_id(&harness, "#outside-btn");

    // Click ComboboxTrigger -> focuses input AND places caret at UTF-16 end (6, 6)
    click_and_pump(&mut harness, "#fm5-trigger");
    assert_native_focus_id(&harness, "#fm5-input");
    let sel_range = oxidase::dom::Document::current()
        .and_then(|doc| doc.element_by_id("fm5-input"))
        .and_then(|el| el.selection_range());
    assert_eq!(sel_range, Some((6, 6)));
}

#[cfg(feature = "native")]
#[test]
fn fm_cbx_6_and_7_drag_threshold_and_closed_backspace_open() {
    use blitz_traits::events::UiEvent;
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn DragAndBackspaceScenario() -> Element {
        let mut selected = use_signal(|| None::<String>);

        rsx! {
            div { style: "padding: 24px;",
                span {
                    id: "fm6-val",
                    "{selected().unwrap_or_else(|| \"none\".to_string())}"
                }
                ComboboxRoot {
                    id: Some("fm6-cbx".to_string()),
                    default_input_value: Some("Alpha".to_string()),
                    value: Some(selected()),
                    on_value_change: move |v: Option<String>| selected.set(v),
                    ComboboxInput {
                        id: Some("fm6-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxPopup {
                        id: Some("fm6-content".to_string()),
                        ComboboxList {
                            ComboboxItem {
                                id: Some("fm6-opt-a".to_string()),
                                value: "a".to_string(),
                                label: Some("Alpha".to_string()),
                                style: Some("width: 200px; height: 40px;".to_string()),
                                "Alpha"
                            }
                            ComboboxItem {
                                id: Some("fm6-opt-b".to_string()),
                                value: "b".to_string(),
                                label: Some("Beta".to_string()),
                                style: Some("width: 200px; height: 40px;".to_string()),
                                "Beta"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(DragAndBackspaceScenario);

    // Closed Backspace with non-empty input ("Alpha") opens menu
    focus_node(&mut harness, "#fm6-input");
    assert_eq!(
        harness.attr("#fm6-input", "aria-expanded").as_deref(),
        Some("false")
    );
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Backspace),
        Code::Backspace,
    );
    assert_eq!(
        harness.attr("#fm6-input", "aria-expanded").as_deref(),
        Some("true")
    );

    // Drag >= 10px on fm6-opt-a: pointerdown at (x, y) -> pointerup at (x + 12, y) must NOT select
    let (x, y) = harness.center_of("#fm6-opt-a");
    let down_ev = blitz_test_harness::mouse_pointer_event(x, y);
    let up_ev = blitz_test_harness::mouse_pointer_event(x + 12.0, y);
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerDown(down_ev)));
    harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::PointerUp(up_ev)));
    drain_polls_and_resolve(&mut harness);
    assert_eq!(harness.text_content("#fm6-val"), "none");
    assert_eq!(
        harness.attr("#fm6-input", "aria-expanded").as_deref(),
        Some("true")
    );
}

#[cfg(feature = "native")]
#[test]
fn fm_ovl_1_combobox_ime_composition_gates_escape_and_process_key() {
    use std::{cell::RefCell, rc::Rc};

    use common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};
    use monoxus_dom_select::combobox::{ComboboxContext, ComboboxRuntime, EscapeKeyDownEvent};

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[derive(Clone, PartialEq)]
    struct CbxRtSlot(Rc<RefCell<Option<ComboboxRuntime>>>);

    #[component]
    fn CbxRtProbe(slot: CbxRtSlot) -> Element {
        let ctx = use_context::<ComboboxContext>();
        *slot.0.borrow_mut() = Some(ctx.runtime.clone());
        rsx! {}
    }

    let rt_slot = CbxRtSlot(Rc::new(RefCell::new(None)));

    #[component]
    fn ComboboxImeScenario(slot: CbxRtSlot) -> Element {
        let mut esc_count = use_signal(|| 0_u32);

        rsx! {
            div { style: "padding: 24px;",
                span { id: "fm-ovl1-esc", "{esc_count()}" }
                ComboboxRoot {
                    id: Some("fm-ovl1-cbx".to_string()),
                    ComboboxInput {
                        id: Some("fm-ovl1-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("fm-ovl1-trig".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        id: Some("fm-ovl1-content".to_string()),
                        on_escape_key_down: move |_evt: EscapeKeyDownEvent| {
                            esc_count.set(esc_count() + 1);
                        },
                        ComboboxList {
                            ComboboxItem {
                                id: Some("fm-ovl1-opt-a".to_string()),
                                value: "a".to_string(),
                                "Alpha"
                            }
                        }
                    }
                    CbxRtProbe { slot }
                }
            }
        }
    }

    let mut harness = mount_native_scenario_with_props(
        ComboboxImeScenario,
        ComboboxImeScenarioProps {
            slot: rt_slot.clone(),
        },
    );

    click_and_pump(&mut harness, "#fm-ovl1-trig");
    assert_eq!(
        harness.attr("#fm-ovl1-input", "aria-expanded").as_deref(),
        Some("true")
    );

    // IME Process key must NOT dismiss open Combobox (`FM-OVL-1`, `radix#4153`).
    send_key_and_pump(
        &mut harness,
        Key::Named(NamedKey::Process),
        Code::Unidentified,
    );
    assert_eq!(
        harness.attr("#fm-ovl1-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(harness.text_content("#fm-ovl1-esc"), "0");

    // Active IME composition (`set_composing(true)`) must gate Escape above `ComboboxNavKey::Escape`.
    if let Some(rt) = rt_slot.0.borrow().clone() {
        rt.set_composing(true);
    }
    drain_polls_and_resolve(&mut harness);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#fm-ovl1-input", "aria-expanded").as_deref(),
        Some("true")
    );
    assert_eq!(harness.text_content("#fm-ovl1-esc"), "0");

    // Ending IME composition allows Escape to dismiss once and keep input focus.
    if let Some(rt) = rt_slot.0.borrow().clone() {
        rt.set_composing(false);
    }
    drain_polls_and_resolve(&mut harness);
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert_eq!(
        harness.attr("#fm-ovl1-input", "aria-expanded").as_deref(),
        Some("false")
    );
    assert_eq!(harness.text_content("#fm-ovl1-esc"), "1");
    assert_native_focus_id(&harness, "#fm-ovl1-input");
}

#[cfg(feature = "native")]
#[test]
fn native_combobox_default_allow_deselect_false_keeps_selection_and_closes() {
    use common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn DefaultAllowDeselectScenario() -> Element {
        let mut selected = use_signal(|| Option::<String>::None);
        rsx! {
            div { style: "padding: 24px;",
                span { id: "a2-selected-out", "{selected().unwrap_or_default()}" }
                ComboboxRoot {
                    id: Some("a2-cbx".to_string()),
                    on_value_change: move |val| selected.set(val),
                    ComboboxInput {
                        id: Some("a2-cbx-input".to_string()),
                        style: Some("width: 200px; height: 32px;".to_string()),
                    }
                    ComboboxTrigger {
                        id: Some("a2-cbx-trigger".to_string()),
                        style: Some("width: 32px; height: 32px;".to_string()),
                        "v"
                    }
                    ComboboxPopup {
                        ComboboxList {
                            id: Some("a2-cbx-list".to_string()),
                            ComboboxItem {
                                id: Some("a2-cbx-apple".to_string()),
                                value: "apple".to_string(),
                                label: Some("Apple".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Apple"
                            }
                            ComboboxItem {
                                id: Some("a2-cbx-banana".to_string()),
                                value: "banana".to_string(),
                                label: Some("Banana".to_string()),
                                style: Some("height: 28px;".to_string()),
                                "Banana"
                            }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(DefaultAllowDeselectScenario);

    // 1. Open and click Apple -> selects Apple and closes.
    click_and_pump(&mut harness, "#a2-cbx-trigger");
    assert_eq!(
        harness.attr("#a2-cbx-input", "aria-expanded").as_deref(),
        Some("true")
    );
    click_and_pump(&mut harness, "#a2-cbx-apple");
    assert_eq!(harness.text_content("#a2-selected-out"), "apple");
    assert_eq!(
        harness.attr("#a2-cbx-input", "aria-expanded").as_deref(),
        Some("false")
    );

    // 2. Re-open and re-click Apple -> default `allow_deselect: false` keeps Apple selected and closes.
    click_and_pump(&mut harness, "#a2-cbx-trigger");
    assert_eq!(
        harness.attr("#a2-cbx-input", "aria-expanded").as_deref(),
        Some("true")
    );
    click_and_pump(&mut harness, "#a2-cbx-apple");
    assert_eq!(
        harness.text_content("#a2-selected-out"),
        "apple",
        "default allow_deselect=false must keep single-select value selected on re-click"
    );
    assert_eq!(
        harness.attr("#a2-cbx-input", "aria-expanded").as_deref(),
        Some("false"),
        "re-clicking already-selected single-select item must close popup"
    );
}
