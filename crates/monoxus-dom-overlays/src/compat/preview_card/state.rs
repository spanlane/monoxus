use ui_sdk::foundation::{
    overlay::{FloatingLayer, GeometryVars, PortalHost, Rect, Size},
    shared::{Direction, ScopeHandle},
    state::DataState,
};

pub use ui_sdk::preview_card::state::{
    PreviewCardGraceStatus, PreviewCardGraceTransit, PreviewCardInteractionState, PreviewCardLifecycle,
};

use super::{
    attrs::{
        PreviewCardArrowAttributes, PreviewCardBackdropAttributes, PreviewCardContentAttributes,
        PreviewCardContentStaticAttributes, PreviewCardPopupAttributes,
        PreviewCardPortalAttributes, PreviewCardPositionerAttributes, PreviewCardRootAttributes,
        PreviewCardTriggerAttributes, PreviewCardViewportAttributes,
    },
    relationships::PreviewCardRelationships,
    types::PreviewCardPart,
};

const MONOXUS_CSS_PREFIX: &str = "monoxus";

// [KEEP-MONOXUS-BRAND] Compat wrapper preserving `--monoxus-preview-card-*` + Base UI unprefixed
// CSS variable emission and `data_monoxus_preview_card_*` attribute projections.
#[derive(Clone, Debug, PartialEq)]
pub struct PreviewCard(ui_sdk::preview_card::state::PreviewCard);

impl From<ui_sdk::preview_card::state::PreviewCard> for PreviewCard {
    fn from(inner: ui_sdk::preview_card::state::PreviewCard) -> Self {
        Self(inner)
    }
}

impl PreviewCard {
    pub fn new(scope: ScopeHandle, open: bool) -> Self {
        Self(ui_sdk::preview_card::state::PreviewCard::new(scope, open))
    }

    pub fn as_inner(&self) -> &ui_sdk::preview_card::state::PreviewCard {
        &self.0
    }

    pub fn into_inner(self) -> ui_sdk::preview_card::state::PreviewCard {
        self.0
    }

    pub const fn parts() -> &'static [PreviewCardPart] {
        ui_sdk::preview_card::state::PreviewCard::parts()
    }

    pub const fn is_open(&self) -> bool {
        self.0.is_open()
    }

    pub fn data_state(&self) -> DataState {
        self.0.data_state()
    }

    pub fn relationships(&self) -> &PreviewCardRelationships {
        self.0.relationships()
    }

    pub fn lifecycle(&self) -> &PreviewCardLifecycle {
        self.0.lifecycle()
    }

    pub fn lifecycle_mut(&mut self) -> &mut PreviewCardLifecycle {
        self.0.lifecycle_mut()
    }

    pub const fn open_delay_ms(&self) -> u64 {
        self.0.open_delay_ms()
    }

    pub const fn close_delay_ms(&self) -> u64 {
        self.0.close_delay_ms()
    }

    pub const fn is_disabled(&self) -> bool {
        self.0.is_disabled()
    }

    pub const fn ignore_non_keyboard_focus(&self) -> bool {
        self.0.ignore_non_keyboard_focus()
    }

    pub fn with_trigger_id(self, trigger_id: impl Into<String>) -> Self {
        Self(self.0.with_trigger_id(trigger_id))
    }

    pub fn set_trigger_id(&mut self, trigger_id: impl Into<String>) {
        self.0.set_trigger_id(trigger_id);
    }

    pub fn with_content_id(self, content_id: impl Into<String>) -> Self {
        Self(self.0.with_content_id(content_id))
    }

    pub fn set_content_id(&mut self, content_id: impl Into<String>) {
        self.0.set_content_id(content_id);
    }

    pub fn with_backdrop_id(self, backdrop_id: impl Into<String>) -> Self {
        Self(self.0.with_backdrop_id(backdrop_id))
    }

    pub fn with_positioner_id(self, positioner_id: impl Into<String>) -> Self {
        Self(self.0.with_positioner_id(positioner_id))
    }

    pub fn with_viewport_id(self, viewport_id: impl Into<String>) -> Self {
        Self(self.0.with_viewport_id(viewport_id))
    }

    pub fn with_arrow_id(self, arrow_id: impl Into<String>) -> Self {
        Self(self.0.with_arrow_id(arrow_id))
    }

    pub fn with_portal_host(self, portal_host: PortalHost) -> Self {
        Self(self.0.with_portal_host(portal_host))
    }

    pub fn set_portal_host(&mut self, portal_host: PortalHost) {
        self.0.set_portal_host(portal_host);
    }

    pub fn with_floating(self, floating: FloatingLayer) -> Self {
        Self(self.0.with_floating(floating))
    }

    pub fn set_floating(&mut self, floating: FloatingLayer) {
        self.0.set_floating(floating);
    }

    pub fn with_direction(self, direction: Direction) -> Self {
        Self(self.0.with_direction(direction))
    }

    pub fn with_open_delay_ms(self, open_delay_ms: u64) -> Self {
        Self(self.0.with_open_delay_ms(open_delay_ms))
    }

    pub fn with_close_delay_ms(self, close_delay_ms: u64) -> Self {
        Self(self.0.with_close_delay_ms(close_delay_ms))
    }

    pub fn with_disabled(self, disabled: bool) -> Self {
        Self(self.0.with_disabled(disabled))
    }

    pub fn with_ignore_non_keyboard_focus(self, ignore_non_keyboard_focus: bool) -> Self {
        Self(
            self.0
                .with_ignore_non_keyboard_focus(ignore_non_keyboard_focus),
        )
    }

    pub fn geometry_vars(&self, anchor: Rect, content: Size) -> GeometryVars {
        self.0
            .geometry_vars(anchor, content)
            .with_css_prefix(MONOXUS_CSS_PREFIX)
    }

    pub fn content_css_variables(geometry: &GeometryVars) -> Vec<(String, String)> {
        let branded = geometry.clone().with_css_prefix(MONOXUS_CSS_PREFIX);
        let mut vars: Vec<(String, String)> = branded.css_iter().collect();
        for (name, value) in geometry.unprefixed_css_iter() {
            if !vars.iter().any(|(existing, _)| existing == &name) {
                vars.push((name, value));
            }
        }
        vars
    }

    pub fn root(&self) -> PreviewCardRootAttributes {
        self.0.root()
    }

    pub fn trigger(
        &self,
        href: Option<String>,
        target: Option<String>,
        rel: Option<String>,
        trigger_disabled: bool,
    ) -> PreviewCardTriggerAttributes {
        self.0.trigger(href, target, rel, trigger_disabled).into()
    }

    pub fn portal(&self) -> PreviewCardPortalAttributes {
        self.0.portal()
    }

    pub fn backdrop(&self) -> PreviewCardBackdropAttributes {
        self.0.backdrop().into()
    }

    pub fn positioner(&self) -> PreviewCardPositionerAttributes {
        self.0.positioner().into()
    }

    pub fn popup(&self) -> PreviewCardPopupAttributes {
        self.0.popup().into()
    }

    pub fn viewport(&self) -> PreviewCardViewportAttributes {
        self.0.viewport().into()
    }

    pub fn content(&self) -> PreviewCardContentAttributes {
        self.0.content().into()
    }

    pub fn content_static(&self) -> PreviewCardContentStaticAttributes {
        self.0.content_static().into()
    }

    pub fn arrow(&self) -> PreviewCardArrowAttributes {
        self.0.arrow().into()
    }
}
