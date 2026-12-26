use std::{cell::Cell, rc::Rc};

use dioxus::prelude::*;
use oxidase::dom::observer::{ImageLoadOptions, ImageLoadStatus, watch_image_load};

use monoxus_dom_foundation::foundation::host::dom_host;

pub use monoxus_core::avatar::{
    AvatarContext, AvatarImageGeneration, try_use_avatar_context, use_avatar_context,
    use_avatar_fallback_delay_with_host,
};
pub use oxidase::WatcherGuard;

use super::types::AvatarImageLoadingStatus;

pub fn use_avatar_fallback_delay(status: AvatarImageLoadingStatus, delay_ms: Option<u64>) -> bool {
    let host = dom_host();
    use_avatar_fallback_delay_with_host(status, delay_ms, &host)
}

pub fn watch_avatar_image<F>(
    src: &str,
    options: ImageLoadOptions,
    generation: u64,
    alive: Rc<Cell<bool>>,
    owns_generation: impl Fn() -> bool + 'static,
    mut on_status: F,
) -> oxidase::error::Result<WatcherGuard>
where
    F: FnMut(u64, AvatarImageLoadingStatus) + 'static,
{
    watch_image_load(src, options, move |status: ImageLoadStatus| {
        if alive.get() && owns_generation() {
            on_status(
                generation,
                super::types::image_load_status_to_avatar(status),
            );
        }
    })
}

#[derive(Clone)]
pub(crate) struct AvatarImageProbe {
    generation: AvatarImageGeneration,
    watcher: Signal<Option<WatcherGuard>>,
}

impl AvatarImageProbe {
    pub fn new() -> Self {
        Self {
            generation: AvatarImageGeneration::new(),
            watcher: use_signal(|| None),
        }
    }

    pub fn begin_generation(&self) -> u64 {
        self.generation.begin_generation()
    }

    pub fn owns_generation(&self, generation: u64) -> impl Fn() -> bool + 'static {
        self.generation.owns_generation_fn(generation)
    }

    pub fn transition(
        &self,
        generation: u64,
        status: AvatarImageLoadingStatus,
    ) -> Option<AvatarImageLoadingStatus> {
        self.generation.transition(generation, status)
    }

    pub fn replace_watcher(&mut self, watcher: Option<WatcherGuard>) {
        if let Ok(mut slot) = self.watcher.try_write() {
            if let Some(previous) = slot.take() {
                previous.stop();
            }
            *slot = watcher;
        }
    }

    pub fn watcher_slot(&self) -> Signal<Option<WatcherGuard>> {
        self.watcher
    }

    pub fn alive(&self) -> Rc<Cell<bool>> {
        self.generation.alive()
    }
}
