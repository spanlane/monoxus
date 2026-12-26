use dioxus::prelude::*;
use iconoxus::lucide::{Check, ChevronDown, Copy, ExternalLink};
use monoxus::ScrollArea;
use monoxus::Switch;
use monoxus::Tooltip;
use storybooxus::StoryContext;

use crate::components::doc_page_header::schedule_copied_reset;
use crate::highlight::highlight_rust;
use crate::theme::copy_to_clipboard;

const COLLAPSIBLE_LINE_THRESHOLD: usize = 10;

#[cfg(target_arch = "wasm32")]
fn measure_element_top(id: &str) -> Option<f64> {
    let window = web_sys::window()?;
    let document = window.document()?;
    let el = document.get_element_by_id(id)?;
    Some(el.get_bounding_client_rect().top())
}

#[cfg(target_arch = "wasm32")]
fn apply_collapse_scroll_anchor(id: &str, rect_top_before: f64) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(rect_top_after) = measure_element_top(id) else {
        return;
    };
    let delta = rect_top_after - rect_top_before;
    if delta < -0.5 {
        let opts = web_sys::ScrollToOptions::new();
        opts.set_top(delta);
        opts.set_behavior(web_sys::ScrollBehavior::Instant);
        window.scroll_by_with_scroll_to_options(&opts);
    }
}

/// Cross-axis alignment for the live preview surface inside `StoryPreviewCard`.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PreviewAlign {
    #[default]
    Center,
    Start,
}

#[component]
fn StoryEmbedMount(context: StoryContext) -> Element {
    let _ = context.revision();
    context.render()
}

