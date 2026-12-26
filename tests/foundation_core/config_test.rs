use std::{cell::RefCell, collections::HashMap, rc::Rc};

use dioxus::prelude::*;
use monoxus::*;
use monoxus_dom_datetime::{
    calendar, date_field, date_picker, date_range_field, date_range_picker, range_calendar,
    time_field, time_range_field,
};
use monoxus_dom_menus::menu;
use monoxus_dom_overlays::{preview_card, toast, tooltip};
use monoxus_dom_overlays_core::{dialog, popover};
use monoxus_dom_select::{combobox, select};

use crate::common::vdom::{clear_active_overlay_stack, flush_vdom, mount_with_props};

#[allow(dead_code)]
fn poll_once<F: std::future::Future>(fut: F) {
    let waker = std::task::Waker::noop();
    let mut cx = std::task::Context::from_waker(waker);
    let mut fut = std::pin::pin!(fut);
    let _ = std::pin::Pin::as_mut(&mut fut).poll(&mut cx);
}

#[allow(dead_code)]
fn pump_vdom(dom: &mut VirtualDom) {
    for _ in 0..4 {
        poll_once(dom.wait_for_work());
        flush_vdom(dom);
    }
}

#[allow(dead_code)]
fn extract_attr(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if attr.name != name {
            return None;
        }
        match &attr.value {
            dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
            dioxus::core::AttributeValue::Int(i) => Some(i.to_string()),
            dioxus::core::AttributeValue::Float(f) => Some(f.to_string()),
            dioxus::core::AttributeValue::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    })
}

#[allow(dead_code)]
fn has_attr(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|attr| attr.name == name)
}

#[derive(Clone)]
struct PtrSlot<T>(Rc<RefCell<T>>);

impl<T> PartialEq for PtrSlot<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> PtrSlot<T> {
    fn new(value: T) -> Self {
        Self(Rc::new(RefCell::new(value)))
    }
}

struct PortalRecorderGuard;

impl PortalRecorderGuard {
    fn start() -> Self {
        monoxus::foundation::overlay::start_portal_op_recording();
        let _ = monoxus::foundation::overlay::take_portal_ops();
        Self
    }
}

