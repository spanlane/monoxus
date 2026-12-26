use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const PAGINATION_DOC: ComponentDoc = ComponentDoc {
    slug: "pagination",
    title: "Pagination",
    description: "Accessible navigation primitive for multi-page datasets with automatic ellipsis computation, roving focus, RTL/vertical orientation support, and render_children snapshot projection.",
    keywords: "pagination pages navigation ellipsis roving focus prev next table list",
    anatomy: "use monoxus::Pagination;\n\nrsx! {\n    Pagination {\n        Pagination::PrevButton {}\n        Pagination::Page {}\n        Pagination::NextButton {}\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/pagination/mod.rs",
    parts: &[
        PartDoc {
            name: "PaginationRoot",
            description: "Navigation container (<nav role=\"navigation\">) computing page ranges, ellipsis items, and roving focus coordination.",
            props: &[
                PropDoc { name: "count", type_simple: "usize", type_full: "usize", default: None, required: true, description: "Total number of items across all pages." },
                PropDoc { name: "per_page", type_simple: "usize", type_full: "usize", default: Some("1"), required: false, description: "Number of items displayed per page." },
                PropDoc { name: "sibling_count", type_simple: "usize", type_full: "usize", default: Some("1"), required: false, description: "Number of sibling page buttons shown on each side of the current page." },
                PropDoc { name: "page", type_simple: "usize", type_full: "Option<usize>", default: None, required: false, description: "Controlled 1-based current page number." },
                PropDoc { name: "default_page", type_simple: "usize", type_full: "usize", default: Some("1"), required: false, description: "Initial 1-based page number when uncontrolled." },
                PropDoc { name: "on_page_change", type_simple: "EventHandler<usize>", type_full: "Option<EventHandler<usize>>", default: None, required: false, description: "Callback invoked when the active page changes." },
                PropDoc { name: "on_page_change_details", type_simple: "EventHandler<ChangeEvent<usize>>", type_full: "Option<EventHandler<ChangeEvent<usize>>>", default: None, required: false, description: "Callback invoked when the active page changes, providing a ChangeEvent with page number and change provenance." },
                PropDoc { name: "loop_focus", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Wraps roving keyboard focus from last item back to first when true." },
                PropDoc { name: "orientation", type_simple: "Orientation", type_full: "monoxus::foundation::shared::Orientation (Horizontal | Vertical)", default: Some("Orientation::Horizontal"), required: false, description: "Roving focus axis exposed via data-orientation." },
                PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<monoxus::foundation::shared::Direction> (Ltr | Rtl)", default: Some("Direction::Ltr"), required: false, description: "Reading direction override; falls back to DirectionProvider context." },
                PropDoc { name: "render_children", type_simple: "Callback<Pagination::Snapshot, Element>", type_full: "Option<Callback<Pagination::Snapshot, Element>>", default: None, required: false, description: "Render callback receiving the live Pagination::Snapshot (pages, range, current_page, total_pages)." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Current pagination layout orientation." },
                DataAttrDoc { name: "data-monoxus-pagination-root", values: "\"\"", description: "Identifies the pagination root element." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "PaginationPage",
            description: "Page selection button emitting aria-current=\"page\" and data-selected when active.",
            props: &[
                PropDoc { name: "page", type_simple: "Pagination::PageData", type_full: "monoxus::Pagination::PageData", default: None, required: true, description: "1-based page descriptor (Pagination::PageData::new(value))." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables selection of this page button." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-value", values: "<number>", description: "1-based page number." },
                DataAttrDoc { name: "data-selected", values: "\"\"", description: "Present when this page is the current page." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
                DataAttrDoc { name: "data-monoxus-pagination-page", values: "\"\"", description: "Identifies the pagination page button." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "PaginationPrevButton",
            description: "Button stepping to the previous page, automatically disabled on page 1.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Explicitly disables the previous button in addition to boundary disabling." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled or already on the first page." },
                DataAttrDoc { name: "data-monoxus-pagination-prev", values: "\"\"", description: "Identifies the previous-page button." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "PaginationNextButton",
            description: "Button stepping to the next page, automatically disabled on the final page.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Explicitly disables the next button in addition to boundary disabling." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled or already on the last page." },
                DataAttrDoc { name: "data-monoxus-pagination-next", values: "\"\"", description: "Identifies the next-page button." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "ArrowRight / ArrowLeft", description: "Moves roving focus between pagination controls in horizontal orientation (RTL-aware)." },
        KeyboardDoc { key: "ArrowDown / ArrowUp", description: "Moves roving focus between pagination controls in vertical orientation." },
        KeyboardDoc { key: "Home / End", description: "Moves roving focus to the first or last enabled pagination control." },
    ],
};
