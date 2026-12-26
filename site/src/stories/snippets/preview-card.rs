use monoxus::PreviewCard;

rsx! {
    PreviewCard {
        p {
            "The principles of good "
            PreviewCard::Trigger {
                href: "https://en.wikipedia.org/wiki/Typography",
                target: "_blank",
                rel: "noopener noreferrer",
                "typography"
            }
            " remain in the digital age."
        }
        PreviewCard::Portal {
            PreviewCard::Backdrop {}
            PreviewCard::Positioner {
                side_offset: 8.0,
                PreviewCard::Popup {
                    PreviewCard::Arrow {}
                    PreviewCardTopicCard {
                        topic: String::from("typography"),
                    }
                }
            }
        }
    }
}