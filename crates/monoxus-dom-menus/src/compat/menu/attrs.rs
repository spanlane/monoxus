// [KEEP-MONOXUS-BRAND] Compat attribute structs delegating to `ui_sdk::menu::attrs` while preserving `data-monoxus-*` `part_attr`.
use ui_sdk::foundation::{
    compose::{Slottable, project_as_child},
    shared::{Direction, Orientation},
    state::DataState,
};

pub use ui_sdk::menu::attrs::{
    MENU_GROUP_ROLE, MENU_ITEM_CHECKBOX_ROLE, MENU_ITEM_RADIO_ROLE, MENU_ITEM_ROLE,
    MENU_ORIENTATION_HORIZONTAL, MENU_ORIENTATION_VERTICAL, MENU_PRESENTATION_ROLE, MENU_ROLE,
    MENU_SEPARATOR_ROLE, menu_orientation_str,
};

use super::types::{CheckedState, MenuPart, MenuPopupInstantReason, MenuVariant};

pub(crate) fn rewrite_part_attr_to_monoxus(part_attr: String) -> String {
    if let Some(rest) = part_attr.strip_prefix("data-ui-") {
        format!("data-monoxus-{rest}")
    } else {
        part_attr
    }
}

/// Attributes for a menu container / trigger root wrapper.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuRootAttributes {
    pub id: String,
    pub data_state: DataState,
    pub part_attr: String,
}

impl MenuRootAttributes {
    pub fn new(id: String, open: bool, variant: MenuVariant) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuRootAttributes::new(
            id, open, variant,
        ))
    }
}

impl From<ui_sdk::menu::attrs::MenuRootAttributes> for MenuRootAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuRootAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuRootAttributes> for ui_sdk::menu::attrs::MenuRootAttributes {
    fn from(attrs: MenuRootAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for a menu trigger button (`Menu.Trigger`, `Menubar.Trigger`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuTriggerAttributes {
    pub id: String,
    pub aria_haspopup: &'static str,
    pub aria_expanded: bool,
    pub aria_controls: Option<String>,
    pub disabled: bool,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub part_attr: String,
}

impl MenuTriggerAttributes {
    pub fn from_parts(
        id: String,
        content_id: &str,
        open: bool,
        disabled: bool,
        variant: MenuVariant,
    ) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuTriggerAttributes::from_parts(
            id, content_id, open, disabled, variant,
        ))
    }

    pub const fn data_popup_open(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Open) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_pressed(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Open) {
            Some("")
        } else {
            None
        }
    }

    pub fn project_as_child<T, C>(&self, target: T, content: Slottable<C>) -> (T, Self, C) {
        let (target, content) = project_as_child(target, content);
        (target, self.clone(), content)
    }
}

impl From<ui_sdk::menu::attrs::MenuTriggerAttributes> for MenuTriggerAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuTriggerAttributes) -> Self {
        Self {
            id: attrs.id,
            aria_haspopup: attrs.aria_haspopup,
            aria_expanded: attrs.aria_expanded,
            aria_controls: attrs.aria_controls,
            disabled: attrs.disabled,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuTriggerAttributes> for ui_sdk::menu::attrs::MenuTriggerAttributes {
    fn from(attrs: MenuTriggerAttributes) -> Self {
        Self {
            id: attrs.id,
            aria_haspopup: attrs.aria_haspopup,
            aria_expanded: attrs.aria_expanded,
            aria_controls: attrs.aria_controls,
            disabled: attrs.disabled,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for a floating or static menu content surface (`Content`, `ContentStatic`, `SubContent`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuContentAttributes {
    pub id: String,
    pub wrapper_id: String,
    pub role: &'static str,
    pub aria_orientation: &'static str,
    pub aria_labelledby: Option<String>,
    pub tabindex: i32,
    pub dir: &'static str,
    pub data_state: DataState,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub nested: bool,
    pub instant: Option<MenuPopupInstantReason>,
    pub part_attr: String,
}

impl MenuContentAttributes {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        wrapper_id: String,
        aria_labelledby: Option<String>,
        direction: Direction,
        open: bool,
        data_side: &'static str,
        data_align: &'static str,
        variant: MenuVariant,
        part: MenuPart,
    ) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuContentAttributes::new(
            id,
            wrapper_id,
            aria_labelledby,
            direction,
            open,
            data_side,
            data_align,
            variant,
            part.into(),
        ))
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.aria_orientation = menu_orientation_str(orientation);
        self
    }

    pub const fn with_nested(mut self, nested: bool) -> Self {
        self.nested = nested;
        self
    }

    pub const fn with_instant(mut self, instant: Option<MenuPopupInstantReason>) -> Self {
        self.instant = instant;
        self
    }

    pub const fn data_open(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Open) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Closed) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_nested(&self) -> Option<&'static str> {
        if self.nested { Some("") } else { None }
    }

    pub const fn data_instant(&self) -> Option<&'static str> {
        match self.instant {
            Some(reason) => Some(reason.as_str()),
            None => None,
        }
    }
}

