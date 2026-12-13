#![deny(non_snake_case)]

use dioxus::prelude::*;
use monoxus::{
    AccessibleIcon, Accordion, Agent, AlertDialog, AspectRatio, Avatar, Button, Calendar, Carousel,
    Checkbox, Collapsible, Combobox, Command, ContextMenu, DateField, DatePicker, DateRangeField,
    DateRangePicker, Dialog, Drawer, DropdownMenu, Field, HoverCard, Label, Menubar, Meter,
    NavigationMenu, Pagination, PinInput, Popover, Progress, RadioGroup, RangeCalendar,
    RatingGroup, Resizable, ScrollArea, Select, Separator, Slider, Switch, Tabs, TimeField,
    TimeRangeField, Toast, Toggle, ToggleGroup, Toolbar, Tooltip, VisuallyHidden,
};

use crate::common::vdom::mount_vdom;

#[component]
fn namespace_compound_and_atomic_tree() -> Element {
    rsx! {
        div {
            AlertDialog::Root {
                id: "ns-alert-dialog",
                AlertDialog::Trigger {
                    id: "ns-alert-trigger",
                    "Delete"
                }
                AlertDialog::Portal {
                    AlertDialog::Overlay {}
                    AlertDialog::Content {
                        AlertDialog::Title { "Confirm" }
                        AlertDialog::Description { "Are you sure?" }
                        AlertDialog::Cancel { "Cancel" }
                        AlertDialog::Action { "Continue" }
                    }
                }
            }
            Dialog::Root {
                id: "ns-dialog",
                Dialog::Trigger { "Open Dialog" }
                Dialog::Content {
                    Dialog::Title { "Settings" }
                    Dialog::Close { "Close" }
                }
            }
            Select::Root {
                Select::Trigger {
                    Select::Value { placeholder: "Pick one" }
                }
                Select::Content {
                    Select::Item { value: "a", "Option A" }
                }
            }
            Tabs::Root {
                default_value: "t1",
                Tabs::List {
                    Tabs::Trigger { value: "t1", "Tab 1" }
                }
                Tabs::Content { value: "t1", "Body 1" }
            }
            Field::Root {
                Field::Label { "Email" }
                Field::Control {
                    input { r#type: "email" }
                }
            }
            Tooltip::Provider {
                Tooltip::Root {
                    Tooltip::Trigger { "Hover me" }
                    Tooltip::Content { "Tip text" }
                }
            }
            Agent::Provider {
                Agent::Boundary {
                    section: "ns-agent",
                    "Scoped"
                }
            }
            Calendar::Root {}
            DropdownMenu::Root {
                DropdownMenu::Trigger { "Menu" }
                DropdownMenu::Content {
                    DropdownMenu::Item { "First" }
                }
            }
            Toast::Provider {
                Toast::Viewport {}
            }
            Button { id: "ns-button", "Action" }
            Toggle { "Bold" }
            Meter { value: 50.0, max: 100.0 }
            Label { "Field Label" }
            Separator {}
            AccessibleIcon {
                label: "Search",
                child: move |attrs: Vec<Attribute>| rsx! {
                    svg { ..attrs }
                },
            }
            AspectRatio {
                ratio: 16.0 / 9.0,
                div { "16:9" }
            }
            VisuallyHidden { "Hidden label" }
        }
    }
}

#[component]
fn snake_case_short_alias_tree() -> Element {
    rsx! {
        div {
            monoxus::alert_dialog::Root {
                id: "snake-alert-dialog",
                monoxus::alert_dialog::Trigger { "Trigger" }
            }
            monoxus::dialog::Root {
                id: "snake-dialog",
                monoxus::dialog::Content { "Content" }
            }
        }
    }
}

#[component]
fn spread_props_tree() -> Element {
    let props = AlertDialog::RootProps {
        id: Some("spread-alert-dialog".into()),
        open: None,
        default_open: false,
        on_open_change: None,
        on_open_change_details: None,
        on_open_change_complete: None,
        handle: Default::default(),
        agent: None,
        children: rsx! {
            AlertDialog::Trigger { id: "spread-trigger", "Spread Trigger" }
        },
    };
    rsx! {
        AlertDialog::Root { ..props }
    }
}

#[component]
fn alert_dialog_namespace_pair() -> Element {
    rsx! {
        div {
            AlertDialog::Root {
                id: "parity-alert",
                AlertDialog::Trigger {
                    id: "parity-trigger",
                    "Open Alert"
                }
            }
            Button {
                id: "parity-btn",
                "Press"
            }
        }
    }
}

#[component]
fn alert_dialog_flat_pair() -> Element {
    rsx! {
        div {
            monoxus::alert_dialog::AlertDialogRoot {
                id: "parity-alert",
                monoxus::alert_dialog::DialogTrigger {
                    id: "parity-trigger",
                    "Open Alert"
                }
            }
            monoxus::button::Button {
                id: "parity-btn",
                "Press"
            }
        }
    }
}

#[test]
fn namespace_and_atomic_vdom_mounts_without_warnings() {
    let _dom = mount_vdom(namespace_compound_and_atomic_tree);
    let _snake_dom = mount_vdom(snake_case_short_alias_tree);
    let _spread_dom = mount_vdom(spread_props_tree);
}

#[test]
fn tooltip_props_and_all_compound_namespaces_resolve() {
    // Verify Tooltip::*Props re-export fix (LD-05)
    let _ = std::any::TypeId::of::<Tooltip::ContentProps>();
    let _ = std::any::TypeId::of::<Tooltip::ProviderProps>();
    let _ = std::any::TypeId::of::<Tooltip::RootProps>();
    let _ = std::any::TypeId::of::<Tooltip::TriggerProps>();
    let _ = std::any::TypeId::of::<Tooltip::PortalProps>();
    let _ = std::any::TypeId::of::<Tooltip::ArrowProps>();

    // Verify canonical function item identity between namespace and flat exports
    assert_eq!(
        std::any::type_name_of_val(&AlertDialog::Root),
        std::any::type_name_of_val(&monoxus::alert_dialog::AlertDialogRoot)
    );
    assert_eq!(
        std::any::type_name_of_val(&AlertDialog::Trigger),
        std::any::type_name_of_val(&monoxus::alert_dialog::DialogTrigger)
    );
    assert_eq!(
        std::any::type_name_of_val(&Dialog::Root),
        std::any::type_name_of_val(&monoxus::dialog::DialogRoot)
    );
    assert_eq!(
        std::any::type_name_of_val(&Button),
        std::any::type_name_of_val(&monoxus::button::Button)
    );
    assert_eq!(
        std::any::type_name_of_val(&Label),
        std::any::type_name_of_val(&monoxus::label::Label)
    );

    // Touch remaining compound namespaces to confirm all 41 resolve
    let _ = Accordion::Root as fn(Accordion::RootProps) -> Element;
    let _ = Avatar::Root as fn(Avatar::RootProps) -> Element;
    let _ = Carousel::Root as fn(Carousel::RootProps) -> Element;
    let _ = Carousel::PlayToggle as fn(Carousel::PlayToggleProps) -> Element;
    let _ = Checkbox::Root as fn(Checkbox::RootProps) -> Element;
    let _ = Collapsible::Root as fn(Collapsible::RootProps) -> Element;
    let _ = Combobox::Root as fn(Combobox::RootProps) -> Element;
    let _ = Command::Root as fn(Command::RootProps) -> Element;
    let _ = ContextMenu::Root as fn(ContextMenu::RootProps) -> Element;
    let _ = DateField::Root as fn(DateField::RootProps) -> Element;
    let _ = DatePicker::Root as fn(DatePicker::RootProps) -> Element;
    let _ = DateRangeField::Root as fn(DateRangeField::RootProps) -> Element;
    let _ = DateRangePicker::Root as fn(DateRangePicker::RootProps) -> Element;
    let _ = Drawer::Root as fn(Drawer::RootProps) -> Element;
    let _ = Drawer::Provider as fn(Drawer::ProviderProps) -> Element;
    let _ = Drawer::Viewport as fn(Drawer::ViewportProps) -> Element;
    let _ = Drawer::Popup as fn(Drawer::PopupProps) -> Element;
    let _ = Drawer::Backdrop as fn(Drawer::BackdropProps) -> Element;
    let _ = Drawer::SwipeHandle as fn(Drawer::SwipeHandleProps) -> Element;
    let _ = Drawer::SwipeArea as fn(Drawer::SwipeAreaProps) -> Element;
    let _ = Drawer::Indent as fn(Drawer::IndentProps) -> Element;
    let _ = Drawer::IndentBackground as fn(Drawer::IndentBackgroundProps) -> Element;
    let _ = Drawer::Outlet as fn(Drawer::OutletProps) -> Element;
    let _ = HoverCard::Root as fn(HoverCard::RootProps) -> Element;
    let _ = Menubar::Root as fn(Menubar::RootProps) -> Element;
    let _ = NavigationMenu::Root as fn(NavigationMenu::RootProps) -> Element;
    let _ = NavigationMenu::Portal as fn(NavigationMenu::PortalProps) -> Element;
    let _ = NavigationMenu::Positioner as fn(NavigationMenu::PositionerProps) -> Element;
    let _ = NavigationMenu::Popup as fn(NavigationMenu::PopupProps) -> Element;
    let _ = NavigationMenu::Arrow as fn(NavigationMenu::ArrowProps) -> Element;
    let _ = NavigationMenu::Backdrop as fn(NavigationMenu::BackdropProps) -> Element;
    let _ = NavigationMenu::Icon as fn(NavigationMenu::IconProps) -> Element;
    let _ = Toast::Content as fn(Toast::ContentProps) -> Element;
    let _ = Toast::Positioner as fn(Toast::PositionerProps) -> Element;
    let _ = Toast::Arrow as fn(Toast::ArrowProps) -> Element;
    let _ = Pagination::Root as fn(Pagination::RootProps) -> Element;
    let _ = PinInput::Root as fn(PinInput::RootProps) -> Element;
    let _ = Popover::Root as fn(Popover::RootProps) -> Element;
    let _ = Progress::Root as fn(Progress::RootProps) -> Element;
    let _ = RadioGroup::Root as fn(RadioGroup::RootProps) -> Element;
    let _ = RangeCalendar::Root as fn(RangeCalendar::RootProps) -> Element;
    let _ = RatingGroup::Root as fn(RatingGroup::RootProps) -> Element;
    let _ = Resizable::Root as fn(Resizable::RootProps) -> Element;
    let _ = ScrollArea::Root as fn(ScrollArea::RootProps) -> Element;
    let _ = Slider::Root as fn(Slider::RootProps) -> Element;
    let _ = Switch::Root as fn(Switch::RootProps) -> Element;
    let _ = TimeField::Root as fn(TimeField::RootProps) -> Element;
    let _ = TimeRangeField::Root as fn(TimeRangeField::RootProps) -> Element;
    let _ = ToggleGroup::Root as fn(ToggleGroup::RootProps) -> Element;
    let _ = Toolbar::Root as fn(Toolbar::RootProps) -> Element;
}

#[test]
fn namespace_and_flat_vdom_both_mount_cleanly() {
    let _ns = mount_vdom(alert_dialog_namespace_pair);
    let _flat = mount_vdom(alert_dialog_flat_pair);
}

#[cfg(feature = "native")]
#[test]
fn namespace_and_flat_dom_output_match() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let ns_harness = mount_native_scenario(alert_dialog_namespace_pair);
    let flat_harness = mount_native_scenario(alert_dialog_flat_pair);

    for attr in ["data-state", "aria-haspopup", "aria-expanded", "type"] {
        assert_eq!(
            ns_harness.attr("#parity-trigger", attr),
            flat_harness.attr("#parity-trigger", attr),
            "trigger attribute `{attr}` must match between namespace and flat API"
        );
    }
    for attr in ["data-button-root", "type"] {
        assert_eq!(
            ns_harness.attr("#parity-btn", attr),
            flat_harness.attr("#parity-btn", attr),
            "button attribute `{attr}` must match between namespace and flat API"
        );
    }
}
