
use crate::common::native_fixture::*;
use dioxus::prelude::*;
use monoxus::foundation::overlay::{
    PresenceState, TransitionStatus, use_presence_with_keep_mounted,
};

#[allow(unused_imports)]
use super::fixtures::*;

#[test]
fn fm_s1_1_presence_transition_status_and_keep_mounted() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn scenario() -> Element {
        let mut open = use_signal(|| true);
        let mut completed = use_signal(Vec::<bool>::new);
        let presence = use_presence_with_keep_mounted(
            open(),
            "keep-mounted-panel",
            true,
            true,
            Some(EventHandler::new(move |val| {
                completed.write().push(val);
            })),
        );

        let status_label = match presence.transition_status() {
            TransitionStatus::None => "none",
            TransitionStatus::Starting => "starting",
            TransitionStatus::Idle => "idle",
            TransitionStatus::Ending => "ending",
        };
        let state_label = match presence.state() {
            PresenceState::Unmounted => "unmounted",
            PresenceState::Mounted => "mounted",
            PresenceState::Suspended => "suspended",
        };

        rsx! {
            style {
                "@keyframes km-exit {{ from {{ opacity: 1; }} to {{ opacity: 0; }} }}
                 .km-exiting {{ animation: km-exit 0.2s linear forwards; }}"
            }
            button {
                id: "km-toggle",
                style: "width: 100px; height: 30px;",
                onclick: move |_| open.toggle(),
                "Toggle"
            }
            if presence.should_render() {
                div {
                    id: "keep-mounted-panel",
                    class: if presence.state() == PresenceState::Suspended { "km-exiting" } else { "" },
                    hidden: presence.is_hidden(),
                    "data-starting-style": presence.data_starting_style(),
                    "data-ending-style": presence.data_ending_style(),
                    "data-transition": status_label,
                    "data-presence": state_label,
                    "data-completed-count": "{completed.read().len()}",
                    "Panel"
                }
            }
        }
    }

    let mut harness = mount_native_scenario(scenario);
    assert!(
        harness.query("#keep-mounted-panel").is_some(),
        "initial panel mounted"
    );
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-transition")
            .as_deref(),
        Some("idle")
    );
    assert_eq!(
        harness.attr("#keep-mounted-panel", "data-ending-style"),
        None
    );
    assert_eq!(harness.attr("#keep-mounted-panel", "hidden"), None);

    // Close -> enters Suspended / Ending with data-ending-style=""
    click_and_pump(&mut harness, "#km-toggle");
    assert!(
        harness.query("#keep-mounted-panel").is_some(),
        "panel remains mounted while exiting"
    );
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-presence")
            .as_deref(),
        Some("suspended")
    );
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-transition")
            .as_deref(),
        Some("ending")
    );
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-ending-style")
            .as_deref(),
        Some("")
    );

    // Finish exit animation -> controller Unmounted, but keep_mounted keeps DOM node hidden!
    advance_frame_and_pump(&mut harness, 0.25);

    assert!(
        harness.query("#keep-mounted-panel").is_some(),
        "keep_mounted must keep node in DOM after exit"
    );
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-presence")
            .as_deref(),
        Some("unmounted")
    );
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-transition")
            .as_deref(),
        Some("none")
    );
    assert_eq!(
        harness.attr("#keep-mounted-panel", "data-ending-style"),
        None
    );
    assert!(
        harness.attr("#keep-mounted-panel", "hidden").is_some(),
        "keep_mounted closed node must carry hidden attribute"
    );
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-completed-count")
            .as_deref(),
        Some("1")
    );

    // Reopen without advancing rAF yet -> enters Starting (data-starting-style="") and clears hidden
    let (tx, ty) = harness.center_of("#km-toggle");
    let click_evt = blitz_test_harness::mouse_pointer_event(tx, ty);
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerDown(click_evt.clone()),
    ));
    harness.dispatch(blitz_traits::events::UiEvent::untimed(
        blitz_traits::events::UiEventData::PointerUp(click_evt),
    ));
    drain_polls_and_resolve(&mut harness);

    assert_eq!(harness.attr("#keep-mounted-panel", "hidden"), None);
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-transition")
            .as_deref(),
        Some("starting")
    );
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-starting-style")
            .as_deref(),
        Some("")
    );

    // Single-rAF enter on native (enter_frame_count() == 1) advances Starting -> Idle on 1st rAF
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness
            .attr("#keep-mounted-panel", "data-transition")
            .as_deref(),
        Some("idle")
    );
    assert_eq!(
        harness.attr("#keep-mounted-panel", "data-starting-style"),
        None
    );
}


