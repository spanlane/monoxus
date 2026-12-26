use iconoxus::lucide::Plus;
use monoxus::Accordion;

rsx! {
    Accordion {
        Accordion::Item {
            Accordion::Header {
                Accordion::Trigger {
                    "What is Monoxus?"
                    Plus {
                        "aria-hidden": "true",
                    }
                }
            }
            Accordion::Panel {
                div {
                    "Monoxus is a library of high-quality headless Dioxus primitives for design systems and web or native apps."
                }
            }
        }
        Accordion::Item {
            Accordion::Header {
                Accordion::Trigger {
                    "How do I get started?"
                    Plus {
                        "aria-hidden": "true",
                    }
                }
            }
            Accordion::Panel {
                div {
                    "Head to the “Quick start” guide in the docs. If you’ve used unstyled libraries before, you’ll feel at home."
                }
            }
        }
        Accordion::Item {
            Accordion::Header {
                Accordion::Trigger {
                    "Can I use it for my project?"
                    Plus {
                        "aria-hidden": "true",
                    }
                }
            }
            Accordion::Panel {
                div {
                    "Of course! Monoxus is free and open source."
                }
            }
        }
    }
}