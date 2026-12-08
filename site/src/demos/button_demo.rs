use dioxus::prelude::*;
use dioxus_icons::lucide::ExternalLink;
use monoxus::Button;

#[component]
pub fn ButtonDemo() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center justify-center gap-3",
            Button {
                class: "inline-flex h-10 items-center justify-center rounded-button bg-dark px-4 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 active:scale-[0.98] disabled:pointer-events-none disabled:opacity-50",
                "Get Started"
            }

            Button {
                href: "https://github.com/spanlane/monoxus",
                target: "_blank",
                rel: "noopener noreferrer",
                class: "inline-flex h-10 items-center justify-center gap-1.5 rounded-button border border-border-card bg-background-alt px-4 text-sm font-medium text-foreground-alt shadow-mini transition-colors hover:bg-muted hover:text-foreground active:scale-[0.98]",
                "GitHub"
                ExternalLink { class: "h-3.5 w-3.5 text-muted-foreground", "aria-hidden": "true" }
            }
        }
    }
}
