use dioxus::prelude::*;
use monoxus::foundation::shared::ScopeHandle;
use monoxus_dom_navigation::resizable::{
    self, MemoryResizableStorage, PanelConstraints, ResizableDirection, ResizableHandle,
    ResizableKeyIntent, ResizableLayoutChangeReason, ResizableOrientation, ResizablePanel,
    ResizablePanelGroup, ResizableSize, ResizableState, ResizableStorage, ResizableStorageHandle,
    resizable_storage_key, use_resizable_group_context,
};

#[cfg(feature = "native")]
use crate::common;

#[component]
fn ResizableOrientationProbe() -> Element {
    let ctx = use_resizable_group_context();
    let orientation = ctx.orientation().as_str();
    let count = ctx.layout().len();
    rsx! {
        span {
            id: "resizable-probe",
            "data-probed-orientation": "{orientation}",
            "data-probed-panel-count": "{count}",
        }
    }
}

#[component]
fn HorizontalResizableScenario() -> Element {
    rsx! {
        ResizablePanelGroup {
            id: "rg-horiz",
            orientation: ResizableOrientation::Horizontal,
            direction: ResizableDirection::Ltr,
            default_layout: Some(vec![30.0, 70.0]),
            ResizablePanel {
                id: "panel-left",
                order: Some(0),
                default_size: Some(30.0),
                min_size: 15.0,
                collapsible: true,
                collapsed_size: 0.0,
                ResizableOrientationProbe {}
            }
            ResizableHandle {
                id: "handle-0",
            }
            ResizablePanel {
                id: "panel-right",
                order: Some(1),
                default_size: Some(70.0),
                min_size: 20.0,
                div { "Right" }
            }
        }
    }
}

#[component]
fn VerticalAliasResizableScenario() -> Element {
    rsx! {
        resizable::Group {
            orientation: ResizableOrientation::Vertical,
            resizable::Panel {
                default_size: Some(50.0),
                "Top"
            }
            resizable::Handle {}
            resizable::Panel {
                default_size: Some(50.0),
                "Bottom"
            }
        }
    }
}

#[test]
fn resizable_scenarios_render_cleanly() {
    let mut horiz = VirtualDom::new(HorizontalResizableScenario);
    horiz.rebuild_in_place();

    let mut vert = VirtualDom::new(VerticalAliasResizableScenario);
    vert.rebuild_in_place();
}

#[test]
fn resizable_state_and_aria_contract() {
    let scope = ScopeHandle::root("resizable").child("test-1");
    let mut state = ResizableState::new(
        scope,
        vec![String::from("p1"), String::from("p2")],
        vec![
            PanelConstraints::new()
                .with_min(20.0)
                .with_max(80.0)
                .with_collapsible(true)
                .with_collapsed(0.0)
                .with_initial(40.0),
            PanelConstraints::new()
                .with_min(20.0)
                .with_max(100.0)
                .with_initial(60.0),
        ],
    )
    .with_orientation(ResizableOrientation::Horizontal)
    .with_step(5.0)
    .with_large_step(15.0);

    let group_attrs = state.group_attrs();
    assert_eq!(group_attrs.aria_orientation(), "horizontal");
    assert_eq!(group_attrs.data_orientation(), "horizontal");

    let handle_attrs = state.handle_attrs(0).expect("handle 0 attrs");
    assert_eq!(handle_attrs.role(), "separator");
    assert_eq!(handle_attrs.tabindex(), Some(0));
    assert_eq!(handle_attrs.aria_orientation(), "vertical");
    assert_eq!(handle_attrs.aria_controls(), "p1");
    assert_eq!(handle_attrs.aria_valuenow(), 40);
    assert_eq!(state.handle_interaction_state(0).as_str(), "inactive");

    let step_reason = state.handle_key(0, ResizableKeyIntent::ArrowRight, false);
    assert_eq!(step_reason, Some(ResizableLayoutChangeReason::StepKey));
    assert!((state.layout()[0] - 45.0).abs() < 1e-6);
    assert!((state.layout()[1] - 55.0).abs() < 1e-6);

    let collapse_reason = state.handle_key(0, ResizableKeyIntent::Enter, false);
    assert_eq!(collapse_reason, Some(ResizableLayoutChangeReason::Collapse));
    assert!(state.is_panel_collapsed(0));

    let expand_reason = state.handle_key(0, ResizableKeyIntent::Enter, false);
    assert_eq!(expand_reason, Some(ResizableLayoutChangeReason::Collapse));
    assert!(!state.is_panel_collapsed(0));
}

