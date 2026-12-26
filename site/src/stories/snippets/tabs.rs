use monoxus::Tabs;

rsx! {
    Tabs {
        default_value: "overview",
        Tabs::List {
            Tabs::Tab {
                value: "overview",
                "Overview"
            }
            Tabs::Tab {
                value: "projects",
                "Projects"
            }
            Tabs::Tab {
                value: "account",
                "Account"
            }
            Tabs::Indicator {}
        }
        div {
            Tabs::Panel {
                value: "overview",
                p {
                    "Workspace stats and activity."
                }
            }
            Tabs::Panel {
                value: "projects",
                p {
                    "Milestones and deadlines."
                }
            }
            Tabs::Panel {
                value: "account",
                p {
                    "Profile and preferences."
                }
            }
        }
    }
}