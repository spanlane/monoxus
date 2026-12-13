pub mod components;
pub mod runtime;

pub use ui_sdk::tabs::{attrs, relationships, state, types};
pub use ui_sdk::tabs::{attrs::*, relationships::*, state::*, types::*};

pub use self::components::TabsRoot as Tabs;
pub use self::{components::*, runtime::*};

pub use self::{
    TabsContent as Content, TabsContentProps as ContentProps, TabsList as List,
    TabsListProps as ListProps, TabsRoot as Root, TabsRootProps as RootProps,
    TabsTrigger as Trigger, TabsTriggerProps as TriggerProps,
};
