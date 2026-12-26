use dioxus::prelude::*;
use monoxus::foundation::{
    overlay::{PortalHost, PortalOp, take_portal_ops},
    shared::ScopeHandle,
};
use monoxus_dom_menus::menu::{
    MenuItem, MenuPopup, MenuPortal, MenuPositioner, MenuRoot, MenuSubmenuRoot, MenuSubmenuTrigger,
    MenuTrigger,
};
use monoxus_dom_overlays::{
    preview_card::{PreviewCardPopup, PreviewCardPositioner, PreviewCardPortal, PreviewCardRoot, PreviewCardTrigger},
    tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipRoot, TooltipTrigger},
};
use monoxus_dom_overlays_core::{
    dialog::{
        DialogPopup, DialogMode, DialogOutsideInteractionPolicy, DialogBackdrop,
        DialogPortal, DialogRoot, DialogTrigger,
    },
    popover::{PopoverPopup, PopoverPositioner, PopoverPortal, PopoverRoot, PopoverTrigger},
};
use monoxus_dom_select::{
    combobox::{ComboboxPopup, ComboboxPositioner, ComboboxInput, ComboboxItem, ComboboxPortal, ComboboxRoot},
    select::{SelectPopup, SelectPositioner, SelectItem, SelectPortal, SelectRoot, SelectTrigger},
};

use crate::common::native_fixture::*;
use crate::common::vdom::clear_active_overlay_stack;
use super::fixtures::*;


fn parent_element_id_of(
    harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    selector: &str,
) -> Option<String> {
    let node_id = harness.query(selector)?;
    let parent_id = harness.base().get_node(node_id)?.parent?;
    harness
        .base()
        .get_node(parent_id)?
        .element_data()?
        .attr(blitz_dom::local_name!("id"))
        .map(str::to_string)
}

fn find_node_by_exact_id(
    harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    target_id: &str,
) -> Option<blitz_dom::NodeId> {
    harness.query_all("[id]").into_iter().find(|&nid| {
        harness
            .base()
            .get_node(nid)
            .and_then(|n| n.element_data())
            .and_then(|el| el.attr(blitz_dom::local_name!("id")))
            == Some(target_id)
    })
}

fn attr_of_node(
    harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    node_id: blitz_dom::NodeId,
    attr_name: &str,
) -> Option<String> {
    harness
        .base()
        .get_node(node_id)?
        .element_data()?
        .attrs()
        .iter()
        .find(|a| &*a.name.local == attr_name)
        .map(|a| a.value.clone())
}

fn has_attr_by_id(
    harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
    target_id: &str,
    attr_name: &str,
) -> bool {
    let Some(node_id) = find_node_by_exact_id(harness, target_id) else {
        return false;
    };
    attr_of_node(harness, node_id, attr_name).is_some()
}

