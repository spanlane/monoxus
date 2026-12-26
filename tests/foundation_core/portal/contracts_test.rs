use dioxus::prelude::*;
use monoxus::foundation::{
    overlay::{PortalHost, PortalOp, active_overlay_layers_snapshot, take_portal_ops},
    shared::ScopeHandle,
};
use monoxus_dom_datetime::{
    date_picker::{DatePickerContent, DatePickerPortal, DatePickerRoot, DatePickerTrigger},
    date_range_picker::{
        DateRangePickerContent, DateRangePickerPortal, DateRangePickerRoot, DateRangePickerTrigger,
    },
};
use monoxus_dom_menus::menu::{
    MenuItem, MenuPopup, MenuPortal, MenuPositioner, MenuRoot, MenuRootContext, MenuSubmenuRoot,
    MenuSubmenuTrigger, MenuTrigger,
};
use monoxus_dom_overlays::{
    preview_card::{PreviewCardPopup, PreviewCardPositioner, PreviewCardPortal, PreviewCardRoot, PreviewCardTrigger},
    tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipRoot, TooltipTrigger},
};
use monoxus_dom_overlays_core::{
    dialog::{
        DialogPopup, DialogBackdrop,
        DialogPortal, DialogRoot, DialogRuntime,
    },
    popover::{
        PopoverPopup, PopoverPositioner, PopoverPortal, PopoverRoot, PopoverRuntime, PopoverTrigger,
    },
};
use monoxus_dom_select::{
    combobox::{ComboboxPopup, ComboboxPositioner, ComboboxInput, ComboboxItem, ComboboxPortal, ComboboxRoot},
    select::{SelectPopup, SelectPositioner, SelectItem, SelectPortal, SelectRoot, SelectTrigger},
};

use crate::common::vdom::clear_active_overlay_stack;
use super::fixtures::*;

#[test]
fn fm_prt_1_all_seven_portals_teleport_default_and_named_and_guard_drop() {
    clear_active_overlay_stack();
    let _rec = PortalRecorderGuard::start();

    // 1. Closed: zero teleport & zero remove on drop.
    let mut closed_dom = VirtualDom::new_with_props(
        AllSevenPortalsHarness,
        AllSevenPortalsHarnessProps {
            open: false,
            host: None,
        },
    );
    closed_dom.rebuild_in_place();
    flush_vdom(&mut closed_dom);
    assert!(
        take_portal_ops().is_empty(),
        "closed portals must not invoke teleport_element_to_host"
    );
    drop(closed_dom);
    assert!(
        take_portal_ops().is_empty(),
        "dropping closed (never-teleported) portals must not call remove_element_by_id"
    );

    // 2. Open with PortalHost::Default: all 7 teleport with host_id = None (#main-first),
    //    then clean up all 7 on drop.
    let mut open_dom = VirtualDom::new_with_props(
        AllSevenPortalsHarness,
        AllSevenPortalsHarnessProps {
            open: true,
            host: None,
        },
    );
    open_dom.rebuild_in_place();
    flush_vdom(&mut open_dom);

    let ops = take_portal_ops();
    let teleported_default: Vec<String> = ops
        .iter()
        .filter_map(|op| match op {
            PortalOp::Teleport {
                element_id,
                host_id: None,
            } => Some(element_id.clone()),
            _ => None,
        })
        .collect();
    assert!(
        teleported_default.len() >= 7,
        "expected >= 7 default-host teleports (all 7 portals), got {ops:?}"
    );
    let expected_ids = [
        ScopeHandle::root("tooltip")
            .child("prt1-tt")
            .qualify("portal"),
        ScopeHandle::root("popover")
            .child("prt1-pop")
            .qualify("portal"),
        ScopeHandle::root("preview-card")
            .child("prt1-hc")
            .qualify("portal"),
        ScopeHandle::root("dialog")
            .child("prt1-dlg")
            .qualify("portal"),
        format!(
            "{}-portal-root",
            ScopeHandle::root("select")
                .child("prt1-sel")
                .qualify("content")
        ),
        "prt1-cbx-content-portal-root".to_string(),
    ];
    for expected in &expected_ids {
        assert!(
            teleported_default.contains(expected),
            "missing default-host teleport for `{expected}` in {teleported_default:?}"
        );
    }
    assert!(
        teleported_default
            .iter()
            .any(|id| id.contains("menu") && id.ends_with("-portal")),
        "missing MenuPortal default-host teleport in {teleported_default:?}"
    );

    drop(open_dom);
    let drop_ops = take_portal_ops();
    let removed_ids: Vec<String> = drop_ops
        .iter()
        .filter_map(|op| match op {
            PortalOp::Remove { element_id } => Some(element_id.clone()),
            _ => None,
        })
        .collect();
    assert!(
        removed_ids.len() >= 7,
        "dropping 7 open teleported portals must clean up all 7, got {drop_ops:?}"
    );

    // 3. Open with PortalHost::Named("custom-host"): all 7 teleport to Some("custom-host").
    let mut named_dom = VirtualDom::new_with_props(
        AllSevenPortalsHarness,
        AllSevenPortalsHarnessProps {
            open: true,
            host: Some(PortalHost::named("custom-host")),
        },
    );
    named_dom.rebuild_in_place();
    flush_vdom(&mut named_dom);
    let named_ops = take_portal_ops();
    let named_teleports = named_ops
        .iter()
        .filter(|op| {
            matches!(
                op,
                PortalOp::Teleport {
                    host_id: Some(h),
                    ..
                } if h == "custom-host"
            )
        })
        .count();
    assert!(
        named_teleports >= 7,
        "all 7 portals must teleport to Named(\"custom-host\"), got {named_ops:?}"
    );
    drop(named_dom);
    let _ = take_portal_ops();
    clear_active_overlay_stack();
}

