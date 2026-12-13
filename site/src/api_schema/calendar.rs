use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const CALENDAR_HEADER_PART: PartDoc = PartDoc {
    name: "CalendarHeader",
    description: "Header landmark (`<header>`) grouping navigation buttons, heading, and optional month/year selects.",
    props: &[],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-header", values: "\"\"", description: "Identifies the calendar header." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the calendar is disabled." },
        DataAttrDoc { name: "data-readonly", values: "\"\"", description: "Present when the calendar is read-only." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_HEADING_PART: PartDoc = PartDoc {
    name: "CalendarHeading",
    description: "Visual month/year heading (`aria-hidden=\"true\"`; screen readers announce the root's visually hidden heading).",
    props: &[],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-heading", values: "\"\"", description: "Identifies the calendar heading." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the calendar is disabled." },
        DataAttrDoc { name: "data-readonly", values: "\"\"", description: "Present when the calendar is read-only." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_PREV_BUTTON_PART: PartDoc = PartDoc {
    name: "CalendarPrevButton",
    description: "Button that navigates to the previous month (or previous page when paged_navigation is true).",
    props: &[
        PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler composed with month paging (call prevent_default to suppress)." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-prev-button", values: "\"\"", description: "Identifies the previous-month navigation button." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled or at min_value boundary." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_NEXT_BUTTON_PART: PartDoc = PartDoc {
    name: "CalendarNextButton",
    description: "Button that navigates to the next month (or next page when paged_navigation is true).",
    props: &[
        PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler composed with month paging (call prevent_default to suppress)." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-next-button", values: "\"\"", description: "Identifies the next-month navigation button." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled or at max_value boundary." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_GRID_PART: PartDoc = PartDoc {
    name: "CalendarGrid",
    description: "Month table (`<table role=\"grid\">`) representing a single visible month.",
    props: &[
        PropDoc { name: "month_idx", type_simple: "usize", type_full: "Option<usize>", default: Some("0"), required: false, description: "Zero-based month index for multi-month calendars." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-grid", values: "\"\"", description: "Identifies a calendar month grid." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the calendar is disabled." },
        DataAttrDoc { name: "data-readonly", values: "\"\"", description: "Present when the calendar is read-only." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_GRID_HEAD_PART: PartDoc = PartDoc {
    name: "CalendarGridHead",
    description: "Table header (`<thead>`) containing the weekday header row.",
    props: &[],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-grid-head", values: "\"\"", description: "Identifies the grid head." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the calendar is disabled." },
        DataAttrDoc { name: "data-readonly", values: "\"\"", description: "Present when the calendar is read-only." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_GRID_BODY_PART: PartDoc = PartDoc {
    name: "CalendarGridBody",
    description: "Table body (`<tbody>`) containing week rows of date cells.",
    props: &[],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-grid-body", values: "\"\"", description: "Identifies the grid body." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the calendar is disabled." },
        DataAttrDoc { name: "data-readonly", values: "\"\"", description: "Present when the calendar is read-only." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_GRID_ROW_PART: PartDoc = PartDoc {
    name: "CalendarGridRow",
    description: "Table row (`<tr>`) for weekday headers or a single 7-day week.",
    props: &[],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-grid-row", values: "\"\"", description: "Identifies a grid row." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the calendar is disabled." },
        DataAttrDoc { name: "data-readonly", values: "\"\"", description: "Present when the calendar is read-only." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_HEAD_CELL_PART: PartDoc = PartDoc {
    name: "CalendarHeadCell",
    description: "Weekday column header cell (`<th>`).",
    props: &[],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-head-cell", values: "\"\"", description: "Identifies a weekday head cell." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the calendar is disabled." },
        DataAttrDoc { name: "data-readonly", values: "\"\"", description: "Present when the calendar is read-only." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_CELL_PART: PartDoc = PartDoc {
    name: "CalendarCell",
    description: "Grid cell (`<td role=\"gridcell\">`) providing date and month context to CalendarDay.",
    props: &[
        PropDoc { name: "date", type_simple: "CalendarDate", type_full: "CalendarDate", default: None, required: true, description: "Date represented by this cell." },
        PropDoc { name: "month", type_simple: "CalendarDate", type_full: "CalendarDate", default: None, required: true, description: "Representative date of the month grid containing this cell." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-cell", values: "\"\"", description: "Identifies the calendar cell." },
        DataAttrDoc { name: "data-value", values: "YYYY-MM-DD", description: "ISO date string for this cell." },
        DataAttrDoc { name: "data-type", values: "\"day\"", description: "Cell granularity type." },
        DataAttrDoc { name: "data-selected", values: "\"\"", description: "Present when this date is selected." },
        DataAttrDoc { name: "data-today", values: "\"\"", description: "Present when this date matches local today." },
        DataAttrDoc { name: "data-focused", values: "\"\"", description: "Present when this date is the active tabbable placeholder." },
        DataAttrDoc { name: "data-outside-month", values: "\"\"", description: "Present when the date belongs to an adjacent month." },
        DataAttrDoc { name: "data-outside-visible-months", values: "\"\"", description: "Present when outside all currently visible months." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the date is disabled." },
        DataAttrDoc { name: "data-unavailable", values: "\"\"", description: "Present when the date is marked unavailable." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_DAY_PART: PartDoc = PartDoc {
    name: "CalendarDay",
    description: "Interactive day button (`role=\"button\"`) handling click selection and roving keyboard navigation.",
    props: &[
        PropDoc { name: "render_children", type_simple: "Callback<CalendarCellSnapshot, Element>", type_full: "Option<Callback<CalendarCellSnapshot, Element>>", default: None, required: false, description: "Custom render callback receiving CalendarCellSnapshot." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-day", values: "\"\"", description: "Identifies the calendar day element." },
        DataAttrDoc { name: "data-bits-day", values: "\"\"", description: "Compatibility day marker used by focus selectors." },
        DataAttrDoc { name: "data-value", values: "YYYY-MM-DD", description: "ISO date string for this day." },
        DataAttrDoc { name: "data-type", values: "\"day\"", description: "Cell granularity type." },
        DataAttrDoc { name: "data-selected", values: "\"\"", description: "Present when selected." },
        DataAttrDoc { name: "data-today", values: "\"\"", description: "Present when matching local today." },
        DataAttrDoc { name: "data-focused", values: "\"\"", description: "Present when active placeholder." },
        DataAttrDoc { name: "data-outside-month", values: "\"\"", description: "Present when outside the current month grid." },
        DataAttrDoc { name: "data-outside-visible-months", values: "\"\"", description: "Present when outside all visible months." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled." },
        DataAttrDoc { name: "data-unavailable", values: "\"\"", description: "Present when unavailable." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_MONTH_SELECT_PART: PartDoc = PartDoc {
    name: "CalendarMonthSelect",
    description: "Native `<select>` dropdown for jumping directly to a month.",
    props: &[
        PropDoc { name: "months", type_simple: "Vec<u8>", type_full: "Option<Vec<u8>>", default: Some("1..=12"), required: false, description: "Optional subset of month numbers (1..=12) to render." },
        PropDoc { name: "month_format", type_simple: "MonthFormat", type_full: "MonthFormat", default: Some("MonthFormat::Long"), required: false, description: "Formatting style for month option labels." },
        PropDoc { name: "month_formatter", type_simple: "Callback<u8, String>", type_full: "Option<Callback<u8, String>>", default: None, required: false, description: "Custom label formatter receiving month number (1..=12)." },
        PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables the month select independently of CalendarRoot." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-month-select", values: "\"\"", description: "Identifies the calendar month select." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_YEAR_SELECT_PART: PartDoc = PartDoc {
    name: "CalendarYearSelect",
    description: "Native `<select>` dropdown for jumping directly to a year.",
    props: &[
        PropDoc { name: "years", type_simple: "Vec<i32>", type_full: "Option<Vec<i32>>", default: None, required: false, description: "Explicit list of years to display; defaults to a range around the placeholder year." },
        PropDoc { name: "year_format", type_simple: "YearFormat", type_full: "YearFormat", default: Some("YearFormat::Numeric"), required: false, description: "Formatting style for year option labels." },
        PropDoc { name: "year_formatter", type_simple: "Callback<i32, String>", type_full: "Option<Callback<i32, String>>", default: None, required: false, description: "Custom label formatter receiving the year integer." },
        PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables the year select independently of CalendarRoot." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-calendar-year-select", values: "\"\"", description: "Identifies the calendar year select." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled." },
    ],
    css_vars: &[],
};

pub(super) const CALENDAR_DOC: ComponentDoc = ComponentDoc {
    slug: "calendar",
    title: "Calendar",
    description: "Accessible single and multiple date selection calendar grid with multi-month layouts, localized month/year selects, roving keyboard navigation, and live-region announcements.",
    keywords: "calendar date grid month year picker schedule selection multiple",
    anatomy: "use monoxus::Calendar;\n\nrsx! {\n    Calendar::Root {\n        render_children: move |snap| rsx! {\n            Calendar::Header {\n                Calendar::PrevButton {}\n                Calendar::Heading {}\n                Calendar::NextButton {}\n            }\n            for (month_idx, month) in snap.months.iter().enumerate() {\n                Calendar::Grid { month_idx,\n                    Calendar::GridHead {\n                        Calendar::GridRow {\n                            for weekday in &snap.weekdays {\n                                Calendar::HeadCell { \"{weekday}\" }\n                            }\n                        }\n                    }\n                    Calendar::GridBody {\n                        for week in &month.weeks {\n                            Calendar::GridRow {\n                                for date in week {\n                                    Calendar::Cell { date: *date, month: month.value,\n                                        Calendar::Day {}\n                                    }\n                                }\n                            }\n                        }\n                    }\n                }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-datetime/src/calendar/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/grid/",
    aria_label: "WAI-ARIA Grid Pattern",
    parts: &[
        PartDoc {
            name: "CalendarRoot",
            description: "Root container (`role=\"application\"`) managing calendar selection, placeholder month navigation, accessible heading, and polite live-region announcements.",
            props: &[
                PropDoc { name: "mode", type_simple: "CalendarMode", type_full: "monoxus::calendar::CalendarMode (Single | Multiple)", default: Some("CalendarMode::Single"), required: false, description: "Selection mode (Single or Multiple)." },
                PropDoc { name: "value", type_simple: "Option<CalendarDate>", type_full: "Option<Option<CalendarDate>>", default: None, required: false, description: "Controlled selected date in Single mode." },
                PropDoc { name: "default_value", type_simple: "CalendarDate", type_full: "Option<CalendarDate>", default: None, required: false, description: "Initial selected date when uncontrolled in Single mode." },
                PropDoc { name: "on_value_change", type_simple: "EventHandler<Option<CalendarDate>>", type_full: "Option<EventHandler<Option<CalendarDate>>>", default: None, required: false, description: "Called when the selected date changes in Single mode." },
                PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<Option<CalendarDate>>>", type_full: "Option<EventHandler<ChangeEvent<Option<CalendarDate>>>>", default: None, required: false, description: "Called with ChangeEvent metadata (value, origin, reason) when the selected date changes in Single mode." },
                PropDoc { name: "values", type_simple: "Vec<CalendarDate>", type_full: "Option<Vec<CalendarDate>>", default: None, required: false, description: "Controlled selected dates in Multiple mode." },
                PropDoc { name: "default_values", type_simple: "Vec<CalendarDate>", type_full: "Option<Vec<CalendarDate>>", default: None, required: false, description: "Initial selected dates when uncontrolled in Multiple mode." },
                PropDoc { name: "on_values_change", type_simple: "EventHandler<Vec<CalendarDate>>", type_full: "Option<EventHandler<Vec<CalendarDate>>>", default: None, required: false, description: "Called when the selected dates change in Multiple mode." },
                PropDoc { name: "on_values_change_details", type_simple: "EventHandler<ChangeEvent<Vec<CalendarDate>>>", type_full: "Option<EventHandler<ChangeEvent<Vec<CalendarDate>>>>", default: None, required: false, description: "Called with ChangeEvent metadata (value, origin, reason) when the selected dates change in Multiple mode." },
                PropDoc { name: "on_date_select", type_simple: "EventHandler<CalendarDate>", type_full: "Option<EventHandler<CalendarDate>>", default: None, required: false, description: "Called whenever a date cell is activated." },
                PropDoc { name: "max_days", type_simple: "usize", type_full: "Option<usize>", default: None, required: false, description: "Maximum number of selected dates in Multiple mode." },
                PropDoc { name: "placeholder", type_simple: "CalendarDate", type_full: "Option<CalendarDate>", default: None, required: false, description: "Controlled focused/visible placeholder date." },
                PropDoc { name: "default_placeholder", type_simple: "CalendarDate", type_full: "Option<CalendarDate>", default: None, required: false, description: "Initial focused/visible placeholder date when uncontrolled." },
                PropDoc { name: "today", type_simple: "CalendarDate", type_full: "Option<CalendarDate>", default: None, required: false, description: "Explicit pinned \"today\" date override for deterministic SSR/hydration." },
                PropDoc { name: "on_placeholder_change", type_simple: "EventHandler<CalendarDate>", type_full: "Option<EventHandler<CalendarDate>>", default: None, required: false, description: "Called when the visible/focused placeholder date changes." },
                PropDoc { name: "on_placeholder_change_details", type_simple: "EventHandler<ChangeEvent<CalendarDate>>", type_full: "Option<EventHandler<ChangeEvent<CalendarDate>>>", default: None, required: false, description: "Called with ChangeEvent metadata (value, origin, reason) when the visible/focused placeholder date changes." },
                PropDoc { name: "min_value", type_simple: "CalendarDate", type_full: "Option<CalendarDate>", default: None, required: false, description: "Earliest selectable date (inclusive)." },
                PropDoc { name: "max_value", type_simple: "CalendarDate", type_full: "Option<CalendarDate>", default: None, required: false, description: "Latest selectable date (inclusive)." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables all calendar interactions." },
                PropDoc { name: "read_only", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Allows navigation while preventing selection changes." },
                PropDoc { name: "prevent_deselect", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Prevents deselecting the active date in Single mode." },
                PropDoc { name: "paged_navigation", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Advances navigation buttons by `number_of_months` instead of 1 month." },
                PropDoc { name: "fixed_weeks", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Always renders 6 week rows per month grid." },
                PropDoc { name: "number_of_months", type_simple: "usize", type_full: "usize", default: Some("1"), required: false, description: "Number of consecutive months displayed simultaneously." },
                PropDoc { name: "week_starts_on", type_simple: "Weekday", type_full: "Option<Weekday>", default: None, required: false, description: "Overrides the locale default first day of the week." },
                PropDoc { name: "weekday_format", type_simple: "WeekdayFormat", type_full: "WeekdayFormat", default: Some("WeekdayFormat::Narrow"), required: false, description: "Formatting style for weekday column headers." },
                PropDoc { name: "month_format", type_simple: "MonthFormat", type_full: "MonthFormat", default: Some("MonthFormat::Long"), required: false, description: "Formatting style for month headings and options." },
                PropDoc { name: "year_format", type_simple: "YearFormat", type_full: "YearFormat", default: Some("YearFormat::Numeric"), required: false, description: "Formatting style for year headings and options." },
                PropDoc { name: "locale", type_simple: "CalendarLocale", type_full: "Option<CalendarLocale>", default: None, required: false, description: "Locale used for month/weekday labels and week start defaults; inherits from <MonoxusConfig default_locale> when None (falling back to CalendarLocale::EnUs)." },
                PropDoc { name: "calendar_label", type_simple: "String", type_full: "String", default: Some("\"Event\""), required: false, description: "Accessible label prefix combined with the visible month heading." },
                PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<Direction>", default: None, required: false, description: "Reading direction override (Ltr or Rtl)." },
                PropDoc { name: "disable_days_outside_month", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Disables pointer/keyboard selection on outside-month day cells." },
                PropDoc { name: "initial_focus", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Automatically focuses the active day cell on mount." },
                PropDoc { name: "is_date_disabled", type_simple: "Callback<CalendarDate, bool>", type_full: "Option<Callback<CalendarDate, bool>>", default: None, required: false, description: "Predicate returning true for dates that cannot be focused or selected." },
                PropDoc { name: "is_date_unavailable", type_simple: "Callback<CalendarDate, bool>", type_full: "Option<Callback<CalendarDate, bool>>", default: None, required: false, description: "Predicate returning true for dates that are focusable but cannot be selected." },
                PropDoc { name: "render_children", type_simple: "Callback<CalendarSnapshot, Element>", type_full: "Option<Callback<CalendarSnapshot, Element>>", default: None, required: false, description: "Render callback receiving a reactive CalendarSnapshot with visible months and weekdays." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-calendar-root", values: "\"\"", description: "Identifies the calendar root container." },
                DataAttrDoc { name: "data-invalid", values: "\"\"", description: "Present when the current selection is invalid." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the calendar is disabled." },
                DataAttrDoc { name: "data-readonly", values: "\"\"", description: "Present when the calendar is read-only." },
            ],
            css_vars: &[],
        },
        CALENDAR_HEADER_PART,
        CALENDAR_HEADING_PART,
        CALENDAR_PREV_BUTTON_PART,
        CALENDAR_NEXT_BUTTON_PART,
        CALENDAR_GRID_PART,
        CALENDAR_GRID_HEAD_PART,
        CALENDAR_GRID_BODY_PART,
        CALENDAR_GRID_ROW_PART,
        CALENDAR_HEAD_CELL_PART,
        CALENDAR_CELL_PART,
        CALENDAR_DAY_PART,
        CALENDAR_MONTH_SELECT_PART,
        CALENDAR_YEAR_SELECT_PART,
        PartDoc {
            name: "CalendarTodayProvider",
            description: "Zero-wrapper-DOM context provider pinning the resolved local \"today\" date for descendant calendar and date-time primitives so SSR and client hydration remain deterministic.",
            props: &[
                PropDoc { name: "today", type_simple: "CalendarDate", type_full: "Option<CalendarDate>", default: None, required: false, description: "Explicit pinned \"today\" date; inherits any ancestor pinned date when None." },
            ],
            data_attrs: &[],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "ArrowLeft / ArrowRight", description: "Moves focus to the previous or next day (direction-aware in RTL)." },
        KeyboardDoc { key: "ArrowUp / ArrowDown", description: "Moves focus to the same weekday in the previous or next week." },
        KeyboardDoc { key: "Home / End", description: "Moves focus to the start or end of the current week." },
        KeyboardDoc { key: "PageUp / PageDown", description: "Moves focus to the previous or next month." },
        KeyboardDoc { key: "Shift + PageUp / PageDown", description: "Moves focus to the previous or next year." },
        KeyboardDoc { key: "Enter / Space", description: "Selects or toggles the focused day cell." },
    ],
};
