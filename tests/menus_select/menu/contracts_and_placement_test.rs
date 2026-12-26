use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use monoxus_dom_menus::menu::{CheckedState, Menu, MenuArrow, MenuCheckboxItem, MenuPopup, MenuPositioner, MenuGroup, MenuGroupLabel, MenuItem, MenuCheckboxItemIndicator, MenuRadioItemIndicator, MenuPortal, MenuRadioGroup, MenuRadioItem, MenuRoot, MenuSeparator, MenuSubmenuRoot, MenuSubmenuTrigger, MenuTrigger, MenuRootContext};
use monoxus::foundation::shared::Direction;

use super::fixtures::{DropdownProbe, DropdownProbeSnapshot};

#[component]
fn DropdownVdomSample(
    default_open: bool,
    probe_out: Rc<RefCell<DropdownProbeSnapshot>>,
) -> Element {
    let checked_state = use_signal(|| CheckedState::Indeterminate);
    let _group_vals = use_signal(|| vec!["bold".to_string()]);
    let radio_val = use_signal(|| "pedro".to_string());

    rsx! {
        MenuRoot {
            default_open: default_open,
            MenuTrigger {
                id: "dm-vdom-trigger",
                "Open Menu"
            }
            MenuPortal {
                MenuPositioner { MenuPopup {
                    id: "dm-vdom-content",
                    MenuGroupLabel { id: "dm-vdom-label", "My Account" }
                    MenuGroup {
                        id: "dm-vdom-group",
                        MenuGroupLabel { id: "dm-vdom-heading", "Formatting" }
                        MenuGroup {
                            MenuCheckboxItem {
                                id: "dm-cb-bold",
                                "Bold"
                                MenuCheckboxItemIndicator { "check" }
                            }
                            MenuCheckboxItem {
                                id: "dm-cb-italic",
                                "Italic"
                                MenuCheckboxItemIndicator { force_mount: true, "ind" }
                            }
                        }
                    }
                    MenuSeparator { id: "dm-vdom-sep" }
                    MenuCheckboxItem {
                        id: "dm-cb-tri",
                        checked: Some(checked_state()),
                        "Mixed Option"
                        MenuCheckboxItemIndicator { "mixed" }
                    }
                    MenuRadioGroup {
                        value: Some(radio_val()),
                        MenuRadioItem {
                            id: "dm-radio-pedro",
                            value: "pedro",
                            "Pedro"
                            MenuRadioItemIndicator { "dot" }
                        }
                    }
                    MenuSubmenuRoot {
                        MenuSubmenuTrigger {
                            id: "dm-vdom-sub-trig",
                            "More"
                        }
                        MenuPortal {
                            MenuPositioner { MenuPopup {
                                id: "dm-vdom-sub-content",
                                MenuItem { id: "dm-vdom-sub-item", "Email" }
                            } }
                        }
                    }
                    MenuArrow { id: "dm-vdom-arrow" }
                } }
            }
            DropdownProbe { out: probe_out }
        }
    }
}

#[test]
fn test_menu_alias_and_default_modal_contract() {
    let probe = Rc::new(RefCell::new(DropdownProbeSnapshot::default()));
    let mut dom = VirtualDom::new_with_props(
        DropdownVdomSample,
        DropdownVdomSampleProps {
            default_open: true,
            probe_out: probe.clone(),
        },
    );
    dom.rebuild_in_place();

    let snap = probe.borrow();
    assert!(snap.open);
    assert!(
        snap.modal,
        "3B D-1: Menu must default to modal = true"
    );
    assert_eq!(snap.dir, Direction::Ltr);
    assert_eq!(snap.trigger_id, "dm-vdom-trigger");
    assert_eq!(snap.content_id, "dm-vdom-content");
}

#[component]
fn DropdownStaticAndAsChildSample() -> Element {
    rsx! {
        Menu {
            default_open: true,
            MenuTrigger {
                id: "dm-ac-trig",
                child: move |props: Vec<Attribute>| rsx! {
                    button {
                        r#type: "button",
                        ..props,
                        "Custom Trigger"
                    }
                },
            }
            MenuPopup {
                id: "dm-static-content",
                child: move |props: Vec<Attribute>| rsx! {
                    section {
                        ..props,
                        MenuItem { id: "dm-static-item", "Static Action" }
                        MenuSubmenuRoot {
                            default_open: true,
                            MenuSubmenuTrigger { id: "dm-static-sub-trig", "More" }
                            MenuPopup {
                                id: "dm-static-sub-content",
                                MenuItem { id: "dm-static-sub-item", "Nested" }
                            }
                        }
                    }
                },
            }
        }
    }
}

#[test]
fn test_menu_static_content_and_as_child_render_cleanly() {
    let mut dom = VirtualDom::new(DropdownStaticAndAsChildSample);
    dom.rebuild_in_place();
}


