use ui_sdk::foundation::state::DataState;
use ui_sdk::preview_card::types::PreviewCardInstantTransition;

pub use ui_sdk::preview_card::attrs::{PreviewCardPortalAttributes, PreviewCardRootAttributes};

// [KEEP-MONOXUS-BRAND] Compat attribute wrappers preserving `data_monoxus_preview_card_*` markers.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewCardTriggerAttributes {
    pub id: String,
    pub href: Option<String>,
    pub target: Option<String>,
    pub rel: Option<String>,
    pub disabled: bool,
    pub aria_disabled: Option<&'static str>,
    pub tabindex: Option<i32>,
    pub data_state: DataState,
    pub data_disabled: Option<&'static str>,
    pub data_monoxus_preview_card_trigger: &'static str,
}

impl PreviewCardTriggerAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn href(&self) -> Option<&str> {
        self.href.as_deref()
    }

    pub fn target(&self) -> Option<&str> {
        self.target.as_deref()
    }

    pub fn rel(&self) -> Option<&str> {
        self.rel.as_deref()
    }

    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub const fn aria_disabled(&self) -> Option<&'static str> {
        self.aria_disabled
    }

    pub const fn tabindex(&self) -> Option<i32> {
        self.tabindex
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_open(&self) -> bool {
        matches!(self.data_state, DataState::Open)
    }

    pub const fn data_closed(&self) -> bool {
        matches!(self.data_state, DataState::Closed)
    }

    pub const fn data_popup_open(&self) -> bool {
        self.data_open()
    }

    pub const fn data_disabled(&self) -> Option<&'static str> {
        self.data_disabled
    }

    pub const fn data_monoxus_preview_card_trigger(&self) -> &'static str {
        self.data_monoxus_preview_card_trigger
    }

    pub fn from_parts(
        id: String,
        href: Option<String>,
        target: Option<String>,
        rel: Option<String>,
        disabled: bool,
        data_state: DataState,
    ) -> Self {
        Self::from(
            ui_sdk::preview_card::attrs::PreviewCardTriggerAttributes::from_parts(
                id, href, target, rel, disabled, data_state,
            ),
        )
    }
}

impl From<ui_sdk::preview_card::attrs::PreviewCardTriggerAttributes> for PreviewCardTriggerAttributes {
    fn from(attrs: ui_sdk::preview_card::attrs::PreviewCardTriggerAttributes) -> Self {
        Self {
            id: attrs.id,
            href: attrs.href,
            target: attrs.target,
            rel: attrs.rel,
            disabled: attrs.disabled,
            aria_disabled: attrs.aria_disabled,
            tabindex: attrs.tabindex,
            data_state: attrs.data_state,
            data_disabled: attrs.data_disabled,
            data_monoxus_preview_card_trigger: "",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewCardBackdropAttributes {
    pub id: String,
    pub data_state: DataState,
    pub data_monoxus_preview_card_backdrop: &'static str,
}

impl PreviewCardBackdropAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_open(&self) -> bool {
        matches!(self.data_state, DataState::Open)
    }

    pub const fn data_closed(&self) -> bool {
        matches!(self.data_state, DataState::Closed)
    }

    pub const fn data_monoxus_preview_card_backdrop(&self) -> &'static str {
        self.data_monoxus_preview_card_backdrop
    }
}

impl From<ui_sdk::preview_card::attrs::PreviewCardBackdropAttributes>
    for PreviewCardBackdropAttributes
{
    fn from(attrs: ui_sdk::preview_card::attrs::PreviewCardBackdropAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            data_monoxus_preview_card_backdrop: "",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewCardPositionerAttributes {
    pub id: String,
    pub data_state: DataState,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub anchor_hidden: bool,
    pub data_monoxus_preview_card_positioner: &'static str,
}

impl PreviewCardPositionerAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_open(&self) -> bool {
        matches!(self.data_state, DataState::Open)
    }

    pub const fn data_closed(&self) -> bool {
        matches!(self.data_state, DataState::Closed)
    }

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_align(&self) -> &'static str {
        self.data_align
    }

    pub const fn with_anchor_hidden(mut self, anchor_hidden: bool) -> Self {
        self.anchor_hidden = anchor_hidden;
        self
    }

    pub const fn data_anchor_hidden(&self) -> bool {
        self.anchor_hidden
    }

    pub const fn data_monoxus_preview_card_positioner(&self) -> &'static str {
        self.data_monoxus_preview_card_positioner
    }
}

