//! Desktop policies exercised without a Windows session.

use std::fs::{self, File, TryLockError};
use std::io;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use gpui_kit::{DisplayId, Pixels, Size, WindowBounds, px, size};
#[cfg(windows)]
use ssr_guard::windows::LOCK_FILE as GUARD_LOCK;
use ssr_types::app::Snapshot;

use crate::{control::Note, log};

const APP_LOCK: &str = "app.lock";
#[cfg(not(windows))]
const GUARD_LOCK: &str = "guard.lock";

fn try_lock(dir: &Path, name: &str) -> io::Result<Option<File>> {
    fs::create_dir_all(dir)?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(name))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

/// Neither the guard nor a direct launch may start during the handoff.
pub fn with_update_locks(dir: &Path, apply: impl FnOnce()) {
    if let Ok(Some(_guard)) = try_lock(dir, GUARD_LOCK)
        && let Ok(Some(_app)) = try_lock(dir, APP_LOCK)
    {
        apply();
    }
}

/// Never restore a previous point until the other instance has been ruled out.
pub(crate) fn acquire(dir: &Path) -> io::Result<Option<File>> {
    let lock = try_lock(dir, APP_LOCK)?;
    if lock.is_none()
        && let Err(error) = ssr_guard::show::request(dir)
    {
        log::line(&format!("shell: request window: {error}"));
    }
    Ok(lock)
}

/// Only the lock owner may restore, and only the waiting caller may remove
/// the point. A worker returning after the deadline cannot consume it.
pub(crate) fn startup_notes(
    point: &Path,
    limit: Duration,
    restore: impl FnOnce() -> (Vec<Note>, bool) + Send + 'static,
) -> io::Result<Option<Vec<Note>>> {
    if !point.try_exists()? {
        return Ok(Some(Vec::new()));
    }
    log::line("shell: the previous run left a restore point");
    let (send, done) = mpsc::channel();
    thread::Builder::new().spawn(move || {
        let _ = send.send(restore());
    })?;
    let notes = match done.recv_timeout(limit) {
        Ok((notes, true)) => notes,
        Ok((_, false)) => return Ok(None),
        Err(error) => {
            log::line(&format!("shell: startup restore: {error}"));
            return Ok(None);
        }
    };
    if let Err(error) = fs::remove_file(point) {
        log::line(&format!("shell: removing previous restore point: {error}"));
        return Ok(None);
    }
    Ok(Some(notes))
}