// =============================================================================
// FM-PRT-5: SelectPortal & ComboboxPortal with Inline or disabled NEVER teleport
// =============================================================================

#[component]
fn SelectAndComboboxInlineDisabledHarness(host: Option<PortalHost>, disabled: bool) -> Element {
    rsx! {
        div { id: "inline-parent",
            SelectRoot {
                id: Some("prt5-sel".to_string()),
                open: true,
                SelectTrigger { "Sel" }
                SelectPortal {
                    host: host.clone(),
                    disabled: disabled,
                    SelectPositioner { SelectPopup {
                        SelectItem { value: "a".to_string(), "Alpha" }
                    } }
                }
            }
            ComboboxRoot {
                id: Some("prt5-cbx".to_string()),
                default_open: true,
                ComboboxInput {}
                ComboboxPortal {
                    host: host.clone(),
                    disabled: disabled,
                    ComboboxPositioner { ComboboxPopup {
                        id: Some("prt5-cbx-content".to_string()),
                        ComboboxItem { value: "a".to_string(), "Alpha" }
                    } }
                }
            }
        }
    }
}

#[test]
fn fm_prt_5_select_and_combobox_portal_inline_and_disabled_never_teleport_or_remove() {
    clear_active_overlay_stack();
    let _rec = PortalRecorderGuard::start();

    // Case A: PortalHost::Inline
    let mut inline_dom = VirtualDom::new_with_props(
        SelectAndComboboxInlineDisabledHarness,
        SelectAndComboboxInlineDisabledHarnessProps {
            host: Some(PortalHost::inline()),
            disabled: false,
        },
    );
    inline_dom.rebuild_in_place();
    flush_vdom(&mut inline_dom);
    assert!(
        take_portal_ops().is_empty(),
        "PortalHost::Inline must NEVER invoke teleport_element_to_host"
    );
    drop(inline_dom);
    assert!(
        take_portal_ops().is_empty(),
        "Dropping inline portals must NEVER invoke remove_element_by_id"
    );

    // Case B: disabled: true even when host is PortalHost::Default
    let mut disabled_dom = VirtualDom::new_with_props(
        SelectAndComboboxInlineDisabledHarness,
        SelectAndComboboxInlineDisabledHarnessProps {
            host: Some(PortalHost::default_host()),
            disabled: true,
        },
    );
    disabled_dom.rebuild_in_place();
    flush_vdom(&mut disabled_dom);
    assert!(
        take_portal_ops().is_empty(),
        "disabled: true portal must NEVER invoke teleport_element_to_host even with Default host"
    );
    drop(disabled_dom);
    assert!(
        take_portal_ops().is_empty(),
        "Dropping disabled portals must NEVER invoke remove_element_by_id"
    );

    clear_active_overlay_stack();
}

// =============================================================================
// FM-PRT-6 (VDOM): Exhaustive OverlayBranchContext registration & upward
//                  propagation into outer Dialog
// =============================================================================