impl From<ui_sdk::preview_card::attrs::PreviewCardPositionerAttributes>
    for PreviewCardPositionerAttributes
{
    fn from(attrs: ui_sdk::preview_card::attrs::PreviewCardPositionerAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            anchor_hidden: attrs.anchor_hidden,
            data_monoxus_preview_card_positioner: "",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewCardPopupAttributes {
    pub id: String,
    pub tabindex: i32,
    pub data_state: DataState,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub instant: Option<PreviewCardInstantTransition>,
    pub data_monoxus_preview_card_popup: &'static str,
}

impl PreviewCardPopupAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn tabindex(&self) -> i32 {
        self.tabindex
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_open(&self) -> bool {
        matches!(self.data_state, DataState::Open)
    }

    pub const fn data_closed(&self) -> bool {
        matches!(self.data_state, DataState::Closed)
    }

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_align(&self) -> &'static str {
        self.data_align
    }

    pub const fn with_instant(mut self, instant: Option<PreviewCardInstantTransition>) -> Self {
        self.instant = instant;
        self
    }

    pub fn data_instant(&self) -> Option<&'static str> {
        self.instant.map(PreviewCardInstantTransition::as_str)
    }

    pub const fn data_monoxus_preview_card_popup(&self) -> &'static str {
        self.data_monoxus_preview_card_popup
    }
}

impl From<ui_sdk::preview_card::attrs::PreviewCardPopupAttributes> for PreviewCardPopupAttributes {
    fn from(attrs: ui_sdk::preview_card::attrs::PreviewCardPopupAttributes) -> Self {
        Self {
            id: attrs.id,
            tabindex: attrs.tabindex,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            instant: attrs.instant,
            data_monoxus_preview_card_popup: "",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewCardViewportAttributes {
    pub id: String,
    pub data_state: DataState,
    pub activation_direction: Option<&'static str>,
    pub transitioning: bool,
    pub instant: Option<PreviewCardInstantTransition>,
    pub data_monoxus_preview_card_viewport: &'static str,
}

impl PreviewCardViewportAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_open(&self) -> bool {
        matches!(self.data_state, DataState::Open)
    }

    pub const fn data_closed(&self) -> bool {
        matches!(self.data_state, DataState::Closed)
    }

    pub const fn with_activation_direction(mut self, direction: Option<&'static str>) -> Self {
        self.activation_direction = direction;
        self
    }

    pub const fn data_activation_direction(&self) -> Option<&'static str> {
        self.activation_direction
    }

    pub const fn with_transitioning(mut self, transitioning: bool) -> Self {
        self.transitioning = transitioning;
        self
    }

    pub const fn data_transitioning(&self) -> bool {
        self.transitioning
    }

    pub const fn with_instant(mut self, instant: Option<PreviewCardInstantTransition>) -> Self {
        self.instant = instant;
        self
    }

    pub fn data_instant(&self) -> Option<&'static str> {
        self.instant.map(PreviewCardInstantTransition::as_str)
    }

    pub const fn data_monoxus_preview_card_viewport(&self) -> &'static str {
        self.data_monoxus_preview_card_viewport
    }
}

