use iconoxus::lucide::ChevronRight;
use monoxus::Collapsible;

rsx! {
    Collapsible {
        Collapsible::Trigger {
            "Recovery keys"
            ChevronRight {
                "aria-hidden": "true",
            }
        }
        Collapsible::Panel {
            div {
                div {
                    "alien-bean-pasta"
                }
                div {
                    "wild-irish-burrito"
                }
                div {
                    "horse-battery-staple"
                }
            }
        }
    }
}