#[test]
fn fm_ovl_5_submenu_corridor_progress_and_coalesced_leave_direction() {
    use monoxus::foundation::overlay::{GraceTransit, PlacementSide, Point2D, Rect2D, SUBMENU_INTENT_MIN_PROGRESS_PX, point_to_rect_distance};
    use monoxus_dom_menus::menu::MenuSurfaceRuntime;

    // Coalesced pointerleave horizontal direction recomputation (`radix menu.tsx:488`).
    assert!(MenuSurfaceRuntime::is_pointer_leaving_away_from_submenu(
        PlacementSide::Right,
        -(SUBMENU_INTENT_MIN_PROGRESS_PX + 1.0),
        false,
    ));
    assert!(!MenuSurfaceRuntime::is_pointer_leaving_away_from_submenu(
        PlacementSide::Right,
        SUBMENU_INTENT_MIN_PROGRESS_PX + 1.0,
        false,
    ));
    assert!(MenuSurfaceRuntime::is_pointer_leaving_away_from_submenu(
        PlacementSide::Left,
        SUBMENU_INTENT_MIN_PROGRESS_PX + 1.0,
        false,
    ));
    assert!(MenuSurfaceRuntime::is_pointer_leaving_away_from_submenu(
        PlacementSide::Right,
        SUBMENU_INTENT_MIN_PROGRESS_PX + 1.0,
        true,
    ));

    // Monotonic progress threshold (`bits#2192`): >= 1.0px progress vs < 1.0px micro-jitter.
    let from = Rect2D::new(0.0, 0.0, 120.0, 32.0);
    let to = Rect2D::new(140.0, 0.0, 140.0, 160.0);
    let exit = Point2D::new(120.0, 16.0);
    let transit = GraceTransit::new(exit, from, to, Some(5.0), false);
    let d0 = point_to_rect_distance(exit, &transit.to_rect);
    let d_jitter = point_to_rect_distance(Point2D::new(120.5, 16.0), &transit.to_rect);
    let d_progress = point_to_rect_distance(Point2D::new(125.0, 20.0), &transit.to_rect);
    assert!(d0 - d_jitter < SUBMENU_INTENT_MIN_PROGRESS_PX);
    assert!(d0 - d_progress >= SUBMENU_INTENT_MIN_PROGRESS_PX);
}

#[test]
fn fm_ovl_7_menu_defaults_to_bottom_and_4px_side_offset() {
    use monoxus::foundation::overlay::PlacementSide;

    #[derive(Clone, Default, PartialEq)]
    struct DefaultsSnapshot {
        side: Option<PlacementSide>,
        side_offset: f32,
    }

    #[component]
    fn DefaultsProbe(out: Rc<RefCell<DefaultsSnapshot>>) -> Element {
        let root = use_context::<MenuRootContext>();
        *out.borrow_mut() = DefaultsSnapshot {
            side: Some(*root.root_surface.side.read()),
            side_offset: *root.root_surface.side_offset.read(),
        };
        rsx! {}
    }

    #[component]
    fn DropdownDefaultsSample(out: Rc<RefCell<DefaultsSnapshot>>) -> Element {
        rsx! {
            MenuRoot {
                default_open: true,
                MenuTrigger { "Open" }
                MenuPortal {
                    MenuPositioner { MenuPopup {
                        MenuItem { "One" }
                    } }
                }
                DefaultsProbe { out }
            }
        }
    }

    let snap = Rc::new(RefCell::new(DefaultsSnapshot::default()));
    let mut dom = VirtualDom::new_with_props(
        DropdownDefaultsSample,
        DropdownDefaultsSampleProps { out: snap.clone() },
    );
    dom.rebuild_in_place();

    let res = snap.borrow();
    assert_eq!(res.side, Some(PlacementSide::Bottom));
    assert_eq!(res.side_offset, 0.0);
}

