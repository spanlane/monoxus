use ui_sdk::foundation::date_time::field_policy::TimeFieldPolicy;

use crate::{
    date_range_field::{
        RangeFieldContext, RangeFieldRuntime, RangeFieldRuntimeInit, try_use_range_field_context,
        use_range_field_context, use_range_field_label_registration,
        use_range_field_runtime_with_host,
    },
    host::HostHandle,
};

/// Reactive runtime for `TimeRangeField`.
pub type TimeRangeFieldRuntime = RangeFieldRuntime<TimeFieldPolicy>;

/// Dioxus context wrapping [`TimeRangeFieldRuntime`].
pub type TimeRangeFieldContext = RangeFieldContext<TimeFieldPolicy>;

/// Host-neutral initialization specification for `TimeRangeField`.
pub type TimeRangeFieldRuntimeInit = RangeFieldRuntimeInit<TimeFieldPolicy>;

/// Initializes a [`TimeRangeFieldRuntime`] via [`use_range_field_runtime_with_host`].
pub fn use_time_range_field_runtime_with_host(
    init: &TimeRangeFieldRuntimeInit,
    initial_placeholder: ui_sdk::foundation::date_time::TimeValue,
    host: HostHandle,
) -> TimeRangeFieldRuntime {
    use_range_field_runtime_with_host::<TimeFieldPolicy>(init, initial_placeholder, host)
}

/// Registers an internal label mount token and optional custom label ID on a [`TimeRangeFieldRuntime`].
pub fn use_time_range_field_label_registration(
    runtime: &mut TimeRangeFieldRuntime,
    custom_id: &Option<String>,
) {
    use_range_field_label_registration::<TimeFieldPolicy>(runtime, custom_id);
}

/// Consumes the nearest ancestor [`TimeRangeFieldRuntime`] context (panics if outside `TimeRangeFieldRoot`).
pub fn use_time_range_field_context() -> TimeRangeFieldRuntime {
    use_range_field_context::<TimeFieldPolicy>()
}

/// Attempts to consume the nearest ancestor [`TimeRangeFieldRuntime`] context.
pub fn try_use_time_range_field_context() -> Option<TimeRangeFieldRuntime> {
    try_use_range_field_context::<TimeFieldPolicy>()
}
