use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::cell::Cell;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::prelude::*;
use oxidase::WatcherGuard;
use ui_sdk::resizable::{ResizableDirection, ResizableOrientation};
#[cfg(target_arch = "wasm32")]
use ui_sdk::resizable::save_layout_into;

use monoxus_core::host::HostGuard;
use monoxus_dom_foundation::foundation::{
    browser::{
        DocumentPointerStreamGuard, get_element_client_rect,
        pointer::try_release_pointer_capture, restore_body_user_select,
        set_body_user_select_none, start_document_pointer_stream,
        start_document_pointer_up_observer,
    },
    shared::ScopeHandle,
};

pub use monoxus_core::resizable::{
    DEFAULT_RESIZABLE_CONTAINER_SIZE_PX, DEFAULT_RESIZABLE_REM_SIZE_PX, MemoryResizableStorage,
    NoopResizableStorage, OptionalResizableSize, RegisteredHandle, RegisteredPanel,
    ResizableGroupContext, ResizableHostAdapter, ResizableStorage, ResizableStorageHandle,
    try_use_resizable_group_context, use_resizable_group_context,
    use_resizable_group_runtime_with_host,
};

type PendingDomCapture = (Option<oxidase::Element>, Option<i32>);

thread_local! {
    static PENDING_DOM_CAPTURE: RefCell<Option<PendingDomCapture>> = const { RefCell::new(None) };
}

struct DomResizableDragGuard {
    pointer_move: Option<DocumentPointerStreamGuard>,
    pointer_up: Option<WatcherGuard>,
    escape_key: Option<WatcherGuard>,
    captured_handle_el: Option<oxidase::Element>,
    captured_handle_id: String,
    captured_pointer_id: Option<i32>,
    body_user_select_locked: bool,
    #[cfg(target_arch = "wasm32")]
    cancel_active: Rc<Cell<bool>>,
}

impl Drop for DomResizableDragGuard {
    fn drop(&mut self) {
        if let Some(mut move_guard) = self.pointer_move.take() {
            move_guard.stop();
        }
        if let Some(up_guard) = self.pointer_up.take() {
            up_guard.stop();
        }
        if let Some(esc_guard) = self.escape_key.take() {
            esc_guard.stop();
        }
        if let Some(pid) = self.captured_pointer_id.take() {
            let el = self.captured_handle_el.take().or_else(|| {
                oxidase::dom::Document::current()
                    .and_then(|doc| doc.element_by_id(&self.captured_handle_id))
            });
            try_release_pointer_capture(None, el.as_ref(), Some(pid));
        } else {
            self.captured_handle_el = None;
        }
        if self.body_user_select_locked {
            self.body_user_select_locked = false;
            restore_body_user_select();
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.cancel_active.set(false);
        }
    }
}

struct DomResizableHost;

impl ResizableHostAdapter for DomResizableHost {
    fn measure_container_size_px(
        &self,
        group_id: &str,
        orientation: ResizableOrientation,
    ) -> Option<f64> {
        measure_element_axis_px(group_id, orientation)
    }

    fn measure_panel_size_px(
        &self,
        panel_id: &str,
        orientation: ResizableOrientation,
    ) -> Option<f64> {
        measure_element_axis_px(panel_id, orientation)
    }

