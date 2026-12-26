use iconoxus::lucide::{ChevronLeft, ChevronRight, Ellipsis};
use monoxus::Pagination;

rsx! {
    Pagination {
        count: 100,
        per_page: 10,
        default_page: 3,
        render_children: move |snap: Pagination::Snapshot| rsx! {
            Pagination::PrevButton { aria_label: "Previous page", ChevronLeft { "aria-hidden": "true" } }
            for item in snap.pages {
                match item {
                    Pagination::PageItem::Page { value, .. } => rsx! {
                        Pagination::Page { page: Pagination::PageData::new(value) }
                    },
                    Pagination::PageItem::Ellipsis { .. } => rsx! {
                        span { Ellipsis { "aria-hidden": "true" } }
                    },
                }
            }
            Pagination::NextButton { aria_label: "Next page", ChevronRight { "aria-hidden": "true" } }
        },
    }
}