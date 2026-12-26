#![allow(dead_code)]

#[cfg(feature = "native")]
pub(super) fn send_backspace_and_pump<D: blitz_dom::Document>(
    harness: &mut blitz_test_harness::Harness<D>,
) {
    use crate::common::native_fixture::*;
    use keyboard_types::{Code, Key, NamedKey};

    #[cfg(target_os = "macos")]
    {
        use blitz_traits::SmolStr;
        use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent};
        use keyboard_types::{Location, Modifiers};

        harness.dispatch(UiEvent::untimed(
            blitz_traits::events::UiEventData::AppleStandardKeybinding(SmolStr::new(
                "deleteBackward:",
            )),
        ));
        let up_event = BlitzKeyEvent {
            key: Key::Named(NamedKey::Backspace),
            code: Code::Backspace,
            modifiers: Modifiers::default(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state: KeyState::Released,
            text: None,
        };
        harness.dispatch(UiEvent::untimed(blitz_traits::events::UiEventData::KeyUp(up_event)));
        drain_polls_and_resolve(harness);
        oxidase::frame::tick(std::time::Duration::from_millis(16));
        drain_polls_and_resolve(harness);
        harness.tick(0.01);
    }
    #[cfg(not(target_os = "macos"))]
    {
        send_key_and_pump(harness, Key::Named(NamedKey::Backspace), Code::Backspace);
    }
}
