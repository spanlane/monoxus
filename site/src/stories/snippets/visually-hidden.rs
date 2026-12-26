use iconoxus::lucide::Star;
use monoxus::VisuallyHidden;

rsx! {
    button {
        r#type: "button",
        Star {
            "aria-hidden": "true",
        }
        VisuallyHidden {
            "Add to bookmarks"
        }
    }
}