impl From<ui_sdk::menu::attrs::MenuContentAttributes> for MenuContentAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuContentAttributes) -> Self {
        Self {
            id: attrs.id,
            wrapper_id: attrs.wrapper_id,
            role: attrs.role,
            aria_orientation: attrs.aria_orientation,
            aria_labelledby: attrs.aria_labelledby,
            tabindex: attrs.tabindex,
            dir: attrs.dir,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            nested: attrs.nested,
            instant: attrs.instant,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuContentAttributes> for ui_sdk::menu::attrs::MenuContentAttributes {
    fn from(attrs: MenuContentAttributes) -> Self {
        Self {
            id: attrs.id,
            wrapper_id: attrs.wrapper_id,
            role: attrs.role,
            aria_orientation: attrs.aria_orientation,
            aria_labelledby: attrs.aria_labelledby,
            tabindex: attrs.tabindex,
            dir: attrs.dir,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            nested: attrs.nested,
            instant: attrs.instant,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `Group` / `RadioGroup` / `CheckboxGroup` containers (`role="group"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuGroupAttributes {
    pub id: String,
    pub role: &'static str,
    pub aria_labelledby: Option<String>,
    pub part_attr: String,
}

impl MenuGroupAttributes {
    pub fn new(
        id: String,
        aria_labelledby: Option<String>,
        variant: MenuVariant,
        part: MenuPart,
    ) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuGroupAttributes::new(
            id,
            aria_labelledby,
            variant,
            part.into(),
        ))
    }
}

impl From<ui_sdk::menu::attrs::MenuGroupAttributes> for MenuGroupAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuGroupAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            aria_labelledby: attrs.aria_labelledby,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuGroupAttributes> for ui_sdk::menu::attrs::MenuGroupAttributes {
    fn from(attrs: MenuGroupAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            aria_labelledby: attrs.aria_labelledby,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `GroupHeading` / `Label`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuHeadingAttributes {
    pub id: String,
    pub part_attr: String,
}

impl MenuHeadingAttributes {
    pub fn new(id: String, variant: MenuVariant, part: MenuPart) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuHeadingAttributes::new(
            id,
            variant,
            part.into(),
        ))
    }
}

impl From<ui_sdk::menu::attrs::MenuHeadingAttributes> for MenuHeadingAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuHeadingAttributes) -> Self {
        Self {
            id: attrs.id,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuHeadingAttributes> for ui_sdk::menu::attrs::MenuHeadingAttributes {
    fn from(attrs: MenuHeadingAttributes) -> Self {
        Self {
            id: attrs.id,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `Item` (`role="menuitem"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItemAttributes {
    pub id: String,
    pub role: &'static str,
    pub tabindex: i32,
    pub aria_disabled: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_highlighted: Option<&'static str>,
    pub data_orientation: &'static str,
    pub part_attr: String,
}

impl MenuItemAttributes {
    pub fn from_parts(id: String, disabled: bool, highlighted: bool, variant: MenuVariant) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuItemAttributes::from_parts(
            id,
            disabled,
            highlighted,
            variant,
        ))
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.data_orientation = menu_orientation_str(orientation);
        self
    }

    pub fn project_as_child<T, C>(&self, target: T, content: Slottable<C>) -> (T, Self, C) {
        let (target, content) = project_as_child(target, content);
        (target, self.clone(), content)
    }
}

impl From<ui_sdk::menu::attrs::MenuItemAttributes> for MenuItemAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuItemAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_disabled: attrs.aria_disabled,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuItemAttributes> for ui_sdk::menu::attrs::MenuItemAttributes {
    fn from(attrs: MenuItemAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_disabled: attrs.aria_disabled,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `CheckboxItem` (`role="menuitemcheckbox"`, `CheckedState` support).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuCheckboxItemAttributes {
    pub id: String,
    pub role: &'static str,
    pub tabindex: i32,
    pub aria_checked: &'static str,
    pub aria_disabled: Option<&'static str>,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_highlighted: Option<&'static str>,
    pub data_orientation: &'static str,
    pub part_attr: String,
}

impl MenuCheckboxItemAttributes {
    pub fn from_parts(
        id: String,
        checked: CheckedState,
        disabled: bool,
        highlighted: bool,
        variant: MenuVariant,
    ) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuCheckboxItemAttributes::from_parts(
            id,
            checked,
            disabled,
            highlighted,
            variant,
        ))
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.data_orientation = menu_orientation_str(orientation);
        self
    }

    pub const fn data_checked(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Checked) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_unchecked(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Unchecked) {
            Some("")
        } else {
            None
        }
    }

    pub fn project_as_child<T, C>(&self, target: T, content: Slottable<C>) -> (T, Self, C) {
        let (target, content) = project_as_child(target, content);
        (target, self.clone(), content)
    }
}

impl From<ui_sdk::menu::attrs::MenuCheckboxItemAttributes> for MenuCheckboxItemAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuCheckboxItemAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_checked: attrs.aria_checked,
            aria_disabled: attrs.aria_disabled,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuCheckboxItemAttributes> for ui_sdk::menu::attrs::MenuCheckboxItemAttributes {
    fn from(attrs: MenuCheckboxItemAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_checked: attrs.aria_checked,
            aria_disabled: attrs.aria_disabled,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `RadioItem` (`role="menuitemradio"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuRadioItemAttributes {
    pub id: String,
    pub role: &'static str,
    pub tabindex: i32,
    pub aria_checked: &'static str,
    pub aria_disabled: Option<&'static str>,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_highlighted: Option<&'static str>,
    pub data_orientation: &'static str,
    pub part_attr: String,
}

impl MenuRadioItemAttributes {
    pub fn from_parts(
        id: String,
        checked: bool,
        disabled: bool,
        highlighted: bool,
        variant: MenuVariant,
    ) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuRadioItemAttributes::from_parts(
            id,
            checked,
            disabled,
            highlighted,
            variant,
        ))
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.data_orientation = menu_orientation_str(orientation);
        self
    }

    pub const fn data_checked(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Checked) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_unchecked(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Unchecked) {
            Some("")
        } else {
            None
        }
    }

    pub fn project_as_child<T, C>(&self, target: T, content: Slottable<C>) -> (T, Self, C) {
        let (target, content) = project_as_child(target, content);
        (target, self.clone(), content)
    }
}

impl From<ui_sdk::menu::attrs::MenuRadioItemAttributes> for MenuRadioItemAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuRadioItemAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_checked: attrs.aria_checked,
            aria_disabled: attrs.aria_disabled,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuRadioItemAttributes> for ui_sdk::menu::attrs::MenuRadioItemAttributes {
    fn from(attrs: MenuRadioItemAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_checked: attrs.aria_checked,
            aria_disabled: attrs.aria_disabled,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `ItemIndicator`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItemIndicatorAttributes {
    pub id: String,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub visible: bool,
    pub highlighted: bool,
    pub starting_style: bool,
    pub ending_style: bool,
    pub part_attr: String,
}

impl MenuItemIndicatorAttributes {
    pub fn from_parts(
        id: String,
        checked: CheckedState,
        disabled: bool,
        force_mount: bool,
        variant: MenuVariant,
    ) -> Self {
        Self::from(
            ui_sdk::menu::attrs::MenuItemIndicatorAttributes::from_parts(
                id,
                checked,
                disabled,
                force_mount,
                variant,
            ),
        )
    }

    pub const fn with_highlighted(mut self, highlighted: bool) -> Self {
        self.highlighted = highlighted;
        self
    }

    pub const fn with_starting_style(mut self, starting_style: bool) -> Self {
        self.starting_style = starting_style;
        self
    }

    pub const fn with_ending_style(mut self, ending_style: bool) -> Self {
        self.ending_style = ending_style;
        self
    }

    pub const fn data_checked(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Checked) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_unchecked(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Unchecked) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_highlighted(&self) -> Option<&'static str> {
        if self.highlighted { Some("") } else { None }
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub const fn data_starting_style(&self) -> Option<&'static str> {
        if self.starting_style { Some("") } else { None }
    }

    pub const fn data_ending_style(&self) -> Option<&'static str> {
        if self.ending_style { Some("") } else { None }
    }
}

impl From<ui_sdk::menu::attrs::MenuItemIndicatorAttributes> for MenuItemIndicatorAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuItemIndicatorAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            visible: attrs.visible,
            highlighted: attrs.highlighted,
            starting_style: attrs.starting_style,
            ending_style: attrs.ending_style,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuItemIndicatorAttributes> for ui_sdk::menu::attrs::MenuItemIndicatorAttributes {
    fn from(attrs: MenuItemIndicatorAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            visible: attrs.visible,
            highlighted: attrs.highlighted,
            starting_style: attrs.starting_style,
            ending_style: attrs.ending_style,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `Separator`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuSeparatorAttributes {
    pub id: String,
    pub role: &'static str,
    pub aria_orientation: &'static str,
    pub part_attr: String,
}

impl MenuSeparatorAttributes {
    pub fn new(id: String, variant: MenuVariant) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuSeparatorAttributes::new(
            id, variant,
        ))
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.aria_orientation = menu_orientation_str(orientation);
        self
    }

    pub const fn data_orientation(&self) -> &'static str {
        self.aria_orientation
    }
}

impl From<ui_sdk::menu::attrs::MenuSeparatorAttributes> for MenuSeparatorAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuSeparatorAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            aria_orientation: attrs.aria_orientation,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuSeparatorAttributes> for ui_sdk::menu::attrs::MenuSeparatorAttributes {
    fn from(attrs: MenuSeparatorAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            aria_orientation: attrs.aria_orientation,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `Arrow`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuArrowAttributes {
    pub id: String,
    pub data_state: DataState,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub uncentered: bool,
    pub part_attr: String,
}

impl MenuArrowAttributes {
    pub fn new(
        id: String,
        open: bool,
        data_side: &'static str,
        data_align: &'static str,
        variant: MenuVariant,
    ) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuArrowAttributes::new(
            id, open, data_side, data_align, variant,
        ))
    }

    pub const fn with_uncentered(mut self, uncentered: bool) -> Self {
        self.uncentered = uncentered;
        self
    }

    pub const fn data_open(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Open) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Closed) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_uncentered(&self) -> Option<&'static str> {
        if self.uncentered { Some("") } else { None }
    }
}

impl From<ui_sdk::menu::attrs::MenuArrowAttributes> for MenuArrowAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuArrowAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            uncentered: attrs.uncentered,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuArrowAttributes> for ui_sdk::menu::attrs::MenuArrowAttributes {
    fn from(attrs: MenuArrowAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            uncentered: attrs.uncentered,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `SubTrigger`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuSubTriggerAttributes {
    pub id: String,
    pub role: &'static str,
    pub tabindex: i32,
    pub aria_haspopup: &'static str,
    pub aria_expanded: bool,
    pub aria_controls: Option<String>,
    pub aria_disabled: Option<&'static str>,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_highlighted: Option<&'static str>,
    pub data_orientation: &'static str,
    pub part_attr: String,
}

impl MenuSubTriggerAttributes {
    #[allow(clippy::too_many_arguments)]
    pub fn from_parts(
        id: String,
        sub_content_id: &str,
        open: bool,
        disabled: bool,
        highlighted: bool,
        variant: MenuVariant,
    ) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuSubTriggerAttributes::from_parts(
            id,
            sub_content_id,
            open,
            disabled,
            highlighted,
            variant,
        ))
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.data_orientation = menu_orientation_str(orientation);
        self
    }

    pub const fn data_popup_open(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Open) {
            Some("")
        } else {
            None
        }
    }

    pub fn project_as_child<T, C>(&self, target: T, content: Slottable<C>) -> (T, Self, C) {
        let (target, content) = project_as_child(target, content);
        (target, self.clone(), content)
    }
}

impl From<ui_sdk::menu::attrs::MenuSubTriggerAttributes> for MenuSubTriggerAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuSubTriggerAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_haspopup: attrs.aria_haspopup,
            aria_expanded: attrs.aria_expanded,
            aria_controls: attrs.aria_controls,
            aria_disabled: attrs.aria_disabled,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuSubTriggerAttributes> for ui_sdk::menu::attrs::MenuSubTriggerAttributes {
    fn from(attrs: MenuSubTriggerAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_haspopup: attrs.aria_haspopup,
            aria_expanded: attrs.aria_expanded,
            aria_controls: attrs.aria_controls,
            aria_disabled: attrs.aria_disabled,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `Backdrop`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuBackdropAttributes {
    pub id: String,
    pub data_state: DataState,
    pub starting_style: bool,
    pub ending_style: bool,
    pub part_attr: String,
}

impl MenuBackdropAttributes {
    pub fn new(id: String, open: bool, variant: MenuVariant) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuBackdropAttributes::new(
            id, open, variant,
        ))
    }

    pub const fn with_starting_style(mut self, starting_style: bool) -> Self {
        self.starting_style = starting_style;
        self
    }

    pub const fn with_ending_style(mut self, ending_style: bool) -> Self {
        self.ending_style = ending_style;
        self
    }

    pub const fn data_open(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Open) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Closed) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_starting_style(&self) -> Option<&'static str> {
        if self.starting_style { Some("") } else { None }
    }

    pub const fn data_ending_style(&self) -> Option<&'static str> {
        if self.ending_style { Some("") } else { None }
    }
}

impl From<ui_sdk::menu::attrs::MenuBackdropAttributes> for MenuBackdropAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuBackdropAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            starting_style: attrs.starting_style,
            ending_style: attrs.ending_style,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuBackdropAttributes> for ui_sdk::menu::attrs::MenuBackdropAttributes {
    fn from(attrs: MenuBackdropAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            starting_style: attrs.starting_style,
            ending_style: attrs.ending_style,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `Positioner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuPositionerAttributes {
    pub id: String,
    pub data_state: DataState,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub nested: bool,
    pub anchor_hidden: bool,
    pub part_attr: String,
}

impl MenuPositionerAttributes {
    pub fn new(
        id: String,
        open: bool,
        data_side: &'static str,
        data_align: &'static str,
        variant: MenuVariant,
    ) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuPositionerAttributes::new(
            id, open, data_side, data_align, variant,
        ))
    }

    pub const fn with_nested(mut self, nested: bool) -> Self {
        self.nested = nested;
        self
    }

    pub const fn with_anchor_hidden(mut self, anchor_hidden: bool) -> Self {
        self.anchor_hidden = anchor_hidden;
        self
    }

    pub const fn data_open(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Open) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Closed) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_nested(&self) -> Option<&'static str> {
        if self.nested { Some("") } else { None }
    }

    pub const fn data_anchor_hidden(&self) -> Option<&'static str> {
        if self.anchor_hidden { Some("") } else { None }
    }

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_align(&self) -> &'static str {
        self.data_align
    }
}