#[component]
fn DialogWithAllNestedOverlaysHarness(
    outer_dialog_rt: Slot<DialogRuntime>,
    menu_root_ctx: Slot<MenuRootContext>,
    popover_rt: Slot<PopoverRuntime>,
    nested_open: bool,
) -> Element {
    rsx! {
        DialogRoot {
            id: Some("outer-dlg".to_string()),
            default_open: true,
            DialogPortal {
                DialogBackdrop { id: Some("outer-dlg-overlay".to_string()) }
                DialogPopup {
                    id: Some("outer-dlg-content".to_string()),

                    // 1. Popover -> Select (3-level forwarding!)
                    PopoverRoot {
                        id: Some("inner-pop".to_string()),
                        default_open: nested_open,
                        PopoverTrigger { "Open Pop" }
                        PopoverPortal {
                            PopoverPositioner { PopoverPopup {
                                id: Some("inner-pop-content".to_string()),
                                SelectRoot {
                                    id: Some("grandchild-sel".to_string()),
                                    open: nested_open,
                                    SelectTrigger { "Sel" }
                                    SelectPortal {
                                        SelectPositioner { SelectPopup {
                                            SelectItem { value: "x".to_string(), "X" }
                                        } }
                                    }
                                }
                            } }
                        }
                        CapturePopoverRuntime { slot: popover_rt }
                    }

                    // 2. DatePicker
                    DatePickerRoot {
                        id: Some("inner-dp".to_string()),
                        default_open: nested_open,
                        DatePickerTrigger { "DP" }
                        DatePickerPortal {
                            DatePickerContent {
                                id: Some("inner-dp-content".to_string()),
                                "DP Body"
                            }
                        }
                    }

                    // 3. DateRangePicker
                    DateRangePickerRoot {
                        id: Some("inner-drp".to_string()),
                        default_open: nested_open,
                        DateRangePickerTrigger { "DRP" }
                        DateRangePickerPortal {
                            DateRangePickerContent {
                                id: Some("inner-drp-content".to_string()),
                                "DRP Body"
                            }
                        }
                    }

                    // 4. Menu + SubMenu
                    MenuRoot {
                        open: Some(nested_open),
                        modal: false,
                        MenuTrigger { "Menu" }
                        MenuPortal {
                            MenuPositioner { MenuPopup {
                                id: Some("inner-menu-content".to_string()),
                                MenuItem { "Root Item" }
                                MenuSubmenuRoot {
                                    open: Some(nested_open),
                                    MenuSubmenuTrigger { "More" }
                                    MenuPortal {
                                        MenuPositioner { MenuPopup {
                                            id: Some("inner-sub-content".to_string()),
                                            MenuItem { "Sub Item" }
                                        } }
                                    }
                                }
                            } }
                        }
                        CaptureMenuRoot { slot: menu_root_ctx }
                    }

                    // 5. Combobox
                    ComboboxRoot {
                        id: Some("inner-cbx".to_string()),
                        default_open: nested_open,
                        ComboboxInput {}
                        ComboboxPortal {
                            ComboboxPositioner { ComboboxPopup {
                                id: Some("inner-cbx-content".to_string()),
                                ComboboxItem { value: "k".to_string(), "K" }
                            } }
                        }
                    }

                    // 6. Tooltip
                    TooltipRoot {
                        id: Some("inner-tt".to_string()),
                        default_open: nested_open,
                        TooltipTrigger { "TT" }
                        TooltipPortal {
                            TooltipPositioner { TooltipPopup {
                                id: Some("inner-tt-content".to_string()),
                                "TT Body"
                            } }
                        }
                    }

                    // 7. PreviewCard
                    PreviewCardRoot {
                        id: Some("inner-hc".to_string()),
                        default_open: nested_open,
                        PreviewCardTrigger { "HC" }
                        PreviewCardPortal {
                            PreviewCardPositioner { PreviewCardPopup {
                                id: Some("inner-hc-content".to_string()),
                                "HC Body"
                            } }
                        }
                    }

                    // 8. Nested Dialog
                    DialogRoot {
                        id: Some("inner-dlg".to_string()),
                        default_open: nested_open,
                        DialogPortal {
                            DialogBackdrop {
                                id: Some("inner-dlg-overlay".to_string()),
                                force_render: true,
                            }
                            DialogPopup {
                                id: Some("inner-dlg-content".to_string()),
                                "Nested Dialog"
                            }
                        }
                    }
                }
            }
            CaptureDialogRuntime { slot: outer_dialog_rt }
        }
    }
}