/// FM-PRT-1 & FM-PRT-5 (Native Blitz DOM): Verify all 7 `*Portal` components emit
/// permanent `[data-portal-anchor]` outer wrappers (both closed and open), inner
/// `#{pid}[data-portal-host="default"]`, and that `SelectPortal`/`ComboboxPortal`
/// with `PortalHost::Inline` or `disabled: true` emit `data-portal-teleported="false"`.
#[test]
fn fm_prt_1_and_5_native_dom_anchor_and_inline_disabled_attributes() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();

    fn app() -> Element {
        let mut open = use_signal(|| false);
        rsx! {
            div { id: "prt1-native-root",
                button {
                    id: "toggle-all",
                    style: "width: 100px; height: 30px;",
                    onclick: move |_| open.toggle(),
                    "Toggle"
                }
                if open() {
                    div { AllSevenPortalsHarness { open: true, host: None } }
                } else {
                    section { AllSevenPortalsHarness { open: false, host: None } }
                }

                // FM-PRT-5 inline & disabled SelectPortal + ComboboxPortal
                SelectRoot {
                    id: Some("n5-sel-inline".to_string()),
                    open: true,
                    modal: false,
                    SelectTrigger { "SelInline" }
                    SelectPortal {
                        host: Some(PortalHost::inline()),
                        SelectPositioner {
                            align_item_with_trigger: false,
                            SelectPopup {
                                SelectItem { value: "a".to_string(), "A" }
                            }
                        }
                    }
                }
                SelectRoot {
                    id: Some("n5-sel-disabled".to_string()),
                    open: true,
                    modal: false,
                    SelectTrigger { "SelDis" }
                    SelectPortal {
                        host: Some(PortalHost::default_host()),
                        disabled: true,
                        SelectPositioner {
                            align_item_with_trigger: false,
                            SelectPopup {
                                SelectItem { value: "a".to_string(), "A" }
                            }
                        }
                    }
                }
                ComboboxRoot {
                    id: Some("n5-cbx-disabled".to_string()),
                    default_open: true,
                    ComboboxInput {}
                    ComboboxPortal {
                        host: Some(PortalHost::default_host()),
                        disabled: true,
                        ComboboxPositioner { ComboboxPopup {
                            id: Some("n5-cbx-dis-content".to_string()),
                            ComboboxItem { value: "a".to_string(), "A" }
                        } }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(app);
    drain_polls_and_resolve(&mut harness);

    // Closed AllSevenPortalsHarness still renders all 7 [data-portal-anchor] elements
    // as phrasing <span> wrappers (HTML5 §4.4.1 / §3.2.5.2.5 inline <p> SSR parity).
    let closed_anchors = harness.query_all("#parent-p [data-portal-anchor]");
    assert_eq!(
        closed_anchors.len(),
        7,
        "all 7 closed portals must render permanent [data-portal-anchor] inside #parent-p"
    );
    for &anchor_id in &closed_anchors {
        let tag = harness
            .base()
            .get_node(anchor_id)
            .and_then(|n| n.element_data())
            .expect("portal anchor must be an element")
            .name
            .local
            .clone();
        assert_eq!(
            tag,
            blitz_dom::local_name!("span"),
            "data-portal-anchor must be a phrasing <span>, not <{tag}>"
        );
    }
    assert!(
        harness.query_all("#parent-p [data-portal-host]").is_empty(),
        "closed portals must not mount inner [data-portal-host]"
    );

    // Verify FM-PRT-5 DOM attributes on inline & disabled SelectPortal + ComboboxPortal.
    let sel_inline_pid = format!(
        "{}-portal-root",
        ScopeHandle::root("select")
            .child("n5-sel-inline")
            .qualify("content")
    );
    let sel_inline_node = find_node_by_exact_id(&harness, &sel_inline_pid)
        .expect("inline SelectPortal root node must exist");
    assert_eq!(
        attr_of_node(&harness, sel_inline_node, "data-portal-host").as_deref(),
        Some("inline")
    );
    assert_eq!(
        attr_of_node(&harness, sel_inline_node, "data-portal-disabled").as_deref(),
        Some("false")
    );
    assert_eq!(
        attr_of_node(&harness, sel_inline_node, "data-portal-teleported").as_deref(),
        Some("false")
    );

    let sel_dis_pid = format!(
        "{}-portal-root",
        ScopeHandle::root("select")
            .child("n5-sel-disabled")
            .qualify("content")
    );
    let sel_dis_node = find_node_by_exact_id(&harness, &sel_dis_pid)
        .expect("disabled SelectPortal root node must exist");
    assert_eq!(
        attr_of_node(&harness, sel_dis_node, "data-portal-disabled").as_deref(),
        Some("true")
    );
    assert_eq!(
        attr_of_node(&harness, sel_dis_node, "data-portal-teleported").as_deref(),
        Some("false")
    );

    assert_eq!(
        harness
            .attr("#n5-cbx-dis-content-portal-root", "data-portal-disabled")
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        harness
            .attr("#n5-cbx-dis-content-portal-root", "data-portal-teleported")
            .as_deref(),
        Some("false")
    );

    // Toggle open -> 7 [data-portal-anchor] stay inside #parent-p while all 7 open
    // [data-portal-host="default"] teleport into the document-level default portal host (#main).
    click_and_pump(&mut harness, "#toggle-all");
    let anchors_in_parent = harness.query_all("#parent-p [data-portal-anchor]");
    assert_eq!(
        anchors_in_parent.len(),
        7,
        "all 7 [data-portal-anchor] placeholders must remain inside #parent-p"
    );
    let open_hosts = harness.query_all("#main [data-portal-host=\"default\"]");
    assert_eq!(
        open_hosts.len(),
        7,
        "all 7 open portals must mount [data-portal-host=\"default\"] under #main"
    );

    drop(harness);
    clear_active_overlay_stack();
}

/// FM-PRT-3 & FM-PRT-4: Adjacent sibling conditional mount stays inside parent `P`,
/// and branch-swap unmount (`if cond { Portal } else { Fallback }`) mounts `#fallback`
/// cleanly inside `P` with zero panic and proper teleport/remove lifecycle.
#[test]
fn fm_prt_3_and_4_native_adjacent_sibling_and_branch_swap_unmount() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();
    let _rec = PortalRecorderGuard::start();

    let expected_portal_id = ScopeHandle::root("dialog")
        .child("swap-dlg")
        .qualify("portal");

    fn app() -> Element {
        let mut show_sibling = use_signal(|| false);
        let mut show_portal = use_signal(|| true);

        rsx! {
            div { id: "app-root",
                button {
                    id: "toggle-sibling",
                    style: "width: 100px; height: 30px;",
                    onclick: move |_| show_sibling.toggle(),
                    "Toggle Sibling"
                }
                button {
                    id: "toggle-portal",
                    style: "width: 100px; height: 30px;",
                    onclick: move |_| show_portal.toggle(),
                    "Toggle Portal"
                }
                div { id: "portal-parent-p",
                    if show_portal() {
                        DialogRoot {
                            id: Some("swap-dlg".to_string()),
                            default_open: true,
                            mode: Some(DialogMode::NonModal),
                            DialogPortal {
                                DialogPopup {
                                    id: Some("swap-dlg-content".to_string()),
                                    outside_interaction: Some(DialogOutsideInteractionPolicy::alert_default()),
                                    style: Some("width: 160px; height: 60px;".to_string()),
                                    "Swappable Dialog"
                                }
                            }
                        }
                    } else {
                        div {
                            id: "fallback-node",
                            style: "width: 120px; height: 30px;",
                            "Fallback"
                        }
                    }
                    if show_sibling() {
                        span { id: "adj-sibling", "Adjacent Sibling" }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(app);
    drain_polls_and_resolve(&mut harness);

    assert!(harness.query("#swap-dlg-content").is_some());
    assert!(harness.query("#adj-sibling").is_none());
    let initial_ops = take_portal_ops();
    assert!(
        initial_ops.iter().any(|op| matches!(
            op,
            PortalOp::Teleport {
                element_id,
                host_id: None
            } if element_id == &expected_portal_id
        )),
        "expected initial default teleport for {expected_portal_id}, got {initial_ops:?}"
    );

    // FM-PRT-3: Mount adjacent sibling while portal is OPEN; must stay in #portal-parent-p.
    click_and_pump(&mut harness, "#toggle-sibling");
    assert!(harness.query("#adj-sibling").is_some());
    assert_eq!(
        parent_element_id_of(&harness, "#adj-sibling").as_deref(),
        Some("portal-parent-p"),
        "adjacent sibling must mount inside parent P"
    );

    // FM-PRT-4: Branch-swap true -> false while portal is OPEN.
    click_and_pump(&mut harness, "#toggle-portal");
    assert!(
        harness.query("#swap-dlg-content").is_none(),
        "old portal content must be unmounted after branch swap"
    );
    assert!(
        harness.query("#fallback-node").is_some(),
        "fallback node must mount after branch swap"
    );
    assert_eq!(
        parent_element_id_of(&harness, "#fallback-node").as_deref(),
        Some("portal-parent-p"),
        "fallback node must mount inside parent P"
    );
    let swap_out_ops = take_portal_ops();
    assert!(
        swap_out_ops.iter().any(|op| matches!(
            op,
            PortalOp::Remove { element_id } if element_id == &expected_portal_id
        )),
        "branch-swap unmount must remove teleported portal node, got {swap_out_ops:?}"
    );

    // Branch-swap false -> true: re-mounts and re-teleports cleanly.
    click_and_pump(&mut harness, "#toggle-portal");
    assert!(harness.query("#swap-dlg-content").is_some());
    assert!(harness.query("#fallback-node").is_none());
    let swap_back_ops = take_portal_ops();
    assert!(
        swap_back_ops.iter().any(|op| matches!(
            op,
            PortalOp::Teleport {
                element_id,
                host_id: None
            } if element_id == &expected_portal_id
        )),
        "branch-swap back to true must re-teleport portal node, got {swap_back_ops:?}"
    );

    drop(harness);
    clear_active_overlay_stack();
}

/// FM-PRT-6 (Native Blitz): Modal `Dialog` containing nested `Popover`, `Menu` (+ submenu),
/// and nested `Dialog`:
/// - Background sibling outside modal dialog gets `inert` + `aria-hidden="true"`.
/// - Nested overlay portal/wrapper/content nodes stay EXEMPT from `inert`/`aria-hidden="true"`.
/// - Interacting inside nested overlay keeps outer `Dialog` open.
/// - `Escape` dismisses ONLY the innermost overlay while outer `Dialog` remains open,
///   and a subsequent `Escape` dismisses outer `Dialog`.
#[test]
fn fm_prt_6_native_modal_dialog_shield_exemption_and_innermost_escape() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();

    fn app() -> Element {
        let mut outer_open = use_signal(|| true);
        let mut pop_open = use_signal(|| false);
        let mut menu_open = use_signal(|| false);
        let mut sub_open = use_signal(|| false);
        let mut inner_dlg_open = use_signal(|| false);
        let mut inner_clicks = use_signal(|| 0usize);

        rsx! {
            div { id: "page-root", style: "padding: 20px;",
                div { id: "bg-sibling", style: "width: 100px; height: 30px;", "Background" }

                DialogRoot {
                    id: Some("n6-outer".to_string()),
                    open: outer_open(),
                    on_open_change: move |v| outer_open.set(v),
                    DialogTrigger { id: Some("n6-outer-trigger".to_string()), "Open Outer" }
                    DialogPortal {
                        DialogBackdrop { id: Some("n6-outer-overlay".to_string()) }
                        DialogPopup {
                            id: Some("n6-outer-content".to_string()),
                            style: Some("width: 400px; height: 300px; display: block;".to_string()),

                            span {
                                id: "click-count",
                                "data-clicks": "{inner_clicks}",
                                "{inner_clicks}"
                            }

                            PopoverRoot {
                                id: Some("n6-pop".to_string()),
                                open: pop_open(),
                                on_open_change: move |v| pop_open.set(v),
                                PopoverTrigger {
                                    id: Some("n6-pop-trigger".to_string()),
                                    style: Some("width: 100px; height: 28px; display: block;".to_string()),
                                    "PopTrig"
                                }
                                PopoverPortal {
                                    PopoverPositioner {
                                        id: Some("n6-pop-positioner".to_string()),
                                        PopoverPopup {
                                            id: Some("n6-pop-content".to_string()),
                                            style: Some("width: 160px; height: 60px; display: block;".to_string()),
                                            button {
                                                id: "n6-pop-btn",
                                                style: "width: 80px; height: 28px; display: block;",
                                                onclick: move |_| inner_clicks += 1,
                                                "Pop Action"
                                            }
                                        }
                                    }
                                }
                            }

                            MenuRoot {
                                open: Some(menu_open()),
                                on_open_change: move |v| {
                                    menu_open.set(v);
                                    sub_open.set(v);
                                },
                                modal: false,
                                MenuTrigger {
                                    id: Some("n6-menu-trigger".to_string()),
                                    style: Some("width: 100px; height: 28px; display: block;".to_string()),
                                    "MenuTrig"
                                }
                                MenuPortal {
                                    MenuPositioner { MenuPopup {
                                        id: Some("n6-menu-content".to_string()),
                                        style: Some("width: 160px; height: 80px; display: block;".to_string()),
                                        MenuItem {
                                            id: Some("n6-menu-item".to_string()),
                                            close_on_select: false,
                                            on_select: move |_| inner_clicks += 1,
                                            "Menu Action"
                                        }
                                        MenuSubmenuRoot {
                                            open: Some(sub_open()),
                                            on_open_change: move |v| sub_open.set(v),
                                            MenuSubmenuTrigger { "More" }
                                            MenuPortal {
                                                MenuPositioner { MenuPopup {
                                                    id: Some("n6-sub-content".to_string()),
                                                    style: Some("width: 140px; height: 60px; display: block;".to_string()),
                                                    MenuItem {
                                                        id: Some("n6-sub-item".to_string()),
                                                        "Sub Action"
                                                    }
                                                } }
                                            }
                                        }
                                    } }
                                }
                            }

                            DialogRoot {
                                id: Some("n6-inner-dlg".to_string()),
                                open: inner_dlg_open(),
                                on_open_change: move |v| inner_dlg_open.set(v),
                                DialogTrigger {
                                    id: Some("n6-inner-dlg-trigger".to_string()),
                                    style: Some("width: 100px; height: 28px; display: block;".to_string()),
                                    "Open Inner Dlg"
                                }
                                DialogPortal {
                                    DialogBackdrop { id: Some("n6-inner-dlg-overlay".to_string()) }
                                    DialogPopup {
                                        id: Some("n6-inner-dlg-content".to_string()),
                                        style: Some("width: 220px; height: 100px; display: block;".to_string()),
                                        button {
                                            id: "n6-inner-dlg-btn",
                                            style: "width: 90px; height: 28px; display: block;",
                                            onclick: move |_| inner_clicks += 1,
                                            "Inner Dlg Action"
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

    let mut harness = mount_native_scenario(app);
    drain_polls_and_resolve(&mut harness);
    advance_frame_and_pump(&mut harness, 0.02);

    // Background sibling outside modal dialog MUST be shielded (either directly or via its #page-root ancestor
    // once DialogPortal teleports to #main).
    assert!(
        has_attr_by_id(&harness, "bg-sibling", "inert")
            || harness.attr("#bg-sibling", "aria-hidden").as_deref() == Some("true")
            || has_attr_by_id(&harness, "page-root", "inert")
            || harness.attr("#page-root", "aria-hidden").as_deref() == Some("true"),
        "background sibling outside modal dialog must be shielded (directly or via #page-root ancestor)"
    );

    let pop_portal_id = ScopeHandle::root("popover")
        .child("n6-pop")
        .qualify("portal");
    let inner_dlg_portal_id = ScopeHandle::root("dialog")
        .child("n6-inner-dlg")
        .qualify("portal");

    // --- 1. Nested Popover inside Modal Dialog ---
    click_and_pump(&mut harness, "#n6-pop-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#n6-pop-content").is_some());
    for id in [
        pop_portal_id.as_str(),
        "n6-pop-positioner",
        "n6-pop-content",
    ] {
        let nid = find_node_by_exact_id(&harness, id)
            .unwrap_or_else(|| panic!("expected node `{id}` to exist"));
        assert!(
            attr_of_node(&harness, nid, "inert").is_none(),
            "{id} must NOT be inert under outer modal Dialog"
        );
        assert_ne!(
            attr_of_node(&harness, nid, "aria-hidden").as_deref(),
            Some("true"),
            "{id} must NOT be aria-hidden under outer modal Dialog"
        );
    }
    // Clicking inside nested Popover must NOT dismiss outer Dialog.
    click_and_pump(&mut harness, "#n6-pop-btn");
    assert!(harness.query("#n6-outer-content").is_some());
    assert_eq!(
        harness.attr("#click-count", "data-clicks").as_deref(),
        Some("1")
    );

    // Escape dismisses ONLY nested Popover; outer Dialog stays OPEN.
    focus_node(&mut harness, "#n6-pop-content");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert!(
        harness.query("#n6-pop-content").is_none(),
        "Escape must dismiss nested Popover"
    );
    assert!(
        harness.query("#n6-outer-content").is_some(),
        "outer Dialog must remain OPEN after nested Popover handles Escape"
    );

    // --- 2. Nested Menu + SubMenu inside Modal Dialog ---
    click_and_pump(&mut harness, "#n6-menu-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#n6-menu-content").is_some());
    assert!(harness.query("#n6-sub-content").is_some());
    for id in ["n6-menu-content", "n6-sub-content"] {
        let nid = find_node_by_exact_id(&harness, id)
            .unwrap_or_else(|| panic!("expected node `{id}` to exist"));
        assert!(
            attr_of_node(&harness, nid, "inert").is_none(),
            "{id} must NOT be inert under outer modal Dialog"
        );
        assert_ne!(
            attr_of_node(&harness, nid, "aria-hidden").as_deref(),
            Some("true"),
            "{id} must NOT be aria-hidden under outer modal Dialog"
        );
    }
    // Escape dismisses ONLY nested Menu tree; outer Dialog stays OPEN.
    focus_node(&mut harness, "#n6-menu-content");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    for _ in 0..6 {
        advance_frame_and_pump(&mut harness, 0.02);
    }
    assert!(
        harness.query("#n6-menu-content").is_none(),
        "Escape must dismiss nested Menu"
    );
    assert!(
        harness.query("#n6-outer-content").is_some(),
        "outer Dialog must remain OPEN after nested Menu handles Escape"
    );

    // --- 3. Nested Dialog inside Modal Dialog ---
    click_and_pump(&mut harness, "#n6-inner-dlg-trigger");
    advance_frame_and_pump(&mut harness, 0.02);
    assert!(harness.query("#n6-inner-dlg-content").is_some());
    for id in [inner_dlg_portal_id.as_str(), "n6-inner-dlg-content"] {
        let nid = find_node_by_exact_id(&harness, id)
            .unwrap_or_else(|| panic!("expected node `{id}` to exist"));
        assert!(
            attr_of_node(&harness, nid, "inert").is_none(),
            "{id} must NOT be inert under outer modal Dialog"
        );
        assert_ne!(
            attr_of_node(&harness, nid, "aria-hidden").as_deref(),
            Some("true"),
            "{id} must NOT be aria-hidden under outer modal Dialog"
        );
    }
    // Interacting inside nested Dialog keeps outer Dialog open.
    click_and_pump(&mut harness, "#n6-inner-dlg-btn");
    assert!(harness.query("#n6-outer-content").is_some());
    assert_eq!(
        harness.attr("#click-count", "data-clicks").as_deref(),
        Some("2")
    );

    // Escape dismisses ONLY nested Dialog; outer Dialog stays OPEN.
    focus_node(&mut harness, "#n6-inner-dlg-content");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#n6-inner-dlg-content").is_none(),
        "Escape must dismiss nested Dialog"
    );
    assert!(
        harness.query("#n6-outer-content").is_some(),
        "outer Dialog must remain OPEN after nested Dialog handles Escape"
    );

    // Second Escape now dismisses outer Dialog.
    focus_node(&mut harness, "#n6-outer-content");
    send_key_and_pump(&mut harness, Key::Named(NamedKey::Escape), Code::Escape);
    advance_frame_and_pump(&mut harness, 0.05);
    assert!(
        harness.query("#n6-outer-content").is_none(),
        "second Escape must dismiss outer Dialog"
    );

    drop(harness);
    clear_active_overlay_stack();
}

#[test]
fn p1_dec_09a_rtl_direction_provider_propagates_dir_to_portals_and_overlay_contents() {
    use monoxus::foundation::shared::{Direction, DirectionProvider};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();

    #[component]
    fn RtlAndDefaultPortalScenario() -> Element {
        rsx! {
            div { id: "dir-test-root",
                DirectionProvider {
                    dir: Direction::Rtl,
                    DialogRoot {
                        id: Some("rtl-dlg".to_string()),
                        default_open: true,
                        DialogPortal {
                            DialogPopup { id: Some("rtl-dlg-content".to_string()), "RTL Dialog" }
                        }
                    }
                    PopoverRoot {
                        id: Some("rtl-pop".to_string()),
                        default_open: true,
                        modal: false,
                        PopoverTrigger { "RTL Pop Trigger" }
                        PopoverPortal {
                            PopoverPositioner { PopoverPopup { id: Some("rtl-pop-content".to_string()), "RTL Popover" } }
                        }
                    }
                    TooltipRoot {
                        id: Some("rtl-tt".to_string()),
                        default_open: true,
                        TooltipTrigger { "RTL Tip Trigger" }
                        TooltipPortal {
                            TooltipPositioner { TooltipPopup { id: Some("rtl-tt-content".to_string()), "RTL Tooltip" } }
                        }
                    }
                }
                // Outside any DirectionProvider: `dir` must be omitted so DOM inheritance wins.
                DialogRoot {
                    id: Some("plain-dlg".to_string()),
                    default_open: true,
                    DialogPortal {
                        DialogPopup { id: Some("plain-dlg-content".to_string()), "Plain Dialog" }
                    }
                }
            }
        }
    }

    let mut harness = mount_native_scenario(RtlAndDefaultPortalScenario);
    advance_frame_and_pump(&mut harness, 0.02);

    let rtl_dlg_portal = ScopeHandle::root("dialog")
        .child("rtl-dlg")
        .qualify("portal");
    let rtl_pop_portal = ScopeHandle::root("popover")
        .child("rtl-pop")
        .qualify("portal");
    let rtl_tt_portal = ScopeHandle::root("tooltip")
        .child("rtl-tt")
        .qualify("portal");
    let plain_dlg_portal = ScopeHandle::root("dialog")
        .child("plain-dlg")
        .qualify("portal");

    for id in [
        rtl_dlg_portal.as_str(),
        "rtl-dlg-content",
        rtl_pop_portal.as_str(),
        "rtl-pop-content",
        rtl_tt_portal.as_str(),
        "rtl-tt-content",
    ] {
        let nid = find_node_by_exact_id(&harness, id)
            .unwrap_or_else(|| panic!("expected RTL node `{id}` to be mounted"));
        assert_eq!(
            attr_of_node(&harness, nid, "dir").as_deref(),
            Some("rtl"),
            "P1-DEC-09a: `{id}` must propagate dir=\"rtl\" from DirectionProvider"
        );
    }

    for id in [plain_dlg_portal.as_str(), "plain-dlg-content"] {
        let nid = find_node_by_exact_id(&harness, id)
            .unwrap_or_else(|| panic!("expected non-provider node `{id}` to be mounted"));
        assert_eq!(
            attr_of_node(&harness, nid, "dir"),
            None,
            "P1-DEC-09a: `{id}` outside DirectionProvider must omit dir attribute"
        );
    }

    drop(harness);
    clear_active_overlay_stack();
}

/// Regression for `/docs/components/preview-card` direct SSR `HydrationMismatch`:
/// Inline `<p>` containing closed `PreviewCard`, `Tooltip`, and `Popover` must emit
/// only phrasing elements (`<a>`, `<button>`, `<span data-portal-anchor="">`) with
/// zero `<div>` descendants inside `<p>` so HTML5 parsing never auto-closes `<p>`.
#[test]
fn inline_paragraph_closed_portals_emit_phrasing_span_anchor_with_zero_div() {
    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear_active_overlay_stack();

    fn inline_paragraph_app() -> Element {
        rsx! {
            p { id: "inline-portal-p",
                "Hover or focus "
                PreviewCardRoot {
                    id: Some("inline-hc".to_string()),
                    PreviewCardTrigger {
                        href: "https://github.com/dioxuslabs",
                        "@monoxus"
                    }
                    PreviewCardPortal {
                        PreviewCardPositioner { PreviewCardPopup {
                            id: Some("inline-hc-content".to_string()),
                            div { "PreviewCard popup body" }
                        } }
                    }
                }
                " or "
                TooltipRoot {
                    id: Some("inline-tt".to_string()),
                    TooltipTrigger { "Tip" }
                    TooltipPortal {
                        TooltipPositioner { TooltipPopup {
                            id: Some("inline-tt-content".to_string()),
                            "Tooltip body"
                        } }
                    }
                }
                " or "
                PopoverRoot {
                    id: Some("inline-pop".to_string()),
                    PopoverTrigger { "Pop" }
                    PopoverPortal {
                        PopoverPositioner { PopoverPopup {
                            id: Some("inline-pop-content".to_string()),
                            div { "Popover body" }
                        } }
                    }
                }
                " to inspect package metadata."
            }
        }
    }

    let mut harness = mount_native_scenario(inline_paragraph_app);
    drain_polls_and_resolve(&mut harness);

    assert!(
        harness.query_all("#inline-portal-p div").is_empty(),
        "closed inline portals inside <p> must emit zero <div> elements"
    );

    let anchors = harness.query_all("#inline-portal-p span[data-portal-anchor]");
    assert_eq!(
        anchors.len(),
        3,
        "all 3 closed inline portals inside <p> must emit <span data-portal-anchor>"
    );
    for &anchor_id in &anchors {
        assert_eq!(
            attr_of_node(&harness, anchor_id, "style").as_deref(),
            Some("display: contents;"),
            "span[data-portal-anchor] must preserve display: contents"
        );
    }

    let p_node = harness.node("#inline-portal-p");
    let child_ids = harness
        .base()
        .get_node(p_node)
        .expect("#inline-portal-p must exist")
        .children
        .clone();
    for cid in child_ids {
        if let Some(el) = harness.base().get_node(cid).and_then(|n| n.element_data()) {
            assert!(
                el.name.local == blitz_dom::local_name!("a")
                    || el.name.local == blitz_dom::local_name!("button")
                    || el.name.local == blitz_dom::local_name!("span"),
                "every child element inside <p> must be phrasing content, found <{}>",
                el.name.local
            );
        }
    }

    drop(harness);
    clear_active_overlay_stack();
}
