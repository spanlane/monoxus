use monoxus::Select;
use iconoxus::lucide::{Check, ChevronDown, ChevronUp, ChevronsUpDown};

const APPLES: [(&str, &str); 5] = [
    ("gala", "Gala"),
    ("fuji", "Fuji"),
    ("honeycrisp", "Honeycrisp"),
    ("granny-smith", "Granny Smith"),
    ("pink-lady", "Pink Lady"),
];

rsx! {
    div {
        Select {
            Select::Label {
                "Apple"
            }
            Select::Trigger {
                Select::Value {
                    placeholder: "Select apple",
                }
                Select::Icon {
                    ChevronsUpDown {
                        "aria-hidden": "true",
                    }
                }
            }
            Select::Portal {
                Select::Positioner {
                    side_offset: 4.0,
                    Select::Popup {
                        Select::ScrollUpArrow {
                            ChevronUp {
                                "aria-hidden": "true",
                            }
                        }
                        Select::List {
                            for (value, label) in APPLES {
                                Select::Item {
                                    value: value,
                                    label: label,
                                    Select::ItemIndicator {
                                        Check {
                                            "aria-hidden": "true",
                                        }
                                    }
                                    Select::ItemText {
                                        "{label}"
                                    }
                                }
                            }
                        }
                        Select::ScrollDownArrow {
                            ChevronDown {
                                "aria-hidden": "true",
                            }
                        }
                    }
                }
            }
        }
    }
}