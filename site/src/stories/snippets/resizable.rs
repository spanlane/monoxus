use monoxus::Resizable;

rsx! {
    div {
        Resizable {
            Resizable::Panel {
                default_size: Resizable::Size::Percent(35.0),
                min_size: Resizable::Size::Percent(20.0),
                collapsible: true,
                collapsed_size: Resizable::Size::Percent(0.0),
                span {
                    "Sidebar"
                }
                span {
                    "Drag or press Enter"
                }
            }
            Resizable::Handle {
                div {}
            }
            Resizable::Panel {
                default_size: Resizable::Size::Percent(65.0),
                min_size: Resizable::Size::Percent(30.0),
                Resizable {
                    orientation: Resizable::Orientation::Vertical,
                    Resizable::Panel {
                        default_size: Resizable::Size::Percent(30.0),
                        min_size: Resizable::Size::Percent(20.0),
                        span {
                            "Header"
                        }
                    }
                    Resizable::Handle {
                        div {}
                    }
                    Resizable::Panel {
                        default_size: Resizable::Size::Percent(70.0),
                        min_size: Resizable::Size::Percent(30.0),
                        span {
                            "Content"
                        }
                    }
                }
            }
        }
    }
}