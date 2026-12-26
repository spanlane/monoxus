use super::date_field::DATE_FIELD_SEGMENT_PART;
use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const DATE_RANGE_FIELD_INPUT_PART: PartDoc = PartDoc {
    name: "DateRangeFieldInput",
    description: "Endpoint container (`Start` or `End`) hosting DateRangeField::Segment items and optional hidden form `<input>`.",
    props: &[
        PropDoc { name: "kind", type_simple: "DateRangeField::InputKind", type_full: "DateRangeField::InputKind (Start | End)", default: None, required: true, description: "Which range endpoint this input edits (Start or End)." },
        PropDoc { name: "name", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Form field name for this endpoint's hidden `<input>`." },
        PropDoc { name: "form", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Associates the hidden input with a form ID." },
        PropDoc { name: "render_children", type_simple: "Callback<Vec<DateRangeField::SegmentItem>, Element>", type_full: "Option<Callback<Vec<DateRangeField::SegmentItem>, Element>>", default: None, required: false, description: "Render callback receiving the ordered segment items for this endpoint." },
    ],
    data_attrs: &[
        DataAttrDoc { name: "data-date-field-input", values: "\"\"", description: "Identifies the underlying date field input." },
        DataAttrDoc { name: "data-range-field-part", values: "\"start\" | \"end\"", description: "Identifies whether this input is the start or end endpoint." },
        DataAttrDoc { name: "data-invalid", values: "\"\"", description: "Present when this endpoint or range is invalid." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled." },
        DataAttrDoc { name: "data-required", values: "\"\"", description: "Present when required." },
    ],
    css_vars: &[],
};

pub(super) const DATE_RANGE_FIELD_LABEL_PART: PartDoc = PartDoc {
    name: "DateRangeFieldLabel",
    description: "Accessible label (`<span>`) linked to the range group via `aria-labelledby`; clicking focuses the first start segment.",
    props: &[],
    data_attrs: &[
        DataAttrDoc { name: "data-date-range-field-label", values: "\"\"", description: "Identifies the date range field label." },
        DataAttrDoc { name: "data-invalid", values: "\"\"", description: "Present when invalid." },
        DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled." },
    ],
    css_vars: &[],
};

pub(super) const DATE_RANGE_FIELD_DOC: ComponentDoc = ComponentDoc {
    slug: "date-range-field",
    title: "Date Range Field",
    description: "Dual-endpoint segmented date and date-time range input with seamless arrow-key traversal across start and end inputs, chronological order validation, and per-endpoint hidden form inputs.",
    keywords: "date range field start end input segment spinbutton validation form",
    anatomy: "use monoxus::DateRangeField;\n\nrsx! {\n    DateRangeField {\n        DateRangeField::Label {}\n        DateRangeField::Input {\n            DateRangeField::Segment {}\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-datetime/src/date_range_field/mod.rs",
    parts: &[
        PartDoc {
            name: "DateRangeFieldRoot",
            description: "Group container (`<div role=\"group\">`) coordinating start/end segmented inputs, range validation, and Field context. Renders segments via re-exported `DateRangeField::Segment`.",
            props: &[
                PropDoc { name: "value", type_simple: "DateValueRange", type_full: "Option<DateValueRange>", default: None, required: false, description: "Controlled aggregate date range `{ start, end }`." },
                PropDoc { name: "default_value", type_simple: "DateValueRange", type_full: "Option<DateValueRange>", default: None, required: false, description: "Initial date range when uncontrolled." },
                PropDoc { name: "on_value_change", type_simple: "EventHandler<DateValueRange>", type_full: "Option<EventHandler<DateValueRange>>", default: None, required: false, description: "Called when either endpoint updates the range." },
                PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<DateValueRange>>", type_full: "Option<EventHandler<ChangeEvent<DateValueRange>>>", default: None, required: false, description: "Called with ChangeEvent metadata (value, origin, reason) when either endpoint updates the range." },
                PropDoc { name: "start_value", type_simple: "Option<DateValue>", type_full: "Option<Option<DateValue>>", default: None, required: false, description: "Controlled start endpoint override." },
                PropDoc { name: "on_start_value_change", type_simple: "EventHandler<Option<DateValue>>", type_full: "Option<EventHandler<Option<DateValue>>>", default: None, required: false, description: "Called when the start endpoint changes." },
                PropDoc { name: "on_start_value_change_details", type_simple: "EventHandler<ChangeEvent<Option<DateValue>>>", type_full: "Option<EventHandler<ChangeEvent<Option<DateValue>>>>", default: None, required: false, description: "Called with ChangeEvent metadata (value, origin, reason) when the start endpoint changes." },
                PropDoc { name: "end_value", type_simple: "Option<DateValue>", type_full: "Option<Option<DateValue>>", default: None, required: false, description: "Controlled end endpoint override." },
                PropDoc { name: "on_end_value_change", type_simple: "EventHandler<Option<DateValue>>", type_full: "Option<EventHandler<Option<DateValue>>>", default: None, required: false, description: "Called when the end endpoint changes." },
                PropDoc { name: "on_end_value_change_details", type_simple: "EventHandler<ChangeEvent<Option<DateValue>>>", type_full: "Option<EventHandler<ChangeEvent<Option<DateValue>>>>", default: None, required: false, description: "Called with ChangeEvent metadata (value, origin, reason) when the end endpoint changes." },
                PropDoc { name: "placeholder", type_simple: "DateValue", type_full: "Option<DateValue>", default: None, required: false, description: "Controlled placeholder shared by empty segments." },
                PropDoc { name: "default_placeholder", type_simple: "DateValue", type_full: "Option<DateValue>", default: None, required: false, description: "Initial placeholder when uncontrolled." },
                PropDoc { name: "today", type_simple: "CalendarDate", type_full: "Option<CalendarDate>", default: None, required: false, description: "Explicit pinned \"today\" date override for deterministic SSR/hydration." },
                PropDoc { name: "on_placeholder_change", type_simple: "EventHandler<DateValue>", type_full: "Option<EventHandler<DateValue>>", default: None, required: false, description: "Called when the placeholder value changes." },
                PropDoc { name: "on_placeholder_change_details", type_simple: "EventHandler<ChangeEvent<DateValue>>", type_full: "Option<EventHandler<ChangeEvent<DateValue>>>", default: None, required: false, description: "Called with ChangeEvent metadata (value, origin, reason) when the placeholder value changes." },
                PropDoc { name: "on_focus_out", type_simple: "EventHandler<FocusEvent>", type_full: "Option<EventHandler<FocusEvent>>", default: None, required: false, description: "Called when focus leaves the entire range field group." },
                PropDoc { name: "granularity", type_simple: "Granularity", type_full: "Option<Granularity>", default: None, required: false, description: "Explicit segment precision (Day, Hour, Minute, Second)." },
                PropDoc { name: "hour_cycle", type_simple: "HourCycle", type_full: "Option<HourCycle>", default: None, required: false, description: "12-hour or 24-hour clock override for time segments." },
                PropDoc { name: "locale", type_simple: "CalendarLocale", type_full: "Option<CalendarLocale>", default: None, required: false, description: "Locale determining segment order and separators; inherits from <MonoxusConfig default_locale> when None (falling back to CalendarLocale::EnUs)." },
                PropDoc { name: "hide_time_zone", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Hides the time-zone literal segment when present." },
                PropDoc { name: "min_value", type_simple: "DateValue", type_full: "Option<DateValue>", default: None, required: false, description: "Minimum valid date/date-time (inclusive)." },
                PropDoc { name: "max_value", type_simple: "DateValue", type_full: "Option<DateValue>", default: None, required: false, description: "Maximum valid date/date-time (inclusive)." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables both start and end inputs." },
                PropDoc { name: "read_only", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Makes all segments read-only." },
                PropDoc { name: "required", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Marks both endpoint inputs as required." },
                PropDoc { name: "read_only_segments", type_simple: "Vec<EditableSegmentKind>", type_full: "Vec<EditableSegmentKind>", default: Some("Vec::new()"), required: false, description: "Specific segments locked as read-only." },
                PropDoc { name: "is_date_unavailable", type_simple: "Callback<CalendarDate, bool>", type_full: "Option<Callback<CalendarDate, bool>>", default: None, required: false, description: "Marks matching calendar dates as unavailable/invalid." },
                PropDoc { name: "validate", type_simple: "Callback<DateValueRange, Option<Vec<String>>>", type_full: "Option<Callback<DateValueRange, Option<Vec<String>>>>", default: None, required: false, description: "Custom validator receiving the complete DateValueRange." },
                PropDoc { name: "on_invalid", type_simple: "EventHandler<DateRangeField::InvalidEvent>", type_full: "Option<EventHandler<DateRangeField::InvalidEvent>>", default: None, required: false, description: "Called when range validation transitions to invalid." },
                PropDoc { name: "error_message_id", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Element ID of an external error message linked via aria-describedby when invalid." },
                PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<Direction>", default: None, required: false, description: "Reading direction override (Ltr or Rtl)." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-date-range-field-root", values: "\"\"", description: "Identifies the date range field root container." },
                DataAttrDoc { name: "data-invalid", values: "\"\"", description: "Present when the range is invalid." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled." },
            ],
            css_vars: &[],
        },
        DATE_RANGE_FIELD_INPUT_PART,
        DATE_FIELD_SEGMENT_PART,
        DATE_RANGE_FIELD_LABEL_PART,
    ],
    keyboard: &[
        KeyboardDoc { key: "ArrowLeft / ArrowRight", description: "Moves focus across segments and seamlessly crosses between Start and End inputs (direction-aware in RTL)." },
        KeyboardDoc { key: "ArrowUp / ArrowDown", description: "Increments or decrements the focused segment value." },
        KeyboardDoc { key: "PageUp / PageDown", description: "Steps the focused segment by a larger increment." },
        KeyboardDoc { key: "Home / End", description: "Sets the focused segment to its minimum or maximum value." },
        KeyboardDoc { key: "0-9", description: "Types numeric digits directly into the segment and auto-advances when complete." },
        KeyboardDoc { key: "Backspace / Delete", description: "Deletes digits or clears the focused segment back to its placeholder." },
    ],
};
