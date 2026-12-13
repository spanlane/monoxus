use dioxus::prelude::*;

use monoxus_dom_foundation::foundation::compose::{collect_user_attrs, merge_props};
use crate::toast::components::{element_has_content, root::ToastRootContext};
use crate::toast::runtime::try_toast_store_signal;
use crate::toast::types::{ToastType, toast_dom_id};

#[derive(Props, Clone, PartialEq)]
pub struct ToastDescriptionProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Semantic `<p>` container for toast description details.
///
/// Consumes [`ToastRootContext`] to fall back to `toast.description` when `children` is empty,
/// suppresses DOM rendering and clears `aria-describedby` when no renderable content exists,
/// and publishes `data-type`.
#[component]
pub fn ToastDescription(props: ToastDescriptionProps) -> Element {
    let root_ctx = try_use_context::<ToastRootContext>();
    let has_explicit_children = element_has_content(&props.children);

    let (store_desc, toast_type, default_id) = if let Some(ctx) = root_ctx {
        let tid = ctx.toaster_id.read().clone();
        let toast_id = *ctx.toast_id.read();
        let toast_type = *ctx.toast_type.read();
        let fallback_desc = try_toast_store_signal(tid.as_deref())
            .and_then(|sig| {
                sig.read()
                    .toasts
                    .iter()
                    .find(|t| t.id == toast_id)
                    .and_then(|t| t.description.clone())
            })
            .filter(|d| !d.is_empty());
        let dom_id = toast_dom_id(tid.as_deref(), toast_id);
        (
            fallback_desc,
            toast_type,
            Some(format!("{dom_id}-description")),
        )
    } else {
        (None, ToastType::Default, None)
    };

    let has_renderable_content = has_explicit_children || store_desc.is_some();
    let resolved_id = if has_renderable_content {
        props.id.clone().or(default_id)
    } else {
        None
    };

    if let Some(mut ctx) = root_ctx
        && *ctx.description_id.peek() != resolved_id
    {
        ctx.description_id.set(resolved_id.clone());
    }

    use_drop(move || {
        if let Some(mut ctx) = root_ctx {
            let _ = ctx.description_id.try_write().map(|mut slot| *slot = None);
        }
    });

    if !has_renderable_content {
        return rsx! {};
    }

    let mut base = Vec::with_capacity(3);
    if let Some(id) = resolved_id {
        base.push(Attribute::new("id", id, None, false));
    }
    base.push(Attribute::new("data-description", "", None, false));
    base.push(Attribute::new("data-type", toast_type.as_str(), None, false));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        p {
            ..merged,
            if has_explicit_children {
                {props.children}
            } else if let Some(ref desc) = store_desc {
                "{desc}"
            }
        }
    }
}
