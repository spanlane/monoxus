use dioxus::prelude::*;
use monoxus::ScrollArea;

use crate::docs_data::sidebar_groups;
use crate::routes::Route;

/// Sticky left documentation sidebar (`240px`) on desktop viewports.
#[component]
pub fn SidebarNav() -> Element {
    rsx! {
        aside {
            aria_label: "Documentation navigation",
            class: "sticky top-[71px] hidden h-[calc(100vh-71px)] w-[240px] shrink-0 self-start lg:block",
            ScrollArea {
                r#type: ScrollArea::Type::Hover,
                class: "h-full w-full overflow-hidden border-r border-border-card pr-3",
                ScrollArea::Viewport {
                    class: "h-full w-full overscroll-contain px-1 py-6 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foreground",
                    ScrollArea::Content {
                        SidebarNavList {}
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

/// Shared grouped sidebar navigation list used by both desktop sidebar and mobile drawer.
#[component]
pub fn SidebarNavList(#[props(default)] on_navigate: Option<EventHandler<()>>) -> Element {
    let current_route = use_route::<Route>().to_string();
    let current_path = current_route
        .split(['?', '#'])
        .next()
        .unwrap_or(&current_route)
        .trim_end_matches('/');
    let groups = sidebar_groups();

    rsx! {
        nav {
            class: "space-y-6",
            for group in groups.iter() {
                div {
                    key: "{group.title}",
                    class: "space-y-1.5",
                    h4 {
                        class: "px-2.5 text-xs font-semibold tracking-wider text-muted-foreground uppercase",
                        "{group.title}"
                    }
                    ul {
                        class: "space-y-0.5",
                        for item in group.items.iter() {
                            {
                                let is_active = current_path == item.path.trim_end_matches('/');
                                let link_cls = if is_active {
                                    "flex items-center justify-between rounded-button bg-muted px-2.5 py-1.5 text-sm font-medium text-foreground transition-colors focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foreground"
                                } else {
                                    "flex items-center justify-between rounded-button px-2.5 py-1.5 text-sm text-foreground-alt transition-colors hover:bg-muted/60 hover:text-foreground aria-[current=page]:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foreground"
                                };
                                let path = item.path;
                                rsx! {
                                    li {
                                        key: "{item.path}",
                                        Link {
                                            to: path,
                                            class: "{link_cls}",
                                            "aria-current": is_active.then_some("page"),
                                            "data-active": is_active.then_some(""),
                                            onclick: move |_| {
                                                if let Some(cb) = on_navigate {
                                                    cb.call(());
                                                }
                                            },
                                            span { "{item.title}" }
                                            if let Some(badge) = item.badge {
                                                span {
                                                    class: "rounded-full border border-border-card bg-background px-1.5 py-0.5 text-[10px] font-medium text-foreground-alt",
                                                    "{badge}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
