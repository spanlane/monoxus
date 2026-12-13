use dioxus::core::{DynamicNode, VNode, VNodeChild};
use dioxus::prelude::Element;

pub mod action;
pub mod arrow;
pub mod close;
pub mod content;
pub mod description;
pub mod portal;
pub mod positioner;
pub mod provider;
pub mod root;
pub mod title;
pub mod viewport;

pub use self::action::*;
pub use self::arrow::*;
pub use self::close::*;
pub use self::content::*;
pub use self::description::*;
pub use self::portal::*;
pub use self::positioner::*;
pub use self::provider::*;
pub use self::root::*;
pub use self::title::*;
pub use self::viewport::*;

pub(crate) fn element_has_content(children: &Element) -> bool {
    let Ok(vnode) = children else {
        return false;
    };
    vnode_has_content(vnode)
}

fn vnode_has_content(vnode: &VNode) -> bool {
    vnode.children().any(child_has_content)
}

fn child_has_content(child: VNodeChild<'_>) -> bool {
    match child {
        VNodeChild::Text(static_text) => !static_text.text().trim().is_empty(),
        VNodeChild::Element(_) => true,
        VNodeChild::Dynamic(anchor) => anchor.nodes().any(|slot| match &*slot {
            DynamicNode::Text(vtext) => !vtext.value.trim().is_empty(),
            DynamicNode::Fragment(nodes) => nodes.iter().any(vnode_has_content),
            DynamicNode::Component(_) => true,
        }),
    }
}
