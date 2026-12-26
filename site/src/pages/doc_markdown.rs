use dioxus::prelude::*;
use monoxus::Dialog;

use crate::components::{DocPageHeader, DocPageShell, PageHead};
use crate::docs_data::find_markdown_doc;
use crate::routes::Route;

const GETTING_STARTED_SPLIT_MARKER: &str = r#"<h2 id="style-try-it">"#;

/// Documentation page for `/docs/overview/:slug`.
#[component]
pub fn OverviewDoc(slug: String) -> Element {
    rsx! {
        MarkdownDocView {
            section: "overview".to_string(),
            slug,
        }
    }
}

/// Documentation page for `/docs/guides/:slug`.
#[component]
pub fn GuideDoc(slug: String) -> Element {
    rsx! {
        MarkdownDocView {
            section: "guides".to_string(),
            slug,
        }
    }
}

#[component]
fn MarkdownDocView(section: String, slug: String) -> Element {
    let current_path = format!("/docs/{section}/{slug}");
    let Some(doc) = find_markdown_doc(&section, &slug) else {
        return rsx! {
            PageHead {
                title: "Document Not Found — Monoxus".to_string(),
                description: format!("No documentation page matched /docs/{section}/{slug}."),
                robots: "noindex, follow".to_string(),
            }
            DocPageShell {
                toc: Vec::new(),
                current_path,
                div {
                    class: "rounded-card border border-border-card bg-background-alt p-8 text-center shadow-mini",
                    h1 { class: "text-2xl font-semibold text-foreground", "Document not found" }
                    p {
                        class: "mt-2 text-sm text-foreground-alt",
                        "No documentation page matched /docs/{section}/{slug}."
                    }
                    Link {
                        to: Route::OverviewDoc { slug: "introduction".to_string() },
                        class: "mt-5 inline-flex h-9 items-center rounded-button bg-dark px-4 text-xs font-semibold text-background hover:opacity-90",
                        "Go to Introduction"
                    }
                }
            }
        };
    };

    let getting_started_split = if section == "overview" && slug == "getting-started" {
        doc.html
            .split_once(GETTING_STARTED_SPLIT_MARKER)
            .map(|(before, rest)| (before, format!("{GETTING_STARTED_SPLIT_MARKER}{rest}")))
    } else {
        None
    };

    rsx! {
        PageHead {
            title: format!("{} — Monoxus", doc.title),
            description: doc.description.to_string(),
            canonical_path: current_path.clone(),
        }
        DocPageShell {
            toc: doc.toc.to_vec(),
            current_path,
            DocPageHeader {
                title: doc.title.to_string(),
                description: doc.description.to_string(),
                markdown_content: doc.raw_md.to_string(),
            }
            if let Some((before, after)) = getting_started_split {
                div {
                    div {
                        class: "prose-monoxus",
                        dangerous_inner_html: "{before}",
                    }
                    div {
                        GettingStartedDialogPreview {}
                    }
                    div {
                        class: "prose-monoxus",
                        dangerous_inner_html: "{after}",
                    }
                }
            } else {
                div {
                    class: "prose-monoxus",
                    dangerous_inner_html: "{doc.html}",
                }
            }
        }
    }
}

/// Live interactive preview matching the `EditProfileDialog` snippet in Getting Started.
#[component]
fn GettingStartedDialogPreview() -> Element {
    rsx! {
        div {
            class: "my-6 overflow-hidden rounded-card border-2 border-muted bg-background shadow-card",
            div {
                class: "flex items-center justify-between border-b border-border-card bg-muted/30 px-4 py-2",
                span {
                    class: "text-xs font-medium text-foreground-alt",
                    "Live Preview"
                }
                span {
                    class: "font-mono text-xs text-muted-foreground",
                    "EditProfileDialog"
                }
            }
            div {
                class: "flex min-h-[180px] w-full items-center justify-center bg-zinc-50/80 p-6 sm:p-10 dark:bg-neutral-900/50",
                Dialog {
                    Dialog::Trigger {
                        class: "inline-flex h-10 items-center justify-center rounded-button bg-dark px-4 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90",
                        "Edit Profile"
                    }
                    Dialog::Portal {
                        Dialog::Backdrop {
                            class: "fixed inset-0 z-50 bg-black/50 backdrop-blur-[1px]",
                        }
                        Dialog::Popup {
                            class: "fixed left-1/2 top-1/2 z-50 w-[calc(100%-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 rounded-card-sm border border-border-card bg-background p-6 shadow-popover outline-none",
                            Dialog::Title {
                                class: "text-base font-semibold tracking-tight text-foreground",
                                "Edit Profile"
                            }
                            Dialog::Description {
                                class: "mt-1.5 text-sm text-muted-foreground",
                                "Update your display name and preferences."
                            }
                            div {
                                class: "mt-6 flex justify-end",
                                Dialog::Close {
                                    class: "inline-flex h-9 items-center justify-center rounded-button bg-dark px-4 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90",
                                    "Done"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
