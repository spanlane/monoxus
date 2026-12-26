use dioxus::prelude::*;
use iconoxus::lucide::{ChevronLeft, ChevronRight};
use monoxus::ScrollArea;
use monoxus::Separator;

use crate::components::sidebar_nav::SidebarNav;
use crate::components::site_header::SiteHeader;
use crate::docs_data::{TocItem, prev_next_nav};
use crate::routes::Route;

/// Outer 3-column documentation layout (`SiteHeader` + `SidebarNav` + routed page outlet).
#[component]
pub fn DocsLayout() -> Element {
    rsx! {
        div {
            class: "min-h-screen bg-background text-foreground",
            SiteHeader {}
            div {
                class: "mx-auto flex w-full max-w-[1440px] px-4 sm:px-6 lg:px-8",
                SidebarNav {}
                main {
                    class: "min-w-0 flex-1 py-8 lg:pl-8",
                    Outlet::<Route> {}
                }
                // Workaround for dioxus 0.8.0-alpha.3 markerless hydration anchor bug.
                {}
            }
            // Workaround for dioxus 0.8.0-alpha.3 markerless hydration anchor bug.
            {}
        }
    }
}

/// Page wrapper pairing main documentation content + bottom pager with the sticky right TOC.
#[component]
pub fn DocPageShell(toc: Vec<TocItem>, current_path: String, children: Element) -> Element {
    rsx! {
        div {
            class: "grid grid-cols-1 gap-10 xl:grid-cols-[minmax(0,1fr)_220px]",
            article {
                class: "min-w-0 max-w-[780px]",
                {children}
                DocsPager { current_path }
            }
            aside {
                aria_label: "On this page",
                class: "sticky top-[103px] hidden self-start xl:block",
                if !toc.is_empty() {
                    ScrollArea {
                        r#type: ScrollArea::Type::Hover,
                        class: "max-h-[calc(100vh-120px)] w-full overflow-hidden",
                        ScrollArea::Viewport {
                            class: "max-h-[calc(100vh-120px)] w-full overscroll-contain px-1 pr-3 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foreground",
                            ScrollArea::Content {
                                h4 {
                                    class: "mb-3 text-xs font-semibold tracking-wider text-foreground uppercase",
                                    "On this page"
                                }
                                ul {
                                    class: "space-y-1.5 border-l border-border-card text-[13px]",
                                    for item in toc.iter() {
                                        {
                                            let pad = if item.level >= 3 { "pl-6" } else { "pl-3.5" };
                                            let href = format!("#{}", item.id);
                                            rsx! {
                                                li {
                                                    key: "{item.id}",
                                                    a {
                                                        href: "{href}",
                                                        class: "block rounded-sm py-0.5 text-foreground-alt transition-colors hover:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foreground {pad}",
                                                        "{item.title}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        ScrollArea::Scrollbar {
                            orientation: ScrollArea::Orientation::Vertical,
                            class: "flex w-2 touch-none select-none p-0.5 opacity-0 transition-opacity duration-150 data-[state=visible]:opacity-100",
                            ScrollArea::Thumb {
                                class: "relative flex-1 rounded-full bg-dark-10 hover:bg-dark-40",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Previous / Next navigation cards rendered at the bottom of each documentation page.
#[component]
pub fn DocsPager(current_path: String) -> Element {
    let (prev, next) = prev_next_nav(&current_path);
    if prev.is_none() && next.is_none() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "mt-14 space-y-6",
            Separator {
                orientation: Separator::Orientation::Horizontal,
                decorative: true,
                class: "h-px w-full bg-border-card",
            }
            div {
                class: "grid grid-cols-1 gap-4 sm:grid-cols-2",
                if let Some(prev_item) = prev {
                    Link {
                        to: prev_item.path,
                        class: "group flex items-center gap-3 rounded-card-sm border border-border-card bg-background-alt p-4 transition-colors hover:border-border-input-hover hover:bg-muted/40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                        ChevronLeft {
                            class: "h-4 w-4 shrink-0 text-muted-foreground transition-transform group-hover:-translate-x-0.5 group-hover:text-foreground",
                            "aria-hidden": "true",
                        }
                        div {
                            class: "min-w-0",
                            div { class: "text-xs text-muted-foreground", "Previous" }
                            div { class: "truncate text-sm font-medium text-foreground", "{prev_item.title}" }
                        }
                    }
                } else {
                    div {}
                }
                if let Some(next_item) = next {
                    Link {
                        to: next_item.path,
                        class: "group flex items-center justify-end gap-3 rounded-card-sm border border-border-card bg-background-alt p-4 text-right transition-colors hover:border-border-input-hover hover:bg-muted/40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                        div {
                            class: "min-w-0",
                            div { class: "text-xs text-muted-foreground", "Next" }
                            div { class: "truncate text-sm font-medium text-foreground", "{next_item.title}" }
                        }
                        ChevronRight {
                            class: "h-4 w-4 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 group-hover:text-foreground",
                            "aria-hidden": "true",
                        }
                    }
                }
            }
            // Workaround for dioxus 0.8.0-alpha.3 markerless hydration anchor bug.
            {}
        }
    }
}
