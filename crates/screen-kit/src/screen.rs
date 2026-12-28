use std::cell::RefCell;
use std::collections::HashSet;
use std::mem::{Discriminant, discriminant};
use std::ops::Deref;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    App, AppContext as _, ClickEvent, Context, Entity, ScrollHandle, SharedString, TaskExt as _,
    Window, WindowAppearance, point, px,
};
use screen_model::{Begin, Controller, Moment, Tab, UpdateState, ViewState};
use ssr_types::app::{Intent, Snapshot, UserError};
use ssr_types::status::EngineStatus;

use crate::backend::{Backend, FileKind, Link};
use crate::live::Live;

/// How long the controls wait for the snapshot that follows an intent.
const SETTLE: Duration = Duration::from_secs(1);

/// The palette, from the OS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Light,
    Dark,
}

impl From<WindowAppearance> for Scheme {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
        }
    }
}

/// The screen's state and its line to the shell. The shell keeps it for the
/// app's life; a window that is closed and opened again shows the same thing.
pub struct Screen {
    controller: Controller,
    backend: Rc<dyn Backend>,
    /// Instead of the window's, for the gallery.
    scheme: Option<Scheme>,
    /// Windows' text size, 1 to 2.25.
    text_scale: f32,
    page: ScrollHandle,
    live: Entity<Live>,
    /// Statuses since the page was drawn for one.
    beats: u8,
}

impl std::fmt::Debug for Screen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Screen")
            .field("controller", &self.controller)
            .field("scheme", &self.scheme)
            .finish_non_exhaustive()
    }
}

impl Screen {
    pub fn new(
        snapshot: Snapshot,
        tab: Tab,
        backend: Rc<dyn Backend>,
        cx: &mut Context<Self>,
    ) -> Self {
        let autostart = backend.autostart(cx);
        cx.spawn(async move |this, cx| {
            let enabled = autostart.await;
            this.update(cx, |this, cx| {
                this.view(|view| view.autostart = enabled, cx);
            })
        })
        .detach_and_log_err(cx);
        let controller = Controller::new(snapshot, tab);
        let engine = playing(&controller);
        Self {
            controller,
            backend,
            scheme: None,
            text_scale: 1.,
            page: ScrollHandle::new(),
            live: cx.new(|_| {
                let mut live = Live::default();
                live.follow(engine);
                live
            }),
            beats: 0,
        }
    }

    pub fn controller(&self) -> &Controller {
        &self.controller
    }

    pub fn set_scheme(&mut self, scheme: Option<Scheme>, cx: &mut Context<Self>) {
        self.scheme = scheme;
        cx.notify();
    }

    /// The text size the user chose in Windows, beside the display's scale.
    pub fn set_text_scale(&mut self, scale: f32, cx: &mut Context<Self>) {
        self.text_scale = scale;
        cx.notify();
    }

    pub fn text_scale(&self) -> f32 {
        self.text_scale
    }

    /// The shell has a new snapshot.
    pub fn show(&mut self, snapshot: Snapshot, cx: &mut Context<Self>) {
        self.controller.show(snapshot);
        self.beats = 0;
        let engine = playing(&self.controller);
        self.live.update(cx, |live, _| live.follow(engine));
        cx.notify();
    }

    /// The shell has the running engine's status (30 Hz).
    pub fn meter(&mut self, engine: EngineStatus, cx: &mut Context<Self>) {
        if !self.controller.meter(engine) {
            return;
        }
        let engine = playing(&self.controller);
        let page_every = self.live.update(cx, |live, cx| live.beat(engine, cx));
        if self.beats == 0 {
            cx.notify();
        }
        self.beats = (self.beats + 1) % page_every;
    }

    /// What the root view lays over the page; see [`crate::moving`].
    pub fn live(&self) -> &Entity<Live> {
        &self.live
    }

