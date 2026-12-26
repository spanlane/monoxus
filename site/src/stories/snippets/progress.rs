use monoxus::Progress;

rsx! {
    Progress {
        value: 20.0,
        Progress::Label {
            "Export data"
        }
        Progress::Value {}
        Progress::Track {
            Progress::Indicator {}
        }
    }
}