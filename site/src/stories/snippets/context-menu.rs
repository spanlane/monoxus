use monoxus::ContextMenu;

rsx! {
    ContextMenu {
        ContextMenu::Trigger {
            "Right click here"
        }
        ContextMenu::Portal {
            ContextMenu::Backdrop {}
            ContextMenu::Positioner {
                ContextMenu::Popup {
                    ContextMenu::Item {
                        "Add to Library"
                    }
                    ContextMenu::Item {
                        "Add to Playlist"
                    }
                    ContextMenu::Separator {}
                    ContextMenu::Item {
                        "Play Next"
                    }
                    ContextMenu::Item {
                        "Play Last"
                    }
                    ContextMenu::Separator {}
                    ContextMenu::Item {
                        "Favorite"
                    }
                    ContextMenu::Item {
                        "Share"
                    }
                }
            }
        }
    }
}