impl Drop for PortalRecorderGuard {
    fn drop(&mut self) {
        let _ = monoxus::foundation::overlay::take_portal_ops();
        monoxus::foundation::overlay::stop_portal_op_recording();
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ConfigProbeSnapshot {
    values: MonoxusConfig::Values,
    dir: foundation::shared::Direction,
    portal: foundation::overlay::PortalHost,
    locale: foundation::date_time::CalendarLocale,
}

#[component]
fn ConfigProbe(out: PtrSlot<Option<ConfigProbeSnapshot>>) -> Element {
    let snap = ConfigProbeSnapshot {
        values: MonoxusConfig::use_context(),
        dir: foundation::shared::use_direction_context(None),
        portal: foundation::config::use_portal_host_context(
            None,
            foundation::overlay::PortalHost::default_host(),
        ),
        locale: foundation::config::use_locale_context(None),
    };
    *out.0.borrow_mut() = Some(snap);
    rsx! { span { "probe" } }
}

#[component]
fn CascadingConfigAndDirectionApp(
    nested_out: PtrSlot<Option<ConfigProbeSnapshot>>,
    interleaved_a_out: PtrSlot<Option<ConfigProbeSnapshot>>,
    interleaved_b_out: PtrSlot<Option<ConfigProbeSnapshot>>,
) -> Element {
    use foundation::{
        date_time::CalendarLocale,
        overlay::PortalHost,
        shared::{Direction, DirectionProvider},
    };

    rsx! {
        div {
            // 1. Nested MonoxusConfig inherits omitted fields and overrides only specified field.
            MonoxusConfig {
                dir: Direction::Rtl,
                default_portal_to: PortalHost::named("outer-portal"),
                default_locale: CalendarLocale::KoKr,
                MonoxusConfig {
                    default_portal_to: PortalHost::named("inner-portal"),
                    ConfigProbe { out: nested_out }
                }
            }

            // 2. Interleaved MonoxusConfig -> DirectionProvider -> MonoxusConfig.
            MonoxusConfig {
                dir: Direction::Rtl,
                default_portal_to: PortalHost::named("outer-interleaved"),
                default_locale: CalendarLocale::KoKr,
                DirectionProvider {
                    dir: Direction::Ltr,
                    MonoxusConfig {
                        default_locale: CalendarLocale::EnGb,
                        ConfigProbe { out: interleaved_a_out }
                    }
                }
            }

            // 3. Interleaved DirectionProvider -> MonoxusConfig -> DirectionProvider.
            DirectionProvider {
                dir: Direction::Rtl,
                MonoxusConfig {
                    dir: Direction::Ltr,
                    default_portal_to: PortalHost::named("mid-portal"),
                    DirectionProvider {
                        dir: Direction::Rtl,
                        ConfigProbe { out: interleaved_b_out }
                    }
                }
            }
        }
    }
}

#[test]
fn item5_nested_monoxus_config_and_interleaved_direction_provider() {
    use foundation::{date_time::CalendarLocale, overlay::PortalHost, shared::Direction};

    let nested_out = PtrSlot::new(None);
    let interleaved_a_out = PtrSlot::new(None);
    let interleaved_b_out = PtrSlot::new(None);

    let mut dom = mount_with_props(
        CascadingConfigAndDirectionApp,
        CascadingConfigAndDirectionAppProps {
            nested_out: nested_out.clone(),
            interleaved_a_out: interleaved_a_out.clone(),
            interleaved_b_out: interleaved_b_out.clone(),
        },
    );
    pump_vdom(&mut dom);

    let nested = nested_out.0.borrow().clone().expect("nested snapshot");
    assert_eq!(nested.dir, Direction::Rtl);
    assert_eq!(nested.values.dir, Some(Direction::Rtl));
    assert_eq!(nested.portal, PortalHost::named("inner-portal"));
    assert_eq!(nested.locale, CalendarLocale::KoKr);

    let inter_a = interleaved_a_out
        .0
        .borrow()
        .clone()
        .expect("interleaved A snapshot");
    assert_eq!(inter_a.dir, Direction::Ltr);
    assert_eq!(inter_a.portal, PortalHost::named("outer-interleaved"));
    assert_eq!(inter_a.locale, CalendarLocale::EnGb);

    let inter_b = interleaved_b_out
        .0
        .borrow()
        .clone()
        .expect("interleaved B snapshot");
    assert_eq!(inter_b.dir, Direction::Rtl);
    assert_eq!(inter_b.portal, PortalHost::named("mid-portal"));
}

#[component]
fn AllSevenPortalsUnderConfigApp(
    explicit_host: Option<foundation::overlay::PortalHost>,
) -> Element {
    rsx! {
        MonoxusConfig {
            default_portal_to: foundation::overlay::PortalHost::named("cfg-portal-host"),
            dialog::DialogRoot {
                id: "cfg-dlg",
                default_open: true,
                dialog::DialogTrigger { "Dlg" }
                dialog::DialogPortal {
                    host: explicit_host.clone(),
                    dialog::DialogPopup { id: "cfg-dlg-content", "Dlg" }
                }
            }
            popover::PopoverRoot {
                id: "cfg-pop",
                default_open: true,
                popover::PopoverTrigger { "Pop" }
                popover::PopoverPortal {
                    host: explicit_host.clone(),
                    popover::PopoverPositioner { popover::PopoverPopup { id: "cfg-pop-content", "Pop" } }
                }
            }
            tooltip::TooltipRoot {
                id: "cfg-tt",
                default_open: true,
                tooltip::TooltipTrigger { "TT" }
                tooltip::TooltipPortal {
                    host: explicit_host.clone(),
                    tooltip::TooltipPositioner { tooltip::TooltipPopup { id: "cfg-tt-content", "TT" } }
                }
            }
            preview_card::PreviewCardRoot {
                id: "cfg-hc",
                default_open: true,
                preview_card::PreviewCardTrigger { "HC" }
                preview_card::PreviewCardPortal {
                    host: explicit_host.clone(),
                    preview_card::PreviewCardPositioner { preview_card::PreviewCardPopup { id: "cfg-hc-content", "HC" } }
                }
            }
            select::SelectRoot {
                id: Some("cfg-sel".to_string()),
                open: true,
                select::SelectTrigger { "Sel" }
                select::SelectPortal {
                    host: explicit_host.clone(),
                    select::SelectPositioner { select::SelectPopup {
                        select::SelectItem { value: "a".to_string(), "Alpha" }
                    } }
                }
            }
            menu::MenuRoot {
                open: Some(true),
                modal: false,
                menu::MenuTrigger { "Menu" }
                menu::MenuPortal {
                    host: explicit_host.clone(),
                    menu::MenuPositioner { menu::MenuPopup {
                        id: Some("cfg-menu-content".to_string()),
                        menu::MenuItem { "One" }
                    } }
                }
            }
            combobox::ComboboxRoot {
                id: Some("cfg-cbx".to_string()),
                default_open: true,
                combobox::ComboboxInput {}
                combobox::ComboboxPortal {
                    host: explicit_host,
                    combobox::ComboboxPositioner { combobox::ComboboxPopup {
                        id: Some("cfg-cbx-content".to_string()),
                        combobox::ComboboxItem { value: "a".to_string(), "Alpha" }
                    } }
                }
            }
        }
    }
}

#[test]
fn item5_all_seven_portals_inherit_default_portal_to_and_honor_explicit_host_override() {
    clear_active_overlay_stack();
    let _rec = PortalRecorderGuard::start();
    let _ = foundation::overlay::take_portal_ops();

    // 1. Omitted `host` -> all 7 inherit `default_portal_to: "cfg-portal-host"`.
    let mut inherited_dom = mount_with_props(
        AllSevenPortalsUnderConfigApp,
        AllSevenPortalsUnderConfigAppProps {
            explicit_host: None,
        },
    );
    pump_vdom(&mut inherited_dom);

    let inherited_hosts: Vec<Option<String>> = foundation::overlay::take_portal_ops()
        .into_iter()
        .filter_map(|op| match op {
            foundation::overlay::PortalOp::Teleport { host_id, .. } => Some(host_id),
            foundation::overlay::PortalOp::Remove { .. } => None,
        })
        .collect();
    assert_eq!(
        inherited_hosts.len(),
        7,
        "all 7 *Portal components must teleport when open"
    );
    assert!(
        inherited_hosts
            .iter()
            .all(|h| h.as_deref() == Some("cfg-portal-host")),
        "all 7 *Portal components must inherit default_portal_to, got {inherited_hosts:?}"
    );
    drop(inherited_dom);
    let _ = foundation::overlay::take_portal_ops();

    // 2. Explicit `host` -> all 7 honor explicit override `"override-portal-host"`.
    clear_active_overlay_stack();
    let mut override_dom = mount_with_props(
        AllSevenPortalsUnderConfigApp,
        AllSevenPortalsUnderConfigAppProps {
            explicit_host: Some(foundation::overlay::PortalHost::named(
                "override-portal-host",
            )),
        },
    );
    pump_vdom(&mut override_dom);

    let override_hosts: Vec<Option<String>> = foundation::overlay::take_portal_ops()
        .into_iter()
        .filter_map(|op| match op {
            foundation::overlay::PortalOp::Teleport { host_id, .. } => Some(host_id),
            foundation::overlay::PortalOp::Remove { .. } => None,
        })
        .collect();
    assert_eq!(
        override_hosts.len(),
        7,
        "all 7 *Portal components must teleport with explicit host"
    );
    assert!(
        override_hosts
            .iter()
            .all(|h| h.as_deref() == Some("override-portal-host")),
        "all 7 *Portal components must honor explicit host override, got {override_hosts:?}"
    );
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DirInheritSnapshot {
    preview_card_floating: Option<String>,
    preview_card_static: Option<String>,
    toast_viewport: Option<String>,
    preview_card_override: Option<String>,
    toast_override: Option<String>,
}

#[component]
fn PreviewCardAndToastDirApp(out: PtrSlot<DirInheritSnapshot>) -> Element {
    let out_f = out.clone();
    let out_s = out.clone();
    let out_t = out.clone();
    let out_ho = out.clone();
    let out_to = out;

    rsx! {
        MonoxusConfig {
            dir: foundation::shared::Direction::Rtl,
            preview_card::PreviewCardRoot {
                id: "hc-dir-floating",
                default_open: true,
                preview_card::PreviewCardTrigger { "F" }
                preview_card::PreviewCardPositioner {
                    force_mount: true,
                    preview_card::PreviewCardPopup {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            out_f.0.borrow_mut().preview_card_floating = extract_attr(&attrs, "dir");
                            rsx! { div { ..attrs, "Floating" } }
                        }),
                    }
                }
            }
            preview_card::PreviewCardRoot {
                id: "hc-dir-static",
                default_open: true,
                preview_card::PreviewCardTrigger { "S" }
                preview_card::PreviewCardPopup {
                    force_mount: true,
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        out_s.0.borrow_mut().preview_card_static = extract_attr(&attrs, "dir");
                        rsx! { div { ..attrs, "Static" } }
                    }),
                }
            }
            preview_card::PreviewCardRoot {
                id: "hc-dir-override",
                default_open: true,
                preview_card::PreviewCardTrigger { "O" }
                preview_card::PreviewCardPopup {
                    force_mount: true,
                    dir: foundation::shared::Direction::Ltr,
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        out_ho.0.borrow_mut().preview_card_override = extract_attr(&attrs, "dir");
                        rsx! { div { ..attrs, "Override" } }
                    }),
                }
            }
            toast::ToastViewport {
                id: "toast-vp-inherited",
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    out_t.0.borrow_mut().toast_viewport = extract_attr(&attrs, "dir");
                    rsx! { ol { ..attrs } }
                }),
            }
            toast::ToastViewport {
                id: "toast-vp-override",
                dir: foundation::shared::Direction::Ltr,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    out_to.0.borrow_mut().toast_override = extract_attr(&attrs, "dir");
                    rsx! { ol { ..attrs } }
                }),
            }
        }
    }
}