    /// The shell's updater has something to say.
    pub fn updated(&mut self, update: UpdateState, cx: &mut Context<Self>) {
        self.view(|view| view.update = Some(update), cx);
    }

    /// Changes what is the window's own. Another page starts at its top.
    pub fn view(&mut self, change: impl FnOnce(&mut ViewState), cx: &mut Context<Self>) {
        let tab = self.controller.view().tab;
        self.controller.change_view(change);
        if self.controller.view().tab != tab {
            self.page.set_offset(point(px(0.), px(0.)));
        }
        cx.notify();
    }

    /// See [`Frame::page`].
    pub fn page(&self) -> &ScrollHandle {
        &self.page
    }

    /// Shows an error that is not in a snapshot.
    pub fn report(&mut self, error: UserError, cx: &mut Context<Self>) {
        self.controller.report(error);
        cx.notify();
    }

    pub fn dismiss(&mut self, error: &UserError, cx: &mut Context<Self>) {
        self.controller.dismiss(error);
        cx.notify();
    }

    pub fn choose_output(&mut self, cx: &mut Context<Self>) {
        self.controller.choose_output();
        self.page.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    /// Sends `intent` unless one is in flight or the playground asks first.
    pub fn send(&mut self, intent: Intent, cx: &mut Context<Self>) {
        let begun = self.controller.begin(intent.clone());
        if let Begin::Send(serial) = begun {
            self.carry(serial, intent, cx);
        }
        cx.notify();
    }

    /// The playground's question is answered.
    pub fn answer(&mut self, yes: bool, cx: &mut Context<Self>) {
        if !yes {
            self.controller.decline();
        } else if let Some((serial, intent)) = self.controller.agree() {
            self.carry(serial, (*intent).clone(), cx);
        }
        cx.notify();
    }

    fn carry(&mut self, serial: u64, intent: Intent, cx: &mut Context<Self>) {
        let reply = self.backend.clone().dispatch(intent, cx);
        cx.spawn(async move |this, cx| {
            let result = reply.await;
            this.update(cx, |this, cx| {
                this.controller.replied(serial, result);
                cx.notify();
            })?;
            cx.background_executor().timer(SETTLE).await;
            this.update(cx, |this, cx| {
                this.controller.settle(serial);
                cx.notify();
            })
        })
        .detach_and_log_err(cx);
    }

    /// Asks for a folder and sends what `intent` makes of it.
    pub fn pick_folder(
        &mut self,
        title: SharedString,
        intent: impl FnOnce(PathBuf) -> Intent + 'static,
        cx: &mut Context<Self>,
    ) {
        let picked = self.backend.clone().pick_folder(title, cx);
        self.send_picked(picked, intent, cx);
    }

    /// Asks for a file and sends what `intent` makes of it.
    pub fn pick_file(
        &mut self,
        title: SharedString,
        kind: FileKind,
        intent: impl FnOnce(PathBuf) -> Intent + 'static,
        cx: &mut Context<Self>,
    ) {
        let picked = self.backend.clone().pick_file(title, kind, cx);
        self.send_picked(picked, intent, cx);
    }

    fn send_picked(
        &mut self,
        picked: gpui_kit::Task<Option<PathBuf>>,
        intent: impl FnOnce(PathBuf) -> Intent + 'static,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            if let Some(path) = picked.await {
                this.update(cx, |this, cx| this.send(intent(path), cx))?;
            }
            anyhow_ok()
        })
        .detach_and_log_err(cx);
    }

    /// Sets login autostart and shows what the OS holds afterwards.
    pub fn set_autostart(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.controller.view().autostart_wanted.is_some() {
            return;
        }
        self.view(|view| view.autostart_wanted = Some(enabled), cx);
        let set = self.backend.clone().set_autostart(enabled, cx);
        cx.spawn(async move |this, cx| {
            let (held, refused) = set.await;
            this.update(cx, |this, cx| {
                if let Some(refused) = refused {
                    this.report(refused, cx);
                }
                this.view(
                    |view| {
                        view.autostart = held.or(view.autostart);
                        view.autostart_wanted = None;
                    },
                    cx,
                );
            })
        })
        .detach_and_log_err(cx);
    }

    pub fn open_link(&mut self, link: Link, cx: &mut Context<Self>) {
        self.backend.clone().open_link(link, cx);
    }

    pub fn apply_update(&mut self, cx: &mut Context<Self>) {
        let applied = self.backend.clone().apply_update(cx);
        cx.spawn(async move |this, cx| {
            if let Err(error) = applied.await {
                this.update(cx, |this, cx| this.report(error, cx))?;
            }
            anyhow_ok()
        })
        .detach_and_log_err(cx);
    }
}

