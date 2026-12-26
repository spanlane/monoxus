use dioxus::prelude::*;
use monoxus_dom_overlays_core::alert_dialog::AlertDialogRoot;
use monoxus_dom_overlays_core::dialog::{DialogClose, DialogPopup, DialogDescription, DialogBackdrop, DialogPortal, DialogRoot, DialogTitle, DialogTrigger};

#[component]
fn DialogCompoundSample() -> Element {
    rsx! {
        DialogRoot {
            default_open: true,
            DialogTrigger {
                "Open Dialog"
            }
            DialogPortal {
                DialogBackdrop {}
                DialogPopup {
                    DialogTitle { "Sample Title" }
                    DialogDescription { "Sample Description" }
                    DialogClose { "Close" }
                }
            }
        }
    }
}

#[component]
fn AlertDialogCompoundSample() -> Element {
    rsx! {
        AlertDialogRoot {
            default_open: true,
            DialogTrigger {
                "Open Alert"
            }
            DialogPortal {
                DialogBackdrop {}
                DialogPopup {
                    DialogTitle { "Confirm Action" }
                    DialogDescription { "Are you sure?" }
                    DialogClose { "Cancel" }
                    DialogClose { "Confirm" }
                }
            }
        }
    }
}

#[test]
fn test_dialog_compound_components_render() {
    let mut dom = VirtualDom::new(DialogCompoundSample);
    dom.rebuild_in_place();
}

#[test]
fn test_alert_dialog_compound_components_render() {
    let mut dom = VirtualDom::new(AlertDialogCompoundSample);
    dom.rebuild_in_place();
}

#[component]
fn DeclarativeDialogClosedSample() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        DialogRoot {
            open: open(),
            on_open_change: move |v| open.set(v),
            DialogTrigger {
                id: "test-trigger",
                "Trigger"
            }
            DialogPortal {
                DialogBackdrop {
                    id: "test-overlay"
                }
                DialogPopup {
                    id: "test-content",
                    DialogTitle { "Title" }
                    DialogClose {
                        id: "test-close",
                        "Close"
                    }
                }
            }
        }
    }
}

#[component]
fn DeclarativeDialogOpenSample() -> Element {
    let mut open = use_signal(|| true);
    rsx! {
        DialogRoot {
            open: open(),
            on_open_change: move |v| open.set(v),
            DialogTrigger {
                id: "test-trigger",
                "Trigger"
            }
            DialogPortal {
                DialogBackdrop {
                    id: "test-overlay"
                }
                DialogPopup {
                    id: "test-content",
                    DialogTitle { "Title" }
                    DialogClose {
                        id: "test-close",
                        "Close"
                    }
                }
            }
        }
    }
}

#[test]
fn test_declarative_dialog_render_toggle() {
    let mut dom = VirtualDom::new(DeclarativeDialogClosedSample);
    dom.rebuild_in_place();

    let mut dom_open = VirtualDom::new(DeclarativeDialogOpenSample);
    dom_open.rebuild_in_place();
}

#[component]
fn DialogTitleDescriptionOmissionSample(
    title_registered: std::rc::Rc<std::cell::RefCell<Option<String>>>,
    desc_registered: std::rc::Rc<std::cell::RefCell<Option<String>>>,
) -> Element {
    let title_c = title_registered.clone();
    let desc_c = desc_registered.clone();
    rsx! {
        DialogRoot {
            default_open: true,
            DialogTrigger { "Open" }
            DialogPortal {
                DialogPopup {
                    DialogTitleDescriptionProbe {
                        title_target: title_c,
                        desc_target: desc_c,
                    }
                }
            }
        }
    }
}

#[component]
fn DialogTitleDescriptionProbe(
    title_target: std::rc::Rc<std::cell::RefCell<Option<String>>>,
    desc_target: std::rc::Rc<std::cell::RefCell<Option<String>>>,
) -> Element {
    let ctx = use_context::<monoxus_dom_overlays_core::dialog::DialogContext>();
    *title_target.borrow_mut() = ctx.title_id.read().clone();
    *desc_target.borrow_mut() = ctx.description_id.read().clone();
    rsx! {}
}

