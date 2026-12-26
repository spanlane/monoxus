use monoxus::Slider;

rsx! {
    Slider {
        default_value: 25.0,
        Slider::Control {
            Slider::Track {
                Slider::Indicator {}
                Slider::Thumb {
                    "aria-label": "Volume",
                }
            }
        }
    }
}