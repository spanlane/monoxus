use dioxus::prelude::*;
use monoxus::toast::{ToastActionData, ToastManager, ToastOptions, ToastPosition, toast};
use monoxus::Toast;
use std::time::Duration;

const SECONDARY_BTN: &str = "inline-flex h-9 items-center justify-center rounded-button border border-border-input bg-background px-3.5 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted";
const POS_BTN_BASE: &str = "inline-flex h-7 items-center justify-center rounded-input border px-2 text-xs font-medium";

const VARIANTS: [(&str, &str, fn(&'static str)); 4] = [
    ("Success", "Build artifacts verified", |m| { toast::success(m, None); }),
    ("Info", "Schema snapshot synced", |m| { toast::info(m, None); }),
    ("Warning", "Rate limit approaching", |m| { toast::warning(m, None); }),
    ("Error", "Edge worker failed to start", |m| { toast::error(m, None); }),
];

const POSITIONS: [(ToastPosition, &str); 6] = [
    (ToastPosition::TopLeft, "Top Left"),
    (ToastPosition::TopCenter, "Top Center"),
    (ToastPosition::TopRight, "Top Right"),
    (ToastPosition::BottomLeft, "Bottom Left"),
    (ToastPosition::BottomCenter, "Bottom Center"),
    (ToastPosition::BottomRight, "Bottom Right"),
];

#[component]
pub fn ToastDemo() -> Element {
    let mut pos = use_signal(|| ToastPosition::BottomRight);

    rsx! {
        Toast::Provider {
            toast_manager: ToastManager::global(),
            close_button: Some(true),

            div { class: "flex w-full max-w-md flex-col items-center gap-4",
                div { class: "flex flex-wrap items-center justify-center gap-2",
                    button {
                        r#type: "button",
                        class: "inline-flex h-9 items-center justify-center rounded-button bg-dark px-3.5 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90",
                        onclick: move |_| {
                            toast::message(
                                "Deployment scheduled",
                                Some(ToastOptions {
                                    description: Some("Release v0.2.0 queued for edge rollout.".into()),
                                    action: Some(
                                        ToastActionData::new("Undo", "Cancel scheduled deployment")
                                            .with_handler(|| {
                                                toast::info("Deployment cancelled", None);
                                            }),
                                    ),
                                    cancel: Some(ToastActionData::new("Dismiss", "Dismiss notification")),
                                    ..Default::default()
                                }),
                            );
                        },
                        "Message"
                    }
                    for (label, msg, fire) in VARIANTS {
                        button {
                            key: "{label}",
                            r#type: "button",
                            class: SECONDARY_BTN,
                            onclick: move |_| fire(msg),
                            "{label}"
                        }
                    }
                    button {
                        r#type: "button",
                        class: SECONDARY_BTN,
                        onclick: move |_| {
                            spawn(async move {
                                let _ = toast::promise(
                                    async {
                                        futures_timer::Delay::new(Duration::from_millis(1200)).await;
                                        Ok::<&str, &str>("v0.2.0 live on edge")
                                    },
                                    "Deploying release...",
                                    |res| format!("Deployed: {res}"),
                                    |err| format!("Failed: {err}"),
                                )
                                .await;
                            });
                        },
                        "Promise"
                    }
                    button {
                        r#type: "button",
                        class: SECONDARY_BTN,
                        onclick: move |_| { toast::dismiss(None); },
                        "Dismiss all"
                    }
                }

                div { class: "grid w-full grid-cols-3 gap-1.5 rounded-card-sm border border-border-card bg-background-alt p-2",
                    for (next, label) in POSITIONS {
                        button {
                            key: "{next.as_str()}",
                            r#type: "button",
                            class: if pos() == next {
                                format!("{POS_BTN_BASE} border-dark bg-dark text-background shadow-mini")
                            } else {
                                format!("{POS_BTN_BASE} border-border-input bg-background text-muted-foreground transition-colors hover:bg-muted hover:text-foreground")
                            },
                            onclick: move |_| {
                                pos.set(next);
                                toast::set_position(next);
                            },
                            "{label}"
                        }
                    }
                }
            }

            Toast::Viewport { position: pos(), class: "monoxus-toast-viewport" }
        }
    }
}
