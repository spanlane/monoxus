//! Dev-only diagnostic reporting, capture guards, and lane-partitioned
//! controlled-refusal tracking (`S2-LD-05`, `FM-A2`), backed by `monoxus-core`.

pub use monoxus_core::foundation::diagnostics::{
    DEFAULT_CONTROLLED_REFUSAL_GRACE, DevDiagnostic, DiagnosticCaptureGuard, DiagnosticKind,
    cancel_pending_controlled_check, cancel_pending_controlled_check_for_lane, capture_diagnostics,
    controlled_refusal_grace, emit_diagnostic, flush_pending_controlled_checks,
    flush_pending_controlled_checks_for_lane, is_strict_mode, next_diagnostic_instance_id,
    register_pending_controlled_check_with_host, set_strict_mode, warn_detached_handle_action,
    warn_handle_overlap, warn_invalid_prop, with_controlled_refusal_grace,
};

#[cfg(debug_assertions)]
#[allow(dead_code)]
pub(crate) fn register_pending_controlled_check(key: u64, epoch: u64, check: Box<dyn FnOnce()>) {
    register_pending_controlled_check_with_host(
        crate::foundation::host::dom_host(),
        key,
        epoch,
        check,
    );
}
