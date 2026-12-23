//! The screen's outbound port. Never wait for a Bridge on either GPUI executor.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::thread;

use futures_channel::oneshot;
use gpui_kit::{AnyWindowHandle, App, SharedString, Task};
use rfd::AsyncFileDialog;
use screen_kit::{Backend, FileKind, Link};
use ssr_types::app::{Intent, NextAction, UserError};

use super::{Event, Events, post};
use crate::{control::Bridge, desktop, ending::Ending, log, update};

pub(super) struct Port {
    pub tx: Events,
    pub replies: Rc<RefCell<desktop::Replies>>,
    pub bridge: Bridge,
    pub ending: Ending,
    pub updater: update::Updater,
    pub window: Rc<Cell<Option<AnyWindowHandle>>>,
}

impl Port {
    fn worker(
        &self,
        cx: &App,
        work: impl FnOnce(Bridge) -> Result<(), UserError> + Send + 'static,
    ) -> Task<Result<(), UserError>> {
        let bridge = self.bridge.clone();
        let language = bridge.language();
        let (send, reply) = oneshot::channel();
        thread::spawn(move || {
            let _ = send.send(work(bridge));
        });
        cx.spawn(async move |_| {
            reply
                .await
                .unwrap_or_else(|_| Err(crate::control::quitting(language)))
        })
    }

    fn pick(&self, title: SharedString, kind: Option<FileKind>, cx: &App) -> Task<Option<PathBuf>> {
        let parent = self.window.get();
        // The click still has the window borrowed. Re-enter it on the next
        // foreground turn, and cancel if that particular window is gone.
        cx.spawn(async move |cx| {
            let dialog = parent?
                .update(cx, |_, window, _| {
                    AsyncFileDialog::new()
                        .set_title(title.to_string())
                        .set_parent(window)
                })
                .ok()?;
            let picked = match kind {
                Some(kind) => {
                    dialog
                        .add_filter(kind.name.to_string(), kind.extensions)
                        .pick_file()
                        .await
                }
                None => dialog.pick_folder().await,
            };
            picked.map(|file| file.path().to_owned())
        })
    }
}

impl Backend for Port {
    fn dispatch(&self, intent: Intent, cx: &mut App) -> Task<Result<(), UserError>> {
        if intent == Intent::Quit {
            self.ending.request(0);
            return Task::ready(Ok(()));
        }
        let replies = self.replies.clone();
        let tx = self.tx.clone();
        let language = self.bridge.language();
        let (send, reply) = oneshot::channel();
        self.bridge.dispatch_async(intent, move |result| {
            post(&tx, Event::Reply(send, result));
        });
        cx.spawn(async move |_| {
            let result = reply
                .await
                .unwrap_or_else(|_| Err(crate::control::quitting(language)));
            replies.borrow_mut().delivered();
            result
        })
    }

    fn pick_folder(&self, title: SharedString, cx: &mut App) -> Task<Option<PathBuf>> {
        self.pick(title, None, cx)
    }

    fn pick_file(
        &self,
        title: SharedString,
        kind: FileKind,
        cx: &mut App,
    ) -> Task<Option<PathBuf>> {
        self.pick(title, Some(kind), cx)
    }

    fn autostart(&self, cx: &mut App) -> Task<Option<bool>> {
        cx.background_executor().spawn(async { login(None).0 })
    }

    fn set_autostart(
        &self,
        enabled: bool,
        cx: &mut App,
    ) -> Task<(Option<bool>, Option<UserError>)> {
        cx.background_executor()
            .spawn(async move { login(Some(enabled)) })
    }

    fn open_link(&self, link: Link, cx: &mut App) {
        cx.open_url(match link {
            Link::Repo => update::REPO_URL,
            Link::Sponsors => "https://github.com/sponsors/115dkk",
        });
    }

    fn apply_update(&self, cx: &mut App) -> Task<Result<(), UserError>> {
        let ending = self.ending.clone();
        let updater = self.updater.clone();
        self.worker(cx, move |bridge| {
            updater.apply(bridge.language(), || ending.request(0))
        })
    }
}

/// What the OS holds, after the change if there is one, and why that failed.
/// The reason is the system's own words, such as a policy's.
fn login(change: Option<bool>) -> (Option<bool>, Option<UserError>) {
    let refused = |error: String| {
        log::line(&format!("shell: change autostart: {error}"));
        change.map(|_| UserError {
            message: error,
            next: NextAction::None,
        })
    };
    let auto = match std::env::current_exe()
        .map_err(|error| error.to_string())
        .and_then(|exe| desktop::login(&exe).map_err(|error| error.to_string()))
    {
        Ok(auto) => auto,
        Err(error) => return (None, refused(error)),
    };
    let changed = match change {
        Some(true) => auto.enable(),
        Some(false) => auto.disable(),
        None => Ok(()),
    };
    let held = auto
        .is_enabled()
        .inspect_err(|error| log::line(&format!("shell: read autostart: {error}")))
        .ok();
    (
        held,
        changed.err().and_then(|error| refused(error.to_string())),
    )
}