#[test]
fn item5_preview_card_and_toast_viewport_inherit_dir_from_monoxus_config() {
    clear_active_overlay_stack();
    let out = PtrSlot::new(DirInheritSnapshot::default());
    let mut dom = mount_with_props(
        PreviewCardAndToastDirApp,
        PreviewCardAndToastDirAppProps { out: out.clone() },
    );
    pump_vdom(&mut dom);

    let snap = out.0.borrow().clone();
    assert_eq!(snap.preview_card_floating.as_deref(), Some("rtl"));
    assert_eq!(snap.preview_card_static.as_deref(), Some("rtl"));
    assert_eq!(snap.toast_viewport.as_deref(), Some("rtl"));
    assert_eq!(snap.preview_card_override.as_deref(), Some("ltr"));
    assert_eq!(snap.toast_override.as_deref(), Some("ltr"));
}

#[component]
fn CalendarLocaleProbe(
    key_name: &'static str,
    out: PtrSlot<HashMap<&'static str, foundation::date_time::CalendarLocale>>,
) -> Element {
    let ctx = calendar::use_calendar_context();
    let loc = ctx.runtime.config.read().locale.clone();
    out.0.borrow_mut().insert(key_name, loc);
    rsx! {}
}

#[component]
fn RangeCalendarLocaleProbe(
    key_name: &'static str,
    out: PtrSlot<HashMap<&'static str, foundation::date_time::CalendarLocale>>,
) -> Element {
    let ctx = range_calendar::use_range_calendar_context();
    let loc = ctx.runtime.base.config.read().locale.clone();
    out.0.borrow_mut().insert(key_name, loc);
    rsx! {}
}