/// Live Storybooxus-backed preview card paired with a collapsible dual Headless/Styled RSX code panel
/// and a direct `Open in Storybooxus` link.
#[component]
pub fn StoryPreviewCard(
    slug: String,
    #[props(default = false)] default_open: bool,
    #[props(default)] align: PreviewAlign,
) -> Element {
    let Some(story) = crate::stories::find_story(&slug) else {
        return rsx! {};
    };

    let rev = use_signal(|| 0u64);
    let mut last_slug = use_signal(|| slug.clone());
    let mut context_sig = use_signal(|| StoryContext::new(story.instantiate(), Some(rev)));
    let mut code_open = use_signal(|| default_open);
    let mut styled = use_signal(|| false);
    let mut copied = use_signal(|| false);
    #[cfg(target_arch = "wasm32")]
    let mut pending_anchor: CopyValue<Option<f64>> = use_hook(|| CopyValue::new(None));

    if *last_slug.peek() != slug {
        last_slug.set(slug.clone());
        context_sig.set(StoryContext::new(story.instantiate(), Some(rev)));
        code_open.set(default_open);
        styled.set(false);
        copied.set(false);
        #[cfg(target_arch = "wasm32")]
        pending_anchor.set(None);
    }

    let toggle_id = format!("code-toggle-story-{slug}");
    #[cfg(target_arch = "wasm32")]
    {
        use_effect(move || {
            let is_open = code_open();
            if !is_open {
                if let Some(rect_top_before) = pending_anchor.write().take() {
                    let current_id = format!("code-toggle-story-{}", last_slug.peek());
                    apply_collapse_scroll_anchor(&current_id, rect_top_before);
                }
            }
        });
    }

    let context = context_sig();
    let is_styled = styled();
    let raw_code = if is_styled {
        context.render_styled_codegen(None, false)
    } else {
        context.render_codegen(None, false)
    };
    let is_collapsible = raw_code.lines().count() > COLLAPSIBLE_LINE_THRESHOLD;
    let is_expanded = !is_collapsible || code_open();
    let highlighted_code = highlight_rust(&raw_code);
    let copy_code = raw_code.clone();
    let filename = format!("{slug}.rs");
    let storybooxus_href = format!("/storybooxus/{slug}");

    let align_class = match align {
        PreviewAlign::Center => "items-center",
        PreviewAlign::Start => "items-start",
    };

    #[cfg(target_arch = "wasm32")]
    let toggle_id_click = toggle_id.clone();

    rsx! {
        div {
            class: "my-6 overflow-clip rounded-card border-2 border-muted bg-background shadow-card",

            // Live Interactive Preview Surface
            div {
                class: "flex min-h-[320px] w-full {align_class} justify-center bg-zinc-50/80 p-0 dark:bg-neutral-900/50",
                for _ in std::iter::once(&slug) {
                    div {
                        key: "{slug}",
                        class: "contents",
                        StoryEmbedMount { context: context.clone() }
                    }
                }
            }

            // Attached Expandable Dual Headless / Styled Code Panel
            div {
                class: "border-t border-border-card bg-background",
                div {
                    class: "flex flex-wrap items-center justify-between gap-2 border-b border-border-card bg-muted/30 px-3 py-2",
                    span {
                        class: "inline-flex items-center rounded-[4px] bg-muted/80 px-2.5 py-1 font-mono text-xs font-medium text-foreground",
                        "{filename}"
                    }

                    div {
                        class: "flex flex-wrap items-center gap-2",
                        label {
                            class: "inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-button border border-border-input bg-background px-2.5 text-xs font-medium text-foreground-alt select-none transition-colors hover:border-border-input-hover hover:text-foreground",
                            span { "Styled" }
                            Switch {
                                checked: is_styled,
                                on_checked_change: move |next: bool| {
                                    styled.set(next);
                                    copied.set(false);
                                },
                                "aria-label": "Styled",
                                "data-doc-styled-toggle": "true",
                                class: "inline-flex h-4 w-7 shrink-0 cursor-pointer items-center rounded-full border border-transparent bg-dark-10 p-0.5 transition-colors data-[state=checked]:bg-dark focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                Switch::Thumb {
                                    class: "pointer-events-none block h-3 w-3 rounded-full bg-background shadow-mini transition-transform data-[state=checked]:translate-x-3",
                                }
                            }
                        }

                        a {
                            href: "{storybooxus_href}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            class: "inline-flex h-7 items-center gap-1.5 rounded-button border border-border-input bg-background px-2.5 text-xs font-medium text-foreground-alt transition-colors hover:border-border-input-hover hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                            span { "Open in Storybooxus" }
                            ExternalLink { class: "h-3 w-3", "aria-hidden": "true" }
                        }

                        Tooltip {
                            span {
                                class: "inline-flex",
                                onclick: move |_| {
                                    copy_to_clipboard(&copy_code);
                                    copied.set(true);
                                    schedule_copied_reset(copied);
                                },
                                Tooltip::Trigger {
                                    class: "inline-flex h-7 items-center gap-1.5 rounded-button border border-border-input bg-background px-2.5 text-xs font-medium text-foreground-alt transition-colors hover:border-border-input-hover hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                    if copied() {
                                        Check { class: "h-3.5 w-3.5 text-foreground", "aria-hidden": "true" }
                                        span { "Copied" }
                                    } else {
                                        Copy { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                        span { "Copy" }
                                    }
                                }
                            }
                            Tooltip::Portal {
                                Tooltip::Positioner {
                                    side: Tooltip::Side::Top,
                                    side_offset: 6.0,
                                    Tooltip::Popup {
                                        class: "relative z-50 rounded-button border border-border-card bg-dark px-2.5 py-1 text-xs font-medium text-background shadow-popover",
                                        if copied() {
                                            "Copied to clipboard"
                                        } else {
                                            "Copy active snippet"
                                        }
                                    }
                                }
                            }
                        }
                        // Workaround for dioxus 0.8.0-alpha.3 markerless hydration anchor bug.
                        {}
                    }
                }

                div {
                    class: if is_expanded {
                        "relative max-h-none bg-zinc-50/60 dark:bg-neutral-900/70"
                    } else {
                        "relative max-h-[236px] overflow-hidden bg-zinc-50/60 dark:bg-neutral-900/70"
                    },
                    ScrollArea {
                        r#type: ScrollArea::Type::Hover,
                        class: "w-full",
                        ScrollArea::Viewport {
                            class: "w-full overscroll-x-contain focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foreground",
                            ScrollArea::Content {
                                pre {
                                    class: "p-4 font-mono text-[13px] leading-relaxed text-foreground",
                                    code {
                                        dangerous_inner_html: "{highlighted_code}",
                                    }
                                }
                            }
                        }
                        ScrollArea::Scrollbar {
                            orientation: ScrollArea::Orientation::Horizontal,
                            class: "flex h-2.5 touch-none select-none p-0.5 opacity-0 transition-opacity duration-150 data-[state=visible]:opacity-100",
                            ScrollArea::Thumb {
                                class: "relative flex-1 rounded-full bg-dark-40 hover:bg-foreground/60",
                            }
                        }
                    }

                    if is_collapsible {
                        div {
                            class: if code_open() {
                                "hidden"
                            } else {
                                "pointer-events-none absolute inset-x-0 bottom-0 h-20 bg-gradient-to-t from-zinc-50 via-zinc-50/80 to-transparent dark:from-neutral-900 dark:via-neutral-900/80"
                            },
                            "aria-hidden": "true",
                        }
                        div {
                            class: if code_open() {
                                "pointer-events-none sticky bottom-3 z-10 flex justify-center pt-1 pb-3"
                            } else {
                                "pointer-events-none absolute inset-x-0 bottom-3 z-10 flex justify-center"
                            },
                            button {
                                id: "{toggle_id}",
                                r#type: "button",
                                onclick: move |_| {
                                    if code_open() {
                                        #[cfg(target_arch = "wasm32")]
                                        {
                                            pending_anchor.set(measure_element_top(&toggle_id_click));
                                        }
                                        code_open.set(false);
                                    } else {
                                        code_open.set(true);
                                    }
                                },
                                class: "pointer-events-auto inline-flex h-8 items-center gap-1.5 rounded-button border border-border-input bg-background/95 px-3 text-xs font-medium text-foreground shadow-mini backdrop-blur-xs transition-colors hover:border-border-input-hover hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                                span {
                                    if code_open() { "Collapse code" } else { "Expand code" }
                                }
                                ChevronDown {
                                    class: if code_open() {
                                        "h-3.5 w-3.5 rotate-180 transition-transform duration-150"
                                    } else {
                                        "h-3.5 w-3.5 transition-transform duration-150"
                                    },
                                    "aria-hidden": "true",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
