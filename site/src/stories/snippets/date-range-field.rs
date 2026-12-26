use monoxus::DateRangeField;

rsx! {
    DateRangeField {
        default_value: DateRangeField::DateValueRange::between(
            DateRangeField::Date::from_ymd_clamped(2026, 5, 10),
            DateRangeField::Date::from_ymd_clamped(2026, 5, 16),
        ),
        DateRangeField::Label {
            "Hotel dates"
        }
        div {
            DateRangeField::Input {
                kind: DateRangeField::InputKind::Start,
                render_children: move |segments: Vec<DateRangeField::SegmentItem>| rsx! {
                    for seg in segments {
                        DateRangeField::Segment {
                            part: seg.kind(),
                            index: seg.index,
                        }
                    }
                },
            }
            span {
                "aria-hidden": "true",
                "–"
            }
            DateRangeField::Input {
                kind: DateRangeField::InputKind::End,
                render_children: move |segments: Vec<DateRangeField::SegmentItem>| rsx! {
                    for seg in segments {
                        DateRangeField::Segment {
                            part: seg.kind(),
                            index: seg.index,
                        }
                    }
                },
            }
        }
    }
}