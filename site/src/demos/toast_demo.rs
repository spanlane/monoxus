use dioxus::prelude::*;
use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};
use monoxus::toast::{
    ToastActionData, ToastManager, ToastOptions, ToastPosition, ToastPositionerConfig,
    create_toast_manager, toast,
};
use monoxus::Toast;
use std::time::Duration;

const SECONDARY_BTN: &str = "inline-flex h-9 items-center justify-center rounded-button border border-border-input bg-background px-3.5 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted";
const POS_BTN_BASE: &str = "inline-flex h-7 items-center justify-center rounded-input border px-2 text-xs font-medium";
const ANCHOR_BTN_ID: &str = "monoxus-anchored-toast-trigger";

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
    let anchored_manager = use_hook(create_toast_manager);
    let anchored_toasts = anchored_manager.toasts();
    let anchored_trigger_mgr = anchored_manager.clone();
    let mut anchored_count = use_signal(|| 0_u32);

    rsx! {
        div { class: "flex w-full max-w-md flex-col items-center gap-6",
            Toast::Provider {
                toast_manager: ToastManager::global(),
                close_button: Some(true),

                div { class: "flex w-full flex-col items-center gap-4",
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

            Toast::Provider {
                toast_manager: anchored_manager,
                limit: Some(1),

                div { class: "flex w-full flex-col items-center gap-3 rounded-card-sm border border-border-card bg-background-alt p-4",
                    div { class: "space-y-0.5 text-center",
                        p { class: "text-xs font-semibold text-foreground",
                            "Anchored Toast (ToastPositioner + ToastArrow)"
                        }
                        p { class: "text-xs text-muted-foreground",
                            "Pins a floating toast directly to a trigger element with collision-aware arrow placement."
                        }
                    }

                    button {
                        id: ANCHOR_BTN_ID,
                        r#type: "button",
                        class: SECONDARY_BTN,
                        onclick: move |_| {
                            let next = anchored_count() + 1;
                            anchored_count.set(next);
                            anchored_trigger_mgr.add(
                                "Copied to clipboard",
                                Some(
                                    ToastOptions::new()
                                        .with_description(format!(
                                            "Snippet #{next} anchored to trigger."
                                        ))
                                        .with_duration(Duration::from_millis(2400))
                                        .with_positioner_props(
                                            ToastPositionerConfig::new()
                                                .with_anchor(ANCHOR_BTN_ID)
                                                .with_side(PlacementSide::Top)
                                                .with_align(PlacementAlign::Center)
                                                .with_side_offset(8.0),
                                        ),
                                ),
                            );
                        },
                        "Copy with anchored toast"
                    }
                }

                Toast::Portal {
                    Toast::Viewport {
                        class: "pointer-events-none fixed inset-0 z-50 m-0 list-none p-0",
                        for item in anchored_toasts {
                            Toast::Positioner {
                                key: "{item.id.0}",
                                toast_id: item.id,
                                class: "pointer-events-auto z-50",
                                Toast::Root {
                                    id: item.id,
                                    class: "relative w-64 rounded-card-sm border border-border-card bg-background px-3.5 py-2.5 shadow-popover transition-[opacity,transform] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",
                                    Toast::Arrow {
                                        class: "pointer-events-none flex items-center justify-center data-[side=bottom]:-top-2 data-[side=bottom]:rotate-180 data-[side=left]:-right-3 data-[side=left]:-rotate-90 data-[side=right]:-left-3 data-[side=right]:rotate-90 data-[side=top]:-bottom-2",
                                        svg {
                                            width: "12",
                                            height: "6",
                                            view_box: "0 0 12 6",
                                            class: "fill-background stroke-border-card",
                                            path { d: "M0 0L6 6L12 0" }
                                        }
                                    }
                                    Toast::Content {
                                        class: "flex items-start justify-between gap-2",
                                        div { class: "space-y-0.5",
                                            Toast::Title { class: "text-xs font-semibold text-foreground" }
                                            Toast::Description { class: "text-xs text-muted-foreground" }
                                        }
                                        Toast::Close {
                                            class: "inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-input text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground",
                                            "×"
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
