use iconoxus::lucide::Search;
use monoxus::{AccessibleIcon, Button};

rsx! {
    Button {
        AccessibleIcon {
            label: "Search",
            child: move |props: Vec<Attribute>| rsx! { Search { attributes: props } },
        }
    }
}