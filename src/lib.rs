#[doc(hidden)]
pub mod compat {
    pub use monoxus_dom_overlays::compat_toast as toast;
}

pub use monoxus_core::host;
pub use monoxus_dom_foundation::foundation;
pub use ui_sdk::kernel;

pub(crate) use monoxus_dom_datetime::{
    calendar, date_field, date_picker, date_range_field, date_range_picker, range_calendar,
    time_field, time_range_field,
};
pub(crate) use monoxus_dom_forms::{
    button, checkbox, field, label, otp_field, radio_group, rating_group, slider, switch, toggle,
    toggle_group,
};
pub(crate) use monoxus_dom_foundation::{agent, visually_hidden};
pub(crate) use monoxus_dom_menus::{command, context_menu, menu, menubar};
pub(crate) use monoxus_dom_navigation::{
    accessible_icon, accordion, aspect_ratio, avatar, carousel, collapsible, meter,
    navigation_menu, pagination, progress, resizable, scroll_area, separator, tabs, toolbar,
};
pub(crate) use monoxus_dom_overlays::{drawer, preview_card, toast, tooltip};
pub(crate) use monoxus_dom_overlays_core::{alert_dialog, dialog, popover};
pub(crate) use monoxus_dom_select::{combobox, select};

mod namespaces;
pub use self::namespaces::*;
