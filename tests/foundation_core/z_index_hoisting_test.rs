//! Floating Wrapper Z-Index Hoisting & Base UI Positioner Z-Index Test Suite (`FM-ZIX-1`..`FM-ZIX-6`).

use monoxus::foundation::overlay::{
    FloatingLayer, FloatingReadiness, PlacementSide, Rect, Size, normalize_hoisted_z_index,
};

/// FM-ZIX-2 (Pure / Core): `auto` normalizes to `None`, while `0` and `-1` are preserved.
#[test]
fn fm_zix_2_normalize_hoisted_z_index_and_wrapper_style() {
    assert_eq!(normalize_hoisted_z_index(None), None);
    assert_eq!(normalize_hoisted_z_index(Some("")), None);
    assert_eq!(normalize_hoisted_z_index(Some("auto")), None);
    assert_eq!(normalize_hoisted_z_index(Some("AUTO")), None);
    assert_eq!(normalize_hoisted_z_index(Some("0")), Some("0".to_string()));
    assert_eq!(
        normalize_hoisted_z_index(Some("-1")),
        Some("-1".to_string())
    );
    assert_eq!(
        normalize_hoisted_z_index(Some("50")),
        Some("50".to_string())
    );

    let placement = FloatingLayer::new(PlacementSide::Bottom)
        .position(Rect::new(10.0, 20.0, 100.0, 32.0), Size::new(160.0, 80.0));
    assert!(
        !placement
            .wrapper_style(FloatingReadiness::Ready, None)
            .contains("z-index:")
    );
    assert!(
        placement
            .wrapper_style(FloatingReadiness::Ready, Some("0"))
            .contains("z-index: 0;")
    );
    assert!(
        placement
            .wrapper_style(FloatingReadiness::Ready, Some("-1"))
            .contains("z-index: -1;")
    );
    assert!(!FloatingReadiness::wrapper_measuring_style(None).contains("z-index:"));
    assert!(FloatingReadiness::wrapper_measuring_style(Some("50")).contains("z-index: 50;"));
}

#[cfg(feature = "native")]
mod native_z_index_tests {
    use dioxus::prelude::*;
    use monoxus_dom_datetime::{
        date_picker::{DatePickerContent, DatePickerRoot, DatePickerTrigger},
        date_range_picker::{DateRangePickerContent, DateRangePickerRoot, DateRangePickerTrigger},
    };
    use monoxus_dom_menus::menu::{
        MenuItem, MenuPopup, MenuPositioner, MenuRoot, MenuSubmenuRoot, MenuSubmenuTrigger,
        MenuTrigger,
    };
    use monoxus_dom_overlays::{
        preview_card::{
            PreviewCardPopup, PreviewCardPositioner, PreviewCardRoot, PreviewCardTrigger,
        },
        tooltip::{TooltipPopup, TooltipPositioner, TooltipRoot, TooltipTrigger},
    };
    use monoxus_dom_overlays_core::popover::{
        PopoverPopup, PopoverPositioner, PopoverRoot, PopoverTrigger,
    };
    use monoxus_dom_select::{
        combobox::{ComboboxInput, ComboboxItem, ComboboxPopup, ComboboxPositioner, ComboboxRoot},
        select::{SelectItem, SelectPopup, SelectPositioner, SelectRoot, SelectTrigger},
    };

    use crate::common::native_fixture::*;

    fn pump_z_index(harness: &mut blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>) {
        drain_polls_and_resolve(harness);
        advance_frame_and_pump(harness, 0.02);
        drain_polls_and_resolve(harness);
        advance_frame_and_pump(harness, 0.02);
        drain_polls_and_resolve(harness);
    }

    fn node_style(
        harness: &blitz_test_harness::Harness<dioxus_native_dom::DioxusDocument>,
        node_id: blitz_dom::NodeId,
    ) -> String {
        harness
            .base()
            .get_node(node_id)
            .and_then(|n| n.element_data())
            .and_then(|e| e.attr(blitz_dom::local_name!("style")))
            .unwrap_or("")
            .to_string()
    }

