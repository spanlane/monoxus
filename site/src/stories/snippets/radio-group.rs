use monoxus::RadioGroup;

const APPLES: [(&str, &str); 3] = [
    ("fuji-apple", "Fuji"),
    ("gala-apple", "Gala"),
    ("granny-smith-apple", "Granny Smith"),
];

rsx! {
    RadioGroup {
        default_value: "fuji-apple",
        "aria-labelledby": "best-apple-caption",
        div {
            id: "best-apple-caption",
            "Best apple"
        }
        for (val, text) in APPLES {
            label {
                RadioGroup::Item {
                    value: val,
                    RadioGroup::Indicator {}
                }
                "{text}"
            }
        }
    }
}