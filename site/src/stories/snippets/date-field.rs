use monoxus::DateField;

rsx! {
    DateField {
        default_value: DateField::Date::from_ymd_clamped(2026, 5, 14),
        div {
            DateField::Label {
                "Birthday"
            }
            DateField::Input {
                render_children: move |segments: Vec<DateField::SegmentItem>| rsx! {
                    for seg in segments {
                        DateField::Segment {
                            part: seg.kind(),
                            index: seg.index,
                        }
                    }
                },
            }
        }
    }
}