impl From<ui_sdk::preview_card::attrs::PreviewCardViewportAttributes>
    for PreviewCardViewportAttributes
{
    fn from(attrs: ui_sdk::preview_card::attrs::PreviewCardViewportAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            activation_direction: attrs.activation_direction,
            transitioning: attrs.transitioning,
            instant: attrs.instant,
            data_monoxus_preview_card_viewport: "",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewCardContentAttributes {
    pub id: String,
    pub wrapper_id: String,
    pub tabindex: i32,
    pub data_state: DataState,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub data_monoxus_preview_card_content: &'static str,
}

impl PreviewCardContentAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn wrapper_id(&self) -> &str {
        &self.wrapper_id
    }

    pub const fn tabindex(&self) -> i32 {
        self.tabindex
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_open(&self) -> bool {
        matches!(self.data_state, DataState::Open)
    }

    pub const fn data_closed(&self) -> bool {
        matches!(self.data_state, DataState::Closed)
    }

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_align(&self) -> &'static str {
        self.data_align
    }

    pub const fn data_monoxus_preview_card_content(&self) -> &'static str {
        self.data_monoxus_preview_card_content
    }
}

impl From<ui_sdk::preview_card::attrs::PreviewCardContentAttributes> for PreviewCardContentAttributes {
    fn from(attrs: ui_sdk::preview_card::attrs::PreviewCardContentAttributes) -> Self {
        Self {
            id: attrs.id,
            wrapper_id: attrs.wrapper_id,
            tabindex: attrs.tabindex,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            data_monoxus_preview_card_content: "",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewCardContentStaticAttributes {
    pub id: String,
    pub tabindex: i32,
    pub data_state: DataState,
    pub data_monoxus_preview_card_content: &'static str,
}

impl PreviewCardContentStaticAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn tabindex(&self) -> i32 {
        self.tabindex
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_open(&self) -> bool {
        matches!(self.data_state, DataState::Open)
    }

    pub const fn data_closed(&self) -> bool {
        matches!(self.data_state, DataState::Closed)
    }

    pub const fn data_monoxus_preview_card_content(&self) -> &'static str {
        self.data_monoxus_preview_card_content
    }
}

impl From<ui_sdk::preview_card::attrs::PreviewCardContentStaticAttributes>
    for PreviewCardContentStaticAttributes
{
    fn from(attrs: ui_sdk::preview_card::attrs::PreviewCardContentStaticAttributes) -> Self {
        Self {
            id: attrs.id,
            tabindex: attrs.tabindex,
            data_state: attrs.data_state,
            data_monoxus_preview_card_content: "",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewCardArrowAttributes {
    pub id: String,
    pub data_state: DataState,
    pub data_side: &'static str,
    pub data_align: &'static str,
    pub uncentered: bool,
    pub data_monoxus_preview_card_arrow: &'static str,
}

impl PreviewCardArrowAttributes {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_state(&self) -> &DataState {
        &self.data_state
    }

    pub const fn data_open(&self) -> bool {
        matches!(self.data_state, DataState::Open)
    }

    pub const fn data_closed(&self) -> bool {
        matches!(self.data_state, DataState::Closed)
    }

    pub const fn data_side(&self) -> &'static str {
        self.data_side
    }

    pub const fn data_align(&self) -> &'static str {
        self.data_align
    }

    pub const fn with_uncentered(mut self, uncentered: bool) -> Self {
        self.uncentered = uncentered;
        self
    }

    pub const fn data_uncentered(&self) -> bool {
        self.uncentered
    }

    pub const fn data_monoxus_preview_card_arrow(&self) -> &'static str {
        self.data_monoxus_preview_card_arrow
    }
}

impl From<ui_sdk::preview_card::attrs::PreviewCardArrowAttributes> for PreviewCardArrowAttributes {
    fn from(attrs: ui_sdk::preview_card::attrs::PreviewCardArrowAttributes) -> Self {
        Self {
            id: attrs.id,
            data_state: attrs.data_state,
            data_side: attrs.data_side,
            data_align: attrs.data_align,
            uncentered: attrs.uncentered,
            data_monoxus_preview_card_arrow: "",
        }
    }
}
