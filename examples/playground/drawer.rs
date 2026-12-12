use dioxus::prelude::*;
use monoxus::drawer::{DrawerDirection, DrawerSnapPoint};
use monoxus::Drawer;

const CARD_STYLE: &str = "border-radius: 1rem; border: 1px solid #e2e8f0; background-color: #ffffff; padding: 1.5rem; box-shadow: 0 1px 3px rgba(15, 23, 42, 0.06); display: flex; flex-direction: column; gap: 1rem;";

#[component]
pub fn DrawerPlayground() -> Element {
    rsx! {
        div {
            class: "max-w-4xl mx-auto space-y-8",
            style: "max-width: 56rem; margin: 0 auto; display: flex; flex-direction: column; gap: 2rem;",

            div {
                style: "display: flex; flex-direction: column; gap: 0.375rem;",
                h2 {
                    style: "margin: 0; font-size: 1.5rem; font-weight: 700; color: #0f172a; letter-spacing: -0.025em;",
                    "Drawer"
                }
                p {
                    style: "margin: 0; font-size: 0.875rem; color: #64748b;",
                    "Edge-attached sheet overlay with snap points, handle stepping, pointer drag physics, background outlet scaling, and modal focus management."
                }
            }

            PrimaryDrawerScenario {}
            SideDrawerScenario {}
        }
    }
}