#[cfg(feature = "native")]
mod native_tests {
    use super::*;
    use common::native_fixture::*;
    use keyboard_types::{Code, Key, Modifiers, NamedKey};

    #[component]
    fn NativeKeyboardResizableApp() -> Element {
        let mut commit_count = use_signal(|| 0usize);
        let mut last_committed = use_signal(String::new);

        rsx! {
            div { style: "width: 500px; height: 200px;",
                div {
                    id: "rg-status",
                    "data-commits": "{commit_count}",
                    "data-last-committed": "{last_committed}",
                }
                ResizablePanelGroup {
                    id: "rg-group",
                    orientation: ResizableOrientation::Horizontal,
                    step: 5.0,
                    large_step: 15.0,
                    default_layout: Some(vec![40.0, 60.0]),
                    on_layout_commit: move |layout: Vec<f64>| {
                        commit_count += 1;
                        let formatted = layout
                            .iter()
                            .map(|v| format!("{v:.0}"))
                            .collect::<Vec<_>>()
                            .join(",");
                        last_committed.set(formatted);
                    },
                    ResizablePanel {
                        id: "rg-panel-a",
                        order: Some(0),
                        default_size: Some(40.0),
                        min_size: 20.0,
                        max_size: 80.0,
                        collapsible: true,
                        collapsed_size: 0.0,
                        div { "Panel A" }
                    }
                    ResizableHandle {
                        id: "rg-handle-0",
                        style: "width: 8px; height: 200px;",
                    }
                    ResizablePanel {
                        id: "rg-panel-b",
                        order: Some(1),
                        default_size: Some(60.0),
                        min_size: 20.0,
                        div { "Panel B" }
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_resizable_flex_aria_compat_and_keyboard() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeKeyboardResizableApp);

        // Group ARIA + compat attrs (`DEC-B5-03`, `REM-04(d)`).
        assert_eq!(
            harness.attr("#rg-group", "aria-orientation").as_deref(),
            Some("horizontal")
        );
        assert_eq!(
            harness.attr("#rg-group", "data-orientation").as_deref(),
            Some("horizontal")
        );
        assert_eq!(
            harness
                .attr("#rg-group", "data-panel-group-direction")
                .as_deref(),
            Some("horizontal")
        );

        // Panel initial `flex: 0 1 {size}%` (`REM-04(e)`) and compat `data-panel-size`.
        let panel_a_style = harness.attr("#rg-panel-a", "style").unwrap_or_default();
        assert!(
            panel_a_style.contains("flex: 0 1 40%"),
            "expected flex: 0 1 40%, got: {panel_a_style}"
        );
        assert_eq!(
            harness.attr("#rg-panel-a", "data-panel-size").as_deref(),
            Some("40")
        );
        let panel_b_style = harness.attr("#rg-panel-b", "style").unwrap_or_default();
        assert!(
            panel_b_style.contains("flex: 0 1 60%"),
            "expected flex: 0 1 60%, got: {panel_b_style}"
        );
        assert_eq!(
            harness.attr("#rg-panel-b", "data-panel-size").as_deref(),
            Some("60")
        );

        // Handle perpendicular `aria-orientation`, compat `data-resize-handle-state`, and base styles.
        assert_eq!(
            harness.attr("#rg-handle-0", "role").as_deref(),
            Some("separator")
        );
        assert_eq!(
            harness.attr("#rg-handle-0", "aria-orientation").as_deref(),
            Some("vertical")
        );
        assert_eq!(
            harness.attr("#rg-handle-0", "aria-valuenow").as_deref(),
            Some("40")
        );
        assert_eq!(
            harness.attr("#rg-handle-0", "tabindex").as_deref(),
            Some("0")
        );
        assert_eq!(
            harness
                .attr("#rg-handle-0", "data-resize-handle-state")
                .as_deref(),
            Some("inactive")
        );
        let handle_style = harness.attr("#rg-handle-0", "style").unwrap_or_default();
        assert!(
            handle_style.contains("flex: none")
                && handle_style.contains("touch-action: none")
                && handle_style.contains("user-select: none"),
            "expected handle base styles, got: {handle_style}"
        );

        // Focus handle and step with ArrowRight (+5) -> 45.
        focus_node(&mut harness, "#rg-handle-0");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        assert_eq!(
            harness.attr("#rg-panel-a", "data-panel-size").as_deref(),
            Some("45")
        );
        assert_eq!(
            harness.attr("#rg-handle-0", "aria-valuenow").as_deref(),
            Some("45")
        );

        // Shift+ArrowRight (+15) -> 60.
        send_key_and_pump_with(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
            Modifiers::SHIFT,
        );
        assert_eq!(
            harness.attr("#rg-panel-a", "data-panel-size").as_deref(),
            Some("60")
        );

        // Alt+ArrowRight must be ignored (layout stays 60).
        send_key_and_pump_with(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
            Modifiers::ALT,
        );
        assert_eq!(
            harness.attr("#rg-panel-a", "data-panel-size").as_deref(),
            Some("60")
        );

        // End -> max (80).
        send_key_and_pump(&mut harness, Key::Named(NamedKey::End), Code::End);
        assert_eq!(
            harness.attr("#rg-panel-a", "data-panel-size").as_deref(),
            Some("80")
        );

        // Home -> lowest (collapsed 0).
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Home), Code::Home);
        assert_eq!(
            harness.attr("#rg-panel-a", "data-panel-size").as_deref(),
            Some("0")
        );
        assert_eq!(
            harness.attr("#rg-panel-a", "data-collapsed").as_deref(),
            Some("")
        );

        // Enter expands back to remembered expanded size (80).
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
        assert_eq!(harness.attr("#rg-panel-a", "data-collapsed"), None);
        assert_eq!(
            harness.attr("#rg-panel-a", "data-panel-size").as_deref(),
            Some("80")
        );

        // Enter again collapses panel A.
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
        assert_eq!(
            harness.attr("#rg-panel-a", "data-collapsed").as_deref(),
            Some("")
        );
    }

    #[component]
    fn NativeControlledRejectionApp() -> Element {
        let mut proposed_log = use_signal(String::new);

        rsx! {
            div { style: "width: 500px; height: 200px;",
                div {
                    id: "ctrl-status",
                    "data-proposed": "{proposed_log}",
                }
                ResizablePanelGroup {
                    id: "ctrl-group",
                    step: 5.0,
                    layout: Some(vec![40.0, 60.0]),
                    on_layout_change: move |next: Vec<f64>| {
                        // Intentionally reject by not updating `layout` prop.
                        let formatted = next
                            .iter()
                            .map(|v| format!("{v:.0}"))
                            .collect::<Vec<_>>()
                            .join(",");
                        proposed_log.set(formatted);
                    },
                    ResizablePanel { id: "ctrl-a", order: Some(0), "A" }
                    ResizableHandle { id: "ctrl-handle", style: "width: 8px; height: 200px;" }
                    ResizablePanel { id: "ctrl-b", order: Some(1), "B" }
                }
            }
        }
    }

    #[test]
    fn test_native_resizable_controlled_layout_rejection() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(NativeControlledRejectionApp);

        assert_eq!(
            harness.attr("#ctrl-a", "data-panel-size").as_deref(),
            Some("40")
        );

        focus_node(&mut harness, "#ctrl-handle");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );

        // Proposal was emitted to `on_layout_change`, while DOM stayed pinned at [40, 60].
        assert_eq!(
            harness.attr("#ctrl-status", "data-proposed").as_deref(),
            Some("45,55")
        );
        assert_eq!(
            harness.attr("#ctrl-a", "data-panel-size").as_deref(),
            Some("40")
        );
        assert_eq!(
            harness.attr("#ctrl-b", "data-panel-size").as_deref(),
            Some("60")
        );
    }

    #[derive(Clone, PartialEq, Props)]
    struct PersistProps {
        storage: ResizableStorageHandle,
    }

    #[component]
    fn NativePersistAndPixelApp(props: PersistProps) -> Element {
        rsx! {
            div { style: "width: 500px; height: 200px;",
                ResizablePanelGroup {
                    id: "persist-group",
                    step: 5.0,
                    auto_save_id: "persist-demo",
                    storage: Some(props.storage),
                    ResizablePanel {
                        id: "persist-a",
                        order: Some(0),
                        default_size: ResizableSize::Pixels(150.0),
                        min_size: ResizableSize::Pixels(100.0),
                        "A"
                    }
                    ResizableHandle {
                        id: "persist-handle",
                        style: "width: 8px; height: 200px;",
                    }
                    ResizablePanel {
                        id: "persist-b",
                        order: Some(1),
                        min_size: 20.0,
                        "B"
                    }
                }
            }
        }
    }

    #[test]
    fn test_native_resizable_auto_save_id_and_pixel_size() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mem = MemoryResizableStorage::new();
        let handle = ResizableStorageHandle::new(mem.clone());

        // First mount: resize via keyboard -> persists rounded layout into storage.
        let mut harness = mount_native_scenario_with_props(
            NativePersistAndPixelApp,
            PersistProps {
                storage: handle.clone(),
            },
        );
        let initial_a = harness
            .attr("#persist-a", "data-panel-size")
            .unwrap_or_default()
            .parse::<f64>()
            .expect("numeric initial panel A size");
        assert!(
            initial_a > 0.0 && initial_a < 100.0,
            "expected valid resolved px size percentage, got {initial_a}"
        );

        focus_node(&mut harness, "#persist-handle");
        send_key_and_pump(
            &mut harness,
            Key::Named(NamedKey::ArrowRight),
            Code::ArrowRight,
        );
        let after_a = harness
            .attr("#persist-a", "data-panel-size")
            .unwrap_or_default()
            .parse::<f64>()
            .expect("numeric resized panel A size");
        assert!(
            (after_a - (initial_a + 5.0)).abs() < 0.2,
            "expected panel A to grow by ~5%, before={initial_a}, after={after_a}"
        );

        let key = resizable_storage_key("persist-demo");
        let saved_raw = mem
            .get_item(&key)
            .expect("expected auto_save_id entry in storage");
        assert!(
            saved_raw.contains("persist-a,persist-b"),
            "expected panel-id key in saved JSON, got: {saved_raw}"
        );

        // Second mount with the same storage hydrates the persisted layout.
        let harness2 = mount_native_scenario_with_props(
            NativePersistAndPixelApp,
            PersistProps { storage: handle },
        );
        let hydrated_a = harness2
            .attr("#persist-a", "data-panel-size")
            .unwrap_or_default()
            .parse::<f64>()
            .expect("numeric hydrated panel A size");
        assert!(
            (hydrated_a - after_a).abs() < 0.2,
            "expected hydrated panel A size ~{after_a}, got {hydrated_a}"
        );
    }

    #[test]
    fn test_native_resizable_group_no_inline_100_percent_allows_class_height() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn ResizableClassHeightApp() -> Element {
            rsx! {
                style { ".h-200-utility {{ height: 200px; width: 400px; }}" }
                div { style: "width: 600px; height: 500px;",
                    ResizablePanelGroup {
                        id: "u3-rg-group",
                        class: "h-200-utility",
                        orientation: ResizableOrientation::Horizontal,
                        default_layout: Some(vec![50.0, 50.0]),
                        ResizablePanel {
                            id: "u3-panel-a",
                            order: Some(0),
                            default_size: Some(50.0),
                            "A"
                        }
                        ResizableHandle { id: "u3-handle" }
                        ResizablePanel {
                            id: "u3-panel-b",
                            order: Some(1),
                            default_size: Some(50.0),
                            "B"
                        }
                    }
                }
            }
        }

        let harness = mount_native_scenario(ResizableClassHeightApp);
        let style = harness.attr("#u3-rg-group", "style").unwrap_or_default();
        assert!(
            !style.contains("height: 100%"),
            "ResizablePanelGroup must not emit inline height: 100%, got: {style}"
        );
        assert!(
            !style.contains("width: 100%"),
            "ResizablePanelGroup must not emit inline width: 100%, got: {style}"
        );
        let rect = harness.layout_rect("#u3-rg-group");
        assert!(
            (rect.height - 200.0).abs() < 1.0,
            "expected class-driven height 200px (not clobbered to 500px), got: {}",
            rect.height
        );
        assert!(
            (rect.width - 400.0).abs() < 1.0,
            "expected class-driven width 400px (not clobbered to 600px), got: {}",
            rect.width
        );
    }

    #[test]
    fn p1_resizable_namespaced_base_styles_preserve_consumer_style() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        #[component]
        fn ResizableNamespacedStyleApp() -> Element {
            rsx! {
                div { style: "width: 500px; height: 200px;",
                    ResizablePanelGroup {
                        id: "p1-rg-group",
                        orientation: ResizableOrientation::Horizontal,
                        style: "width: 500px; height: 200px; background: white;",
                        default_layout: Some(vec![35.0, 65.0]),
                        ResizablePanel {
                            id: "p1-panel-a",
                            order: Some(0),
                            default_size: Some(35.0),
                            style: "background: red;",
                            "A"
                        }
                        ResizableHandle {
                            id: "p1-handle",
                            style: "width: 8px; background: gray;",
                        }
                        ResizablePanel {
                            id: "p1-panel-b",
                            order: Some(1),
                            default_size: Some(65.0),
                            style: "background: blue;",
                            "B"
                        }
                    }
                }
            }
        }

        let harness = mount_native_scenario(ResizableNamespacedStyleApp);

        let group_style = harness.attr("#p1-rg-group", "style").unwrap_or_default();
        assert!(
            group_style.contains("background: white")
                && group_style.contains("display: flex")
                && group_style.contains("flex-direction: row")
                && group_style.contains("overflow: hidden"),
            "ResizablePanelGroup must preserve consumer style alongside namespaced base styles, got: {group_style}"
        );

        let panel_a_style = harness.attr("#p1-panel-a", "style").unwrap_or_default();
        assert!(
            panel_a_style.contains("background: red")
                && panel_a_style.contains("flex: 0 1 35%")
                && panel_a_style.contains("min-width: 0")
                && panel_a_style.contains("min-height: 0"),
            "ResizablePanel must preserve consumer style alongside namespaced base styles, got: {panel_a_style}"
        );

        let handle_style = harness.attr("#p1-handle", "style").unwrap_or_default();
        assert!(
            handle_style.contains("width: 8px")
                && handle_style.contains("flex: none")
                && handle_style.contains("touch-action: none")
                && handle_style.contains("user-select: none"),
            "ResizableHandle must preserve consumer style alongside namespaced base styles, got: {handle_style}"
        );
    }

    #[test]
    fn test_native_resizable_drag_fires_layout_change_once_per_move() {
        use blitz_traits::events::{
            BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
            PointerDetails, UiEvent, UiEventData,
        };

        fn make_mouse_ptr(
            x: f32,
            y: f32,
            button: MouseEventButton,
            buttons: MouseEventButtons,
        ) -> BlitzPointerEvent {
            BlitzPointerEvent {
                id: BlitzPointerId::MOUSE,
                is_primary: true,
                coords: PointerCoords {
                    page_x: x,
                    page_y: y,
                    screen_x: x,
                    screen_y: y,
                    client_x: x,
                    client_y: y,
                },
                button,
                buttons,
                mods: Default::default(),
                details: PointerDetails::default(),
                element: Default::default(),
                active_pointers: Default::default(),
            }
        }

        #[component]
        fn ControlledDragCountApp() -> Element {
            let mut change_count = use_signal(|| 0usize);
            let mut last_proposed = use_signal(String::new);

            rsx! {
                div { style: "width: 600px; height: 220px;",
                    div {
                        id: "drag-dedup-status",
                        "data-change-count": "{change_count}",
                        "data-last-proposed": "{last_proposed}",
                    }
                    ResizablePanelGroup {
                        id: "drag-dedup-group",
                        orientation: ResizableOrientation::Horizontal,
                        style: "width: 500px; height: 200px;",
                        layout: Some(vec![50.0, 50.0]),
                        on_layout_change: move |next: Vec<f64>| {
                            change_count += 1;
                            let formatted = next
                                .iter()
                                .map(|v| format!("{v:.0}"))
                                .collect::<Vec<_>>()
                                .join(",");
                            last_proposed.set(formatted);
                        },
                        ResizablePanel {
                            id: "drag-dedup-a",
                            order: Some(0),
                            default_size: Some(50.0),
                            min_size: 10.0,
                            "A"
                        }
                        ResizableHandle {
                            id: "drag-dedup-handle",
                            style: "width: 10px; height: 200px;",
                        }
                        ResizablePanel {
                            id: "drag-dedup-b",
                            order: Some(1),
                            default_size: Some(50.0),
                            min_size: 10.0,
                            "B"
                        }
                    }
                }
            }
        }

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(ControlledDragCountApp);

        let (hx, hy) = harness.center_of("#drag-dedup-handle");
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            hx,
            hy,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        ))));
        drain_polls_and_resolve(&mut harness);

        assert_eq!(
            harness
                .attr("#drag-dedup-handle", "data-resize-handle-state")
                .as_deref(),
            Some("drag"),
            "P3-DEC-02c: handle must enter drag state on primary pointerdown"
        );

        // Single PointerMove inside group must invoke update_drag / on_layout_change ONCE (not twice).
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            hx + 50.0,
            hy,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        ))));
        drain_polls_and_resolve(&mut harness);

        assert_eq!(
            harness
                .attr("#drag-dedup-status", "data-change-count")
                .as_deref(),
            Some("1"),
            "P3-DEC-02c: single pointermove must fire on_layout_change exactly once"
        );

        // Second PointerMove outside group bounds still drives drag via document pointer stream.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            hx + 100.0,
            hy + 180.0,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        ))));
        drain_polls_and_resolve(&mut harness);

        assert_eq!(
            harness
                .attr("#drag-dedup-status", "data-change-count")
                .as_deref(),
            Some("2"),
            "P3-DEC-02c: second pointermove outside group must fire on_layout_change once more"
        );

        // PointerUp ends drag cleanly.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(make_mouse_ptr(
            hx + 100.0,
            hy + 180.0,
            MouseEventButton::Main,
            MouseEventButtons::empty(),
        ))));
        drain_polls_and_resolve(&mut harness);

        assert_eq!(
            harness
                .attr("#drag-dedup-handle", "data-resize-handle-state")
                .as_deref(),
            Some("inactive"),
            "P3-DEC-02c: pointerup must exit handle drag state cleanly"
        );
    }

    #[test]
    fn native_resizable_unregister_handle_mid_drag_clears_drag_state() {
        use blitz_traits::events::{
            BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
            PointerDetails, UiEvent, UiEventData,
        };

        fn make_mouse_ptr(
            x: f32,
            y: f32,
            button: MouseEventButton,
            buttons: MouseEventButtons,
        ) -> BlitzPointerEvent {
            BlitzPointerEvent {
                id: BlitzPointerId::MOUSE,
                is_primary: true,
                coords: PointerCoords {
                    page_x: x,
                    page_y: y,
                    screen_x: x,
                    screen_y: y,
                    client_x: x,
                    client_y: y,
                },
                button,
                buttons,
                mods: Default::default(),
                details: PointerDetails::default(),
                element: Default::default(),
                active_pointers: Default::default(),
            }
        }

        #[component]
        fn UnregisterHandleMidDragApp() -> Element {
            let mut show_handle = use_signal(|| true);
            let mut dragging_events = use_signal(Vec::<bool>::new);
            let events_str = dragging_events()
                .iter()
                .map(|b| if *b { "1" } else { "0" })
                .collect::<Vec<_>>()
                .join(",");

            rsx! {
                div {
                    button {
                        id: "unmount-handle-btn",
                        r#type: "button",
                        onclick: move |_| show_handle.set(false),
                        "Unmount"
                    }
                    div {
                        id: "unmount-drag-status",
                        "data-events": "{events_str}",
                    }
                    ResizablePanelGroup {
                        id: "unmount-drag-group",
                        orientation: ResizableOrientation::Horizontal,
                        style: "width: 400px; height: 200px;",
                        ResizablePanel {
                            id: "unmount-drag-a",
                            order: Some(0),
                            default_size: Some(50.0),
                            min_size: 10.0,
                            "A"
                        }
                        if show_handle() {
                            ResizableHandle {
                                id: "unmount-drag-handle",
                                style: "width: 10px; height: 200px;",
                                on_dragging: move |active: bool| dragging_events.write().push(active),
                            }
                        }
                        ResizablePanel {
                            id: "unmount-drag-b",
                            order: Some(1),
                            default_size: Some(50.0),
                            min_size: 10.0,
                            "B"
                        }
                    }
                }
            }
        }

        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut harness = mount_native_scenario(UnregisterHandleMidDragApp);

        let (hx, hy) = harness.center_of("#unmount-drag-handle");
        harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(make_mouse_ptr(
            hx,
            hy,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        ))));
        drain_polls_and_resolve(&mut harness);

        assert_eq!(
            harness
                .attr("#unmount-drag-handle", "data-resize-handle-state")
                .as_deref(),
            Some("drag"),
            "W11-2: handle must enter drag state before unmount"
        );
        assert_eq!(
            harness
                .attr("#unmount-drag-status", "data-events")
                .as_deref(),
            Some("1"),
        );

        // Unmount the handle while drag is active (keyboard Enter avoids dispatching
        // a PointerUp that would end drag before unmount).
        focus_node(&mut harness, "#unmount-handle-btn");
        send_key_and_pump(&mut harness, Key::Named(NamedKey::Enter), Code::Enter);
        assert!(harness.query("#unmount-drag-handle").is_none());

        // Subsequent pointer move after handle unmount must be a clean no-op.
        harness.dispatch(UiEvent::untimed(UiEventData::PointerMove(make_mouse_ptr(
            hx + 80.0,
            hy,
            MouseEventButton::Main,
            MouseEventButtons::Primary,
        ))));
        drain_polls_and_resolve(&mut harness);
    }
}