#[test]
fn fm_s1_3_three_layer_tooltip_dialog_button_composition() {
    use monoxus_dom_forms::button::Button;
    use monoxus_dom_overlays_core::dialog::{DialogPopup, DialogRoot, DialogTrigger};
    use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipProvider, TooltipRoot, TooltipTrigger};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn scenario() -> Element {
        let mut open_clicks = use_signal(|| 0usize);
        let mut veto_clicks = use_signal(|| 0usize);

        rsx! {
            TooltipProvider {
                // Variant 1: 3-layer composition opens Dialog and runs user click handler
                DialogRoot {
                    TooltipRoot {
                        TooltipTrigger {
                            id: "tri-btn",
                            class: "tt-cls",
                            style: "--tt: 1;",
                            "data-tt-layer": "yes",
                            child: move |tp: Vec<Attribute>| rsx! {
                                DialogTrigger {
                                    id: "tri-btn",
                                    class: "dlg-cls",
                                    style: "--dlg: 2;",
                                    "data-dlg-layer": "yes",
                                    attributes: tp,
                                    child: move |dp: Vec<Attribute>| rsx! {
                                        Button {
                                            id: "tri-btn",
                                            class: "usr-cls",
                                            style: "padding: 4px;",
                                            attributes: dp,
                                            on_click: move |_evt: MouseEvent| {
                                                open_clicks += 1;
                                            },
                                            "Open"
                                        }
                                    },
                                }
                            },
                        }
                        TooltipPositioner { TooltipPopup { id: "tri-tt-content", "Tooltip Hint" } }
                    }
                    DialogPopup { id: "tri-dialog-content", "Dialog Body" }
                }
                div { id: "tri-open-clicks", "data-count": "{open_clicks}" }

                // Variant 2: user prevent_default() suppresses Dialog opening while still running user handler
                DialogRoot {
                    TooltipRoot {
                        TooltipTrigger {
                            id: "tri-btn-veto",
                            class: "tt-veto-cls",
                            child: move |tp: Vec<Attribute>| rsx! {
                                DialogTrigger {
                                    id: "tri-btn-veto",
                                    attributes: tp,
                                    on_click: move |evt: MouseEvent| {
                                        veto_clicks += 1;
                                        evt.prevent_default();
                                    },
                                    child: move |dp: Vec<Attribute>| rsx! {
                                        Button {
                                            id: "tri-btn-veto",
                                            class: "usr-veto-cls",
                                            style: "padding: 4px;",
                                            attributes: dp,
                                            "Blocked Open"
                                        }
                                    },
                                }
                            },
                        }
                        TooltipPositioner { TooltipPopup { id: "tri-tt-veto-content", "Blocked Hint" } }
                    }
                    DialogPopup { id: "tri-dialog-veto-content", "Should Not Open" }
                }
                div { id: "tri-veto-clicks", "data-count": "{veto_clicks}" }
            }
        }
    }

    let mut harness = mount_native_scenario(scenario);

    // 1. Single <button id="tri-btn"> with zero nested <button> descendants.
    let btn_nid = harness.node("#tri-btn");
    let btn_tag = harness
        .base()
        .get_node(btn_nid)
        .and_then(|n| n.element_data())
        .map(|el| el.name.local.to_string());
    assert_eq!(btn_tag.as_deref(), Some("button"));
    assert_eq!(
        harness.query_all("#tri-btn button").len(),
        0,
        "3-layer composition must not emit nested <button> elements"
    );

    // 2. Class, style, and data/ARIA attrs from all 3 layers are merged.
    let cls = harness.attr("#tri-btn", "class").unwrap_or_default();
    assert!(
        cls.contains("tt-cls"),
        "missing TooltipTrigger class: {cls}"
    );
    assert!(
        cls.contains("dlg-cls"),
        "missing DialogTrigger class: {cls}"
    );
    assert!(cls.contains("usr-cls"), "missing Button class: {cls}");

    let style = harness.attr("#tri-btn", "style").unwrap_or_default();
    assert!(
        style.contains("--tt: 1"),
        "missing TooltipTrigger style: {style}"
    );
    assert!(
        style.contains("--dlg: 2"),
        "missing DialogTrigger style: {style}"
    );
    assert!(
        style.contains("padding: 4px"),
        "missing Button style: {style}"
    );

    assert_eq!(
        harness.attr("#tri-btn", "data-tt-layer").as_deref(),
        Some("yes")
    );
    assert_eq!(
        harness.attr("#tri-btn", "data-dlg-layer").as_deref(),
        Some("yes")
    );
    assert_eq!(
        harness.attr("#tri-btn", "data-button-root").as_deref(),
        Some("")
    );
    assert_eq!(
        harness.attr("#tri-btn", "aria-haspopup").as_deref(),
        Some("dialog")
    );
    assert_eq!(
        harness.attr("#tri-btn", "data-state").as_deref(),
        Some("closed")
    );

    // 3. Variant 2: prevent_default() suppresses Dialog opening while still incrementing user counter.
    assert!(harness.query("#tri-dialog-veto-content").is_none());
    click_and_pump(&mut harness, "#tri-btn-veto");
    assert_eq!(
        harness.attr("#tri-veto-clicks", "data-count").as_deref(),
        Some("1")
    );
    assert!(
        harness.query("#tri-dialog-veto-content").is_none(),
        "prevent_default() in composed trigger must suppress Dialog opening"
    );

    // 4. Variant 1: normal click opens Dialog AND increments user click counter.
    assert!(harness.query("#tri-dialog-content").is_none());
    click_and_pump(&mut harness, "#tri-btn");
    assert_eq!(
        harness.attr("#tri-open-clicks", "data-count").as_deref(),
        Some("1")
    );
    assert!(
        harness.query("#tri-dialog-content").is_some(),
        "composed 3-layer trigger click must open DialogPopup"
    );
}

