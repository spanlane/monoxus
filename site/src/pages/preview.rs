use dioxus::prelude::*;
use storybooxus::EmbeddedStoryWorkbench;
use storybooxus::storycore::{EmbedMode, ThemeMode};

use crate::stories::find_story;

/// Chromeless isolated preview page for Phase 2 pilot stories (`/preview/:slug?:..query`).
#[component]
pub fn Preview(slug: String, query: String) -> Element {
    let _ = query;
    let site_theme = crate::theme::use_theme();
    let hydrated_theme = (site_theme.0)().map(|m| match m {
        crate::theme::ThemeMode::Light => ThemeMode::Light,
        crate::theme::ThemeMode::Dark => ThemeMode::Dark,
    });
    let container_style = "position: fixed; inset: 0; margin: 0; padding: 0; font-family: sans-serif;";

    if let Some(found) = find_story(&slug) {
        rsx! {
            div {
                style: "{container_style}",
                EmbeddedStoryWorkbench {
                    key: "{slug}",
                    story: found,
                    embed: EmbedMode::Preview,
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
                }
            }
        }
    } else {
        rsx! {
            div {
                style: "{container_style} display: flex; align-items: center; justify-content: center; background-color: #ffffff; color: #09090b;",
                "data-story-stage": "true",
                "data-story-ready": "true",
                "data-story-slug": "{slug}",
                p {
                    style: "margin: 0; font-family: sans-serif; font-size: 14px;",
                    "Unknown preview story: {slug}"
                }
            }
        }
    }
}
