#![deny(non_snake_case)]

use dioxus::prelude::*;
use monoxus::{
    AccessibleIcon, Accordion, Agent, AlertDialog, AspectRatio, Avatar, Button, Calendar, Carousel,
    Checkbox, Collapsible, Combobox, Command, ContextMenu, DateField, DatePicker, DateRangeField,
    DateRangePicker, Dialog, Drawer, Menu, Field, PreviewCard, Label, Menubar, Meter,
    MonoxusConfig, NavigationMenu, Pagination, OtpField, Popover, Progress, RadioGroup,
    RangeCalendar, RatingGroup, Resizable, ScrollArea, Select, Separator, Slider, Switch, Tabs,
    TimeField, TimeRangeField, Toast, Toggle, ToggleGroup, Toolbar, Tooltip, VisuallyHidden,
};

use crate::common::vdom::mount_vdom;

#[component]
fn config_consumer_probe() -> Element {
    let _cfg: MonoxusConfig::Values = MonoxusConfig::use_context();
    let _drawer_handle: Drawer::Handle = Drawer::use_handle();
    let _dialog_handle: Dialog::Handle = Dialog::use_handle();
    let _toast_mgr: Toast::Manager = Toast::use_manager();
    rsx! { span { "config-probe" } }
}

#[component]
fn namespace_compound_and_atomic_tree() -> Element {
    let _checked: Checkbox::CheckedState = Checkbox::CheckedState::Checked;
    let _menu_checked: Menu::CheckedState = Menu::CheckedState::Unchecked;
    let _popover_side: Popover::Side = Popover::Side::Bottom;
    let _popover_align: Popover::Align = Popover::Align::Center;
    let _hints = Agent::Hints::default();

    rsx! {
        MonoxusConfig {
            div {
                config_consumer_probe {}
                AlertDialog {
                    id: "ns-alert-dialog",
                    AlertDialog::Trigger {
                        id: "ns-alert-trigger",
                        "Delete"
                    }
                    AlertDialog::Portal {
                        AlertDialog::Backdrop {}
                        AlertDialog::Popup {
                            AlertDialog::Title { "Confirm" }
                            AlertDialog::Description { "Are you sure?" }
                            AlertDialog::Close { "Cancel" }
                            AlertDialog::Close { "Continue" }
                        }
                    }
                }
                Dialog {
                    id: "ns-dialog",
                    Dialog::Trigger { "Open Dialog" }
                    Dialog::Popup {
                        Dialog::Title { "Settings" }
                        Dialog::Close { "Close" }
                    }
                }
                Select {
                    Select::Trigger {
                        Select::Value { placeholder: "Pick one" }
                    }
                    Select::Positioner {
                        Select::Popup {
                            Select::List {
                                Select::Item { value: "a", "Option A" }
                            }
                        }
                    }
                }
                Tabs {
                    default_value: "t1",
                    Tabs::List {
                        Tabs::Tab { value: "t1", "Tab 1" }
                    }
                    Tabs::Panel { value: "t1", "Body 1" }
                }
                Field {
                    Field::Label { "Email" }
                    Field::Control {
                        input { r#type: "email" }
                    }
                }
                Tooltip::Provider {
                    Tooltip {
                        Tooltip::Trigger { "Hover me" }
                        Tooltip::Positioner {
                            Tooltip::Popup { "Tip text" }
                        }
                    }
                }
                Agent::Provider {
                    Agent::Boundary {
                        section: "ns-agent",
                        "Scoped"
                    }
                }
                Calendar {}
                Menu {
                    Menu::Trigger { "Menu" }
                    Menu::Positioner {
                        Menu::Popup {
                            Menu::Item { "First" }
                        }
                    }
                }
                Resizable {
                    Resizable::Panel { id: "p1", "Panel 1" }
                    Resizable::Handle {}
                    Resizable::Panel { id: "p2", "Panel 2" }
                }
                Toast::Provider {
                    Toast::Viewport {}
                }
                Button { id: "ns-button", r#type: Button::Type::Submit, "Action" }
                Toggle { r#type: Toggle::Type::Button, "Bold" }
                Meter { value: 50.0, max: 100.0 }
                Label { "Field Label" }
                Separator { orientation: Separator::Orientation::Vertical }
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
}

#[component]
fn spread_props_tree() -> Element {
    let props = AlertDialog::Props {
        id: Some("spread-alert-dialog".into()),
        open: None,
        default_open: false,
        on_open_change: None,
        on_open_change_details: None,
        on_open_change_complete: None,
        handle: Default::default(),
        trigger_id: None,
        default_trigger_id: None,
        agent: None,
        children: rsx! {
            AlertDialog::Trigger { id: "spread-trigger", "Spread Trigger" }
        },
    };
    rsx! {
        AlertDialog { ..props }
    }
}

#[component]
fn alert_dialog_namespace_pair() -> Element {
    rsx! {
        div {
            AlertDialog {
                id: "parity-alert",
                AlertDialog::Trigger {
                    id: "parity-trigger",
                    "Open Alert"
                }
            }
            Button {
                id: "parity-btn",
                r#type: Button::Type::Button,
                "Press"
            }
        }
    }
}

#[test]
fn namespace_and_atomic_vdom_mounts_without_warnings() {
    let _dom = mount_vdom(namespace_compound_and_atomic_tree);
    let _spread_dom = mount_vdom(spread_props_tree);
    let _pair_dom = mount_vdom(alert_dialog_namespace_pair);
}

#[test]
fn all_40_compound_8_atomic_and_config_namespaces_resolve() {
    // Atomic roots + Props + associated types
    let _ = AccessibleIcon as fn(AccessibleIcon::Props) -> Element;
    let _ = AspectRatio as fn(AspectRatio::Props) -> Element;
    let _ = Button as fn(Button::Props) -> Element;
    let _ = Label as fn(Label::Props) -> Element;
    let _ = Meter as fn(Meter::Props) -> Element;
    let _ = Separator as fn(Separator::Props) -> Element;
    let _ = Toggle as fn(Toggle::Props) -> Element;
    let _ = VisuallyHidden as fn(VisuallyHidden::Props) -> Element;

    let _ = std::any::TypeId::of::<Button::Type>();
    let _ = std::any::TypeId::of::<Button::AsyncAction>();
    let _ = std::any::TypeId::of::<Button::AsyncActionHandle>();
    let _ = std::any::TypeId::of::<Separator::Orientation>();
    let _ = std::any::TypeId::of::<Toggle::Type>();

    // Global config
    let _ = MonoxusConfig as fn(MonoxusConfig::Props) -> Element;
    let _ = std::any::TypeId::of::<MonoxusConfig::Values>();
    let _ = std::any::TypeId::of::<MonoxusConfig::Context>();

    // Agent (module-only)
    let _ = Agent::Provider as fn(Agent::ProviderProps) -> Element;
    let _ = Agent::Boundary as fn(Agent::BoundaryProps) -> Element;
    let _ = std::any::TypeId::of::<Agent::Hints>();
    let _ = std::any::TypeId::of::<Agent::BridgeHandle>();

    // Tooltip Props
    let _ = std::any::TypeId::of::<Tooltip::PopupProps>();
    let _ = std::any::TypeId::of::<Tooltip::PositionerProps>();
    let _ = std::any::TypeId::of::<Tooltip::ProviderProps>();
    let _ = std::any::TypeId::of::<Tooltip::Props>();
    let _ = std::any::TypeId::of::<Tooltip::TriggerProps>();
    let _ = std::any::TypeId::of::<Tooltip::PortalProps>();
    let _ = std::any::TypeId::of::<Tooltip::ArrowProps>();

    // All 40 compound roots + Props
    let _ = Accordion as fn(Accordion::Props) -> Element;
    let _ = AlertDialog as fn(AlertDialog::Props) -> Element;
    let _ = Avatar as fn(Avatar::Props) -> Element;
    let _ = Calendar as fn(Calendar::Props) -> Element;
    let _ = Carousel as fn(Carousel::Props) -> Element;
    let _ = Carousel::PlayToggle as fn(Carousel::PlayToggleProps) -> Element;
    let _ = Checkbox as fn(Checkbox::Props) -> Element;
    let _ = Collapsible as fn(Collapsible::Props) -> Element;
    let _ = Combobox as fn(Combobox::Props) -> Element;
    let _ = Command as fn(Command::Props) -> Element;
    let _ = ContextMenu as fn(ContextMenu::Props) -> Element;
    let _ = DateField as fn(DateField::Props) -> Element;
    let _ = DatePicker as fn(DatePicker::Props) -> Element;
    let _ = DateRangeField as fn(DateRangeField::Props) -> Element;
    let _ = DateRangePicker as fn(DateRangePicker::Props) -> Element;
    let _ = Dialog as fn(Dialog::Props) -> Element;
    let _ = Drawer as fn(Drawer::Props) -> Element;
    let _ = Drawer::Provider as fn(Drawer::ProviderProps) -> Element;
    let _ = Drawer::Viewport as fn(Drawer::ViewportProps) -> Element;
    let _ = Drawer::Popup as fn(Drawer::PopupProps) -> Element;
    let _ = Drawer::Backdrop as fn(Drawer::BackdropProps) -> Element;
    let _ = Drawer::SwipeHandle as fn(Drawer::SwipeHandleProps) -> Element;
    let _ = Drawer::SwipeArea as fn(Drawer::SwipeAreaProps) -> Element;
    let _ = Drawer::Indent as fn(Drawer::IndentProps) -> Element;
    let _ = Drawer::IndentBackground as fn(Drawer::IndentBackgroundProps) -> Element;
    let _ = Menu as fn(Menu::Props) -> Element;
    let _ = Field as fn(Field::Props) -> Element;
    let _ = PreviewCard as fn(PreviewCard::Props) -> Element;
    let _ = Menubar as fn(Menubar::Props) -> Element;
    let _ = NavigationMenu as fn(NavigationMenu::Props) -> Element;
    let _ = NavigationMenu::Portal as fn(NavigationMenu::PortalProps) -> Element;
    let _ = NavigationMenu::Positioner as fn(NavigationMenu::PositionerProps) -> Element;
    let _ = NavigationMenu::Popup as fn(NavigationMenu::PopupProps) -> Element;
    let _ = NavigationMenu::Arrow as fn(NavigationMenu::ArrowProps) -> Element;
    let _ = NavigationMenu::Backdrop as fn(NavigationMenu::BackdropProps) -> Element;
    let _ = NavigationMenu::Icon as fn(NavigationMenu::IconProps) -> Element;
    let _ = Pagination as fn(Pagination::Props) -> Element;
    let _ = OtpField as fn(OtpField::Props) -> Element;
    let _ = OtpField::Input as fn(OtpField::InputProps) -> Element;
    let _ = OtpField::Separator as fn(OtpField::SeparatorProps) -> Element;
    let _ = std::any::TypeId::of::<OtpField::ValidationType>();
    let _ = Popover as fn(Popover::Props) -> Element;
    let _ = Progress as fn(Progress::Props) -> Element;
    let _ = Progress::Track as fn(Progress::TrackProps) -> Element;
    let _ = Progress::Label as fn(Progress::LabelProps) -> Element;
    let _ = Progress::Value as fn(Progress::ValueProps) -> Element;
    let _ = std::any::TypeId::of::<Progress::Status>();
    let _ = Meter::Label as fn(Meter::LabelProps) -> Element;
    let _ = Meter::Track as fn(Meter::TrackProps) -> Element;
    let _ = Meter::Indicator as fn(Meter::IndicatorProps) -> Element;
    let _ = Meter::Value as fn(Meter::ValueProps) -> Element;
    let _ = RadioGroup as fn(RadioGroup::Props) -> Element;
    let _ = RangeCalendar as fn(RangeCalendar::Props) -> Element;
    let _ = RatingGroup as fn(RatingGroup::Props) -> Element;
    let _ = Resizable as fn(Resizable::Props) -> Element;
    let _ = ScrollArea as fn(ScrollArea::Props) -> Element;
    let _ = Select as fn(Select::Props) -> Element;
    let _ = Select::use_context;
    let _ = Slider as fn(Slider::Props) -> Element;
    // Split Slider::Value (<output> component) vs Slider::ThumbValue / Slider::OptionalThumbValue (D-DX-01)
    let _ = std::any::TypeId::of::<Slider::ThumbValue>();
    let _ = std::any::TypeId::of::<Slider::OptionalThumbValue>();
    let _ = Slider::Value as fn(Slider::ValueProps) -> Element;
    let _ = Slider::Mark as fn(Slider::MarkProps) -> Element;
    let _ = Slider::MarkLabel as fn(Slider::MarkLabelProps) -> Element;
    let _ = std::any::TypeId::of::<Button::OptionalAsyncAction>();
    let _ = std::any::TypeId::of::<Checkbox::OptionalCheckedState>();
    let _ = std::any::TypeId::of::<Menu::OptionalCheckedState>();
    let _ = std::any::TypeId::of::<ContextMenu::OptionalCheckedState>();
    let _ = std::any::TypeId::of::<ScrollArea::OptionalOverflowEdgeThreshold>();
    let _ = std::any::TypeId::of::<RatingGroup::OptionalAriaValuetext>();
    let _ = Slider::Control as fn(Slider::ControlProps) -> Element;
    let _ = Slider::Indicator as fn(Slider::IndicatorProps) -> Element;
    let _ = Slider::Label as fn(Slider::LabelProps) -> Element;
    let _ = std::any::TypeId::of::<Slider::ThumbCollisionBehavior>();
    let _ = Switch as fn(Switch::Props) -> Element;
    let _ = Tabs as fn(Tabs::Props) -> Element;
    let _ = TimeField as fn(TimeField::Props) -> Element;
    let _ = TimeRangeField as fn(TimeRangeField::Props) -> Element;
    let _ = Toast as fn(Toast::Props) -> Element;
    let _ = Toast::Content as fn(Toast::ContentProps) -> Element;
    let _ = Toast::Positioner as fn(Toast::PositionerProps) -> Element;
    let _ = Toast::Arrow as fn(Toast::ArrowProps) -> Element;
    let _ = ToggleGroup as fn(ToggleGroup::Props) -> Element;
    let _ = Toolbar as fn(Toolbar::Props) -> Element;
    let _ = Tooltip as fn(Tooltip::Props) -> Element;
}

#[cfg(feature = "native")]
#[test]
fn namespace_root_shorthand_dom_output_is_valid() {
    use crate::common::native_fixture::{NATIVE_TEST_LOCK, mount_native_scenario};

    let _lock = NATIVE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let harness = mount_native_scenario(alert_dialog_namespace_pair);

    assert_eq!(harness.attr("#parity-trigger", "data-state").as_deref(), Some("closed"));
    assert_eq!(harness.attr("#parity-trigger", "aria-haspopup").as_deref(), Some("dialog"));
    assert_eq!(harness.attr("#parity-trigger", "aria-expanded").as_deref(), Some("false"));
    assert_eq!(harness.attr("#parity-btn", "data-button-root").as_deref(), Some(""));
    assert_eq!(harness.attr("#parity-btn", "type").as_deref(), Some("button"));
}