#[test]
fn test_dialog_title_description_omission_leaves_context_ids_none() {
    let title_res = std::rc::Rc::new(std::cell::RefCell::new(Some("initial".to_string())));
    let desc_res = std::rc::Rc::new(std::cell::RefCell::new(Some("initial".to_string())));

    let mut dom = VirtualDom::new_with_props(
        DialogTitleDescriptionOmissionSample,
        DialogTitleDescriptionOmissionSampleProps {
            title_registered: title_res.clone(),
            desc_registered: desc_res.clone(),
        },
    );
    dom.rebuild_in_place();

    assert_eq!(
        *title_res.borrow(),
        None,
        "title_id must be None when DialogTitle is omitted"
    );
    assert_eq!(
        *desc_res.borrow(),
        None,
        "description_id must be None when DialogDescription is omitted"
    );
}

#[component]
fn DialogTitleDescriptionMountSample(
    title_registered: std::rc::Rc<std::cell::RefCell<Option<String>>>,
    desc_registered: std::rc::Rc<std::cell::RefCell<Option<String>>>,
) -> Element {
    let title_c = title_registered.clone();
    let desc_c = desc_registered.clone();
    rsx! {
        DialogRoot {
            default_open: true,
            DialogTrigger { "Open" }
            DialogPortal {
                DialogPopup {
                    DialogTitle { id: "custom-title", "Custom Title" }
                    DialogDescription { id: "custom-desc", "Custom Description" }
                    DialogTitleDescriptionProbe {
                        title_target: title_c,
                        desc_target: desc_c,
                    }
                }
            }
        }
    }
}

#[test]
fn test_dialog_title_description_mounting_registers_ids() {
    let title_res = std::rc::Rc::new(std::cell::RefCell::new(None));
    let desc_res = std::rc::Rc::new(std::cell::RefCell::new(None));

    let mut dom = VirtualDom::new_with_props(
        DialogTitleDescriptionMountSample,
        DialogTitleDescriptionMountSampleProps {
            title_registered: title_res.clone(),
            desc_registered: desc_res.clone(),
        },
    );
    dom.rebuild_in_place();

    assert_eq!(*title_res.borrow(), Some("custom-title".to_string()));
    assert_eq!(*desc_res.borrow(), Some("custom-desc".to_string()));
}

