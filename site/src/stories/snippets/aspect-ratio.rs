use monoxus::AspectRatio;

rsx! {
    div {
        AspectRatio {
            ratio: 16.0 / 9.0,
            div {
                span {
                    "16:9"
                }
                span {
                    "Fixed aspect ratio frame"
                }
            }
        }
    }
}