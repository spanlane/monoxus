use iconoxus::lucide::Check;
use monoxus::Checkbox;

rsx! {
    label {
        Checkbox {
            default_checked: Checkbox::CheckedState::Checked,
            Checkbox::Indicator {
                Check {}
            }
        }
        "Enable notifications"
    }
}