#[test]
fn fm_prt_6_all_nested_overlays_register_full_branch_triples_and_propagate_upward() {
    clear_active_overlay_stack();
    let outer_dlg_slot = Slot::new();
    let menu_slot = Slot::new();
    let popover_slot = Slot::new();

    let mut dom = VirtualDom::new_with_props(
        DialogWithAllNestedOverlaysHarness,
        DialogWithAllNestedOverlaysHarnessProps {
            outer_dialog_rt: outer_dlg_slot.clone(),
            menu_root_ctx: menu_slot.clone(),
            popover_rt: popover_slot.clone(),
            nested_open: true,
        },
    );
    dom.rebuild_in_place();
    flush_vdom(&mut dom);

    let outer_dlg = outer_dlg_slot.get().expect("outer dialog runtime");
    let menu_root = menu_slot.get().expect("menu root context");
    let pop_rt = popover_slot.get().expect("popover runtime");

    let sel_content = ScopeHandle::root("select")
        .child("grandchild-sel")
        .qualify("content");
    let sel_positioner = ScopeHandle::root("select")
        .child("grandchild-sel")
        .qualify("positioner");
    let expected_in_outer = vec![
        // Popover [content, positioner, portal]
        "inner-pop-content".to_string(),
        ScopeHandle::root("popover")
            .child("inner-pop")
            .qualify("positioner"),
        ScopeHandle::root("popover")
            .child("inner-pop")
            .qualify("portal"),
        // Grandchild Select forwarded upward through Popover!
        sel_content.clone(),
        sel_positioner.clone(),
        // DatePicker [content, wrapper, portal]
        "inner-dp-content".to_string(),
        "inner-dp-content-wrapper".to_string(),
        ScopeHandle::root("popover")
            .child(
                ScopeHandle::root("date-picker")
                    .child("inner-dp")
                    .qualify("popover"),
            )
            .qualify("portal"),
        // DateRangePicker [content, wrapper, portal]
        "inner-drp-content".to_string(),
        "inner-drp-content-wrapper".to_string(),
        ScopeHandle::root("popover")
            .child(
                ScopeHandle::root("date-range-picker")
                    .child("inner-drp")
                    .qualify("popover"),
            )
            .qualify("portal"),
        // Menu + SubMenu content
        "inner-menu-content".to_string(),
        "inner-sub-content".to_string(),
        // Combobox [content, positioner]
        "inner-cbx-content".to_string(),
        ScopeHandle::root("inner-cbx").qualify("positioner"),
        // Tooltip [content, positioner, portal]
        "inner-tt-content".to_string(),
        ScopeHandle::root("tooltip")
            .child("inner-tt")
            .qualify("positioner"),
        ScopeHandle::root("tooltip")
            .child("inner-tt")
            .qualify("portal"),
        // PreviewCard [content, positioner, portal]
        "inner-hc-content".to_string(),
        ScopeHandle::root("preview-card")
            .child("inner-hc")
            .qualify("positioner"),
        ScopeHandle::root("preview-card")
            .child("inner-hc")
            .qualify("portal"),
        // Nested Dialog [content, overlay, portal]
        "inner-dlg-content".to_string(),
        "inner-dlg-overlay".to_string(),
        ScopeHandle::root("dialog")
            .child("inner-dlg")
            .qualify("portal"),
    ];

    dom.in_scope(dioxus::core::ScopeId::ROOT, || {
        let dlg_branches = outer_dlg.branches();

        for expected in &expected_in_outer {
            assert!(
                dlg_branches.contains(expected),
                "expected `{expected}` in outer Dialog branches: {dlg_branches:?}"
            );
        }

        // Menu's own wrapper + portal AND submenu's wrapper + portal must also be present
        let menu_wrapper = menu_root.root_surface.current_wrapper_id();
        let menu_portal = format!("{}-portal", menu_root.root_surface.surface_key);
        assert!(
            dlg_branches.contains(&menu_wrapper),
            "expected menu wrapper `{menu_wrapper}` in outer Dialog branches: {dlg_branches:?}"
        );
        assert!(
            dlg_branches.contains(&menu_portal),
            "expected menu portal `{menu_portal}` in outer Dialog branches: {dlg_branches:?}"
        );

        // MenuSurfaceRuntime itself must have submenu content registered in its `branches`!
        let menu_branches = menu_root.root_surface.branches();
        assert!(
            menu_branches.iter().any(|b| b == "inner-sub-content"),
            "expected submenu content in MenuSurfaceRuntime.branches(): {menu_branches:?}"
        );

        // Popover itself must have grandchild Select branches too
        let pop_branches = pop_rt.branches();
        assert!(
            pop_branches.contains(&sel_positioner),
            "expected grandchild select positioner in Popover branches: {pop_branches:?}"
        );
    });

    drop(dom);
    assert!(
        active_overlay_layers_snapshot().is_empty(),
        "dropping nested overlays must clean up ACTIVE_OVERLAY_LAYERS, left: {:?}",
        active_overlay_layers_snapshot()
    );
}

// =============================================================================
// Native Blitz DOM Proofs (`FM-PRT-1`, `FM-PRT-3`, `FM-PRT-4`, `FM-PRT-5`, `FM-PRT-6`)
// =============================================================================