impl From<ui_sdk::menu::attrs::MenuPositionerAttributes> for MenuPositionerAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuPositionerAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            nested: attrs.nested,
            anchor_hidden: attrs.anchor_hidden,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuPositionerAttributes> for ui_sdk::menu::attrs::MenuPositionerAttributes {
    fn from(attrs: MenuPositionerAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            nested: attrs.nested,
            anchor_hidden: attrs.anchor_hidden,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `Popup` (`role="menu"`, `tabindex="-1"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuPopupAttributes {
    pub id: String,
    pub role: &'static str,
    pub tabindex: i32,
    pub aria_orientation: &'static str,
    pub aria_labelledby: Option<String>,
    pub dir: &'static str,
    pub data_state: DataState,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub nested: bool,
    pub instant: Option<MenuPopupInstantReason>,
    pub starting_style: bool,
    pub ending_style: bool,
    pub part_attr: String,
}

impl MenuPopupAttributes {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        aria_labelledby: Option<String>,
        direction: Direction,
        open: bool,
        data_side: &'static str,
        data_align: &'static str,
        variant: MenuVariant,
    ) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuPopupAttributes::new(
            id,
            aria_labelledby,
            direction,
            open,
            data_side,
            data_align,
            variant,
        ))
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.aria_orientation = menu_orientation_str(orientation);
        self
    }

    pub const fn with_nested(mut self, nested: bool) -> Self {
        self.nested = nested;
        self
    }

    pub const fn with_instant(mut self, instant: Option<MenuPopupInstantReason>) -> Self {
        self.instant = instant;
        self
    }

    pub const fn with_starting_style(mut self, starting_style: bool) -> Self {
        self.starting_style = starting_style;
        self
    }

    pub const fn with_ending_style(mut self, ending_style: bool) -> Self {
        self.ending_style = ending_style;
        self
    }

    pub const fn data_open(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Open) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_closed(&self) -> Option<&'static str> {
        if matches!(self.data_state, DataState::Closed) {
            Some("")
        } else {
            None
        }
    }

    pub const fn data_nested(&self) -> Option<&'static str> {
        if self.nested { Some("") } else { None }
    }

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_align(&self) -> &'static str {
        self.data_align
    }

    pub const fn data_instant(&self) -> Option<&'static str> {
        match self.instant {
            Some(reason) => Some(reason.as_str()),
            None => None,
        }
    }

    pub const fn data_starting_style(&self) -> Option<&'static str> {
        if self.starting_style { Some("") } else { None }
    }

    pub const fn data_ending_style(&self) -> Option<&'static str> {
        if self.ending_style { Some("") } else { None }
    }
}

impl From<ui_sdk::menu::attrs::MenuPopupAttributes> for MenuPopupAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuPopupAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_orientation: attrs.aria_orientation,
            aria_labelledby: attrs.aria_labelledby,
            dir: attrs.dir,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            nested: attrs.nested,
            instant: attrs.instant,
            starting_style: attrs.starting_style,
            ending_style: attrs.ending_style,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuPopupAttributes> for ui_sdk::menu::attrs::MenuPopupAttributes {
    fn from(attrs: MenuPopupAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_orientation: attrs.aria_orientation,
            aria_labelledby: attrs.aria_labelledby,
            dir: attrs.dir,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            nested: attrs.nested,
            instant: attrs.instant,
            starting_style: attrs.starting_style,
            ending_style: attrs.ending_style,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `Viewport`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuViewportAttributes {
    pub id: String,
    pub current: bool,
    pub previous: bool,
    pub activation_direction: Option<&'static str>,
    pub transitioning: bool,
    pub instant: Option<MenuPopupInstantReason>,
    pub part_attr: String,
}

impl MenuViewportAttributes {
    pub fn new(id: String, variant: MenuVariant) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuViewportAttributes::new(id, variant))
    }

    pub const fn with_current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    pub const fn with_previous(mut self, previous: bool) -> Self {
        self.previous = previous;
        self
    }

    pub const fn with_activation_direction(mut self, direction: Option<&'static str>) -> Self {
        self.activation_direction = direction;
        self
    }

    pub const fn with_transitioning(mut self, transitioning: bool) -> Self {
        self.transitioning = transitioning;
        self
    }

    pub const fn with_instant(mut self, instant: Option<MenuPopupInstantReason>) -> Self {
        self.instant = instant;
        self
    }

    pub const fn data_current(&self) -> Option<&'static str> {
        if self.current { Some("") } else { None }
    }

    pub const fn data_previous(&self) -> Option<&'static str> {
        if self.previous { Some("") } else { None }
    }

    pub const fn data_activation_direction(&self) -> Option<&'static str> {
        self.activation_direction
    }

    pub const fn data_transitioning(&self) -> Option<&'static str> {
        if self.transitioning { Some("") } else { None }
    }

    pub const fn data_instant(&self) -> Option<&'static str> {
        match self.instant {
            Some(reason) => Some(reason.as_str()),
            None => None,
        }
    }
}

impl From<ui_sdk::menu::attrs::MenuViewportAttributes> for MenuViewportAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuViewportAttributes) -> Self {
        Self {
            id: attrs.id,
            current: attrs.current,
            previous: attrs.previous,
            activation_direction: attrs.activation_direction,
            transitioning: attrs.transitioning,
            instant: attrs.instant,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuViewportAttributes> for ui_sdk::menu::attrs::MenuViewportAttributes {
    fn from(attrs: MenuViewportAttributes) -> Self {
        Self {
            id: attrs.id,
            current: attrs.current,
            previous: attrs.previous,
            activation_direction: attrs.activation_direction,
            transitioning: attrs.transitioning,
            instant: attrs.instant,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `LinkItem` (`role="menuitem"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuLinkItemAttributes {
    pub id: String,
    pub role: &'static str,
    pub tabindex: i32,
    pub aria_disabled: Option<&'static str>,
    pub data_disabled: Option<&'static str>,
    pub data_highlighted: Option<&'static str>,
    pub data_orientation: &'static str,
    pub part_attr: String,
}

impl MenuLinkItemAttributes {
    pub fn from_parts(id: String, disabled: bool, highlighted: bool, variant: MenuVariant) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuLinkItemAttributes::from_parts(
            id,
            disabled,
            highlighted,
            variant,
        ))
    }

    pub const fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.data_orientation = menu_orientation_str(orientation);
        self
    }

    pub const fn data_highlighted(&self) -> Option<&'static str> {
        self.data_highlighted
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub fn project_as_child<T, C>(&self, target: T, content: Slottable<C>) -> (T, Self, C) {
        let (target, content) = project_as_child(target, content);
        (target, self.clone(), content)
    }
}

