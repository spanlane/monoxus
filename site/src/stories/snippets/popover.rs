use iconoxus::lucide::{Info, X};
use monoxus::Popover;

rsx! {
    Popover {
        Popover::Trigger {
            "aria-label": "Shipping information",
            Info {
                "aria-hidden": "true",
            }
        }
        Popover::Portal {
            Popover::Backdrop {}
            Popover::Positioner {
                side_offset: 8.0,
                Popover::Popup {
                    Popover::Arrow {}
                    Popover::Title {
                        "Free shipping"
                    }
                    Popover::Description {
                        "Orders over $50 arrive in 3–5 business days at no extra cost."
                    }
                    a {
                        href: "#shipping-policy",
                        "View shipping policy"
                    }
                    Popover::Close {
                        "aria-label": "Close",
                        X {
                            "aria-hidden": "true",
                        }
                    }
                }
            }
        }
    }
}