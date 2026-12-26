use monoxus::AlertDialog;

rsx! {
    AlertDialog {
        AlertDialog::Trigger {
            "Discard draft"
        }
        AlertDialog::Portal {
            AlertDialog::Backdrop {}
            AlertDialog::Viewport {
                AlertDialog::Popup {
                    AlertDialog::Title {
                        "Discard draft?"
                    }
                    AlertDialog::Description {
                        "You can't undo this action."
                    }
                    AlertDialog::Close {
                        "Cancel"
                    }
                    AlertDialog::Close {
                        "Discard"
                    }
                }
            }
        }
    }
}