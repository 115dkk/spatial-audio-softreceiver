//! A single shutdown owner, independent of the UI executor. Even a session
//! end during a tray quit waits for that quit, not a competing restore.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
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
    Quit {
        code: i32,
        failed: Sender<End>,
        session_end: Option<Instant>,
    },
    Stopped {
        died: bool,
    },
    QuitFailed,
}

impl Ending {
    /// `quit` runs on its own thread: a stuck control thread cannot delay
    /// the watchdog. `restore` must likewise never run in the UI apartment.
    pub(crate) fn start(
        installing: Arc<AtomicBool>,
        quit: impl FnOnce() -> Result<(), UserError> + Send + 'static,
        restore: impl FnOnce(bool) + Send + 'static,
        notify: impl FnOnce(i32) + Send + 'static,
    ) -> Self {
        Self::with_waits(installing, quit, restore, notify, QUIT_WAIT, RESTORE_WAIT)
    }

    fn with_waits(
        installing: Arc<AtomicBool>,
        quit: impl FnOnce() -> Result<(), UserError> + Send + 'static,
        restore: impl FnOnce(bool) + Send + 'static,
        notify: impl FnOnce(i32) + Send + 'static,
        quit_wait: Duration,
        restore_wait: Duration,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let finished = Arc::new(Completion::default());
        let done = finished.clone();
        thread::spawn(move || {
            let code = coordinate(rx, &installing, quit, restore, quit_wait, restore_wait);
            // Wake the synchronous session-end path before posting to GPUI.
            *done.code.lock().unwrap_or_else(PoisonError::into_inner) = Some(code);
            done.ready.notify_all();
            notify(code);
        });
        Self { tx, finished }
    }

    pub(crate) fn request(&self, code: i32) {
        self.request_quit(code, None);
    }

    fn request_quit(&self, code: i32, session_end: Option<Instant>) {
        let _ = self.tx.send(End::Quit {
            code,
            failed: self.tx.clone(),
            session_end,
        });
    }

    pub(crate) fn stopped(&self, died: bool) {
        let _ = self.tx.send(End::Stopped { died });
    }

