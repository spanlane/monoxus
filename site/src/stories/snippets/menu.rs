use iconoxus::lucide::ChevronDown;
use monoxus::Menu;

rsx! {
    Menu {
        Menu::Trigger {
            "Song"
            ChevronDown {
                "aria-hidden": "true",
            }
        }
        Menu::Portal {
            Menu::Backdrop {}
            Menu::Positioner {
                align: Menu::Align::Start,
                side_offset: 8.0,
                Menu::Popup {
                    Menu::Item {
                        "Add to Library"
                    }
                    Menu::Item {
                        "Add to Playlist"
                    }
                    Menu::Separator {}
                    Menu::Item {
                        "Play Next"
                    }
                    Menu::Item {
                        "Play Last"
                    }
                    Menu::Separator {}
                    Menu::Item {
                        "Favorite"
                    }
                    Menu::Item {
                        "Share"
                    }
                }
            }
        }
    }
}