/// auto-launch joins path and arguments verbatim; quote just the executable.
pub(crate) fn login(exe: &Path) -> auto_launch::Result<AutoLaunch> {
    AutoLaunchBuilder::new()
        .set_app_name("Spatial SoftReceiver")
        .set_app_path(&format!(r#""{}""#, exe.display()))
        .set_args(&["--minimized"])
        .build()
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Placement(Option<(DisplayId, WindowBounds)>);

impl Placement {
    pub(crate) fn remember(
        &mut self,
        display: Option<DisplayId>,
        bounds: WindowBounds,
        visible: bool,
    ) {
        // A minimized window no longer reports SW_SHOWMAXIMIZED.
        if visible || self.0.is_none() {
            self.0 = display.map(|id| (id, bounds));
        }
    }

    pub(crate) fn reopen(
        self,
        present: impl FnOnce(DisplayId) -> bool,
        centered: impl FnOnce() -> WindowBounds,
    ) -> (Option<DisplayId>, WindowBounds) {
        match self.0 {
            Some((id, bounds)) if present(id) => (Some(id), bounds),
            _ => (None, centered()),
        }
    }
}

/// How large a window opens and how small it may get, at the text size of
/// Windows. A display with `room` for less gets a window that fits it, and
/// the screen a text that fits the window (`screen_kit::follow_text_size`).
pub(crate) fn window_sizes(
    text_scale: f32,
    room: Option<Size<Pixels>>,
) -> (Size<Pixels>, Size<Pixels>) {
    let sized = |width: f32, height: f32| {
        let asked = size(px(width * text_scale), px(height * text_scale));
        // The rest is the title bar's and the frame's.
        room.map_or(asked, |room| {
            asked
                .min(&room.map(|side| side * 0.9))
                .max(&size(px(width), px(height)))
        })
    };
    (sized(960., 640.), sized(720., 480.))
}

/// Only snapshots queued after the reply belong behind the screen's notification.
#[derive(Default)]
pub(crate) struct Replies {
    held: Option<Vec<Snapshot>>,
    delivered: bool,
}

impl Replies {
    pub fn begin(&mut self) {
        self.held = Some(Vec::new());
    }

    pub fn show(&mut self, snapshot: Snapshot, show: impl FnOnce(Snapshot)) {
        if let Some(held) = &mut self.held {
            held.push(snapshot);
        } else {
            show(snapshot);
        }
    }

    pub fn holding(&self) -> bool {
        self.held.is_some()
    }

    pub fn delivered(&mut self) {
        self.delivered = true;
    }

    pub fn notified(&mut self) -> Vec<Snapshot> {
        // A previous show in the same drain can notify before the reply task runs.
        if std::mem::take(&mut self.delivered) {
            self.held.take().unwrap_or_default()
        } else {
            Vec::new()
        }
    }
}

#[derive(Debug)]
pub(crate) enum Delivery<T, M> {
    Event(T),
    Meter(M),
}

/// A snapshot carries its own, newer engine status. Never replay a meter
/// from before it over the top (possibly even from a different session).
pub(crate) fn drain<T, M>(
    first: Delivery<T, M>,
    rx: &async_channel::Receiver<Delivery<T, M>>,
    mut deliver: impl FnMut(T) -> bool,
) -> Option<M> {
    let mut last = None;
    for event in std::iter::once(first).chain(std::iter::from_fn(|| rx.try_recv().ok())) {
        match event {
            Delivery::Meter(meter) => last = Some(meter),
            Delivery::Event(event) => {
                if deliver(event) {
                    last = None;
                }
            }
        }
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{Bounds, point};

    #[test]
    fn second_launch_requests_window_until_owner_drops_lock() {
        let dir = std::env::temp_dir().join(format!("ssr-app-lock-{}", std::process::id()));
        let held = acquire(&dir).unwrap().unwrap();
        assert!(acquire(&dir).unwrap().is_none());
        assert!(ssr_guard::show::take(&dir));
        drop(held);
        assert!(acquire(&dir).unwrap().is_some());
        assert!(acquire(&dir.join("app.lock")).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn pending_updates_wait_for_either_owner_and_for_unreadable_locks() {
        let dir = std::env::temp_dir().join(format!("ssr-update-lock-{}", std::process::id()));
        let mut applied = false;
        with_update_locks(&dir, || {
            for name in [GUARD_LOCK, APP_LOCK] {
                assert!(try_lock(&dir, name).unwrap().is_none());
            }
            applied = true;
        });
        assert!(applied);
        for name in [GUARD_LOCK, APP_LOCK] {
            let lock = try_lock(&dir, name).unwrap().unwrap();
            with_update_locks(&dir, || panic!("owner still running"));
            drop(lock);
            assert!(!ssr_guard::show::take(&dir));
        }
        fs::remove_file(dir.join(APP_LOCK)).unwrap();
        fs::create_dir(dir.join(APP_LOCK)).unwrap();
        with_update_locks(&dir, || panic!("unreadable lock"));
        assert!(try_lock(&dir, GUARD_LOCK).unwrap().is_some());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_a_timely_successful_restore_consumes_the_point() {
        let point = std::env::temp_dir().join(format!("ssr-startup-{}", std::process::id()));
        let limit = Duration::from_secs(2);
        let (tx, calls) = mpsc::channel();
        let restore = move || {
            tx.send(()).unwrap();
            (Vec::new(), true)
        };
        assert!(
            startup_notes(&point, limit, restore.clone())
                .unwrap()
                .is_some()
        );
        fs::write(&point, "previous").unwrap();
        assert!(calls.try_recv().is_err());
        let (release, wait) = mpsc::channel::<()>();
        let late = restore.clone();
        assert!(
            startup_notes(&point, Duration::from_millis(5), move || {
                let _ = wait.recv();
                late()
            })
            .unwrap()
            .is_none()
        );
        drop(release);
        calls.recv_timeout(limit).unwrap();
        assert!(
            startup_notes(&point, limit, || (Vec::new(), false))
                .unwrap()
                .is_none()
        );
        assert_eq!(fs::read_to_string(&point).unwrap(), "previous");
        assert!(startup_notes(&point, limit, restore).unwrap().is_some());
        assert!(!point.exists());
    }

    #[test]
    fn login_entry_keeps_product_name_and_quotes_only_the_executable() {
        let path = r"C:\My Apps\spatial-softreceiver.exe";
        let auto = login(Path::new(path)).unwrap();
        assert_eq!(auto.get_app_name(), "Spatial SoftReceiver");
        assert_eq!(auto.get_app_path(), format!(r#""{path}""#));
        assert_eq!(auto.get_args(), ["--minimized"]);
    }

    #[test]
    fn placement_keeps_restore_rectangle_and_maximized_state() {
        let mut placement = Placement::default();
        let rect = Bounds::new(point(px(-800.), px(42.)), size(px(860.), px(500.)));
        let center = WindowBounds::default;
        assert_eq!(
            placement.reopen(|_| true, center),
            (None, WindowBounds::default())
        );
        let second = DisplayId::new(2);
        for bounds in [WindowBounds::Windowed(rect), WindowBounds::Maximized(rect)] {
            placement.remember(Some(second), bounds, true);
            placement.remember(Some(DisplayId::new(1)), WindowBounds::Windowed(rect), false);
            assert_eq!(
                placement.reopen(|id| id == second, || unreachable!()),
                (Some(second), bounds)
            );
            assert_eq!(
                placement.reopen(|_| false, center),
                (None, WindowBounds::default())
            );
        }
    }

    #[test]
    fn a_larger_text_opens_a_larger_window_as_far_as_the_display_goes() {
        let of = |width, height| size(px(width), px(height));
        let usual = (of(960., 640.), of(720., 480.));
        assert_eq!(window_sizes(1., Some(of(1920., 1040.))), usual);
        assert_eq!(window_sizes(1.5, None), (of(1440., 960.), of(1080., 720.)));
        // The largest text on a full HD display.
        assert_eq!(
            window_sizes(2.25, Some(of(1920., 1040.))),
            (of(1728., 936.), of(1620., 936.))
        );
        // Never less than at the usual size.
        assert_eq!(window_sizes(1.5, Some(of(800., 500.))), usual);
    }

    fn check_reply_order(one_drain: bool) {
        use screen_model::{Begin, Controller, Tab};
        use ssr_types::app::{Intent, Language, Phase};
        let mut old = crate::control::quit_snapshot(Language::En);
        old.phase = Phase::Ready;
        let mut new = old.clone();
        new.phase = Phase::Running;
        let mut screen = Controller::new(old.clone(), Tab::Status);
        let Begin::Send(serial) = screen.begin(Intent::Enable) else {
            panic!()
        };
        old.notes.push("old".into());
        let mut replies = Replies::default();
        let (tx, rx) = async_channel::unbounded::<Delivery<Option<Snapshot>, ()>>();
        tx.try_send(Delivery::Event(Some(old))).unwrap();
        tx.try_send(Delivery::Event(None)).unwrap();
        if one_drain {
            tx.try_send(Delivery::Event(Some(new.clone()))).unwrap();
        }
        drain(rx.try_recv().unwrap(), &rx, |event| match event {
            Some(snapshot) => {
                replies.show(snapshot, |snapshot| screen.show(snapshot));
                true
            }
            None => {
                assert_eq!(screen.snapshot().notes, ["old"]);
                replies.begin();
                false
            }
        });
        assert!(replies.notified().is_empty());
        assert!(replies.holding());
        assert_eq!(screen.snapshot().phase, Phase::Ready);
        replies.delivered();
        screen.replied(serial, Ok(()));
        assert!(screen.moment().busy());
        for snapshot in replies.notified() {
            screen.show(snapshot);
        }
        if !one_drain {
            assert!(screen.moment().busy());
            replies.show(new, |snapshot| screen.show(snapshot));
        }
        assert!(!replies.holding());
        assert!(!screen.moment().busy());
        assert_eq!(screen.snapshot().phase, Phase::Running);
    }

    #[test]
    fn an_older_snapshot_cannot_unlock_a_replied_intent() {
        check_reply_order(false);
    }

    #[test]
    fn one_drain_holds_only_the_snapshot_after_the_reply() {
        check_reply_order(true);
    }

    #[test]
    fn pending_snapshots_are_fifo_and_only_the_freshest_meter_survives() {
        use Delivery::{Event, Meter};
        let (tx, rx) = async_channel::unbounded();
        for event in [
            Meter(1),
            Event("running"),
            Event("ready"),
            Event("running"),
            Meter(2),
            Meter(3),
        ] {
            tx.try_send(event).unwrap();
        }
        let mut snapshots = vec![];
        assert_eq!(
            drain(rx.try_recv().unwrap(), &rx, |s| {
                snapshots.push(s);
                true
            }),
            Some(3)
        );
        assert_eq!(snapshots, ["running", "ready", "running"]);
        tx.try_send(Event("ready")).unwrap();
        assert_eq!(drain(Meter(4), &rx, |_| true), None);
    }
}
