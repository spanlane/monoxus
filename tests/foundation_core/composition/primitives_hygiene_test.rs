
use crate::common::native_fixture::*;
use dioxus::prelude::*;

#[allow(unused_imports)]
use super::fixtures::*;

#[test]
fn fm_s1_4_select_modernization_range_calendar_child_and_menu_hygiene() {
    use monoxus_dom_menus::menu::{
        Menu, MenuPopup, MenuPositioner, MenuItem, MenuTrigger,
    };
    use monoxus::foundation::date_time::CalendarDate;
    use monoxus_dom_datetime::range_calendar::{
        RangeCalendar, RangeCalendarCell, RangeCalendarDay, RangeCalendarGrid,
        RangeCalendarGridBody, RangeCalendarGridRow, RangeCalendarSnapshot,
    };
    use monoxus_dom_select::select::{
        Select, SelectPopup, SelectPositioner, SelectGroup, SelectHiddenInput, SelectItem, SelectItemIndicator,
        SelectLabel, SelectSeparator, SelectTrigger,
    };

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    fn scenario() -> Element {
        let mut sel_ctrl_veto = use_signal(|| 0usize);

        rsx! {
            // 1. Select modernization: Select alias, SelectItemIndicator, SelectGroup+SelectLabel auto-link,
            //    SelectSeparator style hygiene, SelectHiddenInput GlobalAttributes forwarding.
            Select {
                default_open: true,
                default_value: "apple",
                SelectTrigger { id: "s14-sel-open-trig", "Apple" }
                SelectPositioner { SelectPopup {
                    id: "s14-sel-open-content",
                    SelectGroup {
                        id: "s14-sel-grp",
                        SelectLabel { id: "s14-sel-grp-lbl", "Fruits" }
                        SelectItem {
                            id: "s14-sel-item-apple",
                            value: "apple",
                            SelectItemIndicator { id: "s14-sel-ind-apple" }
                            "Apple"
                        }
                        SelectSeparator { id: "s14-sel-sep" }
                        SelectItem {
                            id: "s14-sel-item-banana",
                            value: "banana",
                            SelectItemIndicator { id: "s14-sel-ind-banana" }
                            "Banana"
                        }
                        SelectItem {
                            id: "s14-sel-item-cherry",
                            value: "cherry",
                            SelectItemIndicator { id: "s14-sel-ind-cherry", force_mount: true }
                            "Cherry"
                        }
                    }
                } }
            }
            SelectHiddenInput {
                id: "s14-sel-hidden",
                name: "fruit",
                value: "apple",
                "data-hidden-extra": "yes",
            }

            // Uncontrolled Select { default_open: false } opens on trigger click
            Select {
                default_open: false,
                SelectTrigger { id: "s14-sel-unctl-trig", "Pick" }
                SelectPositioner { SelectPopup {
                    id: "s14-sel-unctl-content",
                    SelectItem { value: "x", "X" }
                } }
            }

            // Controlled Select { open: Some(false) } with vetoing on_open_change stays closed
            Select {
                open: Some(false),
                on_open_change: move |_next: bool| sel_ctrl_veto += 1,
                SelectTrigger { id: "s14-sel-ctl-trig", "Locked" }
                SelectPositioner { SelectPopup {
                    id: "s14-sel-ctl-content",
                    SelectItem { value: "y", "Y" }
                } }
            }
            div { id: "s14-sel-ctl-count", "data-count": "{sel_ctrl_veto}" }

            // 2. RangeCalendarDay with `child` preserving class, style, attributes, and focus/hover preview
            RangeCalendar {
                id: "s14-rc",
                default_placeholder: CalendarDate::new(2024, 1, 1).unwrap(),
                render_children: move |snap: RangeCalendarSnapshot| rsx! {
                    RangeCalendarGrid {
                        RangeCalendarGridBody {
                            for (r_idx, week) in snap.months[0].weeks.iter().enumerate() {
                                RangeCalendarGridRow {
                                    key: "{r_idx}",
                                    for date in week.iter().copied() {
                                        RangeCalendarCell {
                                            key: "{date}",
                                            date,
                                            month: snap.months[0].value,
                                            RangeCalendarDay {
                                                id: "s14-rc-day-{date}",
                                                class: "rc-day-cls",
                                                style: "min-width: 24px;",
                                                "data-day-extra": "preserved",
                                                child: move |props: Vec<Attribute>| rsx! {
                                                    button {
                                                        ..props,
                                                        "{date.day}"
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }

            // 3. Unstyled Menu emits zero empty class="" or style=""
            Menu {
                default_open: true,
                modal: false,
                MenuTrigger { id: "s14-dm-trig", "Actions" }
                MenuPositioner { MenuPopup {
                    id: "s14-dm-content",
                    MenuItem { id: "s14-dm-item", "Copy" }
                } }
            }
        }
    }

    let mut harness = mount_native_scenario(scenario);

    // 1a. SelectItemIndicator: rendered when selected, omitted when unselected, force_mount renders unchecked.
    assert!(
        harness.query("#s14-sel-ind-apple").is_some(),
        "selected SelectItemIndicator must render"
    );
    assert_eq!(
        harness.attr("#s14-sel-ind-apple", "data-state").as_deref(),
        Some("checked")
    );
    assert!(
        harness.query("#s14-sel-ind-banana").is_none(),
        "unselected SelectItemIndicator without force_mount must omit DOM"
    );
    assert!(
        harness.query("#s14-sel-ind-cherry").is_some(),
        "force_mount SelectItemIndicator must render when unselected"
    );
    assert_eq!(
        harness.attr("#s14-sel-ind-cherry", "data-state").as_deref(),
        Some("unchecked")
    );

    // 1b. SelectGroup + SelectLabel auto-link aria-labelledby via context without group_key.
    assert_eq!(
        harness.attr("#s14-sel-grp", "role").as_deref(),
        Some("group")
    );
    assert_eq!(
        harness.attr("#s14-sel-grp", "aria-labelledby").as_deref(),
        Some("s14-sel-grp-lbl")
    );

    // 1c. SelectSeparator emits no inline #e2e8f0 style.
    assert!(harness.query("#s14-sel-sep").is_some());
    let sep_style = harness.attr("#s14-sel-sep", "style").unwrap_or_default();
    assert!(
        !sep_style.contains("#e2e8f0"),
        "SelectSeparator must not emit inline #e2e8f0 style: {sep_style}"
    );

    // 1d. SelectHiddenInput forwards GlobalAttributes.
    assert_eq!(
        harness
            .attr("#s14-sel-hidden", "data-hidden-extra")
            .as_deref(),
        Some("yes")
    );

    // Close the initially-open Select before testing uncontrolled/controlled triggers.
    click_and_pump(&mut harness, "#s14-sel-open-trig");

    // 1e. Uncontrolled Select opens on trigger click; controlled Select veto stays closed.
    assert!(harness.query("#s14-sel-unctl-content").is_none());
    click_and_pump(&mut harness, "#s14-sel-unctl-trig");
    assert!(
        harness.query("#s14-sel-unctl-content").is_some(),
        "uncontrolled Select must open on trigger click"
    );
    click_and_pump(&mut harness, "#s14-sel-unctl-trig");

    assert!(harness.query("#s14-sel-ctl-content").is_none());
    click_and_pump(&mut harness, "#s14-sel-ctl-trig");
    assert_eq!(
        harness.attr("#s14-sel-ctl-count", "data-count").as_deref(),
        Some("1")
    );
    assert!(
        harness.query("#s14-sel-ctl-content").is_none(),
        "controlled Select open=Some(false) with vetoing on_open_change must stay closed"
    );

    // 2. RangeCalendarDay `child` preserves class, style, attributes, and hover/focus range preview.
    let day10_nid = harness.node("#s14-rc-day-2024-01-10");
    let day10_tag = harness
        .base()
        .get_node(day10_nid)
        .and_then(|n| n.element_data())
        .map(|el| el.name.local.to_string());
    assert_eq!(day10_tag.as_deref(), Some("button"));
    assert!(
        harness
            .attr("#s14-rc-day-2024-01-10", "class")
            .unwrap_or_default()
            .contains("rc-day-cls")
    );
    assert!(
        harness
            .attr("#s14-rc-day-2024-01-10", "style")
            .unwrap_or_default()
            .contains("min-width: 24px")
    );
    assert_eq!(
        harness
            .attr("#s14-rc-day-2024-01-10", "data-day-extra")
            .as_deref(),
        Some("preserved")
    );

    // Select start date Jan 10, then focus Jan 14 -> range preview highlights Jan 10..=14.
    click_and_pump(&mut harness, "#s14-rc-day-2024-01-10");
    assert_eq!(
        harness
            .attr("#s14-rc-day-2024-01-10", "data-selection-start")
            .as_deref(),
        Some("")
    );
    focus_node(&mut harness, "#s14-rc-day-2024-01-14");
    for day in 10..=14 {
        let sel = format!("#s14-rc-day-2024-01-{day:02}");
        assert_eq!(
            harness.attr(&sel, "data-highlighted").as_deref(),
            Some(""),
            "{sel} must carry data-highlighted during range preview"
        );
    }
    assert_eq!(
        harness.attr("#s14-rc-day-2024-01-15", "data-highlighted"),
        None
    );

    // 3. Unstyled Menu emits zero empty class="" or style="" attributes.
    click_and_pump(&mut harness, "#s14-dm-trig");
    for sel in ["#s14-dm-trig", "#s14-dm-content", "#s14-dm-item"] {
        assert!(harness.query(sel).is_some(), "{sel} must be mounted");
        assert_ne!(
            harness.attr(sel, "class").as_deref(),
            Some(""),
            "{sel} must not emit empty class"
        );
        assert_ne!(
            harness.attr(sel, "style").as_deref(),
            Some(""),
            "{sel} must not emit empty style"
        );
    }
}
