use monoxus::Drawer;
use iconoxus::lucide::X;

rsx! {
    Drawer {
        Drawer::Trigger {
            "Open Drawer"
        }
        Drawer::Portal {
            Drawer::Backdrop {}
            Drawer::Viewport {
                Drawer::Popup {
                    Drawer::Content {
                        Drawer::Title {
                            "Notifications"
                        }
                        Drawer::Description {
                            "You are all caught up. Swipe along the drawer edge or press Escape to dismiss."
                        }
                        Drawer::Close {
                            "Close"
                        }
                        Drawer::Close {
                            "aria-label": "Close",
                            X {
                                "aria-hidden": "true",
                            }
                        }
                    }
                }
            }
        }
    }
}