impl From<ui_sdk::menu::attrs::MenuLinkItemAttributes> for MenuLinkItemAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuLinkItemAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_disabled: attrs.aria_disabled,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuLinkItemAttributes> for ui_sdk::menu::attrs::MenuLinkItemAttributes {
    fn from(attrs: MenuLinkItemAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            tabindex: attrs.tabindex,
            aria_disabled: attrs.aria_disabled,
            data_disabled: attrs.data_disabled,
            data_highlighted: attrs.data_highlighted,
            data_orientation: attrs.data_orientation,
            part_attr: attrs.part_attr,
        }
    }
}

/// Attributes for `GroupLabel` (`role="presentation"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuGroupLabelAttributes {
    pub id: String,
    pub role: &'static str,
    pub part_attr: String,
}

impl MenuGroupLabelAttributes {
    pub fn new(id: String, variant: MenuVariant) -> Self {
        Self::from(ui_sdk::menu::attrs::MenuGroupLabelAttributes::new(
            id, variant,
        ))
    }
}

impl From<ui_sdk::menu::attrs::MenuGroupLabelAttributes> for MenuGroupLabelAttributes {
    fn from(attrs: ui_sdk::menu::attrs::MenuGroupLabelAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            part_attr: rewrite_part_attr_to_monoxus(attrs.part_attr),
        }
    }
}

