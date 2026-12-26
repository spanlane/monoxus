use dioxus::prelude::*;
use iconoxus::lucide::{Menu, Moon, Search, Sun, X};
use monoxus::Button;
use monoxus::Dialog;
use monoxus::Toggle;
use monoxus::Tooltip;

use crate::components::icons::{GithubIcon, MonoxusMark};
use crate::components::search_dialog::SearchDialog;
use crate::components::sidebar_nav::SidebarNavList;
use crate::docs_data::MONOXUS_VERSION_TAG;
use crate::routes::Route;
use crate::theme::use_theme;

/// Sticky monochrome header shared by the landing page and documentation layout.
#[component]
pub fn SiteHeader() -> Element {
    let mut theme = use_theme();
    let is_dark = theme.is_dark();
    let mut search_open = use_signal(|| false);
    let mut mobile_open = use_signal(|| false);

    rsx! {
        header {
            class: "sticky top-0 z-40 h-[71px] w-full border-b border-border-card bg-background/85 backdrop-blur-md",
            div {
                class: "mx-auto flex h-full max-w-[1440px] items-center justify-between gap-4 px-4 sm:px-6 lg:px-8",

                // Left: Brand + Primary Navigation
                div {
                    class: "flex items-center gap-6",
                    div {
                        class: "flex items-center gap-2.5",
                        Link {
                            to: Route::Home {},
                            class: "inline-flex items-center gap-2.5 rounded-button text-foreground transition-opacity hover:opacity-85 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            MonoxusMark { class: "h-6 w-6" }
                            span {
                                class: "text-[15px] font-semibold tracking-tight",
                                "Monoxus"
                            }
                        }
                        Tooltip {
                            Tooltip::Trigger {
                                class: "inline-flex items-center rounded-full border border-border-card bg-muted/80 px-2 py-0.5 font-mono text-[11px] font-medium text-foreground-alt transition-colors hover:border-border-input-hover hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                "{MONOXUS_VERSION_TAG}"
                            }
                            Tooltip::Portal {
                                Tooltip::Positioner {
                                    side: Tooltip::Side::Bottom,
                                    side_offset: 8.0,
                                    Tooltip::Popup {
                                        class: "relative z-50 rounded-button border border-border-card bg-background px-2.5 py-1.5 text-xs font-medium text-foreground shadow-popover",
                                        "Dioxus 0.8 · Web + Blitz Native"
                                    }
                                }
                            }
                        }
                    }

                    nav {
                        aria_label: "Primary",
                        class: "hidden items-center gap-5 text-sm font-medium md:flex",
                        Link {
                            to: Route::OverviewDoc { slug: "introduction".to_string() },
                            class: "rounded-sm text-foreground-alt transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Docs"
                        }
                        Link {
                            to: Route::ComponentDocPage { slug: "button".to_string() },
                            class: "rounded-sm text-foreground-alt transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Components"
                        }
                        Link {
                            to: Route::StorybooxusIndex {},
                            class: "rounded-sm text-foreground-alt transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            "Storybooxus"
                        }
                    }
                }

                // Right: Search, Theme Toggle, GitHub, Mobile Drawer
                div {
                    class: "flex items-center gap-2",
                    Button {
                        class: "hidden h-9 items-center gap-2.5 rounded-input border border-border-input bg-background-alt px-3 text-xs font-medium text-foreground-alt shadow-mini transition-colors hover:border-border-input-hover hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background sm:inline-flex",
                        aria_label: "Search documentation",
                        on_click: move |_| search_open.set(true),
                        Search {
                            class: "h-3.5 w-3.5 text-muted-foreground",
                            "aria-hidden": "true",
                        }
                        span { "Search docs..." }
                        kbd {
                            class: "ml-2 rounded border border-border-input bg-muted/70 px-1.5 py-0.5 font-mono text-[10px] font-medium text-foreground-alt shadow-kbd",
                            "⌘K"
                        }
                    }

                    Button {
                        class: "inline-flex h-9 w-9 items-center justify-center rounded-input border border-border-input bg-background-alt text-foreground-alt shadow-mini transition-colors hover:border-border-input-hover hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background sm:hidden",
                        aria_label: "Search documentation",
                        on_click: move |_| search_open.set(true),
                        Search { class: "h-4 w-4", "aria-hidden": "true" }
                    }

                    Toggle {
                        pressed: is_dark,
                        on_pressed_change: move |_| theme.toggle(),
                        aria_label: if is_dark { "Switch to light mode" } else { "Switch to dark mode" },
                        title: if is_dark { "Switch to light mode" } else { "Switch to dark mode" },
                        class: "inline-flex h-9 w-9 items-center justify-center rounded-input border border-border-input bg-background-alt text-foreground-alt shadow-mini transition-colors hover:border-border-input-hover hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                        Sun { class: "hidden h-4 w-4 dark:block", "aria-hidden": "true" }
                        Moon { class: "h-4 w-4 dark:hidden", "aria-hidden": "true" }
                    }

                    Button {
                        href: "https://github.com/spanlane/monoxus",
                        target: "_blank",
                        rel: "noreferrer",
                        aria_label: "Monoxus on GitHub",
                        class: "inline-flex h-9 w-9 items-center justify-center rounded-input border border-border-input bg-background-alt text-foreground-alt shadow-mini transition-colors hover:border-border-input-hover hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                        GithubIcon { class: "h-4 w-4" }
                    }

                    // Mobile navigation drawer
                    div {
                        class: "lg:hidden",
                        Dialog {
                            open: mobile_open(),
                            on_open_change: move |next| mobile_open.set(next),
                            Dialog::Trigger {
                                class: "inline-flex h-9 w-9 items-center justify-center rounded-input border border-border-input bg-background-alt text-foreground-alt shadow-mini transition-colors hover:border-border-input-hover hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                span { class: "sr-only", "Open navigation menu" }
                                Menu { class: "h-4 w-4", "aria-hidden": "true" }
                            }
                            Dialog::Portal {
                                Dialog::Backdrop {
                                    class: "fixed inset-0 z-50 bg-black/50 backdrop-blur-[2px] animate-fade-in",
                                }
                                Dialog::Popup {
                                    class: "fixed inset-y-0 left-0 z-50 flex w-[min(85vw,20rem)] flex-col border-r border-border-card bg-background p-5 shadow-popover outline-hidden",
                                    div {
                                        class: "mb-5 flex items-center justify-between border-b border-border-card pb-4 pr-10",
                                        Dialog::Title {
                                            class: "flex items-center gap-2 text-sm font-semibold text-foreground",
                                            MonoxusMark { class: "h-5 w-5" }
                                            "Monoxus Docs"
                                        }
                                        Dialog::Description {
                                            class: "sr-only",
                                            "Navigate Monoxus documentation sections and components."
                                        }
                                    }

                                    div {
                                        class: "mb-4 flex flex-wrap gap-2 border-b border-border-card pb-4 text-xs font-medium",
                                        Link {
                                            to: Route::OverviewDoc { slug: "introduction".to_string() },
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-button border border-border-card px-2.5 py-1.5 text-foreground hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Docs"
                                        }
                                        Link {
                                            to: Route::ComponentDocPage { slug: "button".to_string() },
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-button border border-border-card px-2.5 py-1.5 text-foreground hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Components"
                                        }
                                        Link {
                                            to: Route::StorybooxusIndex {},
                                            onclick: move |_| mobile_open.set(false),
                                            class: "rounded-button border border-border-card px-2.5 py-1.5 text-foreground hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                            "Storybooxus"
                                        }
                                    }

                                    div {
                                        class: "min-h-0 flex-1 overflow-y-auto overscroll-contain px-1",
                                        SidebarNavList {
                                            on_navigate: move |_| mobile_open.set(false),
                                        }
                                    }

                                    Dialog::Close {
                                        class: "absolute top-4 right-4 inline-flex h-8 w-8 items-center justify-center rounded-button text-foreground-alt hover:bg-muted hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                        span { class: "sr-only", "Close" }
                                        X { class: "h-4 w-4", "aria-hidden": "true" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        SearchDialog { open: search_open }
    }
}
