use iconoxus::lucide::ChevronRight;
use monoxus::{Menu, Menubar};

rsx! {
    Menubar {
        Menu {
            Menu::Trigger {
                "File"
            }
            Menu::Portal {
                Menu::Positioner {
                    side_offset: 4.0,
                    Menu::Popup {
                        Menu::Item {
                            "New"
                        }
                        Menu::Item {
                            "Open"
                        }
                        Menu::Item {
                            "Save"
                        }
                        Menu::SubmenuRoot {
                            Menu::SubmenuTrigger {
                                "Export"
                                ChevronRight {
                                    "aria-hidden": "true",
                                }
                            }
                            Menu::Portal {
                                Menu::Positioner {
                                    side_offset: -4.0,
                                    align_offset: -4.0,
                                    Menu::Popup {
                                        Menu::Item {
                                            "PDF"
                                        }
                                        Menu::Item {
                                            "PNG"
                                        }
                                        Menu::Item {
                                            "SVG"
                                        }
                                    }
                                }
                            }
                        }
                        Menu::Separator {}
                        Menu::Item {
                            "Print"
                        }
                    }
                }
            }
        }
        Menu {
            Menu::Trigger {
                "Edit"
            }
            Menu::Portal {
                Menu::Positioner {
                    side_offset: 4.0,
                    Menu::Popup {
                        Menu::Item {
                            "Cut"
                        }
                        Menu::Item {
                            "Copy"
                        }
                        Menu::Item {
                            "Paste"
                        }
                    }
                }
            }
        }
        Menu {
            Menu::Trigger {
                "View"
            }
            Menu::Portal {
                Menu::Positioner {
                    side_offset: 4.0,
                    Menu::Popup {
                        Menu::Item {
                            "Zoom In"
                        }
                        Menu::Item {
                            "Zoom Out"
                        }
                        Menu::SubmenuRoot {
                            Menu::SubmenuTrigger {
                                "Layout"
                                ChevronRight {
                                    "aria-hidden": "true",
                                }
                            }
                            Menu::Portal {
                                Menu::Positioner {
                                    side_offset: -4.0,
                                    align_offset: -4.0,
                                    Menu::Popup {
                                        Menu::Item {
                                            "Single Page"
                                        }
                                        Menu::Item {
                                            "Two Pages"
                                        }
                                        Menu::Item {
                                            "Continuous"
                                        }
                                    }
                                }
                            }
                        }
                        Menu::Separator {}
                        Menu::Item {
                            "Full Screen"
                        }
                    }
                }
            }
        }
        Menu {
            disabled: true,
            Menu::Trigger {
                "Help"
            }
        }
    }
}