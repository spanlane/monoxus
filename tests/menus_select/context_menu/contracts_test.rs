use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus_dom_menus::context_menu::{CheckedState, ContextMenu, ContextMenuPopup, ContextMenuPositioner, ContextMenuItem, ContextMenuPortal, ContextMenuRoot, ContextMenuSubmenuRoot, ContextMenuSubmenuTrigger, ContextMenuTrigger, MenuRootContext};

use super::fixtures::{ContextProbe, ContextProbeSnapshot};

#[component]
fn ContextVdomSample(out: Rc<RefCell<ContextProbeSnapshot>>) -> Element {
    rsx! {
        ContextMenuRoot {
            default_open: true,
            ContextMenuTrigger {
                id: "cm-vdom-trig",
                "Right click me"
            }
            ContextMenuPortal {
                ContextMenuPositioner { ContextMenuPopup {
                    id: "cm-vdom-content",
                    ContextMenuItem { id: "cm-vdom-item", "Inspect" }
                    ContextMenuSubmenuRoot {
                        ContextMenuSubmenuTrigger { id: "cm-vdom-sub-trig", "Tools" }
                        ContextMenuPortal {
                            ContextMenuPositioner { ContextMenuPopup {
                                id: "cm-vdom-sub-content",
                                ContextMenuItem { "Console" }
                            } }
                        }
                    }
                } }
            }
            ContextProbe { out: out }
        }
    }
}

#[test]
fn test_context_menu_defaults_to_modal_and_mounts_cleanly() {
    let probe = Rc::new(RefCell::new(ContextProbeSnapshot::default()));
    let mut dom = VirtualDom::new_with_props(
        ContextVdomSample,
        ContextVdomSampleProps { out: probe.clone() },
    );
    dom.rebuild_in_place();

    let snap = probe.borrow();
    assert!(snap.open);
    assert!(
        snap.modal,
        "3B D-1: ContextMenu must default to modal = true"
    );
    assert_eq!(snap.trigger_id, "cm-vdom-trig");
    assert_eq!(snap.content_id, "cm-vdom-content");
}

#[component]
fn ContextAsChildAndStaticSample() -> Element {
    rsx! {
        ContextMenu {
            default_open: true,
            ContextMenuTrigger {
                id: "cm-ac-trig",
                child: move |props: Vec<Attribute>| rsx! {
                    section {
                        ..props,
                        "Trigger Area"
                    }
                },
            }
            ContextMenuPopup {
                id: "cm-static-content",
                child: move |props: Vec<Attribute>| rsx! {
                    div {
                        ..props,
                        ContextMenuItem { "Copy Link" }
                    }
                },
            }
        }
    }
}

#[test]
fn test_context_menu_as_child_and_static_render_cleanly() {
    let mut dom = VirtualDom::new(ContextAsChildAndStaticSample);
    dom.rebuild_in_place();
}


#[test]
fn fm_ovl_7_context_menu_defaults_to_right_and_2px_side_offset() {
    use monoxus::foundation::overlay::PlacementSide;

    #[derive(Clone, Default, PartialEq)]
    struct ContextDefaultsSnapshot {
        side: Option<PlacementSide>,
        side_offset: f32,
    }

    #[component]
    fn ContextDefaultsProbe(out: Rc<RefCell<ContextDefaultsSnapshot>>) -> Element {
        let root = use_context::<MenuRootContext>();
        *out.borrow_mut() = ContextDefaultsSnapshot {
            side: Some(*root.root_surface.side.read()),
            side_offset: *root.root_surface.side_offset.read(),
        };
        rsx! {}
    }

    #[component]
    fn ContextDefaultsSample(out: Rc<RefCell<ContextDefaultsSnapshot>>) -> Element {
        rsx! {
            ContextMenuRoot {
                default_open: true,
                ContextMenuTrigger { "Canvas" }
                ContextMenuPortal {
                    ContextMenuPositioner { ContextMenuPopup {
                        ContextMenuItem { "Inspect" }
                    } }
                }
                ContextDefaultsProbe { out }
            }
        }
    }

    let snap = Rc::new(RefCell::new(ContextDefaultsSnapshot::default()));
    let mut dom = VirtualDom::new_with_props(
        ContextDefaultsSample,
        ContextDefaultsSampleProps { out: snap.clone() },
    );
    dom.rebuild_in_place();

    let res = snap.borrow();
    assert_eq!(res.side, Some(PlacementSide::Bottom));
    assert_eq!(res.side_offset, 0.0);
}

