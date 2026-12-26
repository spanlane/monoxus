use monoxus::Avatar;

rsx! {
    div {
        Avatar {
            Avatar::Image {
                src: "/assets/monoxus-avatar.svg",
                alt: "User avatar",
                width: "48",
                height: "48",
            }
            Avatar::Fallback {
                delay: 600,
                "LT"
            }
        }
        Avatar {
            "LT"
        }
    }
}