use dioxus::prelude::*;
use monoxus_dom_overlays::toast::*;
use std::time::Duration;

const BASE_UI_TOAST_STYLE: &str = r#"
html, body, main {
    min-height: 100%;
    height: 100%;
}

#monoxus-toast-viewport {
    --gap: 14px;
    --width: 356px;
    --offset-top: 24px;
    --offset-right: 24px;
    --offset-bottom: 24px;
    --offset-left: 24px;
    position: fixed;
    width: var(--width, 356px);
    max-width: calc(100vw - 32px);
    margin: 0;
    padding: 0;
    list-style: none;
    outline: none;
    z-index: 999999;
    pointer-events: none;
    box-sizing: border-box;
}

#monoxus-toast-viewport[data-x-position="right"] {
    right: var(--offset-right, 24px);
    left: auto;
}

#monoxus-toast-viewport[data-x-position="left"] {
    left: var(--offset-left, 24px);
    right: auto;
}

#monoxus-toast-viewport[data-x-position="center"] {
    left: 50%;
    right: auto;
    transform: translateX(-50%);
}

#monoxus-toast-viewport[data-y-position="top"] {
    top: var(--offset-top, 24px);
    bottom: auto;
}

#monoxus-toast-viewport[data-y-position="bottom"] {
    bottom: var(--offset-bottom, 24px);
    top: auto;
}

#monoxus-toast-viewport [role="dialog"],
#monoxus-toast-viewport [role="alertdialog"] {
    position: absolute;
    width: 100%;
    box-sizing: border-box;
    pointer-events: auto !important;
    touch-action: none;
    background-color: #ffffff;
    border: 1px solid #e2e8f0;
    border-radius: 10px;
    box-shadow: 0 10px 25px -5px rgba(0, 0, 0, 0.1), 0 8px 10px -6px rgba(0, 0, 0, 0.1);
    padding: 14px 40px 14px 16px;
    color: #0f172a;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    font-size: 0.875rem;
    line-height: 1.25rem;
    transition: transform 350ms cubic-bezier(0.16, 1, 0.3, 1), opacity 300ms ease, height 350ms ease;
    z-index: calc(1000 - var(--toast-index, 0));
    outline: none;
}

#monoxus-toast-viewport [role="dialog"] [data-title],
#monoxus-toast-viewport [role="alertdialog"] [data-title] {
    margin: 0;
    font-size: 0.875rem;
    line-height: 1.25rem;
    font-weight: 600;
    color: #0f172a;
    min-width: 0;
    overflow-wrap: anywhere;
}

#monoxus-toast-viewport [role="dialog"] [data-description],
#monoxus-toast-viewport [role="alertdialog"] [data-description] {
    margin: 4px 0 0 0;
    color: #475569;
    font-size: 0.8125rem;
    line-height: 1.2rem;
    min-width: 0;
    overflow-wrap: anywhere;
}

#monoxus-toast-viewport [role="dialog"] [data-button],
#monoxus-toast-viewport [role="alertdialog"] [data-button] {
    margin-top: 10px;
    margin-right: 6px;
    padding: 4px 10px;
    border-radius: 6px;
    border: 1px solid #0f172a;
    background-color: #0f172a;
    color: #ffffff;
    font-size: 0.75rem;
    font-weight: 600;
    line-height: 1rem;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
}

#monoxus-toast-viewport [role="dialog"] [data-cancel],
#monoxus-toast-viewport [role="alertdialog"] [data-cancel] {
    margin-top: 10px;
    margin-right: 6px;
    padding: 4px 10px;
    border-radius: 6px;
    border: 1px solid #cbd5e1;
    background-color: #f1f5f9;
    color: #334155;
    font-size: 0.75rem;
    font-weight: 600;
    line-height: 1rem;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
}

#monoxus-toast-viewport [role="dialog"] [data-close-button],
#monoxus-toast-viewport [role="alertdialog"] [data-close-button] {
    position: absolute;
    top: 8px;
    right: 8px;
    width: 24px;
    height: 24px;
    padding: 0;
    margin: 0;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 6px;
    border: 1px solid #e2e8f0;
    background-color: #f8fafc;
    color: #64748b;
    font-size: 15px;
    line-height: 1;
    cursor: pointer;
}