#[test]
fn fm_s1_3_overlay_non_dom_roots_tooltip_isolation_and_controlled_veto() {
    use keyboard_types::{Code, Key, NamedKey};
    use monoxus_dom_overlays_core::alert_dialog::AlertDialogRoot;
    use monoxus_dom_select::combobox::{ComboboxPopup, ComboboxPositioner, ComboboxInput, ComboboxRoot, ComboboxTrigger};
    use monoxus_dom_datetime::date_picker::{DatePickerContent, DatePickerRoot, DatePickerTrigger};
    use monoxus_dom_overlays_core::dialog::{
        DialogClose, DialogPopup, DialogRoot, DialogTrigger, EscapeKeyDownEvent,
    };
    use monoxus::foundation::overlay::DismissBehavior;
    use monoxus_dom_overlays::preview_card::{PreviewCardRoot, PreviewCardTrigger};
    use monoxus_dom_overlays_core::popover::{PopoverPopup, PopoverPositioner, PopoverRoot, PopoverTrigger};
    use monoxus_dom_select::select::{SelectPopup, SelectPositioner, SelectItem, SelectRoot, SelectTrigger};
    use monoxus_dom_overlays::tooltip::{TooltipPopup, TooltipPositioner, TooltipProvider, TooltipRoot, TooltipTrigger};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn scenario() -> Element {
        let mut dlg_veto = use_signal(|| 0usize);
        let mut pop_veto = use_signal(|| 0usize);
        let mut sel_veto = use_signal(|| 0usize);
        let mut cbx_veto = use_signal(|| 0usize);
        let mut dp_veto = use_signal(|| 0usize);
        let mut esc_pd_count = use_signal(|| 0usize);

        rsx! {
            // 1. Non-DOM root wrappers check (zero <div style="display: contents;">)
            div {
                id: "wrap-dialog",
                DialogRoot {
                    DialogTrigger { id: "nd-dlg-trig", "D" }
                }
            }
            div {
                id: "wrap-alert-dialog",
                AlertDialogRoot {
                    DialogTrigger { id: "nd-adlg-trig", "AD" }
                }
            }
            div {
                id: "wrap-popover",
                PopoverRoot {
                    PopoverTrigger { id: "nd-pop-trig", "P" }
                }
            }
            div {
                id: "wrap-tooltip",
                TooltipProvider {
                    TooltipRoot {
                        TooltipTrigger { id: "nd-tt-trig", "T" }
                    }
                }
            }
            div {
                id: "wrap-preview-card",
                PreviewCardRoot {
                    PreviewCardTrigger { id: "nd-hc-trig", "HC" }
                }
            }
            div {
                id: "wrap-select",
                SelectRoot {
                    SelectTrigger { id: "nd-sel-trig", "S" }
                }
            }

            // 2. Controlled open: Some(false) veto across 5 overlay primitives
            DialogRoot {
                open: Some(false),
                on_open_change: move |_next: bool| dlg_veto += 1,
                DialogTrigger { id: "veto-dlg-trig", "Veto Dialog" }
                DialogPopup { id: "veto-dlg-content", "Body" }
            }
            div { id: "veto-dlg-count", "data-count": "{dlg_veto}" }

            PopoverRoot {
                open: Some(false),
                on_open_change: move |_next: bool| pop_veto += 1,
                PopoverTrigger { id: "veto-pop-trig", "Veto Popover" }
                PopoverPositioner { PopoverPopup { id: "veto-pop-content", "Body" } }
            }
            div { id: "veto-pop-count", "data-count": "{pop_veto}" }

            SelectRoot {
                open: Some(false),
                on_open_change: move |_next: bool| sel_veto += 1,
                SelectTrigger { id: "veto-sel-trig", "Veto Select" }
                SelectPositioner { SelectPopup {
                    id: "veto-sel-content",
                    SelectItem { value: "a", "A" }
                } }
            }
            div { id: "veto-sel-count", "data-count": "{sel_veto}" }

            ComboboxRoot {
                open: Some(false),
                on_open_change: move |_next: bool| cbx_veto += 1,
                ComboboxInput { id: "veto-cbx-input" }
                ComboboxTrigger { id: "veto-cbx-trig", "Veto Combobox" }
                ComboboxPositioner { ComboboxPopup { id: "veto-cbx-content", "Body" } }
            }
            div { id: "veto-cbx-count", "data-count": "{cbx_veto}" }

            DatePickerRoot {
                open: Some(false),
                on_open_change: move |_next: bool| dp_veto += 1,
                DatePickerTrigger { id: "veto-dp-trig", "Veto DatePicker" }
                DatePickerContent { id: "veto-dp-content", "Body" }
            }
            div { id: "veto-dp-count", "data-count": "{dp_veto}" }

            // 3. TooltipRoot single override under TooltipProvider + TooltipRoot/PopoverRoot shared trigger
            TooltipProvider {
                delay_duration: 300,
                TooltipRoot {
                    id: "iso-tt-override",
                    delay_duration: Some(150),
                    TooltipTrigger { id: "iso-tt-trig", "Override Tip" }
                    TooltipPositioner { TooltipPopup { id: "iso-tt-content", "Tip Body" } }
                }
                PopoverRoot {
                    TooltipRoot {
                        delay_duration: Some(150),
                        TooltipTrigger {
                            id: "tp-shared-btn",
                            child: move |tp: Vec<Attribute>| rsx! {
                                PopoverTrigger {
                                    id: "tp-shared-btn",
                                    attributes: tp,
                                    "Shared Trigger"
                                }
                            },
                        }
                        TooltipPositioner { TooltipPopup { id: "tp-shared-tt", "Shared Tip" } }
                    }
                    PopoverPositioner { PopoverPopup { id: "tp-shared-pop", "Shared Popover" } }
                }
            }

            // 4. DialogPopup Escape prevent_default() and DismissBehavior::Ignore
            DialogRoot {
                DialogTrigger { id: "esc-pd-trig", "Open Esc Prevent" }
                DialogPopup {
                    id: "esc-pd-content",
                    on_escape_key_down: move |evt: EscapeKeyDownEvent| {
                        esc_pd_count += 1;
                        evt.prevent_default();
                    },
                    DialogClose { id: "esc-pd-close", "Close" }
                }
            }
            div { id: "esc-pd-count", "data-count": "{esc_pd_count}" }

            DialogRoot {
                DialogTrigger { id: "esc-ign-trig", "Open Esc Ignore" }
                DialogPopup {
                    id: "esc-ign-content",
                    escape_key_down_behavior: Some(DismissBehavior::Ignore),
                    DialogClose { id: "esc-ign-close", "Close" }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(scenario);

    // 1. Assert zero <div style="display: contents;"> root wrappers in direct children.
    for wrap_sel in [
        "#wrap-dialog",
        "#wrap-alert-dialog",
        "#wrap-popover",
        "#wrap-tooltip",
        "#wrap-preview-card",
        "#wrap-select",
    ] {
        let wrap_nid = harness.node(wrap_sel);
        let doc = harness.base();
        let wrap_node = doc.get_node(wrap_nid).unwrap();
        for &child_id in &wrap_node.children {
            let Some(child_node) = doc.get_node(child_id) else {
                continue;
            };
            let Some(el) = child_node.element_data() else {
                continue;
            };
            let is_div = el.name.local == blitz_dom::local_name!("div");
            let is_portal = child_node.attr("data-portal-anchor".into()).is_some()
                || child_node.attr("data-portal-host".into()).is_some()
                || child_node
                    .attr(blitz_dom::local_name!("id"))
                    .is_some_and(|id| id.contains("portal"));
            let has_display_contents = child_node
                .attr(blitz_dom::local_name!("style"))
                .is_some_and(|s| s.contains("display: contents") || s.contains("display:contents"));
            assert!(
                !(is_div && !is_portal && has_display_contents),
                "{wrap_sel} must not contain a non-portal <div style=\"display: contents\"> root wrapper"
            );
        }
    }

    // 2. Controlled open: Some(false) veto across Dialog, Popover, Select, Combobox, DatePicker.
    for (trig_sel, content_sel, count_sel) in [
        ("#veto-dlg-trig", "#veto-dlg-content", "#veto-dlg-count"),
        ("#veto-pop-trig", "#veto-pop-content", "#veto-pop-count"),
        ("#veto-sel-trig", "#veto-sel-content", "#veto-sel-count"),
        ("#veto-cbx-trig", "#veto-cbx-content", "#veto-cbx-count"),
        ("#veto-dp-trig", "#veto-dp-content", "#veto-dp-count"),
    ] {
        assert!(
            harness.query(content_sel).is_none(),
            "{content_sel} must start unmounted"
        );
        click_and_pump(&mut harness, trig_sel);
        let count = harness
            .attr(count_sel, "data-count")
            .as_deref()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        assert!(
            count >= 1,
            "{trig_sel} click must fire on_open_change (count={count})"
        );
        assert!(
            harness.query(content_sel).is_none(),
            "{content_sel} must stay unmounted when controlled open=Some(false) vetoes"
        );
        assert_eq!(
            harness.attr(trig_sel, "data-state").as_deref(),
            Some("closed"),
            "{trig_sel} must remain data-state=closed"
        );
    }

    // 3. TooltipRoot override under TooltipProvider + TooltipRoot/PopoverRoot shared trigger.
    assert!(harness.query("#iso-tt-trig").is_some());
    assert_eq!(harness.query_all("#tp-shared-btn button").len(), 0);
    assert!(harness.query("#tp-shared-pop").is_none());
    click_and_pump(&mut harness, "#tp-shared-btn");
    assert!(
        harness.query("#tp-shared-pop").is_some(),
        "PopoverPopup, PopoverPositioner must open when sharing trigger with TooltipRoot"
    );
    assert_eq!(
        harness.attr("#tp-shared-pop", "data-state").as_deref(),
        Some("open")
    );
    // Close shared popover before dialog Escape checks.
    click_and_pump(&mut harness, "#tp-shared-btn");

    // 4. DialogPopup on_escape_key_down prevent_default() blocks Escape close.
    click_and_pump(&mut harness, "#esc-pd-trig");
    assert!(harness.query("#esc-pd-content").is_some());
    focus_node(&mut harness, "#esc-pd-content");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    let esc_count = harness
        .attr("#esc-pd-count", "data-count")
        .as_deref()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    assert!(esc_count >= 1, "on_escape_key_down must fire on Escape");
    assert!(
        harness.query("#esc-pd-content").is_some(),
        "prevent_default() in on_escape_key_down must keep DialogPopup open"
    );
    click_and_pump(&mut harness, "#esc-pd-close");
    assert!(harness.query("#esc-pd-content").is_none());

    // 5. DialogPopup escape_key_down_behavior: Some(DismissBehavior::Ignore) blocks Escape close.
    click_and_pump(&mut harness, "#esc-ign-trig");
    assert!(harness.query("#esc-ign-content").is_some());
    focus_node(&mut harness, "#esc-ign-content");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    assert!(
        harness.query("#esc-ign-content").is_some(),
        "DismissBehavior::Ignore must block Escape close on DialogPopup"
    );
}