impl From<MenuGroupLabelAttributes> for ui_sdk::menu::attrs::MenuGroupLabelAttributes {
    fn from(attrs: MenuGroupLabelAttributes) -> Self {
        Self {
            id: attrs.id,
            role: attrs.role,
            part_attr: attrs.part_attr,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_attrs_emit_monoxus_part_attrs_for_all_parts() {
        assert_eq!(
            MenuRootAttributes::new("r".into(), true, MenuVariant::Menu).part_attr,
            "data-monoxus-menu-root"
        );
        assert_eq!(
            MenuTriggerAttributes::from_parts("t".into(), "c", true, false, MenuVariant::Menu)
                .part_attr,
            "data-monoxus-menu-trigger"
        );
        assert_eq!(
            MenuContentAttributes::new(
                "c".into(),
                "w".into(),
                Some("t".into()),
                Direction::Ltr,
                true,
                "bottom",
                "start",
                MenuVariant::Menu,
                MenuPart::SubContentStatic,
            )
            .part_attr,
            "data-monoxus-menu-sub-content-static"
        );
        assert_eq!(
            MenuGroupAttributes::new(
                "g".into(),
                Some("h".into()),
                MenuVariant::Menubar,
                MenuPart::RadioGroup,
            )
            .part_attr,
            "data-monoxus-menubar-radio-group"
        );
        assert_eq!(
            MenuHeadingAttributes::new("h".into(), MenuVariant::ContextMenu, MenuPart::Label)
                .part_attr,
            "data-monoxus-context-menu-label"
        );
        assert_eq!(
            MenuItemAttributes::from_parts("i".into(), false, true, MenuVariant::ContextMenu)
                .part_attr,
            "data-monoxus-context-menu-item"
        );
        assert_eq!(
            MenuCheckboxItemAttributes::from_parts(
                "cb".into(),
                CheckedState::Indeterminate,
                false,
                true,
                MenuVariant::Menu,
            )
            .part_attr,
            "data-monoxus-menu-checkbox-item"
        );
        assert_eq!(
            MenuRadioItemAttributes::from_parts("ri".into(), true, false, false, MenuVariant::Menu)
                .part_attr,
            "data-monoxus-menu-radio-item"
        );
        assert_eq!(
            MenuItemIndicatorAttributes::from_parts(
                "ind".into(),
                CheckedState::Checked,
                false,
                false,
                MenuVariant::Menubar,
            )
            .part_attr,
            "data-monoxus-menubar-item-indicator"
        );
        assert_eq!(
            MenuSeparatorAttributes::new("sep".into(), MenuVariant::Menu).part_attr,
            "data-monoxus-menu-separator"
        );
        assert_eq!(
            MenuArrowAttributes::new("arr".into(), true, "bottom", "center", MenuVariant::Menu)
                .part_attr,
            "data-monoxus-menu-arrow"
        );
        assert_eq!(
            MenuSubTriggerAttributes::from_parts(
                "st".into(),
                "sc",
                true,
                false,
                true,
                MenuVariant::ContextMenu,
            )
            .part_attr,
            "data-monoxus-context-menu-sub-trigger"
        );
        assert_eq!(
            MenuBackdropAttributes::new("bd".into(), true, MenuVariant::Menu).part_attr,
            "data-monoxus-menu-backdrop"
        );
        assert_eq!(
            MenuPositionerAttributes::new("pos".into(), true, "bottom", "center", MenuVariant::Menu)
                .part_attr,
            "data-monoxus-menu-positioner"
        );
        assert_eq!(
            MenuPopupAttributes::new(
                "pop".into(),
                None,
                Direction::Ltr,
                true,
                "bottom",
                "center",
                MenuVariant::Menu,
            )
            .part_attr,
            "data-monoxus-menu-popup"
        );
        assert_eq!(
            MenuViewportAttributes::new("vp".into(), MenuVariant::Menu).part_attr,
            "data-monoxus-menu-viewport"
        );
        assert_eq!(
            MenuLinkItemAttributes::from_parts("li".into(), false, true, MenuVariant::Menu)
                .part_attr,
            "data-monoxus-menu-link-item"
        );
        assert_eq!(
            MenuGroupLabelAttributes::new("gl".into(), MenuVariant::Menu).part_attr,
            "data-monoxus-menu-group-label"
        );
    }
}