/// The running engine's status.
fn playing(controller: &Controller) -> Option<Rc<EngineStatus>> {
    let moment = controller.moment();
    moment.engine.clone().filter(|_| moment.is_running())
}

fn anyhow_ok() -> gpui_kit::Result<()> {
    Ok(())
}

/// What a skin draws from, taken once per render and cheap to clone: the
/// [`Moment`], the palette, and handlers that act on the [`Screen`].
#[derive(Clone, Debug)]
pub struct Frame {
    moment: Moment,
    pub scheme: Scheme,
    pub screen: Entity<Screen>,
    /// The scroll position of the page. Every skin gives it to the element
    /// that scrolls its page (`track_scroll`), so a redraw keeps the place,
    /// another tab starts at the top, and the gallery knows how much of the
    /// page is out of sight.
    pub page: ScrollHandle,
    pub(crate) live: Entity<Live>,
    offered: Rc<RefCell<HashSet<Discriminant<Intent>>>>,
}

impl Deref for Frame {
    type Target = Moment;

    fn deref(&self) -> &Moment {
        &self.moment
    }
}

impl Frame {
    /// Call once at the top of a skin's `render`.
    pub fn new(screen: &Entity<Screen>, window: &Window, cx: &App) -> Self {
        crate::print::begin_frame();
        screen.read(cx).live.read(cx).clear();
        Self::beside(screen, window, cx)
    }

    /// For what the root view shows beside the skin's page.
    pub fn beside(screen: &Entity<Screen>, window: &Window, cx: &App) -> Self {
        let state = screen.read(cx);
        Self {
            moment: state.controller.moment(),
            scheme: state.scheme.unwrap_or_else(|| window.appearance().into()),
            screen: screen.clone(),
            page: state.page.clone(),
            live: state.live.clone(),
            offered: Rc::default(),
        }
    }

    pub fn dark(&self) -> bool {
        self.scheme == Scheme::Dark
    }

    /// A click that sends `intent`. The intent counts as offered, so an error
    /// band drawn after the body leaves out an action the body already has.
    pub fn sends(
        &self,
        intent: Intent,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + Clone + 'static {
        self.offered.borrow_mut().insert(discriminant(&intent));
        let screen = self.screen.clone();
        move |_, _, cx| {
            screen.update(cx, |screen, cx| screen.send(intent.clone(), cx));
        }
    }

    /// The body drawn so far has a control for this kind of intent.
    pub fn offers(&self, intent: &Intent) -> bool {
        self.offered.borrow().contains(&discriminant(intent))
    }

    /// A click that changes the view state.
    pub fn sets(
        &self,
        change: impl Fn(&mut ViewState) + Clone + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + Clone + 'static {
        let screen = self.screen.clone();
        move |_, _, cx| screen.update(cx, |screen, cx| screen.view(&change, cx))
    }

    /// A click that does something else to the screen.
    pub fn does(
        &self,
        act: impl Fn(&mut Screen, &mut Context<Screen>) + Clone + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + Clone + 'static {
        let screen = self.screen.clone();
        move |_, _, cx| screen.update(cx, |screen, cx| act(screen, cx))
    }
}