#monoxus-toast-viewport [role="dialog"] [data-close-button]:hover,
#monoxus-toast-viewport [role="alertdialog"] [data-close-button]:hover {
    background-color: #f1f5f9;
    color: #0f172a;
}

#monoxus-toast-viewport [role="dialog"] [data-close-button]:empty::before,
#monoxus-toast-viewport [role="alertdialog"] [data-close-button]:empty::before {
    content: '×';
}

#monoxus-toast-viewport [role="dialog"][data-y-position="bottom"],
#monoxus-toast-viewport [role="alertdialog"][data-y-position="bottom"] {
    bottom: 0;
    top: auto;
    --lift: -1;
}

#monoxus-toast-viewport [role="dialog"][data-y-position="top"],
#monoxus-toast-viewport [role="alertdialog"][data-y-position="top"] {
    top: 0;
    bottom: auto;
    --lift: 1;
}

#monoxus-toast-viewport [role="dialog"]:focus-visible,
#monoxus-toast-viewport [role="alertdialog"]:focus-visible {
    box-shadow: 0 0 0 2px #9333ea, 0 10px 25px -5px rgba(0, 0, 0, 0.1);
}

/* Stack Resting Transformations (Base UI CSS vars) */
#monoxus-toast-viewport [role="dialog"],
#monoxus-toast-viewport [role="alertdialog"] {
    --scale: max(0.7, calc(1 - var(--toast-index, 0) * 0.05));
    --y: translateY(calc(var(--lift, -1) * var(--gap, 14px) * var(--toast-index, 0))) scale(var(--scale));
    transform: var(--y);
    height: var(--toast-frontmost-height, var(--toast-height, auto));
}

#monoxus-toast-viewport [role="dialog"]:not([data-expanded]),
#monoxus-toast-viewport [role="alertdialog"]:not([data-expanded]) {
    overflow: hidden;
}

#monoxus-toast-viewport [role="dialog"] > [data-behind]:not([data-expanded]),
#monoxus-toast-viewport [role="alertdialog"] > [data-behind]:not([data-expanded]) {
    opacity: 0;
    pointer-events: none;
}

/* Expanded Stack: reveal items with measured offset + gap */
#monoxus-toast-viewport [role="dialog"][data-expanded],
#monoxus-toast-viewport [role="alertdialog"][data-expanded] {
    --y: translateY(calc(var(--lift, -1) * (var(--toast-offset-y, 0px) + var(--gap, 14px) * var(--toast-index, 0))));
    transform: var(--y);
    height: var(--toast-height, auto);
    overflow: visible;
}

/* Gap Bridge: fills the empty gap between expanded cards so hover is continuous */
#monoxus-toast-viewport [role="dialog"][data-expanded]::after,
#monoxus-toast-viewport [role="alertdialog"][data-expanded]::after {
    content: '';
    position: absolute;
    left: 0;
    height: calc(var(--gap, 14px) + 2px);
    width: 100%;
    pointer-events: auto;
}

#monoxus-toast-viewport [role="dialog"][data-expanded][data-y-position="bottom"]::after,
#monoxus-toast-viewport [role="alertdialog"][data-expanded][data-y-position="bottom"]::after {
    bottom: 100%;
}

#monoxus-toast-viewport [role="dialog"][data-expanded][data-y-position="top"]::after,
#monoxus-toast-viewport [role="alertdialog"][data-expanded][data-y-position="top"]::after {
    top: 100%;
}

/* Active Swiping Gesture: transforms both X and Y components independently */
#monoxus-toast-viewport [role="dialog"][data-swiping],
#monoxus-toast-viewport [role="alertdialog"][data-swiping] {
    transform: var(--y)
               translateY(var(--toast-swipe-movement-y, 0px))
               translateX(var(--toast-swipe-movement-x, 0px)) !important;
    transition: none !important;
    -webkit-user-select: none !important;
    user-select: none !important;
}

/* Entrance starting style */
#monoxus-toast-viewport [role="dialog"][data-starting-style][data-y-position="bottom"],
#monoxus-toast-viewport [role="alertdialog"][data-starting-style][data-y-position="bottom"] {
    opacity: 0;
    transform: translateY(100%);
}

