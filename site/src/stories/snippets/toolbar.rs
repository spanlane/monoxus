use iconoxus::lucide::{Check, ChevronsUpDown};
use monoxus::{Select, Toggle, ToggleGroup, Toolbar};

rsx! {
    Toolbar {
        ToggleGroup {
            "aria-label": "Alignment",
            Toggle {
                value: "align-left",
                "aria-label": "Align left",
                "Align Left"
            }
            Toggle {
                value: "align-right",
                "aria-label": "Align right",
                "Align Right"
            }
        }
        Toolbar::Separator {}
        Toolbar::Group {
            "aria-label": "Numerical format",
            Toolbar::Button {
                "aria-label": "Format as currency",
                "$"
            }
            Toolbar::Button {
                "aria-label": "Format as percent",
                "%"
            }
        }
        Toolbar::Separator {}
        Select {
            default_value: "Helvetica",
            Toolbar::Button {
                child: move |tb_attrs: Vec<Attribute>| rsx! { Select::Trigger { attributes: tb_attrs, Select::Value {} Select::Icon { ChevronsUpDown { size: 14 } } } },
            }
            Select::Portal {
                Select::Positioner {
                    side_offset: 4.0,
                    Select::Popup {
                        Select::List {
                            Select::Item {
                                value: "Helvetica",
                                Select::ItemIndicator {
                                    Check {
                                        size: 14,
                                    }
                                }
                                Select::ItemText {
                                    "Helvetica"
                                }
                            }
                            Select::Item {
                                value: "Arial",
                                Select::ItemIndicator {
                                    Check {
                                        size: 14,
                                    }
                                }
                                Select::ItemText {
                                    "Arial"
                                }
                            }
                        }
                    }
                }
            }
        }
        Toolbar::Separator {}
        Toolbar::Link {
            href: "#",
            "Edited 51m ago"
        }
    }
}