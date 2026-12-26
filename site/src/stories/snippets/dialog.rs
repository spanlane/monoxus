use monoxus::Dialog;

rsx! {
    Dialog {
        Dialog::Trigger {
            "View notifications"
        }
        Dialog::Portal {
            Dialog::Backdrop {}
            Dialog::Viewport {
                Dialog::Popup {
                    Dialog::Title {
                        "Notifications"
                    }
                    Dialog::Description {
                        "You are all caught up. Good job!"
                    }
                    Dialog::Close {
                        "Close"
                    }
                }
            }
        }
    }
}