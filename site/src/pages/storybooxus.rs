use dioxus::prelude::*;
use storybooxus::StoryWorkbench;
use storybooxus::storycore::{EmbedMode, ThemeMode};

use crate::components::{PageHead, SiteHeader};
use crate::routes::Route;
use crate::stories::{find_story, story_catalog};

/// Standalone interactive Storybooxus workbench (`/storybooxus/:slug?:..query`).
#[component]
pub fn Storybooxus(slug: String, query: String) -> Element {
    let _ = query;
    let navigator = use_navigator();
    let site_theme = crate::theme::use_theme();
    let hydrated_theme = (site_theme.0)().map(|m| match m {
        crate::theme::ThemeMode::Light => ThemeMode::Light,
        crate::theme::ThemeMode::Dark => ThemeMode::Dark,
    });
    let theme_hydrated = hydrated_theme.is_some();

    let matched = find_story(&slug);
    let page_title = match matched.as_ref() {
        Some(story) if story.meta().title == "Default" => {
            format!("{} — Storybooxus", story.meta().component_name)
        }
        Some(story) => format!(
            "{} / {} — Storybooxus",
            story.meta().component_name,
            story.meta().title
        ),
        None => format!("Storybooxus ({slug}) — Monoxus"),
    };
    let page_description = match matched.as_ref() {
        Some(story) => format!(
            "Interactive {} workbench in Storybooxus for Monoxus headless Dioxus primitives.",
            story.meta().component_name
        ),
        None => format!("Unknown Storybooxus story \"{slug}\"."),
    };
    let canonical_path = format!("/storybooxus/{slug}");

    rsx! {
        PageHead {
            title: page_title,
            description: page_description,
            canonical_path,
            robots: String::from("noindex, follow"),
        }
        div {
            class: "flex min-h-dvh flex-col bg-background text-foreground",
            SiteHeader {}

            if matched.is_some() {
                main {
                    class: "flex h-[calc(100dvh-71px)] w-full flex-col overflow-hidden bg-background text-foreground",
                    div {
                        class: if theme_hydrated {
                            "flex min-h-0 flex-1 flex-col"
                        } else {
                            "flex min-h-0 flex-1 flex-col dark:opacity-0"
                        },
                        StoryWorkbench {
                            catalog: story_catalog(),
                            selected_slug: slug.clone(),
                            on_story_change: move |next_slug: String| {
                                navigator.push(Route::Storybooxus {
                                    slug: next_slug,
                                    query: String::new(),
                                });
                            },
                            embed: EmbedMode::Full,
                            defer_web_query: true,
                            theme: hydrated_theme,
                            on_theme_change: move |next: ThemeMode| {
                                let mapped = match next {
                                    ThemeMode::Dark => crate::theme::ThemeMode::Dark,
                                    ThemeMode::Light | ThemeMode::System => {
                                        crate::theme::ThemeMode::Light
                                    }
                                };
                                let mut owner = site_theme;
                                owner.set(mapped);
                            },
                            preview_href_base: None,
                        }
                    }
                }
            } else {
                main {
                    class: "mx-auto flex w-full max-w-xl flex-1 flex-col items-center justify-center px-4 py-24 text-center",
                    div {
                        class: "w-full rounded-card border border-border-card bg-background-alt p-8 shadow-mini",
                        h1 {
                            class: "text-xl font-semibold tracking-tight text-foreground",
                            "Unknown Storybooxus story: {slug}"
                        }
                        p {
                            class: "mt-2 text-sm leading-6 text-foreground-alt",
                            "This component is not registered in Storybooxus yet."
                        }
                        div {
                            class: "mt-6 flex justify-center",
                            Link {
                                to: Route::Storybooxus {
                                    slug: String::from("button"),
                                    query: String::new(),
                                },
                                class: "inline-flex h-10 items-center rounded-input bg-dark px-4 text-xs font-semibold text-background shadow-btn transition-opacity hover:opacity-90",
                                "Open Button in Storybooxus"
                            }
                        }
                    }
                }
            }
        }
    }
}
