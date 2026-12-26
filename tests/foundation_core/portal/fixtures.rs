#![allow(dead_code)]

use std::{
    cell::RefCell,
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{Context, Waker},
};

use dioxus::prelude::*;
use monoxus::foundation::overlay::{
    PortalHost, start_portal_op_recording, stop_portal_op_recording,
};
use monoxus_dom_menus::menu::{
    MenuPopup, MenuPositioner, MenuItem, MenuPortal, MenuRoot, MenuRootContext, MenuTrigger,
};
use monoxus_dom_overlays::{
    preview_card::{PreviewCardPopup, PreviewCardPositioner, PreviewCardPortal, PreviewCardRoot, PreviewCardTrigger},
    tooltip::{TooltipPopup, TooltipPositioner, TooltipPortal, TooltipRoot, TooltipTrigger},
};
use monoxus_dom_overlays_core::{
    dialog::{
        DialogPopup, DialogContext, DialogBackdrop, DialogPortal, DialogRoot, DialogRuntime,
        DialogTrigger,
    },
    popover::{
        PopoverPopup, PopoverPositioner, PopoverContext, PopoverPortal, PopoverRoot, PopoverRuntime, PopoverTrigger,
    },
};
use monoxus_dom_select::{
    combobox::{ComboboxPopup, ComboboxPositioner, ComboboxInput, ComboboxItem, ComboboxPortal, ComboboxRoot},
    select::{SelectPopup, SelectPositioner, SelectItem, SelectPortal, SelectRoot, SelectTrigger},
};

pub(super) fn poll_once<F: Future>(fut: F) {
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut fut = std::pin::pin!(fut);
    let _ = Pin::as_mut(&mut fut).poll(&mut cx);
}

pub(super) fn flush_vdom(dom: &mut VirtualDom) {
    for _ in 0..32 {
        poll_once(dom.wait_for_work());
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
    }
}

pub(super) struct PortalRecorderGuard;

impl PortalRecorderGuard {
    pub(super) fn start() -> Self {
        start_portal_op_recording();
        Self
    }
}

impl Drop for PortalRecorderGuard {
    fn drop(&mut self) {
        stop_portal_op_recording();
    }
}

#[derive(Clone)]
pub(super) struct Slot<T>(Rc<RefCell<Option<T>>>);

impl<T> PartialEq for Slot<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> Slot<T> {
    pub(super) fn new() -> Self {
        Self(Rc::new(RefCell::new(None)))
    }

    pub(super) fn set(&self, val: T) {
        *self.0.borrow_mut() = Some(val);
    }

    pub(super) fn get(&self) -> Option<T>
    where
        T: Clone,
    {
        self.0.borrow().clone()
    }
}

#[component]
pub(super) fn CaptureDialogRuntime(slot: Slot<DialogRuntime>) -> Element {
    let ctx = use_context::<DialogContext>();
    slot.set(ctx.runtime.read().clone());
    rsx! {}
}

#[component]
pub(super) fn CapturePopoverRuntime(slot: Slot<PopoverRuntime>) -> Element {
    let ctx = use_context::<PopoverContext>();
    slot.set(ctx.runtime.read().clone());
    rsx! {}
}

#[component]
pub(super) fn CaptureMenuRoot(slot: Slot<MenuRootContext>) -> Element {
    let ctx = use_context::<MenuRootContext>();
    slot.set(ctx);
    rsx! {}
}

// =============================================================================
// FM-PRT-1: All 7 *Portal components unify PortalHost::Default -> #main (None)
//           and permanently render [data-portal-anchor]
// =============================================================================

#[component]
pub(super) fn AllSevenPortalsHarness(open: bool, host: Option<PortalHost>) -> Element {
    rsx! {
        div { id: "parent-p",
            TooltipRoot {
                id: Some("prt1-tt".to_string()),
                default_open: open,
                TooltipTrigger { "TT" }
                TooltipPortal {
                    host: host.clone(),
                    TooltipPositioner { TooltipPopup { id: Some("prt1-tt-content".to_string()), "Tooltip" } }
                }
            }
            PopoverRoot {
                id: Some("prt1-pop".to_string()),
                default_open: open,
                PopoverTrigger { "Pop" }
                PopoverPortal {
                    host: host.clone(),
                    PopoverPositioner { PopoverPopup { id: Some("prt1-pop-content".to_string()), "Popover" } }
                }
            }
            PreviewCardRoot {
                id: Some("prt1-hc".to_string()),
                default_open: open,
                PreviewCardTrigger { "HC" }
                PreviewCardPortal {
                    host: host.clone(),
                    PreviewCardPositioner { PreviewCardPopup { id: Some("prt1-hc-content".to_string()), "PreviewCard" } }
                }
            }
            DialogRoot {
                id: Some("prt1-dlg".to_string()),
                default_open: open,
                DialogTrigger { "Dlg" }
                DialogPortal {
                    host: host.clone(),
                    DialogBackdrop { id: Some("prt1-dlg-overlay".to_string()) }
                    DialogPopup { id: Some("prt1-dlg-content".to_string()), "Dialog" }
                }
            }
            SelectRoot {
                id: Some("prt1-sel".to_string()),
                open: open,
                SelectTrigger { "Sel" }
                SelectPortal {
                    host: host.clone(),
                    SelectPositioner { SelectPopup {
                        SelectItem { value: "a".to_string(), "Alpha" }
                    } }
                }
            }
            MenuRoot {
                open: Some(open),
                modal: false,
                MenuTrigger { "Menu" }
                MenuPortal {
                    host: host.clone(),
                    MenuPositioner { MenuPopup {
                        id: Some("prt1-menu-content".to_string()),
                        MenuItem { "One" }
                    } }
                }
            }
            ComboboxRoot {
                id: Some("prt1-cbx".to_string()),
                default_open: open,
                ComboboxInput {}
                ComboboxPortal {
                    host: host.clone(),
                    ComboboxPositioner { ComboboxPopup {
                        id: Some("prt1-cbx-content".to_string()),
                        ComboboxItem { value: "a".to_string(), "Alpha" }
                    } }
                }
            }
        }
    }
}