#[component]
fn DateFieldLocaleProbe(
    key_name: &'static str,
    out: PtrSlot<HashMap<&'static str, foundation::date_time::CalendarLocale>>,
) -> Element {
    let rt = date_field::use_date_field_context();
    let loc = rt.state.read().def().locale.clone();
    out.0.borrow_mut().insert(key_name, loc);
    rsx! {}
}

#[component]
fn DateRangeFieldLocaleProbe(
    key_name: &'static str,
    out: PtrSlot<HashMap<&'static str, foundation::date_time::CalendarLocale>>,
) -> Element {
    let rt = date_range_field::use_date_range_field_context();
    let loc = rt.state.read().def().locale.clone();
    out.0.borrow_mut().insert(key_name, loc);
    rsx! {}
}

#[component]
fn DatePickerLocaleProbe(
    key_name: &'static str,
    out: PtrSlot<HashMap<&'static str, foundation::date_time::CalendarLocale>>,
) -> Element {
    let rt = date_picker::use_date_picker_context();
    let loc = rt.calendar_config.read().config.locale.clone();
    out.0.borrow_mut().insert(key_name, loc);
    rsx! {}
}

#[component]
fn DateRangePickerLocaleProbe(
    key_name: &'static str,
    out: PtrSlot<HashMap<&'static str, foundation::date_time::CalendarLocale>>,
) -> Element {
    let rt = date_range_picker::use_date_range_picker_context();
    let loc = rt.calendar_config.read().config.locale.clone();
    out.0.borrow_mut().insert(key_name, loc);
    rsx! {}
}

#[component]
fn TimeFieldLocaleProbe(
    key_name: &'static str,
    out: PtrSlot<HashMap<&'static str, foundation::date_time::CalendarLocale>>,
) -> Element {
    let rt = time_field::use_time_field_context();
    let loc = rt.state.read().def().locale.clone();
    out.0.borrow_mut().insert(key_name, loc);
    rsx! {}
}

