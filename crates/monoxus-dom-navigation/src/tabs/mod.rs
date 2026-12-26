pub mod components;
pub mod runtime;

pub use ui_sdk::tabs::{attrs, relationships, state, types};
pub use ui_sdk::tabs::{attrs::*, relationships::*, state::*, types::*};

pub use self::components::TabsRoot as Tabs;
pub use self::{components::*, runtime::*};

pub use self::{
    TabsIndicator as Indicator, TabsIndicatorProps as IndicatorProps, TabsList as List,
    TabsListProps as ListProps, TabsPanel as Panel, TabsPanelProps as PanelProps, TabsRoot as Root,
    TabsRootProps as RootProps, TabsTab as Tab, TabsTabProps as TabProps,
};