    fn save_default_storage(&self, key: &str, panel_ids: &[String], layout: &[f64]) {
        #[cfg(target_arch = "wasm32")]
        {
            persist_layout_wasm_local_storage(key.to_owned(), panel_ids.to_vec(), layout.to_vec());
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (key, panel_ids, layout);
    }

    fn start_drag_capture(
        &self,
        ctx: ResizableGroupContext,
        handle_id: &str,
        _pointer_id: Option<i32>,
        is_touch: bool,
    ) -> Option<HostGuard> {
        let (captured_handle_el, captured_pointer_id) = PENDING_DOM_CAPTURE
            .with(|slot| slot.borrow_mut().take())
            .unwrap_or((None, None));

        let body_user_select_locked = if !is_touch {
            set_body_user_select_none();
            true
        } else {
            false
        };

        let pointer_move = Some(start_document_pointer_stream(move |pt| {
            ctx.update_drag(pt.x, pt.y, None);
        }));
        let pointer_up = Some(start_document_pointer_up_observer(move || {
            ctx.end_drag(None);
        }));
        let escape_key = start_document_escape_observer(ctx);

        #[cfg(target_arch = "wasm32")]
        let cancel_active = {
            let active = Rc::new(Cell::new(true));
            arm_wasm_document_pointercancel(ctx, Rc::clone(&active));
            active
        };

        Some(HostGuard::new(DomResizableDragGuard {
            pointer_move,
            pointer_up,
            escape_key,
            captured_handle_el,
            captured_handle_id: handle_id.to_owned(),
            captured_pointer_id,
            body_user_select_locked,
            #[cfg(target_arch = "wasm32")]
            cancel_active,
        }))
    }
}

static DOM_RESIZABLE_HOST: DomResizableHost = DomResizableHost;

fn measure_element_axis_px(id: &str, orientation: ResizableOrientation) -> Option<f64> {
    let rect = get_element_client_rect(id)?;
    let axis = match orientation {
        ResizableOrientation::Horizontal => rect.width,
        ResizableOrientation::Vertical => rect.height,
    };
    (axis.is_finite() && axis > 0.0).then_some(axis)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_resizable_group_runtime(
    scope: ScopeHandle,
    group_id: String,
    orientation: ResizableOrientation,
    direction: ResizableDirection,
    disabled: bool,
    step: f64,
    large_step: f64,
    layout: Option<Vec<f64>>,
    default_layout: Option<Vec<f64>>,
    auto_save_id: Option<String>,
    storage: Option<ResizableStorageHandle>,
    on_layout_change: Option<EventHandler<Vec<f64>>>,
    on_layout_commit: Option<EventHandler<Vec<f64>>>,
) -> ResizableGroupContext {
    use_resizable_group_runtime_with_host(
        scope,
        group_id,
        orientation,
        direction,
        disabled,
        step,
        large_step,
        layout,
        default_layout,
        auto_save_id,
        storage,
        on_layout_change,
        on_layout_commit,
        &DOM_RESIZABLE_HOST,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn start_dom_drag_with_capture(
    ctx: ResizableGroupContext,
    handle_id: &str,
    client_x: f64,
    client_y: f64,
    pointer_id: Option<i32>,
    is_touch: bool,
    captured_handle_el: Option<oxidase::Element>,
    captured_pointer_id: Option<i32>,
) -> bool {
    PENDING_DOM_CAPTURE.with(|slot| {
        *slot.borrow_mut() = Some((captured_handle_el, captured_pointer_id));
    });
    let started = ctx.start_drag_with_touch(handle_id, client_x, client_y, pointer_id, is_touch);
    PENDING_DOM_CAPTURE.with(|slot| {
        let _ = slot.borrow_mut().take();
    });
    started
}

fn start_document_escape_observer(ctx: ResizableGroupContext) -> Option<WatcherGuard> {
    let live_scope = monoxus_dom_foundation::foundation::browser::LiveScopeHandle::capture_current();
    oxidase::dom::observer::observe_capture_events_with_mask(
        oxidase::dom::observer::CaptureEventMask::KEY_DOWN,
        move |event| {
            if let oxidase::dom::observer::CaptureEventKind::KeyDown { key, is_composing } =
                event.kind
                && !is_composing
                && (key == "Escape" || key == "Esc")
            {
                if let Some(scope) = &live_scope {
                    scope.run(|| ctx.cancel_drag());
                } else {
                    ctx.cancel_drag();
                }
            }
        },
    )
    .ok()
}

#[cfg(target_arch = "wasm32")]
fn persist_layout_wasm_local_storage(key: String, panel_ids: Vec<String>, layout: Vec<f64>) {
    spawn(async move {
        let Ok(quoted_key) = oxidase::serde_json::to_string(&key) else {
            return;
        };
        let read_script = format!(
            "try {{ dioxus.send(window.localStorage.getItem({quoted_key})); }} catch (_) {{ dioxus.send(null); }}"
        );
        let mut read_eval = dioxus::document::eval(&read_script);
        let existing_raw = read_eval.recv::<Option<String>>().await.ok().flatten();
        let next_raw = save_layout_into(existing_raw.as_deref(), &panel_ids, &layout);
        let Ok(quoted_val) = oxidase::serde_json::to_string(&next_raw) else {
            return;
        };
        let write_script = format!(
            "try {{ window.localStorage.setItem({quoted_key}, {quoted_val}); }} catch (_) {{}}"
        );
        let _ = dioxus::document::eval(&write_script);
    });
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn hydrate_layout_wasm_local_storage(ctx: ResizableGroupContext, key: String) {
    spawn(async move {
        let Ok(quoted_key) = oxidase::serde_json::to_string(&key) else {
            return;
        };
        let read_script = format!(
            "try {{ dioxus.send(window.localStorage.getItem({quoted_key})); }} catch (_) {{ dioxus.send(null); }}"
        );
        let mut read_eval = dioxus::document::eval(&read_script);
        let Some(raw) = read_eval.recv::<Option<String>>().await.ok().flatten() else {
            return;
        };
        ctx.apply_saved_raw_layout(&raw);
    });
}

#[cfg(target_arch = "wasm32")]
fn arm_wasm_document_pointercancel(ctx: ResizableGroupContext, active: Rc<Cell<bool>>) {
    spawn(async move {
        let script = r#"
            new Promise((resolve) => {
                const onCancel = () => {
                    window.removeEventListener("pointercancel", onCancel, true);
                    dioxus.send(true);
                    resolve();
                };
                window.addEventListener("pointercancel", onCancel, { capture: true, once: true });
            });
        "#;
        let mut eval_handle = dioxus::document::eval(script);
        if eval_handle.recv::<bool>().await.ok() == Some(true) && active.get() {
            ctx.end_drag(None);
        }
    });
}