#monoxus-toast-viewport [role="dialog"][data-starting-style][data-y-position="top"],
#monoxus-toast-viewport [role="alertdialog"][data-starting-style][data-y-position="top"] {
    opacity: 0;
    transform: translateY(-100%);
}

/* Directional Swipe-Out Exit Animations */
#monoxus-toast-viewport [role="dialog"][data-ending-style][data-swipe-direction],
#monoxus-toast-viewport [role="alertdialog"][data-ending-style][data-swipe-direction] {
    animation-duration: 200ms;
    animation-timing-function: ease-out;
    animation-fill-mode: forwards;
    pointer-events: none;
}

#monoxus-toast-viewport [role="dialog"][data-ending-style][data-swipe-direction='left'],
#monoxus-toast-viewport [role="alertdialog"][data-ending-style][data-swipe-direction='left'] {
    animation-name: swipe-out-left;
}

#monoxus-toast-viewport [role="dialog"][data-ending-style][data-swipe-direction='right'],
#monoxus-toast-viewport [role="alertdialog"][data-ending-style][data-swipe-direction='right'] {
    animation-name: swipe-out-right;
}

#monoxus-toast-viewport [role="dialog"][data-ending-style][data-swipe-direction='up'],
#monoxus-toast-viewport [role="alertdialog"][data-ending-style][data-swipe-direction='up'] {
    animation-name: swipe-out-up;
}

#monoxus-toast-viewport [role="dialog"][data-ending-style][data-swipe-direction='down'],
#monoxus-toast-viewport [role="alertdialog"][data-ending-style][data-swipe-direction='down'] {
    animation-name: swipe-out-down;
}

@keyframes swipe-out-left {
    from {
        transform: var(--y) translateX(var(--toast-swipe-movement-x, 0px));
        opacity: 1;
    }
    to {
        transform: var(--y) translateX(calc(var(--toast-swipe-movement-x, 0px) - 100%));
        opacity: 0;
    }
}

@keyframes swipe-out-right {
    from {
        transform: var(--y) translateX(var(--toast-swipe-movement-x, 0px));
        opacity: 1;
    }
    to {
        transform: var(--y) translateX(calc(var(--toast-swipe-movement-x, 0px) + 100%));
        opacity: 0;
    }
}

@keyframes swipe-out-up {
    from {
        transform: var(--y) translateY(var(--toast-swipe-movement-y, 0px));
        opacity: 1;
    }
    to {
        transform: var(--y) translateY(calc(var(--toast-swipe-movement-y, 0px) - 100%));
        opacity: 0;
    }
}

@keyframes swipe-out-down {
    from {
        transform: var(--y) translateY(var(--toast-swipe-movement-y, 0px));
        opacity: 1;
    }
    to {
        transform: var(--y) translateY(calc(var(--toast-swipe-movement-y, 0px) + 100%));
        opacity: 0;
    }
}

/* Dismissing State without swipe (e.g. timeout / close button) */
#monoxus-toast-viewport [role="dialog"][data-ending-style]:not([data-swipe-direction])[data-y-position="bottom"],
#monoxus-toast-viewport [role="alertdialog"][data-ending-style]:not([data-swipe-direction])[data-y-position="bottom"] {
    opacity: 0;
    transform: translateY(100%) scale(0.95);
    pointer-events: none;
}

#monoxus-toast-viewport [role="dialog"][data-ending-style]:not([data-swipe-direction])[data-y-position="top"],
#monoxus-toast-viewport [role="alertdialog"][data-ending-style]:not([data-swipe-direction])[data-y-position="top"] {
    opacity: 0;
    transform: translateY(-100%) scale(0.95);
    pointer-events: none;
}

/* Hidden beyond limit */
#monoxus-toast-viewport [role="dialog"][data-limited],
#monoxus-toast-viewport [role="alertdialog"][data-limited] {
    opacity: 0;
    pointer-events: none;
}
"#;

