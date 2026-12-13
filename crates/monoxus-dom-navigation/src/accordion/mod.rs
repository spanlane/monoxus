pub mod components;
pub mod runtime;

pub use crate::compat::accordion::{attrs, relationships, state, types};
pub use crate::compat::accordion::{attrs::*, relationships::*, state::*, types::*};

pub use self::components::AccordionRoot as Accordion;
pub use self::{components::*, runtime::*};

pub use self::{
    AccordionContent as Content, AccordionContentProps as ContentProps, AccordionHeader as Header,
    AccordionHeaderProps as HeaderProps, AccordionItem as Item, AccordionItemProps as ItemProps,
    AccordionRoot as Root, AccordionRootProps as RootProps, AccordionTrigger as Trigger,
    AccordionTriggerProps as TriggerProps,
};
