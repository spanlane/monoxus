use monoxus::TimeField;

rsx! {
    TimeField {
        default_value: TimeField::Time::from_hms_clamped(9, 30, 0),
        div {
            TimeField::Label {
                "Appointment time"
            }
            TimeField::Input {
                render_children: move |segments: Vec<TimeField::SegmentItem>| rsx! {
                    for seg in segments {
                        TimeField::Segment {
                            part: seg.kind(),
                            index: seg.index,
                        }
                    }
                },
            }
        }
    }
}