#[component]
fn TimeRangeFieldLocaleProbe(
    key_name: &'static str,
    out: PtrSlot<HashMap<&'static str, foundation::date_time::CalendarLocale>>,
) -> Element {
    let rt = time_range_field::use_time_range_field_context();
    let loc = rt.state.read().def().locale.clone();
    out.0.borrow_mut().insert(key_name, loc);
    rsx! {}
}

#[component]
fn AllEightDateTimeCalendarLocaleApp(
    explicit_locale: Option<foundation::date_time::CalendarLocale>,
    out: PtrSlot<HashMap<&'static str, foundation::date_time::CalendarLocale>>,
) -> Element {
    rsx! {
        MonoxusConfig {
            default_locale: foundation::date_time::CalendarLocale::KoKr,
            calendar::CalendarRoot {
                locale: explicit_locale.clone(),
                CalendarLocaleProbe { key_name: "CalendarRoot", out: out.clone() }
            }
            range_calendar::RangeCalendarRoot {
                locale: explicit_locale.clone(),
                RangeCalendarLocaleProbe { key_name: "RangeCalendarRoot", out: out.clone() }
            }
            date_field::DateFieldRoot {
                locale: explicit_locale.clone(),
                DateFieldLocaleProbe { key_name: "DateFieldRoot", out: out.clone() }
            }
            date_range_field::DateRangeFieldRoot {
                locale: explicit_locale.clone(),
                DateRangeFieldLocaleProbe { key_name: "DateRangeFieldRoot", out: out.clone() }
            }
            date_picker::DatePickerRoot {
                locale: explicit_locale.clone(),
                DatePickerLocaleProbe { key_name: "DatePickerRoot", out: out.clone() }
            }
            date_range_picker::DateRangePickerRoot {
                locale: explicit_locale.clone(),
                DateRangePickerLocaleProbe { key_name: "DateRangePickerRoot", out: out.clone() }
            }
            time_field::TimeFieldRoot {
                locale: explicit_locale.clone(),
                TimeFieldLocaleProbe { key_name: "TimeFieldRoot", out: out.clone() }
            }
            time_range_field::TimeRangeFieldRoot {
                locale: explicit_locale,
                TimeRangeFieldLocaleProbe { key_name: "TimeRangeFieldRoot", out }
            }
        }
    }
}

#[test]
fn item5_all_eight_date_time_calendar_roots_inherit_default_locale_and_honor_override() {
    use foundation::date_time::CalendarLocale;

    const ALL_EIGHT: [&str; 8] = [
        "CalendarRoot",
        "RangeCalendarRoot",
        "DateFieldRoot",
        "DateRangeFieldRoot",
        "DatePickerRoot",
        "DateRangePickerRoot",
        "TimeFieldRoot",
        "TimeRangeFieldRoot",
    ];

    // 1. Omitted locale -> all 8 inherit CalendarLocale::KoKr from MonoxusConfig.
    let inherited = PtrSlot::new(HashMap::new());
    let mut dom_inherited = mount_with_props(
        AllEightDateTimeCalendarLocaleApp,
        AllEightDateTimeCalendarLocaleAppProps {
            explicit_locale: None,
            out: inherited.clone(),
        },
    );
    pump_vdom(&mut dom_inherited);
    {
        let map = inherited.0.borrow();
        assert_eq!(map.len(), 8);
        for name in ALL_EIGHT {
            assert_eq!(
                map.get(name),
                Some(&CalendarLocale::KoKr),
                "{name} must inherit CalendarLocale::KoKr from MonoxusConfig"
            );
        }
    }

    // 2. Explicit locale: CalendarLocale::EnUs -> all 8 honor override back to EnUs.
    let overridden = PtrSlot::new(HashMap::new());
    let mut dom_override = mount_with_props(
        AllEightDateTimeCalendarLocaleApp,
        AllEightDateTimeCalendarLocaleAppProps {
            explicit_locale: Some(CalendarLocale::EnUs),
            out: overridden.clone(),
        },
    );
    pump_vdom(&mut dom_override);
    {
        let map = overridden.0.borrow();
        assert_eq!(map.len(), 8);
        for name in ALL_EIGHT {
            assert_eq!(
                map.get(name),
                Some(&CalendarLocale::EnUs),
                "{name} must honor explicit CalendarLocale::EnUs override"
            );
        }
    }
}

// =============================================================================
// Item 6: Nested `DialogBackdrop` (`DialogBackdrop`)
// =============================================================================
