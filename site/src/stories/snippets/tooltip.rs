use iconoxus::lucide::{Bold, Italic, Underline};
use monoxus::Tooltip;

rsx! {
    Tooltip::Provider {
        div {
            Tooltip {
                Tooltip::Trigger {
                    aria_label: "Bold",
                    Bold {
                        size: "16",
                        "aria-hidden": "true",
                    }
                }
                Tooltip::Portal {
                    Tooltip::Positioner {
                        side_offset: 11.0,
                        Tooltip::Popup {
                            Tooltip::Arrow {}
                            "Bold"
                        }
                    }
                }
            }
            Tooltip {
                Tooltip::Trigger {
                    aria_label: "Italic",
                    Italic {
                        size: "16",
                        "aria-hidden": "true",
                    }
                }
                Tooltip::Portal {
                    Tooltip::Positioner {
                        side_offset: 11.0,
                        Tooltip::Popup {
                            Tooltip::Arrow {}
                            "Italic"
                        }
                    }
                }
            }
            Tooltip {
                Tooltip::Trigger {
                    aria_label: "Underline",
                    Underline {
                        size: "16",
                        "aria-hidden": "true",
                    }
                }
                Tooltip::Portal {
                    Tooltip::Positioner {
                        side_offset: 11.0,
                        Tooltip::Popup {
                            Tooltip::Arrow {}
                            "Underline"
                        }
                    }
                }
            }
        }
    }
}