    /// GPUI gives returned futures just 200 ms. Do this *before* returning one.
    pub(crate) fn loop_ends(&self) -> i32 {
        self.request_quit(0, Some(Instant::now()));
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

fn wait_for_stop(
    rx: &Receiver<End>,
    installing: &AtomicBool,
    mut session_end: Option<Instant>,
    quit_wait: Duration,
) -> Option<bool> {
    const POLL: Duration = Duration::from_millis(20);
    let mut start: Option<Instant> = None;
    loop {
        // Setup may start behind an earlier intent, after Quit was queued.
        let wait = if let Some(end) = session_end {
            let since = start.unwrap_or(end).min(end);
            quit_wait.checked_sub(since.elapsed())?
        } else if installing.load(Ordering::Acquire) {
            start = None;
            POLL
        } else {
            let elapsed = start.get_or_insert_with(Instant::now).elapsed();
            POLL.min(quit_wait.checked_sub(elapsed)?)
        };
        match rx.recv_timeout(wait) {
            Ok(End::Stopped { died }) => return Some(died),
            Ok(End::QuitFailed) => return Some(true),
            Ok(End::Quit {
                session_end: end, ..
            }) => session_end = session_end.or(end),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
}

fn coordinate(
    rx: Receiver<End>,
    installing: &AtomicBool,
    quit: impl FnOnce() -> Result<(), UserError> + Send + 'static,
    restore: impl FnOnce(bool) + Send + 'static,
    quit_wait: Duration,
    restore_wait: Duration,
) -> i32 {
    let (code, stopped) = match rx.recv() {
        Ok(End::Quit {
            code,
            failed,
            session_end,
        }) => {
            thread::spawn(move || {
                if let Err(error) = quit() {
                    log::line(&format!("shell: quit failed: {}", error.message));
                    let _ = failed.send(End::QuitFailed);
                }
            });
            let stopped = wait_for_stop(&rx, installing, session_end, quit_wait);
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

    const SHORT: Duration = Duration::from_millis(30);
    const LIMIT: Duration = Duration::from_millis(500);

    fn quit_during_install(installing: Arc<AtomicBool>) -> (Ending, Receiver<bool>, Receiver<i32>) {
        let (started, quit) = mpsc::channel();
        let (restored, check) = mpsc::channel();
        let (done, code) = mpsc::channel();
        let ending = Ending::with_waits(
            installing,
            move || {
                started.send(()).unwrap();
                Ok(())
            },
            move |keep| restored.send(keep).unwrap(),
            move |result| {
                let _ = done.send(result);
            },
            SHORT,
            SHORT,
        );
        ending.request(0);
        quit.recv_timeout(LIMIT).unwrap();
        assert_eq!(code.recv_timeout(SHORT * 3), Err(RecvTimeoutError::Timeout));
        assert_eq!(check.try_recv(), Err(mpsc::TryRecvError::Empty));
        (ending, check, code)
    }

    #[test]
    fn quit_waits_for_installation_without_restoring() {
        let installing = Arc::new(AtomicBool::new(true));
        let (ending, check, code) = quit_during_install(installing.clone());
        installing.store(false, Ordering::Release);
        ending.stopped(false);
        assert_eq!(code.recv_timeout(LIMIT).unwrap(), 0);
        assert!(check.try_recv().is_err());
    }

    #[test]
    fn a_stalled_quit_gets_a_fresh_deadline_after_installation() {
        let installing = Arc::new(AtomicBool::new(true));
        let (_ending, check, _code) = quit_during_install(installing.clone());
        let start = Instant::now();
        installing.store(false, Ordering::Release);
        assert!(check.recv_timeout(LIMIT).unwrap());
        assert!(start.elapsed() >= SHORT);
    }

    #[test]
    fn session_end_bounds_a_tray_quit_already_waiting_for_installation() {
        let (ending, check, _notified) = quit_during_install(Arc::new(AtomicBool::new(true)));
        let (done, code) = mpsc::channel();
        let start = Instant::now();
        thread::spawn(move || done.send(ending.loop_ends()).unwrap());
        assert_eq!(code.recv_timeout(LIMIT).unwrap(), 0);
        assert!(start.elapsed() >= SHORT);
        assert!(check.try_recv().unwrap());
    }

    #[test]
    fn session_end_joins_an_existing_quit_without_losing_smoke_failure() {
        let (tx, rx) = mpsc::channel();
        let ending = Ending::start(
            Arc::default(),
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
            Arc::default(),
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
        let ending = Ending::start(
            Arc::new(AtomicBool::new(true)),
            || Ok(()),
            move |keep| restored.send(keep).unwrap(),
            |_| {},
        );
        ending.request(0);
        ending.stopped(true);
        assert_eq!(ending.loop_ends(), 1);
        assert!(!check.try_recv().unwrap());
    }

    #[test]
    fn a_rejected_quit_allows_removing_the_point() {
        let (restored, check) = mpsc::channel();
        let ending = Ending::start(
            Arc::default(),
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
        let (restored, check) = mpsc::channel();
        let (release, wait) = mpsc::channel::<()>();
        let (done, code) = mpsc::channel();
        let ending = Ending::with_waits(
            Arc::default(),
            || Ok(()),
            move |keep| {
                restored.send(keep).unwrap();
                let _ = wait.recv();
            },
            move |result| done.send(result).unwrap(),
            Duration::from_millis(5),
            Duration::from_millis(10),
        );
        ending.request(2);
        assert_eq!(code.recv_timeout(LIMIT).unwrap(), 2);
        assert!(check.recv_timeout(LIMIT).unwrap());
        drop(release);
    }
}
