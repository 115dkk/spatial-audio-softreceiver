//! A single shutdown owner, independent of the UI executor. Even a session
//! end during a tray quit waits for that quit, not a competing restore.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ssr_types::app::UserError;

use crate::log;

const QUIT_WAIT: Duration = Duration::from_secs(3);
const RESTORE_WAIT: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub(crate) struct Ending {
    tx: Sender<End>,
    finished: Arc<Completion>,
}

#[derive(Default)]
struct Completion {
    code: Mutex<Option<i32>>,
    ready: Condvar,
}

enum End {
    Quit(i32, Sender<End>),
    Stopped { died: bool },
    QuitFailed,
}

impl Ending {
    /// `quit` runs on its own thread: a stuck control thread cannot delay
    /// the watchdog. `restore` must likewise never run in the UI apartment.
    pub(crate) fn start(
        quit: impl FnOnce() -> Result<(), UserError> + Send + 'static,
        restore: impl FnOnce(bool) + Send + 'static,
        notify: impl FnOnce(i32) + Send + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let finished = Arc::new(Completion::default());
        let done = finished.clone();
        thread::spawn(move || {
            let code = coordinate(rx, quit, restore, QUIT_WAIT, RESTORE_WAIT);
            // Wake the synchronous session-end path before posting to GPUI.
            *done.code.lock().unwrap_or_else(PoisonError::into_inner) = Some(code);
            done.ready.notify_all();
            notify(code);
        });
        Self { tx, finished }
    }

    pub(crate) fn request(&self, code: i32) {
        let _ = self.tx.send(End::Quit(code, self.tx.clone()));
    }

    pub(crate) fn stopped(&self, died: bool) {
        let _ = self.tx.send(End::Stopped { died });
    }

    /// GPUI gives returned futures just 200 ms. Do this *before* returning one.
    pub(crate) fn loop_ends(&self) -> i32 {
        self.request(0);
        // The coordinator bounds both waits. A second timer here would race
        // its final restore and let Windows end the process too early.
        let code = self
            .finished
            .code
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.finished
            .ready
            .wait_while(code, |code| code.is_none())
            .unwrap_or_else(PoisonError::into_inner)
            .unwrap_or(1)
    }
}

fn coordinate(
    rx: Receiver<End>,
    quit: impl FnOnce() -> Result<(), UserError> + Send + 'static,
    restore: impl FnOnce(bool) + Send + 'static,
    quit_wait: Duration,
    restore_wait: Duration,
) -> i32 {
    let (code, stopped) = match rx.recv() {
        Ok(End::Quit(code, failed)) => {
            let start = Instant::now();
            thread::spawn(move || {
                if let Err(error) = quit() {
                    log::line(&format!("shell: quit failed: {}", error.message));
                    let _ = failed.send(End::QuitFailed);
                }
            });
            let stopped = loop {
                match rx.recv_timeout(quit_wait.saturating_sub(start.elapsed())) {
                    Ok(End::Quit(..)) if start.elapsed() < quit_wait => continue,
                    Ok(End::Stopped { died }) => break Some(died),
                    Ok(End::QuitFailed) => break Some(true),
                    _ => break None,
                }
            };
            (code, stopped)
        }
        Ok(End::Stopped { died }) => (0, Some(died)),
        Ok(End::QuitFailed) | Err(_) => (1, Some(true)),
    };
    match stopped {
        Some(false) => return code,
        Some(true) => log::line(
            "shell: the control thread stopped or quit failed; giving the roles back from the restore point",
        ),
        None => log::line(&format!(
            "shell: the supervisor did not quit within {} s",
            quit_wait.as_secs()
        )),
    }
    let (tx, done) = mpsc::channel();
    thread::spawn(move || {
        restore(stopped.is_none());
        let _ = tx.send(());
    });
    if done.recv_timeout(restore_wait).is_err() {
        log::line(&format!(
            "shell: the restore point was not given back within {} s",
            restore_wait.as_secs()
        ));
    }
    if stopped == Some(true) { 1 } else { code }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_end_joins_an_existing_quit_without_losing_smoke_failure() {
        let (tx, rx) = mpsc::channel();
        let ending = Ending::start(
            move || {
                tx.send(()).unwrap();
                Ok(())
            },
            |_| panic!("unexpected restore"),
            |_| {},
        );
        ending.request(2);
        rx.recv_timeout(QUIT_WAIT).unwrap();
        let session = ending.clone();
        let waiter = thread::spawn(move || session.loop_ends());
        ending.stopped(false);
        assert_eq!(ending.loop_ends(), 2);
        assert_eq!(waiter.join().unwrap(), 2);
        assert_eq!(ending.loop_ends(), 2);
    }

    #[test]
    fn session_end_requests_quit_and_waits_for_completion() {
        let (tx, rx) = mpsc::channel::<Ending>();
        let ending = Ending::start(
            move || {
                rx.recv().unwrap().stopped(false);
                Ok(())
            },
            |_| panic!("unexpected restore"),
            |_| {},
        );
        tx.send(ending.clone()).unwrap();
        assert_eq!(ending.loop_ends(), 0);
    }

    #[test]
    fn a_dead_control_thread_restores_before_reporting_failure() {
        let (restored, check) = mpsc::channel();
        let ending = Ending::start(|| Ok(()), move |keep| restored.send(keep).unwrap(), |_| {});
        ending.request(0);
        ending.stopped(true);
        assert_eq!(ending.loop_ends(), 1);
        assert!(!check.try_recv().unwrap());
    }

    #[test]
    fn a_rejected_quit_allows_removing_the_point() {
        let (restored, check) = mpsc::channel();
        let ending = Ending::start(
            || {
                Err(UserError {
                    message: String::new(),
                    next: ssr_types::app::NextAction::None,
                })
            },
            move |keep| restored.send(keep).unwrap(),
            |_| {},
        );
        assert_eq!(ending.loop_ends(), 1);
        assert!(!check.try_recv().unwrap());
    }

    #[test]
    fn stalled_quit_uses_restore_and_neither_wait_is_unbounded() {
        let (tx, rx) = mpsc::channel();
        tx.send(End::Quit(2, tx.clone())).unwrap();
        let (restored, check) = mpsc::channel();
        let (release, wait) = mpsc::channel::<()>();
        let code = coordinate(
            rx,
            || Ok(()),
            move |keep| {
                restored.send(keep).unwrap();
                let _ = wait.recv();
            },
            Duration::from_millis(5),
            Duration::from_millis(10),
        );
        assert_eq!(code, 2);
        assert!(check.recv_timeout(RESTORE_WAIT).unwrap());
        drop(release);
    }
}
