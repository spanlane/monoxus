use std::{borrow::Cow, cell::Cell, rc::Rc};

use dioxus::prelude::*;

pub use ui_sdk::foundation::shared::*;

use super::{config::MonoxusConfigContext, state::sync_signal};

pub const MOUNT_ANIMATION_GUARD_STYLE: &str =
    "animation-name: none; animation-duration: 0s; transition-duration: 0s;";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectionContext(pub Signal<Direction>);

#[component]
pub fn DirectionProvider(dir: Direction, children: Element) -> Element {
    let parent_config = use_hook(|| try_consume_context::<MonoxusConfigContext>());
    let inherited_portal = parent_config.and_then(|ctx| (ctx.default_portal_to)());
    let inherited_locale = parent_config.and_then(|ctx| (ctx.default_locale)());

    let mut signal = use_signal(|| dir);
    sync_signal(&mut signal, dir);

    let mut cfg_dir = use_signal(|| Some(dir));
    sync_signal(&mut cfg_dir, Some(dir));

    let mut cfg_portal = use_signal(|| inherited_portal.clone());
    sync_signal(&mut cfg_portal, inherited_portal);

    let mut cfg_locale = use_signal(|| inherited_locale.clone());
    sync_signal(&mut cfg_locale, inherited_locale);

    use_context_provider(|| DirectionContext(signal));
    use_context_provider(|| MonoxusConfigContext {
        dir: cfg_dir,
        default_portal_to: cfg_portal,
        default_locale: cfg_locale,
    });
    children
}

/// Returns the active [`Direction`] from `MonoxusConfigContext` or `DirectionContext` only when
/// an explicit direction provider is mounted in the component tree.
///
/// Returns `None` when no provider sets a direction so portals and overlay surfaces preserve
/// host-level `dir` inheritance instead of forcing `dir="ltr"`.
pub fn use_active_direction_context() -> Option<Direction> {
    let config_ctx = try_consume_context::<MonoxusConfigContext>();
    let inherited = try_consume_context::<DirectionContext>();
    if let Some(dir) = config_ctx.and_then(|ctx| (ctx.dir)()) {
        return Some(dir);
    }
    if let Some(ctx) = inherited {
        return Some((ctx.0)());
    }
    None
}

pub fn use_direction_context(override_direction: Option<Direction>) -> Direction {
    if let Some(dir) = override_direction {
        return dir;
    }
    use_active_direction_context().unwrap_or(Direction::Ltr)
}

#[derive(Clone)]
struct StableIdCounter(Rc<Cell<u64>>);

impl StableIdCounter {
    fn next_id(&self) -> String {
        let next = self.0.get();
        self.0.set(next + 1);
        format!("monoxus-{next}")
    }
}

/// Generates a deterministic per-`VirtualDom` stable ID (`monoxus-0`, `monoxus-1`, ...)
/// unless `custom_id` is supplied.
pub fn use_stable_id(custom_id: Option<Cow<'static, str>>) -> Cow<'static, str> {
    let counter = use_root_context(|| StableIdCounter(Rc::new(Cell::new(0))));
    let generated = use_hook(|| counter.next_id());

    custom_id.unwrap_or_else(|| Cow::Owned(generated.clone()))
}

#[cfg(test)]
mod tests {
    use std::{borrow::Cow, cell::RefCell, rc::Rc};

    use dioxus::prelude::*;

    use super::{
        Direction, DirectionProvider, use_active_direction_context, use_direction_context,
        use_stable_id,
    };

    #[test]
    fn direction_provider_and_stable_id_work_deterministically() {
        let observed: Rc<RefCell<Option<(Option<Direction>, Direction, Direction, String)>>> =
            Rc::new(RefCell::new(None));

        #[component]
        fn Probe(
            out: Rc<RefCell<Option<(Option<Direction>, Direction, Direction, String)>>>,
        ) -> Element {
            let active = use_active_direction_context();
            let inherited = use_direction_context(None);
            let overridden = use_direction_context(Some(Direction::Ltr));
            let stable = use_stable_id(None);
            let custom = use_stable_id(Some(Cow::Borrowed("custom-id")));
            assert_eq!(custom.as_ref(), "custom-id");
            *out.borrow_mut() = Some((active, inherited, overridden, stable.into_owned()));
            rsx! {}
        }

        let out_clone = Rc::clone(&observed);
        let mut dom = VirtualDom::new_with_props(
            move |()| {
                let out_inner = Rc::clone(&out_clone);
                rsx! {
                    DirectionProvider {
                        dir: Direction::Rtl,
                        Probe { out: out_inner }
                    }
                }
            },
            (),
        );
        dom.rebuild_in_place();

        let (active, inherited, overridden, stable) =
            observed.borrow().clone().expect("probe snapshot");
        assert_eq!(active, Some(Direction::Rtl));
        assert_eq!(inherited, Direction::Rtl);
        assert_eq!(overridden, Direction::Ltr);
        assert_eq!(stable, "monoxus-0");
    }
}