#[component]
pub fn ToastPage() -> Element {
    let mut action_count = use_signal(|| 0usize);
    let store = TOAST_STORE.read();
    let current_pos = store.config.position;
    let allowed_dirs = store.config.effective_swipe_directions();
    let allowed_dirs_str = allowed_dirs
        .iter()
        .map(|d| d.as_str().to_uppercase())
        .collect::<Vec<_>>()
        .join(", ");

    rsx! {
        style { "{BASE_UI_TOAST_STYLE}" }

        div {
            style: "display: flex; flex-direction: column; gap: 2rem; max-width: 52rem; margin: 0 auto; padding-bottom: 5rem;",

            // Header section
            div {
                style: "display: flex; flex-direction: column; gap: 0.5rem; border-bottom: 1px solid #e2e8f0; padding-bottom: 1.5rem;",
                div {
                    style: "display: flex; align-items: center; gap: 0.75rem;",
                    h2 {
                        style: "margin: 0; font-size: 1.75rem; font-weight: 700; color: #0f172a; letter-spacing: -0.025em;",
                        "Toast & Stacked Notifications"
                    }
                    span {
                        style: "font-size: 0.75rem; font-weight: 600; padding: 0.2rem 0.5rem; border-radius: 9999px; background-color: #f3e8ff; color: #7e22ce;",
                        "Base UI Stack"
                    }
                }
                p {
                    style: "margin: 0; font-size: 0.9375rem; color: #64748b; line-height: 1.5;",
                    "Live demonstration of multi-position screen anchoring, card stacking geometry, DOM height measurement (ResizeObserver), hover expand/collapse, hotkey F6 landmark focus toggling, and directional swipe gestures with spring damping."
                }
            }

            // Position Control Matrix
            div {
                style: "background-color: #ffffff; border: 1px solid #e2e8f0; border-radius: 0.75rem; padding: 1.25rem; display: flex; flex-direction: column; gap: 0.875rem;",
                div {
                    style: "display: flex; align-items: center; justify-content: space-between;",
                    span { style: "font-size: 0.8125rem; font-weight: 700; color: #475569; text-transform: uppercase; letter-spacing: 0.05em;", "Screen Placement Anchor" }
                    span {
                        id: "current-position-label",
                        style: "font-size: 0.75rem; font-weight: 600; padding: 0.15rem 0.5rem; border-radius: 0.25rem; background-color: #f3e8ff; color: #7e22ce;",
                        "Active: {current_pos.as_str()}"
                    }
                }
                div {
                    style: "display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.5rem;",
                    for (pos, label) in [
                        (ToastPosition::TopLeft, "Top Left"),
                        (ToastPosition::TopCenter, "Top Center"),
                        (ToastPosition::TopRight, "Top Right"),
                        (ToastPosition::BottomLeft, "Bottom Left"),
                        (ToastPosition::BottomCenter, "Bottom Center"),
                        (ToastPosition::BottomRight, "Bottom Right"),
                    ] {
                        button {
                            key: "{pos.as_str()}",
                            id: "btn-pos-{pos.as_str()}",
                            style: if current_pos == pos {
                                "padding: 0.5rem; border-radius: 0.375rem; font-size: 0.8125rem; font-weight: 600; border: 1px solid #9333ea; background-color: #faf5ff; color: #7e22ce; cursor: pointer;"
                            } else {
                                "padding: 0.5rem; border-radius: 0.375rem; font-size: 0.8125rem; font-weight: 500; border: 1px solid #e2e8f0; background-color: #ffffff; color: #475569; cursor: pointer;"
                            },
                            onclick: move |_| {
                                toast::set_position(pos);
                            },
                            "{label}"
                        }
                    }
                }
                div {
                    style: "font-size: 0.8125rem; color: #64748b; background-color: #f8fafc; padding: 0.5rem 0.75rem; border-radius: 0.375rem; border: 1px solid #f1f5f9; display: flex; align-items: center; justify-content: space-between;",
                    span { "Allowed Dismiss Directions:" }
                    strong {
                        id: "allowed-swipe-directions",
                        style: "color: #0f172a;",
                        "{allowed_dirs_str}"
                    }
                }
            }

            // Controls Grid
            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem;",

                button {
                    id: "dispatch-stack-3",
                    style: "padding: 0.75rem 1rem; border-radius: 0.5rem; background-color: #7e22ce; color: white; font-weight: 600; font-size: 0.875rem; border: none; cursor: pointer; display: flex; align-items: center; justify-content: center; gap: 0.5rem; box-shadow: 0 4px 6px -1px rgba(126, 34, 206, 0.2);",
                    onclick: move |_| {
                        // Dispatch 3 stacked toasts with varying content lengths to exercise height measurement
                        toast::message(
                            "Base notification card (single line)",
                            Some(ToastOptions { duration: Some(Duration::from_millis(20000)), ..Default::default() })
                        );
                        toast::success(
                            "Record updated. Multiple changes committed to the remote data store successfully.",
                            Some(ToastOptions { duration: Some(Duration::from_millis(20000)), ..Default::default() })
                        );
                        toast::warning(
                            "Heads up! Your session will expire in 5 minutes. Please save any unsaved work before navigating away.",
                            Some(ToastOptions { duration: Some(Duration::from_millis(20000)), ..Default::default() })
                        );
                    },
                    "📚 Dispatch 3 Stacked Toasts"
                }

                button {
                    id: "dispatch-info",
                    "data-gui-test-id": "dispatch-info",
                    style: "padding: 0.75rem 1rem; border-radius: 0.5rem; background-color: #ffffff; color: #0284c7; font-weight: 600; font-size: 0.875rem; border: 1px solid #bae6fd; cursor: pointer;",
                    onclick: move |_| {
                        toast::info("Informational update ready", None);
                    },
                    "ℹ️ Info Toast"
                }

                button {
                    id: "dispatch-message",
                    style: "padding: 0.75rem 1rem; border-radius: 0.5rem; background-color: #ffffff; color: #334155; font-weight: 600; font-size: 0.875rem; border: 1px solid #cbd5e1; cursor: pointer;",
                    onclick: move |_| {
                        toast::message("Informational update ready", None);
                    },
                    "💬 Message Toast"
                }

                button {
                    id: "dispatch-success",
                    style: "padding: 0.75rem 1rem; border-radius: 0.5rem; background-color: #ffffff; color: #166534; font-weight: 600; font-size: 0.875rem; border: 1px solid #bbf7d0; cursor: pointer;",
                    onclick: move |_| {
                        toast::success("Operation completed successfully", None);
                    },
                    "✅ Success Toast"
                }

                button {
                    id: "dispatch-error",
                    style: "padding: 0.75rem 1rem; border-radius: 0.5rem; background-color: #ffffff; color: #991b1b; font-weight: 600; font-size: 0.875rem; border: 1px solid #fecaca; cursor: pointer;",
                    onclick: move |_| {
                        toast::error("An unexpected server error occurred", None);
                    },
                    "❌ Error Toast"
                }

                button {
                    id: "dispatch-promise",
                    style: "padding: 0.75rem 1rem; border-radius: 0.5rem; background-color: #ffffff; color: #1e40af; font-weight: 600; font-size: 0.875rem; border: 1px solid #bfdbfe; cursor: pointer;",
                    onclick: move |_| {
                        spawn(async move {
                            let _ = toast::promise(
                                async {
                                    futures_timer::Delay::new(Duration::from_millis(1200)).await;
                                    Ok::<&str, &str>("Payload loaded successfully")
                                },
                                "Fetching data from server...",
                                |res| format!("Done: {res}"),
                                |err| format!("Failed: {err}"),
                            ).await;
                        });
                    },
                    "⏳ Promise Toast"
                }

                button {
                    id: "dispatch-action",
                    style: "padding: 0.75rem 1rem; border-radius: 0.5rem; background-color: #ffffff; color: #166534; font-weight: 600; font-size: 0.875rem; border: 1px solid #bbf7d0; cursor: pointer;",
                    onclick: move |_| {
                        toast::message(
                            "Actionable notification",
                            Some(ToastOptions {
                                duration: Some(Duration::from_millis(30000)),
                                action: Some(
                                    ToastActionData::new("Undo", "Undo last change")
                                        .with_handler(move |_| {
                                            action_count += 1;
                                        }),
                                ),
                                cancel: Some(ToastActionData::new("Dismiss", "Dismiss notification")),
                                ..Default::default()
                            }),
                        );
                    },
                    "🔔 Action Toast"
                }

                button {
                    id: "clear-all",
                    style: "padding: 0.75rem 1rem; border-radius: 0.5rem; background-color: #f1f5f9; color: #475569; font-weight: 600; font-size: 0.875rem; border: 1px solid #e2e8f0; cursor: pointer;",
                    onclick: move |_| {
                        toast::dismiss(None);
                    },
                    "🗑 Clear All"
                }
            }

            // Live State Monitor Panel
            div {
                style: "background-color: #ffffff; border: 1px solid #e2e8f0; border-radius: 0.75rem; padding: 1.25rem; display: flex; flex-direction: column; gap: 1rem;",
                div {
                    style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid #f1f5f9; padding-bottom: 0.75rem;",
                    span { style: "font-size: 0.8125rem; font-weight: 700; color: #475569; text-transform: uppercase; letter-spacing: 0.05em;", "Toaster Engine State" }
                    div {
                        style: "display: flex; align-items: center; gap: 0.5rem;",
                        span {
                            id: "toast-action-count",
                            style: "font-size: 0.75rem; font-weight: 600; padding: 0.125rem 0.5rem; border-radius: 9999px; background-color: #dcfce7; color: #166534;",
                            "Action Count: {action_count()}"
                        }
                        span {
                            id: "active-toasts-count",
                            style: "font-size: 0.75rem; font-weight: 600; padding: 0.125rem 0.5rem; border-radius: 9999px; background-color: #e2e8f0; color: #334155;",
                            "Active Toasts: {store.toasts.len()}"
                        }
                    }
                }
                div {
                    style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 0.75rem; font-size: 0.8125rem;",
                    div {
                        style: "padding: 0.5rem 0.75rem; background-color: #f8fafc; border-radius: 0.375rem; border: 1px solid #f1f5f9;",
                        span { style: "color: #64748b; display: block;", "Expanded:" }
                        strong {
                            id: "state-expanded",
                            style: if store.expanded { "color: #7e22ce;" } else { "color: #64748b;" },
                            "{store.expanded}"
                        }
                    }
                    div {
                        style: "padding: 0.5rem 0.75rem; background-color: #f8fafc; border-radius: 0.375rem; border: 1px solid #f1f5f9;",
                        span { style: "color: #64748b; display: block;", "Paused:" }
                        strong {
                            id: "state-paused",
                            style: if store.paused { "color: #c2410c;" } else { "color: #16a34a;" },
                            "{store.paused}"
                        }
                    }
                    div {
                        style: "padding: 0.5rem 0.75rem; background-color: #f8fafc; border-radius: 0.375rem; border: 1px solid #f1f5f9;",
                        span { style: "color: #64748b; display: block;", "Page Hidden:" }
                        strong { "{store.interaction_state.page_hidden}" }
                    }
                    div {
                        style: "padding: 0.5rem 0.75rem; background-color: #f8fafc; border-radius: 0.375rem; border: 1px solid #f1f5f9;",
                        span { style: "color: #64748b; display: block;", "Hovered:" }
                        strong { "{store.interaction_state.hovered}" }
                    }
                    div {
                        style: "padding: 0.5rem 0.75rem; background-color: #f8fafc; border-radius: 0.375rem; border: 1px solid #f1f5f9;",
                        span { style: "color: #64748b; display: block;", "Swiping:" }
                        strong { "{store.interaction_state.swiping}" }
                    }
                }
            }

            // Interactive Instructions
            div {
                style: "background-color: #faf5ff; border: 1px solid #e9d5ff; border-radius: 0.75rem; padding: 1.25rem; font-size: 0.875rem; color: #581c87; line-height: 1.5;",
                h4 { style: "margin: 0 0 0.5rem 0; font-size: 0.9375rem; font-weight: 700;", "Interaction Proof Guide" }
                ul {
                    style: "margin: 0; padding-left: 1.25rem; display: flex; flex-direction: column; gap: 0.375rem;",
                    li { "Position Anchor: Select any of the 6 screen placement positions. Cards dynamically pivot and stack towards the screen interior." }
                    li { "Directional Swipe: Dragging towards allowed directions dismisses the card; dragging against allowed directions encounters spring damping resistance." }
                    li { "Stacking & Hover Expand: Click 'Dispatch 3 Stacked Toasts', then hover over cards. Notice continuous cursor traversal without flicker." }
                    li { "Hotkey F6: Press F6 anywhere on the page to toggle focus into the landmark notification region and back." }
                }
            }
        }

        // Landmark Viewport auto-mounting toasts
        ToastViewport {}
    }
}