#[cfg(feature = "native")]
#[test]
fn fm_w1_ctx_dialog_post_mount_on_open_change_policy_sync_and_close_focus() {
    use keyboard_types::{Code, Key, NamedKey};

    use crate::common::native_fixture::*;

    let _guard = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn DialogReactivePropsScenario() -> Element {
        use monoxus_dom_overlays_core::dialog::DialogMode;

        let mut open = use_signal(|| false);
        let mut swapped = use_signal(|| false);
        let mut cb1_log = use_signal(Vec::<bool>::new);
        let mut cb2_log = use_signal(Vec::<bool>::new);

        let mode = if swapped() {
            DialogMode::NonModal
        } else {
            DialogMode::Modal
        };
        let on_open_change = if swapped() {
            EventHandler::new(move |next: bool| {
                open.set(next);
                cb2_log.write().push(next);
            })
        } else {
            EventHandler::new(move |next: bool| {
                open.set(next);
                cb1_log.write().push(next);
            })
        };

        rsx! {
            div { style: "padding: 24px;",
                button {
                    id: "w1-dlg-swap",
                    r#type: "button",
                    style: "width: 90px; height: 24px;",
                    onclick: move |_| swapped.set(true),
                    "Swap Policy"
                }
                span { id: "w1-dlg-cb1", "{cb1_log.read().len()}" }
                span { id: "w1-dlg-cb2", "{cb2_log.read().len()}" }

                DialogRoot {
                    id: "w1-ctx-dlg",
                    open: Some(open()),
                    mode: Some(mode),
                    on_open_change: Some(on_open_change),
                    DialogTrigger {
                        id: "w1-ctx-dlg-trig",
                        style: "width: 100px; height: 28px;",
                        "Open Dialog"
                    }
                    DialogPortal {
                        DialogBackdrop { id: "w1-ctx-dlg-overlay" }
                        DialogPopup {
                            id: "w1-ctx-dlg-content",
                            style: "width: 280px; height: 160px; padding: 12px; background: white;",
                            button {
                                id: "w1-ctx-dlg-swap-inside",
                                r#type: "button",
                                style: "width: 90px; height: 24px;",
                                onclick: move |_| swapped.set(true),
                                "Swap Inside"
                            }
                            DialogClose { id: "w1-ctx-dlg-close", "Close" }
                        }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(DialogReactivePropsScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    // Open Dialog in Modal mode with cb1
    click_and_pump(&mut harness, "#w1-ctx-dlg-trig");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w1-ctx-dlg-content").is_some());
    assert!(
        harness.query("#w1-ctx-dlg-overlay").is_some(),
        "P1-DEC-11c: Modal Dialog must render DialogBackdrop"
    );
    assert_eq!(
        harness.attr("#w1-ctx-dlg-content", "aria-modal").as_deref(),
        Some("true")
    );
    assert_eq!(harness.text_content("#w1-dlg-cb1"), "1");
    assert_eq!(harness.text_content("#w1-dlg-cb2"), "0");

    // H-6: Post-mount change mode Modal -> NonModal (with open unchanged!) AND swap on_open_change to cb2
    click_and_pump(&mut harness, "#w1-ctx-dlg-swap-inside");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr("#w1-ctx-dlg-content", "aria-modal").as_deref(),
        Some("false"),
        "H-6: DialogRoot must sync runtime_sig when mode changes even if open is unchanged"
    );
    // Base UI DialogBackdrop renders in both Modal and NonModal modes.
    assert!(
        harness.query("#w1-ctx-dlg-overlay").is_some(),
        "DialogBackdrop remains mounted when mode transitions to NonModal"
    );

    // Dismiss via Escape (invokes DialogPopup's dismiss_handler) -> must fire cb2 (not stale cb1)
    // and L-1 restores focus cleanly to trigger after unshield
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#w1-ctx-dlg-content").is_none());
    assert_eq!(
        harness.text_content("#w1-dlg-cb1"),
        "1",
        "H-6: stale cb1 must NOT fire after on_open_change was swapped"
    );
    assert_eq!(
        harness.text_content("#w1-dlg-cb2"),
        "1",
        "H-6: updated cb2 must fire from DialogPopup dismiss_handler"
    );
    assert_native_focus_id(&harness, "w1-ctx-dlg-trig");
}

#[cfg(feature = "native")]
#[test]
fn p1_dec_11c_non_modal_dialog_renders_backdrop_when_open() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};
    use monoxus_dom_overlays_core::dialog::DialogMode;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[component]
    fn NonModalOverlayScenario() -> Element {
        rsx! {
            DialogRoot {
                id: "non-modal-dlg",
                default_open: true,
                mode: Some(DialogMode::NonModal),
                DialogPortal {
                    DialogBackdrop { id: "non-modal-dlg-overlay", force_mount: true }
                    DialogPopup { id: "non-modal-dlg-content", "Non-modal content" }
                }
            }
        }
    }

    let harness = mount_native_scenario(NonModalOverlayScenario);
    assert!(
        harness.query("#non-modal-dlg-content").is_some(),
        "Non-modal DialogPopup must render when open"
    );
    assert!(
        harness.query("#non-modal-dlg-overlay").is_some(),
        "Base UI DialogBackdrop renders even in NonModal mode"
    );
}

#[cfg(feature = "native")]
#[test]
fn p4_dec_06_dialog_default_ids_and_title_desc_avoid_redundant_rerenders_and_sync_aria() {
    use std::{cell::Cell, rc::Rc};

    use crate::common::native_fixture::*;

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    #[derive(Clone)]
    struct AlwaysDiffCounter(Rc<Cell<usize>>);

    impl PartialEq for AlwaysDiffCounter {
        fn eq(&self, _other: &Self) -> bool {
            false
        }
    }

    #[component]
    fn CountingProbe(counter: AlwaysDiffCounter, id: &'static str) -> Element {
        counter.0.set(counter.0.get() + 1);
        rsx! { span { id: "{id}", "{counter.0.get()}" } }
    }

    #[derive(Clone, Props)]
    struct DialogPerfScenarioProps {
        root_renders: Rc<Cell<usize>>,
        content_renders: Rc<Cell<usize>>,
    }

    impl PartialEq for DialogPerfScenarioProps {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.root_renders, &other.root_renders)
                && Rc::ptr_eq(&self.content_renders, &other.content_renders)
        }
    }

    #[component]
    fn DialogAriaToggleBody() -> Element {
        let mut show_title = use_signal(|| true);
        let mut show_desc = use_signal(|| true);

        rsx! {
            if show_title() {
                DialogTitle { class: "p4-perf-title", "Perf Title" }
            }
            if show_desc() {
                DialogDescription { class: "p4-perf-desc", "Perf Description" }
            }
            button {
                id: "p4-perf-hide-aria",
                r#type: "button",
                style: "width: 100px; height: 24px;",
                onclick: move |_| {
                    show_title.set(false);
                    show_desc.set(false);
                },
                "Hide Aria"
            }
            button {
                id: "p4-perf-show-aria",
                r#type: "button",
                style: "width: 100px; height: 24px;",
                onclick: move |_| {
                    show_title.set(true);
                    show_desc.set(true);
                },
                "Show Aria"
            }
        }
    }

    #[component]
    fn DialogPerfScenario(props: DialogPerfScenarioProps) -> Element {
        let mut open = use_signal(|| false);

        rsx! {
            div { style: "padding: 24px;",
                DialogRoot {
                    id: "p4-perf-dlg",
                    open: open(),
                    on_open_change: move |v| open.set(v),
                    CountingProbe {
                        counter: AlwaysDiffCounter(Rc::clone(&props.root_renders)),
                        id: "p4-perf-root-probe",
                    }
                    DialogTrigger {
                        class: "p4-perf-trigger",
                        style: "width: 100px; height: 28px;",
                        "Open Dialog"
                    }
                    DialogPortal {
                        DialogBackdrop { class: "p4-perf-overlay" }
                        DialogPopup {
                            class: "p4-perf-content",
                            style: "width: 280px; height: 180px; padding: 12px; background: white;",
                            DialogAriaToggleBody {}
                            CountingProbe {
                                counter: AlwaysDiffCounter(Rc::clone(&props.content_renders)),
                                id: "p4-perf-content-probe",
                            }
                            DialogClose { class: "p4-perf-close", "Close" }
                        }
                    }
                }
            }
        }
    }

    let root_renders = Rc::new(Cell::new(0usize));
    let content_renders = Rc::new(Cell::new(0usize));
    let mut harness = mount_native_scenario_with_props(
        DialogPerfScenario,
        DialogPerfScenarioProps {
            root_renders: Rc::clone(&root_renders),
            content_renders: Rc::clone(&content_renders),
        },
    );

    assert_eq!(
        root_renders.get(),
        1,
        "DialogRoot must render once on closed mount without default trigger_id_sig churn"
    );

    // Open Dialog with default overlay/content/title/description IDs
    click_and_pump(&mut harness, ".p4-perf-trigger");
    advance_frame_and_pump(&mut harness, 0.05);

    assert_eq!(
        root_renders.get(),
        2,
        "Opening Dialog with default IDs must not trigger redundant DialogRoot re-renders"
    );

    let title_id = harness
        .attr(".p4-perf-title", "id")
        .expect("DialogTitle must render deterministic id");
    let desc_id = harness
        .attr(".p4-perf-desc", "id")
        .expect("DialogDescription must render deterministic id");
    assert_eq!(
        harness.attr(".p4-perf-content", "aria-labelledby").as_deref(),
        Some(title_id.as_str()),
        "DialogPopup must sync aria-labelledby to DialogTitle id via effect"
    );
    assert_eq!(
        harness.attr(".p4-perf-content", "aria-describedby").as_deref(),
        Some(desc_id.as_str()),
        "DialogPopup must sync aria-describedby to DialogDescription id via effect"
    );

    // Unmounting and remounting DialogTitle/DialogDescription must update DOM ARIA
    // attributes without re-rendering DialogPopup or its sibling children.
    let renders_before_aria_toggle = content_renders.get();
    click_and_pump(&mut harness, "#p4-perf-hide-aria");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr(".p4-perf-content", "aria-labelledby"),
        None,
        "Unmounting DialogTitle must remove aria-labelledby"
    );
    assert_eq!(
        harness.attr(".p4-perf-content", "aria-describedby"),
        None,
        "Unmounting DialogDescription must remove aria-describedby"
    );

    click_and_pump(&mut harness, "#p4-perf-show-aria");
    advance_frame_and_pump(&mut harness, 0.02);
    assert_eq!(
        harness.attr(".p4-perf-content", "aria-labelledby").as_deref(),
        Some(title_id.as_str()),
        "Remounting DialogTitle must restore aria-labelledby"
    );
    assert_eq!(
        harness.attr(".p4-perf-content", "aria-describedby").as_deref(),
        Some(desc_id.as_str()),
        "Remounting DialogDescription must restore aria-describedby"
    );
    assert_eq!(
        content_renders.get(),
        renders_before_aria_toggle,
        "Toggling DialogTitle/DialogDescription must not re-render DialogPopup or its children"
    );
    assert_eq!(
        root_renders.get(),
        2,
        "Toggling DialogTitle/DialogDescription must not re-render DialogRoot"
    );
}