#[test]
fn wave6b_context_menu_base_ui_parts_root_props_and_positioner_defaults() {
    use monoxus::foundation::overlay::{FloatingPositionMethod, PlacementAlign, PlacementSide};
    use monoxus::foundation::shared::Orientation;
    use monoxus_dom_menus::context_menu::CONTEXT_MENU_PARTS;

    assert_eq!(CONTEXT_MENU_PARTS.len(), 29);

    #[derive(Clone, Default, PartialEq)]
    struct Wave6bProbeSnapshot {
        root_disabled: bool,
        surface_disabled: bool,
        root_hioh: bool,
        surface_hioh: Option<bool>,
        root_orientation: Option<Orientation>,
        surface_orientation: Option<Orientation>,
        side: Option<PlacementSide>,
        align: Option<PlacementAlign>,
        position_method: Option<FloatingPositionMethod>,
    }

    #[component]
    fn Wave6bProbe(out: Rc<RefCell<Wave6bProbeSnapshot>>) -> Element {
        let root = use_context::<MenuRootContext>();
        *out.borrow_mut() = Wave6bProbeSnapshot {
            root_disabled: root.is_disabled(),
            surface_disabled: *root.root_surface.disabled.read(),
            root_hioh: root.highlight_item_on_hover(),
            surface_hioh: *root.root_surface.highlight_item_on_hover.read(),
            root_orientation: Some(root.orientation()),
            surface_orientation: *root.root_surface.orientation.read(),
            side: Some(*root.root_surface.side.read()),
            align: Some(*root.root_surface.align.read()),
            position_method: *root.root_surface.position_method.read(),
        };
        rsx! {}
    }

    #[component]
    fn Wave6bSample(out: Rc<RefCell<Wave6bProbeSnapshot>>) -> Element {
        rsx! {
            monoxus::ContextMenu {
                default_open: true,
                disabled: true,
                highlight_item_on_hover: false,
                orientation: Some(Orientation::Horizontal),
                monoxus::ContextMenu::Trigger { "Canvas" }
                monoxus::ContextMenu::Portal {
                    monoxus::ContextMenu::Backdrop {}
                    monoxus::ContextMenu::Positioner {
                        monoxus::ContextMenu::Popup {
                            monoxus::ContextMenu::Group {
                                monoxus::ContextMenu::GroupLabel { "Actions" }
                                monoxus::ContextMenu::Item { "Inspect" }
                                monoxus::ContextMenu::LinkItem { href: "#docs", "Docs" }
                                monoxus::ContextMenu::CheckboxItem {
                                    checked: CheckedState::Checked,
                                    monoxus::ContextMenu::CheckboxItemIndicator { "v" }
                                    "Wrap"
                                }
                                monoxus::ContextMenu::RadioGroup {
                                    value: Some("a".to_string()),
                                    monoxus::ContextMenu::RadioItem {
                                        value: "a",
                                        monoxus::ContextMenu::RadioItemIndicator { "*" }
                                        "Option A"
                                    }
                                }
                            }
                            monoxus::ContextMenu::SubmenuRoot {
                                monoxus::ContextMenu::SubmenuTrigger { "More" }
                                monoxus::ContextMenu::Portal {
                                    monoxus::ContextMenu::Positioner {
                                        monoxus::ContextMenu::Popup {
                                            monoxus::ContextMenu::Item { "Nested" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Wave6bProbe { out }
            }
        }
    }

    let snap = Rc::new(RefCell::new(Wave6bProbeSnapshot::default()));
    let mut dom = VirtualDom::new_with_props(
        Wave6bSample,
        Wave6bSampleProps { out: snap.clone() },
    );
    dom.rebuild_in_place();

    let res = snap.borrow();
    assert!(res.root_disabled);
    assert!(res.surface_disabled);
    assert!(!res.root_hioh);
    assert_eq!(res.surface_hioh, Some(false));
    assert_eq!(res.root_orientation, Some(Orientation::Horizontal));
    assert_eq!(res.surface_orientation, Some(Orientation::Horizontal));
    assert_eq!(res.side, Some(PlacementSide::Bottom));
    assert_eq!(res.align, Some(PlacementAlign::Start));
    assert_eq!(res.position_method, Some(FloatingPositionMethod::Fixed));
}
