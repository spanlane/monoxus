use dioxus::prelude::*;
use dioxus_icons::lucide::X;
use monoxus::drawer::{DrawerDirection, DrawerSnapPoint};
use monoxus::Drawer;

const FOCUS_RING: &str = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

#[component]
pub fn DrawerDemo() -> Element {
    let mut active_snap = use_signal(|| Some(DrawerSnapPoint::Fraction(0.5)));
    let snap_label = active_snap()
        .map(|point| point.id())
        .unwrap_or_else(|| "content".to_string());

    rsx! {
        Drawer::Root {
            direction: DrawerDirection::Bottom,
            should_scale_background: true,
            snap_points: vec![DrawerSnapPoint::Fraction(0.5), DrawerSnapPoint::Fraction(0.85)],
            active_snap_point: active_snap(),
            default_snap_point: Some(DrawerSnapPoint::Fraction(0.5)),
            on_snap_point_change: move |next| active_snap.set(next),

            Drawer::Outlet {
                class: "flex items-center justify-center rounded-card-sm border border-border-card bg-background-alt p-6 transition-transform duration-200",
                Drawer::Trigger {
                    class: format!("inline-flex h-10 items-center justify-center rounded-button bg-dark px-4 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 active:scale-[0.98] {FOCUS_RING}"),
                    "Open Drawer"
                }
            }

            Drawer::Portal {
                Drawer::Backdrop {
                    class: "fixed inset-0 z-50 bg-black/50 backdrop-blur-[1px] transition-opacity duration-150 ease-out data-[starting-style]:opacity-0 data-[ending-style]:opacity-0",
                }
                Drawer::Viewport {
                    class: "fixed inset-0 z-50 flex items-end justify-center",
                    Drawer::Popup {
                        class: "relative mx-auto w-full max-w-lg rounded-t-card border border-b-0 border-border-card bg-background p-6 shadow-popover outline-none transition-[transform,opacity] duration-200 ease-out data-[starting-style]:translate-y-8 data-[starting-style]:opacity-0 data-[ending-style]:translate-y-8 data-[ending-style]:opacity-0",

                        div { class: "mb-4 flex justify-center",
                            Drawer::SwipeHandle {
                                interactive: true,
                                "aria-label": "Cycle drawer snap point",
                                class: format!("h-1.5 w-12 rounded-full bg-muted-foreground/30 transition-colors hover:bg-muted-foreground/50 {FOCUS_RING}"),
                            }
                        }

                        Drawer::Content {
                            div { class: "space-y-1 pr-8",
                                Drawer::Title {
                                    class: "text-base font-semibold tracking-tight text-foreground",
                                    "Move goal"
                                }
                                Drawer::Description {
                                    class: "text-sm text-muted-foreground",
                                    "Click the top handle to cycle snap points, drag downward to dismiss, or press Escape."
                                }
                            }

                            div { class: "mt-5 flex items-center justify-between rounded-card-sm border border-border-card bg-muted/40 px-4 py-3 text-xs",
                                span { class: "font-medium text-foreground-alt", "Active snap point" }
                                span { class: "font-mono font-semibold text-foreground", "{snap_label}" }
                            }

                            div { class: "mt-6 flex items-center justify-end gap-2",
                                Drawer::Close {
                                    class: format!("inline-flex h-9 items-center justify-center rounded-button border border-border-input bg-background px-3.5 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted {FOCUS_RING}"),
                                    "Cancel"
                                }
                                Drawer::Close {
                                    class: format!("inline-flex h-9 items-center justify-center rounded-button bg-dark px-3.5 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 {FOCUS_RING}"),
                                    "Apply"
                                }
                            }

                            Drawer::Close {
                                class: format!("absolute top-4 right-4 inline-flex h-7 w-7 items-center justify-center rounded-button text-sm text-muted-foreground transition-colors hover:bg-muted hover:text-foreground {FOCUS_RING}"),
                                X { class: "h-4 w-4", "aria-hidden": "true" }
                                span { class: "sr-only", "Close" }
                            }
                        }
                    }
                }
            }
        }
    }
}
