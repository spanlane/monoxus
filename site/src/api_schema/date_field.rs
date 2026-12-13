use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const DATE_FIELD_INPUT_PART: PartDoc = PartDoc {
    name: "DateFieldInput",
    description: "Group container (`role=\"group\"`) hosting segments and rendering an automatic hidden `<input>` when `name` or `form` is set.",
    props: &[
        PropDoc { name: "name", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Form field name for the hidden `<input>` submitting ISO-8601 values." },
        PropDoc { name: "form", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Associates the hidden input with a form ID." },
        PropDoc { name: "render_children", type_simple: "Callback<Vec<DateFieldSegmentItem>, Element>", type_full: "Option<Callback<Vec<DateFieldSegmentItem>, Element>>", default: None, required: false, description: "Render callback receiving the ordered locale segment items." },
        PropDoc { name: "on_focus_out", type_simple: "EventHandler<FocusEvent>", type_full: "Option<EventHandler<FocusEvent>>", default: None, required: false, description: "Called when focus leaves the input group." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-date-field-input", values: "\"\"", description: "Identifies the date field input container." },
        DataAttrDoc { name: "data-invalid", values: "\"\"", description: "Present when the field is invalid." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled." },
        DataAttrDoc { name: "data-required", values: "\"\"", description: "Present when required." },
        DataAttrDoc { name: "data-range-field-part", values: "\"start\" | \"end\"", description: "Present only when rendered inside a DateRangeField." },
    ],
    css_vars: &[],
};

pub(super) const DATE_FIELD_SEGMENT_PART: PartDoc = PartDoc {
    name: "DateFieldSegment",
    description: "Individual interactive spinbutton (`role=\"spinbutton\"`) or literal separator segment.",
    props: &[
        PropDoc { name: "part", type_simple: "SegmentKind", type_full: "SegmentKind", default: None, required: true, description: "Segment kind (Month, Day, Year, Hour, Minute, Second, DayPeriod, Literal, TimeZoneName)." },
        PropDoc { name: "index", type_simple: "usize", type_full: "Option<usize>", default: None, required: false, description: "Template position index distinguishing repeated literal segments." },
        PropDoc { name: "on_paste", type_simple: "EventHandler<ClipboardEvent>", type_full: "Option<EventHandler<ClipboardEvent>>", default: None, required: false, description: "Paste handler composed with ISO date parsing." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-date-field-segment", values: "\"\"", description: "Identifies a date field segment." },
        DataAttrDoc { name: "data-segment", values: "\"year\" | \"month\" | \"day\" | \"hour\" | \"minute\" | \"second\" | \"dayPeriod\" | \"literal\" | \"timeZoneName\"", description: "Segment kind token." },
        DataAttrDoc { name: "data-placeholder", values: "\"\"", description: "Present when showing a placeholder value." },
        DataAttrDoc { name: "data-invalid", values: "\"\"", description: "Present when the field is invalid." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled." },
        DataAttrDoc { name: "data-readonly", values: "\"\"", description: "Present when read-only." },
    ],
    css_vars: &[],
};

pub(super) const DATE_FIELD_LABEL_PART: PartDoc = PartDoc {
    name: "DateFieldLabel",
    description: "Accessible label linked to DateFieldInput via `aria-labelledby`; clicking focuses the first interactive segment.",
    props: &[],
    data_attrs: &[
        DataAttrDoc { name: "data-date-field-label", values: "\"\"", description: "Identifies the date field label." },
        DataAttrDoc { name: "data-invalid", values: "\"\"", description: "Present when invalid." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled." },
    ],
    css_vars: &[],
};

pub(super) const DATE_FIELD_DOC: ComponentDoc = ComponentDoc {
    slug: "date-field",
    title: "Date Field",
    description: "Segmented date and date-time spinbutton input with locale-aware formatting, keyboard stepping, clipboard paste parsing, validation, Field context integration, and hidden form input sync.",
    keywords: "date field input segment spinbutton datetime form validation locale",
    anatomy: "use monoxus::DateField;\n\nrsx! {\n    DateField::Root {\n        DateField::Label { \"Event date\" }\n        DateField::Input {\n            render_children: move |segments| rsx! {\n                for seg in segments {\n                    DateField::Segment {\n                        key: \"{seg.index}\",\n                        part: seg.kind(),\n                        index: Some(seg.index),\n                    }\n                }\n            }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-datetime/src/date_field/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/spinbutton/",
    aria_label: "WAI-ARIA Spinbutton Pattern",
    parts: &[
        PartDoc {
            name: "DateFieldRoot",
            description: "Non-DOM state provider managing segmented date/date-time editing, validation, accessible description, and live-region announcements.",
            props: &[
                PropDoc { name: "value", type_simple: "Option<DateValue>", type_full: "Option<Option<DateValue>>", default: None, required: false, description: "Controlled date or date-time value." },
                PropDoc { name: "default_value", type_simple: "DateValue", type_full: "Option<DateValue>", default: None, required: false, description: "Initial value when uncontrolled." },
                PropDoc { name: "on_value_change", type_simple: "EventHandler<Option<DateValue>>", type_full: "Option<EventHandler<Option<DateValue>>>", default: None, required: false, description: "Called when a complete value is committed or cleared." },
                PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<Option<DateValue>>>", type_full: "Option<EventHandler<ChangeEvent<Option<DateValue>>>>", default: None, required: false, description: "Called with ChangeEvent metadata (value, origin, reason) when a complete value is committed or cleared." },
                PropDoc { name: "placeholder", type_simple: "DateValue", type_full: "Option<DateValue>", default: None, required: false, description: "Controlled reference placeholder used when stepping empty segments." },
                PropDoc { name: "default_placeholder", type_simple: "DateValue", type_full: "Option<DateValue>", default: None, required: false, description: "Initial placeholder date when uncontrolled." },
                PropDoc { name: "today", type_simple: "CalendarDate", type_full: "Option<CalendarDate>", default: None, required: false, description: "Explicit pinned \"today\" date override for deterministic SSR/hydration." },
                PropDoc { name: "on_placeholder_change", type_simple: "EventHandler<DateValue>", type_full: "Option<EventHandler<DateValue>>", default: None, required: false, description: "Called when the placeholder value changes." },
                PropDoc { name: "on_placeholder_change_details", type_simple: "EventHandler<ChangeEvent<DateValue>>", type_full: "Option<EventHandler<ChangeEvent<DateValue>>>", default: None, required: false, description: "Called with ChangeEvent metadata (value, origin, reason) when the placeholder value changes." },
                PropDoc { name: "on_focus_out", type_simple: "EventHandler<FocusEvent>", type_full: "Option<EventHandler<FocusEvent>>", default: None, required: false, description: "Called when focus leaves the composite field input." },
                PropDoc { name: "granularity", type_simple: "Granularity", type_full: "Option<Granularity>", default: None, required: false, description: "Explicit segment precision (Day, Hour, Minute, Second); inferred from value/placeholder when None." },
                PropDoc { name: "hour_cycle", type_simple: "HourCycle", type_full: "Option<HourCycle>", default: None, required: false, description: "12-hour or 24-hour clock override for time segments." },
                PropDoc { name: "locale", type_simple: "CalendarLocale", type_full: "Option<CalendarLocale>", default: None, required: false, description: "Locale determining segment order, separators, and announcements; inherits from <MonoxusConfig default_locale> when None (falling back to CalendarLocale::EnUs)." },
                PropDoc { name: "hide_time_zone", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Hides the time-zone literal segment when present." },
                PropDoc { name: "min_value", type_simple: "DateValue", type_full: "Option<DateValue>", default: None, required: false, description: "Minimum valid date/date-time (inclusive)." },
                PropDoc { name: "max_value", type_simple: "DateValue", type_full: "Option<DateValue>", default: None, required: false, description: "Maximum valid date/date-time (inclusive)." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables all segments and hidden form input." },
                PropDoc { name: "read_only", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Makes all segments focusable but non-editable." },
                PropDoc { name: "required", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Marks the field and hidden input as required." },
                PropDoc { name: "read_only_segments", type_simple: "Vec<EditableSegmentKind>", type_full: "Vec<EditableSegmentKind>", default: Some("Vec::new()"), required: false, description: "Specific segments locked as read-only while others remain editable." },
                PropDoc { name: "is_date_unavailable", type_simple: "Callback<CalendarDate, bool>", type_full: "Option<Callback<CalendarDate, bool>>", default: None, required: false, description: "Marks matching calendar dates as invalid/unavailable." },
                PropDoc { name: "validate", type_simple: "Callback<DateValue, Option<Vec<String>>>", type_full: "Option<Callback<DateValue, Option<Vec<String>>>>", default: None, required: false, description: "Custom validator returning optional error messages." },
                PropDoc { name: "on_invalid", type_simple: "EventHandler<FieldInvalidEvent>", type_full: "Option<EventHandler<FieldInvalidEvent>>", default: None, required: false, description: "Called when validation transitions to an invalid reason." },
                PropDoc { name: "error_message_id", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Element ID of an external error message linked via aria-describedby when invalid." },
                PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<Direction>", default: None, required: false, description: "Reading direction override (Ltr or Rtl)." },
            ],
            data_attrs: &[],
            css_vars: &[],
        },
        DATE_FIELD_INPUT_PART,
        DATE_FIELD_SEGMENT_PART,
        DATE_FIELD_LABEL_PART,
    ],
    keyboard: &[
        KeyboardDoc { key: "ArrowLeft / ArrowRight", description: "Moves focus to the previous or next interactive segment (direction-aware in RTL)." },
        KeyboardDoc { key: "ArrowUp / ArrowDown", description: "Increments or decrements the focused segment value." },
        KeyboardDoc { key: "PageUp / PageDown", description: "Steps the focused segment by a larger increment." },
        KeyboardDoc { key: "Home / End", description: "Sets the focused segment to its minimum or maximum value." },
        KeyboardDoc { key: "0-9", description: "Types numeric digits directly into the segment and auto-advances when complete." },
        KeyboardDoc { key: "Backspace / Delete", description: "Deletes digits or clears the focused segment back to its placeholder." },
        KeyboardDoc { key: "A / P", description: "Toggles AM/PM when focused on a DayPeriod segment." },
    ],
};
