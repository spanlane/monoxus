#[doc(hidden)]
pub mod compat {
    pub use monoxus_dom_overlays::compat_toast as toast;
}

pub use monoxus_core::host;
pub use monoxus_dom_datetime::{
    calendar, date_field, date_picker, date_range_field, date_range_picker, range_calendar,
    time_field, time_range_field,
};
pub use monoxus_dom_forms::{
    button, checkbox, field, label, pin_input, radio_group, rating_group, slider, switch, toggle,
    toggle_group,
};
pub use monoxus_dom_foundation::foundation::config::{
    MonoxusConfig, MonoxusConfigProps, MonoxusConfigValues, use_monoxus_config,
};
pub use monoxus_dom_foundation::{agent, foundation, visually_hidden};
#[doc(hidden)]
pub use monoxus_dom_menus::menu;
pub use monoxus_dom_menus::{command, context_menu, dropdown_menu, menubar};
pub use monoxus_dom_navigation::{
    accessible_icon, accordion, aspect_ratio, avatar, carousel, collapsible, meter,
    navigation_menu, pagination, progress, resizable, scroll_area, separator, tabs, toolbar,
};
pub use monoxus_dom_overlays::{drawer, hover_card, toast, tooltip};
pub use monoxus_dom_overlays_core::{alert_dialog, dialog, popover};
pub use monoxus_dom_select::{combobox, select};
pub use ui_sdk::kernel;

pub use self::field::*;
mod namespaces;
pub use self::namespaces::*;
// Shadow `field::Label` leaked by legacy `pub use self::field::*;` so `monoxus::Label` resolves unambiguously.
pub use self::namespaces::Label;
