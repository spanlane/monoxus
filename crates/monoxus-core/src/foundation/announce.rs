//! Shared accessible polite live-region announcer and thread-local test recorder (`S2-LD-09`, `FM-A4`).
//!
//! Captures trimmed non-empty announcements into the active thread-local recorder (if installed)
//! before dispatching to [`crate::host::AnnounceHost::announce_polite`].

use std::cell::RefCell;
use std::rc::Rc;

use crate::host::HostHandle;

/// Element ID for the shared polite live-region announcer.
pub const LIVE_ANNOUNCER_ID: &str = "monoxus-live-announcer";

type RecorderBuf = Rc<RefCell<Vec<String>>>;

thread_local! {
    static ANNOUNCER_RECORDER: RefCell<Option<RecorderBuf>> = const { RefCell::new(None) };
}

/// RAII guard that captures calls to [`announce_polite_with_host`] on the current thread
/// and restores any previous recorder on drop.
pub struct AnnouncerRecorderGuard {
    buf: RecorderBuf,
    previous: Option<RecorderBuf>,
}

impl AnnouncerRecorderGuard {
    /// Returns a cloned snapshot of all recorded announcements.
    #[inline]
    pub fn messages(&self) -> Vec<String> {
        self.buf.borrow().clone()
    }

    /// Drains and returns all recorded announcements.
    #[inline]
    pub fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.buf.borrow_mut())
    }
}

impl Drop for AnnouncerRecorderGuard {
    fn drop(&mut self) {
        let prev = self.previous.take();
        let _ = ANNOUNCER_RECORDER.try_with(|slot| {
            *slot.borrow_mut() = prev;
        });
    }
}

/// Replaces the thread-local announcer recorder buffer, returning the previous
/// recorder (if any).
pub fn set_announcer_recorder(recorder: Option<RecorderBuf>) -> Option<RecorderBuf> {
    ANNOUNCER_RECORDER.with(|slot| std::mem::replace(&mut *slot.borrow_mut(), recorder))
}

/// Installs a thread-local announcer recorder and returns an RAII guard that
/// restores the previous recorder on drop.
pub fn capture_announcements() -> AnnouncerRecorderGuard {
    let buf = Rc::new(RefCell::new(Vec::new()));
    let previous = set_announcer_recorder(Some(Rc::clone(&buf)));
    AnnouncerRecorderGuard { buf, previous }
}

/// Announces `text` via `host`'s [`crate::host::AnnounceHost`] after recording trimmed
/// non-empty messages in any active thread-local recorder.
///
/// Empty or whitespace-only messages are ignored.
pub fn announce_polite_with_host(host: HostHandle, text: &str) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }

    ANNOUNCER_RECORDER.with(|slot| {
        if let Some(buf) = slot.borrow().as_ref() {
            buf.borrow_mut().push(trimmed.to_owned());
        }
    });

    host.announce().announce_polite(trimmed);
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use crate::host::{AnnounceHost, HostHandle, NOOP_HOST, next_host_lane_id};

    use super::{LIVE_ANNOUNCER_ID, announce_polite_with_host, capture_announcements};

    #[test]
    fn announce_polite_with_host_records_before_host_dispatch_and_nests_guards() {
        thread_local! {
            static HOST_RECEIVED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        }

        struct RecordingAnnounceHost;
        impl AnnounceHost for RecordingAnnounceHost {
            fn announce_polite(&self, text: &str) {
                HOST_RECEIVED.with(|buf| buf.borrow_mut().push(text.to_owned()));
            }
        }
        static HOST_IMPL: RecordingAnnounceHost = RecordingAnnounceHost;
        let host = HostHandle::new(
            next_host_lane_id(),
            NOOP_HOST.focus(),
            NOOP_HOST.clock(),
            &HOST_IMPL,
        );

        assert_eq!(LIVE_ANNOUNCER_ID, "monoxus-live-announcer");
        HOST_RECEIVED.with(|buf| buf.borrow_mut().clear());

        let outer = capture_announcements();
        announce_polite_with_host(host, "");
        announce_polite_with_host(host, "   \n\t  ");
        announce_polite_with_host(host, "Loading");
        announce_polite_with_host(host, "  Saved changes  ");

        assert_eq!(outer.messages(), vec!["Loading", "Saved changes"]);
        assert_eq!(outer.take(), vec!["Loading", "Saved changes"]);
        assert!(outer.messages().is_empty());

        {
            let inner = capture_announcements();
            announce_polite_with_host(host, "inner-1");
            assert_eq!(inner.messages(), vec!["inner-1"]);
        }

        announce_polite_with_host(host, "outer-2");
        assert_eq!(outer.messages(), vec!["outer-2"]);

        HOST_RECEIVED.with(|buf| {
            assert_eq!(
                *buf.borrow(),
                vec!["Loading", "Saved changes", "inner-1", "outer-2"]
            );
        });
    }
}
