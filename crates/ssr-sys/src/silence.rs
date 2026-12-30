//! Which of our endpoints no sound comes through (ADR 0051).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

/// Whether Windows says that spatial sound is off where it could be on. `None`
/// is a question that failed, and neither that nor "not supported" is an
/// answer: over Remote Desktop every output is said not to support it.
pub(crate) fn spatial_sound_is_off(supported: Option<bool>, active: Option<&str>) -> bool {
    supported == Some(true)
        && active.is_some_and(|active| {
            matches!(
                active.trim_matches(['{', '}']),
                "" | "00000000-0000-0000-0000-000000000000"
            )
        })
}

/// Asks on a thread of its own. Windows may ask another company's program
/// before it answers, and the caller's thread also watches over the engine.
#[derive(Clone)]
pub(crate) struct Watch {
    read: Arc<dyn Fn() -> Vec<u16> + Send + Sync>,
    state: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    latest: Vec<u16>,
    reading: bool,
    /// Counts the restored formats: what was asked before one is out of date.
    restored: u64,
}

impl std::fmt::Debug for Watch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Watch").finish_non_exhaustive()
    }
}

impl Watch {
    pub(crate) fn new(read: impl Fn() -> Vec<u16> + Send + Sync + 'static) -> Self {
        Self {
            read: Arc::new(read),
            state: Arc::default(),
        }
    }

    /// What the last finished reading found. Begins another unless one is
    /// still under way.
    pub(crate) fn latest(&self) -> Vec<u16> {
        let mut state = self.lock();
        if !state.reading {
            let (watch, asked) = (self.clone(), state.restored);
            state.reading = thread::Builder::new()
                .name("ssr-formats".into())
                .spawn(move || {
                    let found = (watch.read)();
                    let mut state = watch.lock();
                    state.reading = false;
                    if state.restored == asked {
                        state.latest = found;
                    }
                })
                .is_ok();
        }
        state.latest.clone()
    }

    pub(crate) fn restored(&self, endpoint: u16) {
        let mut state = self.lock();
        state.restored += 1;
        state.latest.retain(|&it| it != endpoint);
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    #[test]
    fn only_a_clear_answer_calls_spatial_sound_off() {
        const NONE: &str = "{00000000-0000-0000-0000-000000000000}";
        const HOME_THEATER: &str = "{a289735d-fa3e-4e35-9d7d-b6f896acb2e7}";
        for none in ["", NONE, NONE.trim_matches(['{', '}'])] {
            assert!(spatial_sound_is_off(Some(true), Some(none)));
            assert!(!spatial_sound_is_off(Some(false), Some(none)));
            assert!(!spatial_sound_is_off(None, Some(none)));
        }
        for supported in [Some(true), Some(false), None] {
            assert!(!spatial_sound_is_off(supported, Some(HOME_THEATER)));
            assert!(!spatial_sound_is_off(supported, None));
        }
    }

    /// A reading that ends when the test says what it finds.
    fn watch() -> (Watch, mpsc::Sender<Vec<u16>>, mpsc::Receiver<()>) {
        let (find, found) = mpsc::channel();
        let (began, begins) = mpsc::channel();
        let found = Mutex::new(found);
        let read = move || {
            began.send(()).unwrap();
            found.lock().unwrap().recv().unwrap()
        };
        (Watch::new(read), find, begins)
    }

    fn settle(watch: &Watch) {
        let limit = Instant::now() + Duration::from_secs(10);
        while watch.lock().reading {
            assert!(Instant::now() < limit, "the reading did not end");
            thread::yield_now();
        }
    }

    #[test]
    fn a_slow_answer_holds_nobody_and_is_asked_for_once() {
        let (watch, find, begins) = watch();
        for _ in 0..3 {
            assert!(watch.latest().is_empty());
        }
        begins.recv().unwrap();
        assert!(begins.try_recv().is_err(), "one question at a time");
        find.send(vec![0, 2]).unwrap();
        settle(&watch);
        assert_eq!(watch.latest(), [0, 2]);
        begins.recv().unwrap();
        find.send(Vec::new()).unwrap();
    }

    #[test]
    fn an_answer_from_before_the_format_was_restored_is_dropped() {
        let (watch, find, begins) = watch();
        watch.latest();
        begins.recv().unwrap();
        find.send(vec![0, 1]).unwrap();
        settle(&watch);
        assert_eq!(watch.latest(), [0, 1]);
        begins.recv().unwrap();
        watch.restored(0);
        find.send(vec![0, 1]).unwrap();
        settle(&watch);
        assert_eq!(watch.latest(), [1]);
        begins.recv().unwrap();
        find.send(vec![1]).unwrap();
    }
}
