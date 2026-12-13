use std::{cell::Cell, rc::Rc};

use ui_sdk::kernel::{ChangeContext, ChangeReason, ChangeSource};

pub use crate::compat::navigation_menu::types::{
    NAVIGATION_MENU_CLOSE_GRACE_MS, NAVIGATION_MENU_DEFAULT_CLOSE_DELAY_MS,
    NAVIGATION_MENU_DEFAULT_DELAY_MS, NAVIGATION_MENU_DEFAULT_SKIP_DELAY_MS,
    NAVIGATION_MENU_GEOMETRY_NAMESPACE, NAVIGATION_MENU_LINK_DEFAULT_CLOSE_ON_CLICK,
    NAVIGATION_MENU_PARTS, NAVIGATION_MENU_POINTER_CLICK_GUARD_MS, NAVIGATION_MENU_RADIX_PREFIX,
    NavigationMenuActivationDirection, NavigationMenuActivationMode, NavigationMenuConfig,
    NavigationMenuFocusProxySide, NavigationMenuGeometryVars, NavigationMenuIndicatorPosition,
    NavigationMenuIndicatorState, NavigationMenuLinkSelectDetail, NavigationMenuLinkSelectEvent,
    NavigationMenuMotion, NavigationMenuOpenChangeReason, NavigationMenuOutsideBehavior,
    NavigationMenuPart, NavigationMenuPopupSize, NavigationMenuPopupSizeMode,
    NavigationMenuTransitionStatus, NavigationMenuTriggerPosition, NavigationMenuViewportSize,
    PATIENT_CLICK_THRESHOLD_MS,
};
pub use monoxus_dom_foundation::foundation::overlay::{
    FloatingCollisionAvoidance, FloatingCollisionAvoidanceMode, FloatingFallbackAxisSide,
    FloatingPositionMethod, PlacementAlign, PlacementSide, PortalHost, StickyStrategy,
};
pub use monoxus_dom_foundation::foundation::shared::{
    EscapeKeyDownEvent, FocusOutsideEvent, InteractOutsideEvent, PointerDownOutsideEvent,
    PreventableEvent,
};

/// Base UI-aligned change event payload for `NavigationMenuRoot`, exposing the 9 semantic
/// [`NavigationMenuOpenChangeReason`] variants alongside [`Self::cancel`],
/// [`Self::prevent_unmount_on_close`], and [`Self::allow_propagation`].
#[derive(Clone, Debug)]
pub struct NavigationMenuChangeEventDetails {
    value: String,
    reason: NavigationMenuOpenChangeReason,
    canceled: Rc<Cell<bool>>,
    unmount_prevented: Rc<Cell<bool>>,
    propagation_allowed: Rc<Cell<bool>>,
}

impl NavigationMenuChangeEventDetails {
    #[inline]
    pub fn new(value: impl Into<String>, reason: NavigationMenuOpenChangeReason) -> Self {
        Self {
            value: value.into(),
            reason,
            canceled: Rc::new(Cell::new(false)),
            unmount_prevented: Rc::new(Cell::new(false)),
            propagation_allowed: Rc::new(Cell::new(false)),
        }
    }

    #[inline]
    pub fn value(&self) -> &str {
        &self.value
    }

    #[inline]
    pub const fn reason(&self) -> NavigationMenuOpenChangeReason {
        self.reason
    }

    #[inline]
    pub fn cancel(&self) {
        self.canceled.set(true);
    }

    #[inline]
    pub fn is_canceled(&self) -> bool {
        self.canceled.get()
    }

    #[inline]
    pub fn prevent_unmount_on_close(&self) {
        self.unmount_prevented.set(true);
    }

    #[inline]
    pub fn is_unmount_prevented(&self) -> bool {
        self.unmount_prevented.get()
    }

    #[inline]
    pub fn allow_propagation(&self) {
        self.propagation_allowed.set(true);
    }

    #[inline]
    pub fn is_propagation_allowed(&self) -> bool {
        self.propagation_allowed.get()
    }
}

impl PartialEq for NavigationMenuChangeEventDetails {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
            && self.reason == other.reason
            && self.canceled.get() == other.canceled.get()
            && self.unmount_prevented.get() == other.unmount_prevented.get()
            && self.propagation_allowed.get() == other.propagation_allowed.get()
    }
}

impl Eq for NavigationMenuChangeEventDetails {}

/// Maps a [`NavigationMenuOpenChangeReason`] to a kernel [`ChangeContext`].
pub const fn navigation_menu_reason_to_change_context(
    reason: NavigationMenuOpenChangeReason,
) -> ChangeContext {
    match reason {
        NavigationMenuOpenChangeReason::TriggerPress => {
            ChangeContext::new(ChangeReason::Toggle, ChangeSource::Mouse)
        }
        NavigationMenuOpenChangeReason::TriggerHover => {
            ChangeContext::new(ChangeReason::Hover, ChangeSource::Mouse)
        }
        NavigationMenuOpenChangeReason::OutsidePress => {
            ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse)
        }
        NavigationMenuOpenChangeReason::ListNavigation => {
            ChangeContext::new(ChangeReason::Navigation, ChangeSource::Keyboard)
        }
        NavigationMenuOpenChangeReason::FocusOut => {
            ChangeContext::new(ChangeReason::FocusOut, ChangeSource::Programmatic)
        }
        NavigationMenuOpenChangeReason::EscapeKey => {
            ChangeContext::new(ChangeReason::EscapeKey, ChangeSource::Keyboard)
        }
        NavigationMenuOpenChangeReason::LinkPress => {
            ChangeContext::new(ChangeReason::Activation, ChangeSource::Mouse)
        }
        NavigationMenuOpenChangeReason::ImperativeAction => {
            ChangeContext::new(ChangeReason::Programmatic, ChangeSource::Programmatic)
        }
        NavigationMenuOpenChangeReason::None => {
            ChangeContext::new(ChangeReason::Selection, ChangeSource::Programmatic)
        }
    }
}
