use iconoxus::lucide::{Check, ChevronDown, X};
use monoxus::Combobox;

const FRUITS: [(&str, &str); 25] = [
    ("apple", "Apple"),
    ("banana", "Banana"),
    ("orange", "Orange"),
    ("pineapple", "Pineapple"),
    ("grape", "Grape"),
    ("mango", "Mango"),
    ("strawberry", "Strawberry"),
    ("blueberry", "Blueberry"),
    ("raspberry", "Raspberry"),
    ("blackberry", "Blackberry"),
    ("cherry", "Cherry"),
    ("peach", "Peach"),
    ("pear", "Pear"),
    ("plum", "Plum"),
    ("kiwi", "Kiwi"),
    ("watermelon", "Watermelon"),
    ("cantaloupe", "Cantaloupe"),
    ("honeydew", "Honeydew"),
    ("papaya", "Papaya"),
    ("guava", "Guava"),
    ("lychee", "Lychee"),
    ("pomegranate", "Pomegranate"),
    ("apricot", "Apricot"),
    ("grapefruit", "Grapefruit"),
    ("passionfruit", "Passionfruit"),
];

rsx! {
    Combobox {
        div {
            label {
                r#for: "combobox-hero-input",
                "Choose a fruit"
            }
            Combobox::InputGroup {
                Combobox::Input {
                    id: "combobox-hero-input",
                    placeholder: "e.g. Apple",
                }
                div {
                    Combobox::Clear {
                        "aria-label": "Clear selection",
                        X {
                            "aria-hidden": "true",
                        }
                    }
                    Combobox::Trigger {
                        "aria-label": "Open popup",
                        ChevronDown {
                            "aria-hidden": "true",
                        }
                    }
                }
            }
        }
        Combobox::Portal {
            Combobox::Positioner {
                side_offset: 4.0,
                Combobox::Popup {
                    Combobox::Empty {
                        div {
                            "No fruits found."
                        }
                    }
                    Combobox::List {
                        for (value, label) in FRUITS {
                            Combobox::Item {
                                value: value,
                                label: label,
                                Combobox::ItemIndicator {
                                    Check {
                                        "aria-hidden": "true",
                                    }
                                }
                                span {
                                    "{label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}