#[component]
fn PrimaryDrawerScenario() -> Element {
    let mut open = use_signal(|| false);
    let mut active_snap = use_signal(|| Some(DrawerSnapPoint::Fraction(0.45)));
    let snap_label = active_snap()
        .map(|point| point.id())
        .unwrap_or_else(|| "none".to_string());

    rsx! {
        div {
            style: CARD_STYLE,
            div {
                style: "display: flex; flex-direction: column; gap: 0.25rem;",
                h3 {
                    style: "margin: 0; font-size: 1rem; font-weight: 600; color: #0f172a;",
                    "1. Bottom Sheet with Snap Points & Scaled Outlet"
                }
                p {
                    style: "margin: 0; font-size: 0.75rem; color: #64748b;",
                    "Opens from the bottom edge with two snap points (0.45, 0.85), clickable handle stepping, and a scaled background outlet."
                }
            }

            Drawer::Root {
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                direction: DrawerDirection::Bottom,
                should_scale_background: true,
                snap_points: vec![DrawerSnapPoint::Fraction(0.45), DrawerSnapPoint::Fraction(0.85)],
                active_snap_point: active_snap(),
                default_snap_point: Some(DrawerSnapPoint::Fraction(0.45)),
                on_snap_point_change: move |next| active_snap.set(next),

                Drawer::Outlet {
                    id: "drawer-outlet",
                    style: "border-radius: 0.75rem; border: 1px dashed #cbd5e1; background-color: #f8fafc; padding: 1.25rem; transition: transform 200ms ease; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 1rem;",

                    div {
                        style: "display: flex; align-items: center; gap: 0.75rem;",
                        Drawer::Trigger {
                            id: "drawer-trigger",
                            class: "sw1a-btn-primary",
                            "Open Drawer"
                        }
                        span {
                            class: "sw1a-pill-slate",
                            "state: ",
                            if open() { "open" } else { "closed" }
                        }
                        span {
                            id: "drawer-snap-readout",
                            class: "sw1a-pill-purple",
                            "snap: {snap_label}"
                        }
                    }

                    span {
                        style: "font-size: 0.75rem; color: #64748b;",
                        "Outlet scales down when drawer opens"
                    }
                }

                Drawer::Portal {
                    Drawer::Backdrop {
                        id: "drawer-overlay",
                        style: "position: fixed; inset: 0; z-index: 50; background-color: rgba(15, 23, 42, 0.45);",
                    }
                    Drawer::Viewport {
                        style: "position: fixed; inset: 0; z-index: 51;",
                        Drawer::Popup {
                            id: "drawer-popup",
                            style: "position: fixed; left: 0; right: 0; bottom: 0; height: 85vh; margin: 0 auto; max-width: 40rem; border-top-left-radius: 1rem; border-top-right-radius: 1rem; border: 1px solid #e2e8f0; background-color: #ffffff; padding: 1.25rem 1.5rem 1.5rem; box-shadow: 0 -12px 32px rgba(15, 23, 42, 0.16); display: flex; flex-direction: column; gap: 1rem; outline: none;",

                            div {
                                style: "display: flex; justify-content: center;",
                                Drawer::SwipeHandle {
                                    id: "drawer-handle",
                                    interactive: true,
                                    "aria-label": "Cycle drawer snap point",
                                    style: "width: 3rem; height: 0.375rem; border-radius: 9999px; border: none; background-color: #cbd5e1; cursor: pointer; padding: 0;",
                                }
                            }

                            Drawer::Content {
                                id: "drawer-content",
                                style: "display: flex; flex-direction: column; gap: 1rem;",
                                div {
                                    style: "display: flex; flex-direction: column; gap: 0.375rem;",
                                    Drawer::Title {
                                        style: "margin: 0; font-size: 1.125rem; font-weight: 700; color: #0f172a;",
                                        "Deployment Settings"
                                    }
                                    Drawer::Description {
                                        style: "margin: 0; font-size: 0.875rem; color: #475569; line-height: 1.5;",
                                        "Click the top handle to cycle snap points (0.45 / 0.85), drag downward to dismiss, or press Escape."
                                    }
                                }

                                div {
                                    style: "display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1rem; border-radius: 0.5rem; background-color: #f8fafc; border: 1px solid #e2e8f0; font-size: 0.8125rem; color: #334155;",
                                    span { "Active snap point" }
                                    span { class: "sw1a-pill-purple", "{snap_label}" }
                                }

                                div {
                                    style: "display: flex; justify-content: flex-end; gap: 0.5rem;",
                                    Drawer::Close {
                                        id: "drawer-close",
                                        class: "sw1a-btn-secondary",
                                        "Close Drawer"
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

#[component]
fn SideDrawerScenario() -> Element {
    rsx! {
        div {
            style: CARD_STYLE,
            div {
                style: "display: flex; flex-direction: column; gap: 0.25rem;",
                h3 {
                    style: "margin: 0; font-size: 1rem; font-weight: 600; color: #0f172a;",
                    "2. Right-Edge Sheet (Uncontrolled)"
                }
                p {
                    style: "margin: 0; font-size: 0.75rem; color: #64748b;",
                    "Uncontrolled right-anchored drawer demonstrating horizontal direction attributes."
                }
            }

            Drawer::Root {
                direction: DrawerDirection::Right,
                div {
                    style: "display: flex; align-items: center; gap: 0.75rem;",
                    Drawer::Trigger {
                        id: "drawer-right-trigger",
                        class: "sw1a-btn-secondary",
                        "Open Right Sheet"
                    }
                }
                Drawer::Portal {
                    Drawer::Backdrop {
                        id: "drawer-right-overlay",
                        style: "position: fixed; inset: 0; z-index: 50; background-color: rgba(15, 23, 42, 0.35);",
                    }
                    Drawer::Viewport {
                        style: "position: fixed; inset: 0; z-index: 51;",
                        Drawer::Popup {
                            id: "drawer-right-popup",
                            style: "position: fixed; top: 0; bottom: 0; right: 0; width: min(90vw, 24rem); border-left: 1px solid #e2e8f0; background-color: #ffffff; padding: 1.5rem; box-shadow: -12px 0 32px rgba(15, 23, 42, 0.14); display: flex; flex-direction: column; gap: 1rem; outline: none;",
                            Drawer::Content {
                                id: "drawer-right-content",
                                style: "display: flex; flex-direction: column; gap: 1rem; height: 100%;",
                                Drawer::Title {
                                    style: "margin: 0; font-size: 1.125rem; font-weight: 700; color: #0f172a;",
                                    "Inspector Panel"
                                }
                                Drawer::Description {
                                    style: "margin: 0; font-size: 0.875rem; color: #475569;",
                                    "Anchored to the right viewport edge with data-drawer-direction=\"right\"."
                                }
                                div {
                                    style: "margin-top: auto; display: flex; justify-content: flex-end;",
                                    Drawer::Close {
                                        id: "drawer-right-close",
                                        class: "sw1a-btn-dark",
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
}