    /// FM-ZIX-1: Base UI `*Positioner` layers accept direct stylesheet/inline `z-index`,
    /// while `DatePickerContent` / `DateRangePickerContent` hoist `z-index` onto their wrapper.
    #[test]
    fn fm_zix_1_native_position_static_hoisting_across_all_8_overlays() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        fn app() -> Element {
            rsx! {
                style {
                    ".z-50 {{ z-index: 50; }} .z-40 {{ z-index: 40; }} .z-60 {{ z-index: 60; }} .box {{ width: 120px; height: 32px; display: block; }}"
                }
                div {
                    style: "padding: 40px; display: flex; flex-direction: column; gap: 16px;",

                    // 1. Tooltip (stylesheet .z-50 on Positioner)
                    TooltipRoot {
                        id: Some("zix1-tt".to_string()),
                        default_open: true,
                        TooltipTrigger { class: "box", "TT" }
                        TooltipPositioner {
                            id: Some("zix1-tt-pos".to_string()),
                            class: "z-50",
                            TooltipPopup {
                                id: Some("zix1-tt-content".to_string()),
                                class: "box",
                                "Tooltip body"
                            }
                        }
                    }

                    // 2. Popover (stylesheet .z-50 on Positioner)
                    PopoverRoot {
                        id: Some("zix1-pop".to_string()),
                        default_open: true,
                        PopoverTrigger { class: "box", "Pop" }
                        PopoverPositioner {
                            id: Some("zix1-pop-pos".to_string()),
                            class: "z-50",
                            PopoverPopup {
                                id: Some("zix1-pop-content".to_string()),
                                class: "box",
                                "Popover body"
                            }
                        }
                    }

                    // 3. DatePicker (hoists z-index from DatePickerContent to wrapper)
                    DatePickerRoot {
                        id: Some("zix1-dp".to_string()),
                        default_open: true,
                        DatePickerTrigger { class: "box", "DP" }
                        DatePickerContent {
                            id: Some("zix1-dp-content".to_string()),
                            class: "z-50 box",
                            "DatePicker body"
                        }
                    }

                    // 4. DateRangePicker (hoists z-index from DateRangePickerContent to wrapper)
                    DateRangePickerRoot {
                        id: Some("zix1-drp".to_string()),
                        default_open: true,
                        DateRangePickerTrigger { class: "box", "DRP" }
                        DateRangePickerContent {
                            id: Some("zix1-drp-content".to_string()),
                            class: "z-50 box",
                            "DateRangePicker body"
                        }
                    }

                    // 5. PreviewCard (stylesheet .z-50 on Positioner)
                    PreviewCardRoot {
                        id: Some("zix1-hc".to_string()),
                        default_open: true,
                        PreviewCardTrigger { class: "box", "HC" }
                        PreviewCardPositioner {
                            id: Some("zix1-hc-pos".to_string()),
                            class: "z-50",
                            PreviewCardPopup {
                                id: Some("zix1-hc-content".to_string()),
                                class: "box",
                                "PreviewCard body"
                            }
                        }
                    }

                    // 6. Select (inline z-index: 50 on Positioner)
                    SelectRoot {
                        id: Some("zix1-sel".to_string()),
                        open: true,
                        modal: false,
                        SelectTrigger { class: Some("box".to_string()), "Sel" }
                        SelectPositioner {
                            id: Some("zix1-sel-pos".to_string()),
                            align_item_with_trigger: false,
                            style: Some("z-index: 50;".to_string()),
                            SelectPopup {
                                style: Some("width: 120px; height: 40px;".to_string()),
                                SelectItem { value: "a".to_string(), "Alpha" }
                            }
                        }
                    }

                    // 7. Combobox (stylesheet .z-50 on Positioner)
                    ComboboxRoot {
                        id: Some("zix1-cbx".to_string()),
                        default_open: true,
                        ComboboxInput { class: Some("box".to_string()) }
                        ComboboxPositioner {
                            id: Some("zix1-cbx-pos".to_string()),
                            class: Some("z-50".to_string()),
                            ComboboxPopup {
                                id: Some("zix1-cbx-content".to_string()),
                                class: Some("box".to_string()),
                                ComboboxItem { value: "a".to_string(), "Alpha" }
                            }
                        }
                    }

                    // 8. Menu + MenuSubmenuRoot (stylesheet .z-40 root + .z-60 sub on Positioners)
                    MenuRoot {
                        open: Some(true),
                        modal: false,
                        MenuTrigger { class: Some("box".to_string()), "Menu" }
                        MenuPositioner {
                            id: Some("zix1-menu-pos".to_string()),
                            class: Some("z-40".to_string()),
                            MenuPopup {
                                id: Some("zix1-menu-content".to_string()),
                                class: Some("box".to_string()),
                                MenuItem { "Item 1" }
                                MenuSubmenuRoot {
                                    open: Some(true),
                                    MenuSubmenuTrigger { class: Some("box".to_string()), "Sub" }
                                    MenuPositioner {
                                        id: Some("zix1-sub-pos".to_string()),
                                        class: Some("z-60".to_string()),
                                        MenuPopup {
                                            id: Some("zix1-sub-content".to_string()),
                                            class: Some("box".to_string()),
                                            MenuItem { "Sub Item 1" }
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
        pump_z_index(&mut harness);

        let doc = oxidase::dom::document();
        for id in [
            "zix1-tt-pos",
            "zix1-pop-pos",
            "zix1-dp-content",
            "zix1-drp-content",
            "zix1-hc-pos",
            "zix1-sel-pos",
            "zix1-cbx-pos",
        ] {
            assert_eq!(
                doc.computed_z_index_by_id(id).as_deref(),
                Some("50"),
                "expected computed z-index 50 on #{id}"
            );
        }
        assert_eq!(
            doc.computed_z_index_by_id("zix1-menu-pos").as_deref(),
            Some("40")
        );
        assert_eq!(
            doc.computed_z_index_by_id("zix1-sub-pos").as_deref(),
            Some("60")
        );

        for wid in ["#zix1-dp-content-wrapper", "#zix1-drp-content-wrapper"] {
            let style = harness.attr(wid, "style").unwrap_or_default();
            assert!(
                style.contains("z-index: 50;"),
                "DatePicker/DateRangePicker wrapper {wid} must hoist z-index: 50;, got: {style}"
            );
        }
    }

    /// FM-ZIX-2 (Native): `z-index: auto` vs `0` vs `-1` on `PopoverPositioner`.
    #[test]
    fn fm_zix_2_native_auto_vs_zero_vs_negative() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        fn app() -> Element {
            rsx! {
                PopoverRoot {
                    id: Some("zix2-auto".to_string()),
                    default_open: true,
                    PopoverTrigger { style: "width: 80px; height: 24px;", "Auto" }
                    PopoverPositioner {
                        id: Some("zix2-auto-pos".to_string()),
                        style: "z-index: auto;",
                        PopoverPopup {
                            id: Some("zix2-auto-content".to_string()),
                            style: "width: 100px; height: 40px;",
                            "Auto"
                        }
                    }
                }
                PopoverRoot {
                    id: Some("zix2-zero".to_string()),
                    default_open: true,
                    PopoverTrigger { style: "width: 80px; height: 24px;", "Zero" }
                    PopoverPositioner {
                        id: Some("zix2-zero-pos".to_string()),
                        style: "z-index: 0;",
                        PopoverPopup {
                            id: Some("zix2-zero-content".to_string()),
                            style: "width: 100px; height: 40px;",
                            "Zero"
                        }
                    }
                }
                PopoverRoot {
                    id: Some("zix2-neg".to_string()),
                    default_open: true,
                    PopoverTrigger { style: "width: 80px; height: 24px;", "Neg" }
                    PopoverPositioner {
                        id: Some("zix2-neg-pos".to_string()),
                        style: "z-index: -1;",
                        PopoverPopup {
                            id: Some("zix2-neg-content".to_string()),
                            style: "width: 100px; height: 40px;",
                            "Neg"
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(app);
        pump_z_index(&mut harness);

        let doc = oxidase::dom::document();
        assert_eq!(
            doc.computed_z_index_by_id("zix2-auto-pos").as_deref(),
            Some("auto")
        );
        assert_eq!(
            doc.computed_z_index_by_id("zix2-zero-pos").as_deref(),
            Some("0")
        );
        assert_eq!(
            doc.computed_z_index_by_id("zix2-neg-pos").as_deref(),
            Some("-1")
        );
    }

    /// FM-ZIX-3 (Native): Select & Combobox omit z-index when unset and apply `z-index: 60;` when set on Positioner.
    #[test]
    fn fm_zix_3_native_select_and_combobox_no_hardcoded_50_and_hoist_60() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        fn app() -> Element {
            let mut apply_z60 = use_signal(|| false);
            let mut open_both = use_signal(|| true);
            let pos_style = if apply_z60() {
                Some("z-index: 60;".to_string())
            } else {
                None
            };
            rsx! {
                button {
                    id: "zix3-toggle-z60",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| {
                        apply_z60.set(true);
                        open_both.set(false);
                    },
                    "Set Z60 & Close"
                }
                button {
                    id: "zix3-reopen",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| open_both.set(true),
                    "Reopen"
                }
                SelectRoot {
                    id: Some("zix3-sel".to_string()),
                    open: open_both(),
                    modal: false,
                    SelectTrigger { style: Some("width: 100px; height: 28px;".to_string()), "Sel" }
                    SelectPositioner {
                        id: Some("zix3-sel-pos".to_string()),
                        "data-zix-pos": "",
                        align_item_with_trigger: false,
                        style: pos_style.clone(),
                        SelectPopup {
                            style: Some("width: 120px; height: 40px;".to_string()),
                            SelectItem { value: "a".to_string(), "Alpha" }
                        }
                    }
                }
                ComboboxRoot {
                    id: Some("zix3-cbx".to_string()),
                    open: Some(open_both()),
                    ComboboxInput { style: Some("width: 100px; height: 28px;".to_string()) }
                    ComboboxPositioner {
                        id: Some("zix3-cbx-pos".to_string()),
                        "data-zix-pos": "",
                        style: pos_style,
                        ComboboxPopup {
                            id: Some("zix3-cbx-content".to_string()),
                            style: Some("width: 120px; height: 40px;".to_string()),
                            ComboboxItem { value: "a".to_string(), "Alpha" }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(app);
        pump_z_index(&mut harness);

        let initial_wrappers = harness.query_all("[data-zix-pos]");
        assert_eq!(initial_wrappers.len(), 2);
        for id in &initial_wrappers {
            let style = node_style(&harness, *id);
            assert!(
                !style.contains("z-index: 50;") && !style.contains("z-index:"),
                "unset Select/Combobox must not emit hardcoded z-index: {style}"
            );
        }

        click_and_pump(&mut harness, "#zix3-toggle-z60");
        pump_z_index(&mut harness);
        click_and_pump(&mut harness, "#zix3-reopen");
        pump_z_index(&mut harness);

        let reopened_wrappers = harness.query_all("[data-zix-pos]");
        assert_eq!(reopened_wrappers.len(), 2);
        for id in &reopened_wrappers {
            let style = node_style(&harness, *id);
            assert!(
                style.contains("z-index: 60;"),
                "Select/Combobox Positioner with z-index: 60 must preserve z-index: 60;: {style}"
            );
        }
    }

    /// FM-ZIX-4 (Native): Cold-mount `default_open` + `force_mount` stylesheet resolution on Positioners
    /// reaches `visibility: visible;` (`FloatingReadiness::Ready`) with computed `z-index: 50`.
    #[test]
    fn fm_zix_4_native_cold_mount_default_open_and_force_mount_post_resolve_sync() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        fn app() -> Element {
            rsx! {
                style { ".z-50 {{ z-index: 50; }}" }
                TooltipRoot {
                    id: Some("zix4-tt".to_string()),
                    default_open: true,
                    TooltipTrigger { style: "width: 100px; height: 28px;", "TT" }
                    TooltipPositioner {
                        id: Some("zix4-tt-pos".to_string()),
                        "data-zix-pos": "",
                        class: "z-50",
                        force_mount: true,
                        TooltipPopup {
                            id: Some("zix4-tt-content".to_string()),
                            style: "width: 120px; height: 32px;",
                            "Cold Tooltip"
                        }
                    }
                }
                PopoverRoot {
                    id: Some("zix4-pop".to_string()),
                    default_open: true,
                    PopoverTrigger { style: "width: 100px; height: 28px;", "Pop" }
                    PopoverPositioner {
                        id: Some("zix4-pop-pos".to_string()),
                        "data-zix-pos": "",
                        class: "z-50",
                        force_mount: true,
                        PopoverPopup {
                            id: Some("zix4-pop-content".to_string()),
                            style: "width: 120px; height: 40px;",
                            "Cold Popover"
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(app);
        pump_z_index(&mut harness);

        let wrappers = harness.query_all("[data-zix-pos]");
        assert_eq!(wrappers.len(), 2);
        for id in wrappers {
            let style = node_style(&harness, id);
            assert!(
                style.contains("visibility: visible;"),
                "cold-mount positioner must reach Ready (visibility: visible;): {style}"
            );
        }
        let doc = oxidase::dom::document();
        assert_eq!(
            doc.computed_z_index_by_id("zix4-tt-pos").as_deref(),
            Some("50")
        );
        assert_eq!(
            doc.computed_z_index_by_id("zix4-pop-pos").as_deref(),
            Some("50")
        );
    }

    /// FM-ZIX-5 (Native): Close -> reopen resets stale `z-index` across Popover and Select.
    #[test]
    fn fm_zix_5_native_close_reopen_resets_stale_z_index() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        fn app() -> Element {
            let mut open = use_signal(|| true);
            let mut with_z70 = use_signal(|| true);
            let pos_style = if with_z70() {
                Some("z-index: 70;".to_string())
            } else {
                None
            };
            rsx! {
                button {
                    id: "zix5-close",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| {
                        open.set(false);
                        with_z70.set(false);
                    },
                    "Close"
                }
                button {
                    id: "zix5-open",
                    style: "width: 80px; height: 24px;",
                    onclick: move |_| open.set(true),
                    "Open"
                }
                PopoverRoot {
                    id: Some("zix5-pop".to_string()),
                    open: Some(open()),
                    on_open_change: move |v| open.set(v),
                    PopoverTrigger { style: "width: 80px; height: 24px;", "Trigger" }
                    PopoverPositioner {
                        "data-zix-pos": "",
                        style: pos_style.clone(),
                        PopoverPopup {
                            id: Some("zix5-pop-content".to_string()),
                            style: "width: 120px; height: 40px;",
                            "Body"
                        }
                    }
                }
                SelectRoot {
                    id: Some("zix5-sel".to_string()),
                    open: open(),
                    modal: false,
                    on_open_change: move |v| open.set(v),
                    SelectTrigger { style: Some("width: 80px; height: 24px;".to_string()), "Sel" }
                    SelectPositioner {
                        "data-zix-pos": "",
                        align_item_with_trigger: false,
                        style: pos_style,
                        SelectPopup {
                            style: Some("width: 120px; height: 40px;".to_string()),
                            SelectItem { value: "a".to_string(), "Alpha" }
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(app);
        pump_z_index(&mut harness);

        let open1_wrappers = harness.query_all("[data-zix-pos]");
        assert_eq!(open1_wrappers.len(), 2);
        for id in &open1_wrappers {
            let style = node_style(&harness, *id);
            assert!(
                style.contains("z-index: 70;"),
                "first open must include z-index: 70;: {style}"
            );
        }

        click_and_pump(&mut harness, "#zix5-close");
        advance_frame_and_pump(&mut harness, 0.35);
        pump_z_index(&mut harness);
        assert!(
            harness.query_all("[data-zix-pos]").is_empty(),
            "positioners should unmount on close"
        );

        click_and_pump(&mut harness, "#zix5-open");
        pump_z_index(&mut harness);

        let open2_wrappers = harness.query_all("[data-zix-pos]");
        assert_eq!(open2_wrappers.len(), 2);
        for id in &open2_wrappers {
            let style = node_style(&harness, *id);
            assert!(
                !style.contains("z-index: 70;") && !style.contains("z-index:"),
                "reopened positioner must not retain stale z-index: 70;: {style}"
            );
        }
    }

    /// FM-ZIX-6 (Native): MenuPositioner (`z-40`) + Submenu MenuPositioner (`z-60`) preserve
    /// independent z-index values in BOTH default and `as_child` render branches.
    #[test]
    fn fm_zix_6_native_menu_and_submenu_independent_z_index_default_and_as_child() {
        let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        fn app() -> Element {
            rsx! {
                style { ".z-40 {{ z-index: 40; }} .z-60 {{ z-index: 60; }}" }
                MenuRoot {
                    open: Some(true),
                    modal: false,
                    MenuTrigger { style: Some("width: 100px; height: 28px;".to_string()), "Menu" }
                    MenuPositioner {
                        id: Some("zix6-root-default-pos".to_string()),
                        class: Some("z-40".to_string()),
                        MenuPopup {
                            id: Some("zix6-root-default".to_string()),
                            style: Some("width: 120px; height: 60px;".to_string()),
                            MenuItem { "Item 1" }
                            MenuSubmenuRoot {
                                open: Some(true),
                                MenuSubmenuTrigger { style: Some("width: 100px; height: 24px;".to_string()), "Sub" }
                                MenuPositioner {
                                    id: Some("zix6-sub-default-pos".to_string()),
                                    class: Some("z-60".to_string()),
                                    MenuPopup {
                                        id: Some("zix6-sub-default".to_string()),
                                        style: Some("width: 120px; height: 60px;".to_string()),
                                        MenuItem { "Sub Item 1" }
                                    }
                                }
                            }
                        }
                    }
                }
                MenuRoot {
                    open: Some(true),
                    modal: false,
                    MenuTrigger { style: Some("width: 100px; height: 28px;".to_string()), "Menu2" }
                    MenuPositioner {
                        id: Some("zix6-root-as-child-pos".to_string()),
                        class: Some("z-40".to_string()),
                        MenuPopup {
                            id: Some("zix6-root-as-child".to_string()),
                            style: Some("width: 120px; height: 60px;".to_string()),
                            child: move |attrs: Vec<Attribute>| {
                                rsx! {
                                    div {
                                        ..attrs,
                                        MenuItem { "Item 1" }
                                        MenuSubmenuRoot {
                                            open: Some(true),
                                            MenuSubmenuTrigger { style: Some("width: 100px; height: 24px;".to_string()), "Sub2" }
                                            MenuPositioner {
                                                id: Some("zix6-sub-as-child-pos".to_string()),
                                                class: Some("z-60".to_string()),
                                                MenuPopup {
                                                    id: Some("zix6-sub-as-child".to_string()),
                                                    style: Some("width: 120px; height: 60px;".to_string()),
                                                    child: move |sub_attrs: Vec<Attribute>| {
                                                        rsx! {
                                                            div {
                                                                ..sub_attrs,
                                                                MenuItem { "Sub Item 1" }
                                                            }
                                                        }
                                                    },
                                                }
                                            }
                                        }
                                    }
                                }
                            },
                        }
                    }
                }
            }
        }

        let mut harness = mount_native_scenario(app);
        pump_z_index(&mut harness);

        let doc = oxidase::dom::document();
        assert_eq!(
            doc.computed_z_index_by_id("zix6-root-default-pos")
                .as_deref(),
            Some("40")
        );
        assert_eq!(
            doc.computed_z_index_by_id("zix6-sub-default-pos")
                .as_deref(),
            Some("60")
        );
        assert_eq!(
            doc.computed_z_index_by_id("zix6-root-as-child-pos")
                .as_deref(),
            Some("40")
        );
        assert_eq!(
            doc.computed_z_index_by_id("zix6-sub-as-child-pos")
                .as_deref(),
            Some("60")
        );
    }
}
