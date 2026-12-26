use ui_sdk::foundation::date_time::field_policy::TimeFieldPolicy;

use crate::{
    date_field::{
        SegmentFieldContext, SegmentFieldRuntime, SegmentFieldRuntimeInit,
        try_use_segment_field_context, use_segment_field_context,
        use_segment_field_label_registration, use_segment_field_runtime_with_host,
    },
    host::HostHandle,
};

/// Reactive runtime for `TimeField`.
pub type TimeFieldRuntime = SegmentFieldRuntime<TimeFieldPolicy>;

/// Dioxus context wrapping [`TimeFieldRuntime`].
pub type TimeFieldContext = SegmentFieldContext<TimeFieldPolicy>;

/// Host-neutral initialization specification for `TimeField`.
pub type TimeFieldRuntimeInit = SegmentFieldRuntimeInit<TimeFieldPolicy>;

/// Initializes a [`TimeFieldRuntime`] via [`use_segment_field_runtime_with_host`].
pub fn use_time_field_runtime_with_host(
    init: &TimeFieldRuntimeInit,
    initial_placeholder: ui_sdk::foundation::date_time::TimeValue,
    host: HostHandle,
) -> TimeFieldRuntime {
    use_segment_field_runtime_with_host::<TimeFieldPolicy>(init, initial_placeholder, host)
}

/// Registers an internal label mount token and optional custom label ID on a [`TimeFieldRuntime`].
pub fn use_time_field_label_registration(
    runtime: &mut TimeFieldRuntime,
    custom_id: &Option<String>,
) {
    use_segment_field_label_registration::<TimeFieldPolicy>(runtime, custom_id);
}

/// Consumes the nearest ancestor [`TimeFieldRuntime`] context (panics if outside `TimeFieldRoot`).
pub fn use_time_field_context() -> TimeFieldRuntime {
    use_segment_field_context::<TimeFieldPolicy>()
}

/// Attempts to consume the nearest ancestor [`TimeFieldRuntime`] context.
pub fn try_use_time_field_context() -> Option<TimeFieldRuntime> {
    try_use_segment_field_context::<TimeFieldPolicy>()
}
