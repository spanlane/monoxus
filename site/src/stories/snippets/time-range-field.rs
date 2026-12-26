use monoxus::TimeRangeField;

rsx! {
    TimeRangeField {
        default_value: TimeRangeField::TimeRange::between(
            TimeRangeField::Time::from_hms_clamped(9, 0, 0),
            TimeRangeField::Time::from_hms_clamped(17, 30, 0),
        ),
        TimeRangeField::Label {
            "Business hours"
        }
        div {
            TimeRangeField::Input {
                kind: TimeRangeField::InputKind::Start,
                render_children: move |segments: Vec<TimeRangeField::SegmentItem>| rsx! {
                    for seg in segments {
                        TimeRangeField::Segment {
                            part: seg.kind(),
                            index: seg.index,
                        }
                    }
                },
            }
            span {
                "aria-hidden": "true",
                "to"
            }
            TimeRangeField::Input {
                kind: TimeRangeField::InputKind::End,
                render_children: move |segments: Vec<TimeRangeField::SegmentItem>| rsx! {
                    for seg in segments {
                        TimeRangeField::Segment {
                            part: seg.kind(),
                            index: seg.index,
                        }
                    }
                },
            }
        }
    }
}