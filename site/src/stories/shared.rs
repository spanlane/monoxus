use monoxus::foundation::overlay::{DismissBehavior, PlacementAlign, PlacementSide};
use storybooxus::storycore::StoryChoice;

/// Uniform sidebar category shared by every Storybooxus component story.
pub const STORY_CATEGORY: &str = "Components";

/// Shared floating-side control choice mapped to component-owned `<Component>::Side`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum SideChoice {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

impl SideChoice {
    pub const fn to_placement_side(self) -> PlacementSide {
        match self {
            Self::Bottom => PlacementSide::Bottom,
            Self::Top => PlacementSide::Top,
            Self::Left => PlacementSide::Left,
            Self::Right => PlacementSide::Right,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

/// Shared floating-alignment control choice mapped to component-owned `<Component>::Align`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum AlignChoice {
    #[default]
    Start,
    Center,
    End,
}

impl AlignChoice {
    pub const fn to_placement_align(self) -> PlacementAlign {
        match self {
            Self::Start => PlacementAlign::Start,
            Self::Center => PlacementAlign::Center,
            Self::End => PlacementAlign::End,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}

/// Shared 4-way overlay dismissal policy choice mapped to component-owned `<Component>::DismissBehavior`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum DismissBehaviorChoice {
    #[default]
    Close,
    DeferOtherwiseClose,
    DeferOtherwiseIgnore,
    Ignore,
}

impl DismissBehaviorChoice {
    pub const fn to_dismiss_behavior(self) -> DismissBehavior {
        match self {
            Self::Close => DismissBehavior::Close,
            Self::DeferOtherwiseClose => DismissBehavior::DeferOtherwiseClose,
            Self::DeferOtherwiseIgnore => DismissBehavior::DeferOtherwiseIgnore,
            Self::Ignore => DismissBehavior::Ignore,
        }
    }

    pub fn rsx_expr(self, prefix: &str) -> String {
        format!("{prefix}::{}", self.rsx_variant())
    }
}
