use dioxus::prelude::EventHandler;

pub use monoxus_core::foundation::state::{
    ChangeOutcome, ControllableConfig, ControllableSignal, ControllableStateHandle,
    ControllableStateProps, ControllableStateReducerHandle, ControllableStateReducerProps,
    ControlledBinding, sync_f64_signal, sync_signal, sync_signal_by,
    use_controllable_signal_config_with_host, use_controllable_state,
    use_controllable_state_reducer, use_effect_with_cleanup,
};
pub use ui_sdk::foundation::state::*;

/// Full-featured hook returning a `Copy` [`ControllableSignal<T>`] backed by
/// [`ui_sdk::kernel::TransitionGate<T>`] and routed through the DOM lane host.
pub fn use_controllable_signal_config<T, S, E>(
    config: ControllableConfig<T, S, E>,
) -> ControllableSignal<T>
where
    T: Clone + 'static,
    S: Fn(T) -> T,
    E: Fn(&T, &T) -> bool,
{
    use_controllable_signal_config_with_host(config, crate::foundation::host::dom_host())
}

/// Zero-overhead hook returning a `Copy` [`ControllableSignal<T>`] without `Rc<dyn Fn>` boxing.
pub fn use_controllable_signal<T>(
    controlled: Option<T>,
    default_value: T,
    on_change: Option<EventHandler<T>>,
) -> ControllableSignal<T>
where
    T: Clone + PartialEq + 'static,
{
    use_controllable_signal_by(controlled, default_value, on_change, |v| v, PartialEq::eq)
}

/// Like [`use_controllable_signal`], applying `sanitize` to the initial default and every
/// incoming controlled prop update.
pub fn use_controllable_signal_with<T>(
    controlled: Option<T>,
    default_value: T,
    on_change: Option<EventHandler<T>>,
    sanitize: impl Fn(T) -> T,
) -> ControllableSignal<T>
where
    T: Clone + PartialEq + 'static,
{
    use_controllable_signal_by(
        controlled,
        default_value,
        on_change,
        sanitize,
        PartialEq::eq,
    )
}

/// Like [`use_controllable_signal_with`], using a custom equality comparator `eq` during
/// render-time synchronization (e.g. `f64::to_bits` for floating-point controls).
pub fn use_controllable_signal_by<T>(
    controlled: Option<T>,
    default_value: T,
    on_change: Option<EventHandler<T>>,
    sanitize: impl Fn(T) -> T,
    eq: impl Fn(&T, &T) -> bool,
) -> ControllableSignal<T>
where
    T: Clone + 'static,
{
    use_controllable_signal_config(ControllableConfig {
        controlled,
        default_value,
        has_explicit_default: false,
        on_change,
        on_change_details: None,
        sanitize,
        eq,
        component: "ControllableSignal",
        prop: "value",
    })
}