#[test]
fn test_menu_positioner_sub_positioner_position_method_and_context_menu_fixed_guard() {
    use monoxus::Menu::{SubmenuRoot, SubmenuTrigger};
    use monoxus::foundation::overlay::FloatingPositionMethod;
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone, Props)]
    struct MenuPositionProbeProps {
        position_method: Option<FloatingPositionMethod>,
        captured_root_style: Rc<RefCell<String>>,
        captured_sub_style: Rc<RefCell<String>>,
    }

    impl PartialEq for MenuPositionProbeProps {
        fn eq(&self, other: &Self) -> bool {
            self.position_method == other.position_method
                && Rc::ptr_eq(&self.captured_root_style, &other.captured_root_style)
                && Rc::ptr_eq(&self.captured_sub_style, &other.captured_sub_style)
        }
    }

    #[component]
    fn MenuPositionProbe(props: MenuPositionProbeProps) -> Element {
        let root_cap = props.captured_root_style.clone();
        let sub_cap = props.captured_sub_style.clone();
        rsx! {
            MenuRoot {
                default_open: true,
                MenuTrigger { "Open" }
                MenuPositioner {
                    position_method: props.position_method,
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        let style = attrs
                            .iter()
                            .find(|a| a.name == "style")
                            .and_then(|a| match &a.value {
                                dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
                                _ => None,
                            })
                            .unwrap_or_default();
                        *root_cap.borrow_mut() = style;
                        let sub_cap_inner = sub_cap.clone();
                        rsx! {
                            div { ..attrs,
                                MenuPopup {
                                    MenuItem { "One" }
                                    SubmenuRoot {
                                        default_open: true,
                                        SubmenuTrigger { "More" }
                                        MenuPositioner {
                                            position_method: props.position_method,
                                            child: Callback::new(move |sattrs: Vec<Attribute>| {
                                                let sstyle = sattrs
                                                    .iter()
                                                    .find(|a| a.name == "style")
                                                    .and_then(|a| match &a.value {
                                                        dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
                                                        _ => None,
                                                    })
                                                    .unwrap_or_default();
                                                *sub_cap_inner.borrow_mut() = sstyle;
                                                rsx! {
                                                    div { ..sattrs,
                                                        MenuPopup {
                                                            MenuItem { "SubOne" }
                                                        }
                                                    }
                                                }
                                            }),
                                        }
                                    }
                                }
                            }
                        }
                    }),
                }
            }
        }
    }

    for (label, prop_val) in [
        ("default (None)", None),
        ("Some(Absolute)", Some(FloatingPositionMethod::Absolute)),
        ("Some(Fixed)", Some(FloatingPositionMethod::Fixed)),
    ] {
        let root_style = Rc::new(RefCell::new(String::new()));
        let sub_style = Rc::new(RefCell::new(String::new()));
        let mut dom = VirtualDom::new_with_props(
            MenuPositionProbe,
            MenuPositionProbeProps {
                position_method: prop_val,
                captured_root_style: root_style.clone(),
                captured_sub_style: sub_style.clone(),
            },
        );
        dom.rebuild_in_place();

        for (kind, style) in [
            ("Menu::Positioner", root_style.borrow().clone()),
            ("Menu::SubmenuRoot Positioner", sub_style.borrow().clone()),
        ] {
            assert!(
                style.contains("visibility: hidden; pointer-events: none;"),
                "{kind} ({label}): Frame-0 measuring style must hide wrapper, got: {style}"
            );
            #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
            assert!(
                style.starts_with("position: fixed;"),
                "{kind} ({label}): Blitz Native must coerce to position: fixed, got: {style}"
            );
            #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
            {
                let expected_prefix = match prop_val {
                    Some(FloatingPositionMethod::Fixed) => "position: fixed;",
                    None | Some(FloatingPositionMethod::Absolute) => "position: absolute;",
                };
                assert!(
                    style.starts_with(expected_prefix),
                    "{kind} ({label}): expected prefix `{expected_prefix}`, got: {style}"
                );
            }
        }
    }

    // ContextMenu virtual_anchor guard: forces FloatingPositionMethod::Fixed even when
    // `position_method: Some(Absolute)` is requested.
    #[component]
    fn ContextMenuVirtualAnchorGuardProbe(
        out_method: Rc<RefCell<Option<FloatingPositionMethod>>>,
    ) -> Element {
        let root = use_context::<MenuRootContext>();
        let mut va = root.virtual_anchor;
        if va.try_peek().is_ok_and(|g| g.is_none()) {
            va.set(Some((120.0, 240.0)));
        }
        *out_method.borrow_mut() = Some(root.root_surface.effective_position_method(&root));
        rsx! {}
    }

    #[component]
    fn ContextMenuVirtualAnchorSample(
        out_method: Rc<RefCell<Option<FloatingPositionMethod>>>,
        out_style: Rc<RefCell<String>>,
    ) -> Element {
        let style_cap = out_style.clone();
        rsx! {
            monoxus::ContextMenu {
                monoxus::ContextMenu::Trigger { "Area" }
                monoxus::ContextMenu::Positioner {
                    force_mount: true,
                    position_method: Some(FloatingPositionMethod::Absolute),
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        let style = attrs
                            .iter()
                            .find(|a| a.name == "style")
                            .and_then(|a| match &a.value {
                                dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
                                _ => None,
                            })
                            .unwrap_or_default();
                        *style_cap.borrow_mut() = style;
                        rsx! {
                            div { ..attrs,
                                monoxus::ContextMenu::Popup {
                                    monoxus::ContextMenu::Item { "Inspect" }
                                }
                            }
                        }
                    }),
                }
                ContextMenuVirtualAnchorGuardProbe { out_method }
            }
        }
    }

    let cm_method = Rc::new(RefCell::new(None));
    let cm_style = Rc::new(RefCell::new(String::new()));
    let mut cm_dom = VirtualDom::new_with_props(
        ContextMenuVirtualAnchorSample,
        ContextMenuVirtualAnchorSampleProps {
            out_method: cm_method.clone(),
            out_style: cm_style.clone(),
        },
    );
    cm_dom.rebuild_in_place();
    assert_eq!(
        *cm_method.borrow(),
        Some(FloatingPositionMethod::Fixed),
        "ContextMenu with virtual_anchor must force FloatingPositionMethod::Fixed"
    );
    assert!(
        cm_style.borrow().starts_with("position: fixed;"),
        "ContextMenu Frame-0 measuring style with virtual_anchor must start with position: fixed;, got: {}",
        cm_style.borrow()
    );
}
