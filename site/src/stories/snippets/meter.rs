use monoxus::Meter;

rsx! {
    Meter {
        value: 24.0,
        Meter::Label {
            "Storage Used"
        }
        Meter::Value {}
        Meter::Track {
            Meter::Indicator {}
        }
    }
}