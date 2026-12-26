use monoxus::Switch;

rsx! {
    label {
        Switch {
            default_checked: true,
            Switch::Thumb {}
        }
        "Notifications"
    }
}