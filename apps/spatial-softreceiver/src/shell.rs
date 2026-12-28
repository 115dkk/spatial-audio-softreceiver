//! GPUI wiring (ADR 0048). The foreground pump owns the tray and one Screen,
//! not a window: closing the last window leaves the engine and guard running.

mod backend;
mod events;
mod recovery;
mod tray;

use std::cell::{Cell, RefCell};
use std::io;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, QuitMode, TitlebarOptions, WindowBounds, WindowOptions};
use screen_kit::Screen;
use screen_model::{Tab, UpdateState};
use ssr_guard::language;
use ssr_sys::host::RESTORE_POINT_FILE;
use ssr_sys::session::SessionWatch;
use ssr_sys::text_size::TextSizeWatch;
use ssr_types::EngineStatus;
use ssr_types::app::{Intent, Phase, Snapshot, UserError};
use supervisor::machine::Config;

use self::backend::Port;
pub(crate) use self::recovery::last_resort_restore;
use self::recovery::{consume_guard_marker, exe_dir, windows_host};
use self::tray::Tray;
use crate::control::{self, ControlConfig, Note};
use crate::desktop::{self, Delivery, Placement};
use crate::ending::Ending;
use crate::launcher::WindowsLauncher;
use crate::log::{self, Log};
use crate::paths::{self, Args};
use crate::plugin_host;
use crate::settings::JsonSettingsFile;
use crate::update::{self, Updater};

type Answer = Result<(), UserError>;

enum Event {
    Reply(futures_channel::oneshot::Sender<Answer>, Answer),
    Snapshot(Box<Snapshot>),
    Update(UpdateState),
    TextSize(f32),
    Open,
    RetryOpen(u64),
    Toggle(crate::tray::Toggle),
    Exit,
}

type Message = Delivery<Event, Box<EngineStatus>>;
type Events = async_channel::Sender<Message>;

fn post(tx: &Events, event: Event) {
    let _ = tx.try_send(Delivery::Event(event));
}

/// Run until GPUI returns from its native message loop. A second launch just
/// asks for the running app's window, without touching its recovery files.
pub fn run(args: Args) -> Result<i32, String> {
    let dir = paths::state_dir(std::env::var_os("LOCALAPPDATA"));
    Log::open(&dir);
    log::line(&format!(
        "shell: Spatial SoftReceiver {} starts with {args:?}",
        env!("CARGO_PKG_VERSION")
    ));
    let Some(_lock) =
        desktop::acquire(&dir).map_err(|error| format!("cannot check app.lock: {error}"))?
    else {
        return Ok(0);
    };
    let result = Rc::new(RefCell::new(None));
    let launched = result.clone();
    gpui_kit::application()
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_kit::init(cx);
            let setup = setup(cx, args, dir).map_err(|error| error.to_string());
            if setup.is_err() {
                cx.quit();
            }
            *launched.borrow_mut() = Some(setup);
        });
    let Some(setup) = result.take() else {
        return Ok(0);
    };
    // The native loop can return without GPUI having borrowed the app to
    // call its quit observers. Keep the session window alive until now.
    let shutdown = setup?;
    let code = shutdown.ending.loop_ends();
    drop(shutdown.session);
    let _ = shutdown.exiting.send(());
    Ok(code)
}

struct Shutdown {
    ending: Ending,
    session: Option<SessionWatch>,
    exiting: mpsc::Sender<()>,
}

fn setup(cx: &mut App, args: Args, state_dir: PathBuf) -> gpui_kit::Result<Shutdown> {
    screen_kit::fonts::install(cx)?;
    let default_language = ssr_i18n::system_language();
    let language = language::resolve_in(&state_dir, default_language);
    if !update::sets_identity() {
        cx.set_app_identity(update::APP_USER_MODEL_ID, language::title(language));
    }
    let icon = exe_dir().join("spatial-softreceiver.ico");
    if let Err(error) =
        ssr_sys::toast::register(language::title(language), icon.is_file().then_some(&icon))
    {
        log::line(&format!("shell: toast registration: {error}"));
    }
    let point = state_dir.join(RESTORE_POINT_FILE);
    let failed = || io::Error::other(Note::RestoreFailed.render(language));
    let restore_dir = state_dir.clone();
    let initial_notes = desktop::startup_notes(&point, Duration::from_secs(10), move || {
        recovery::startup_restore(&restore_dir)
    })?
    .ok_or_else(failed)?;
    // Never replace recovery information while an earlier endpoint or role
    // still needs restoring. The next launch can retry the same point.
    if point.try_exists()? {
        return Err(failed().into());
    }
    let (tx, rx) = async_channel::unbounded();
    let tray = Tray::new(language)?;
    let clean = Arc::new(AtomicBool::new(false));
    let (bridge, control) = control::spawn_with_plugins(
        windows_host(&state_dir),
        WindowsLauncher,
        plugin_host::platform_plugin_host(&exe_dir(), &state_dir),
        Config {
            default_language,
            profile_file: Some(paths::profile_file(&state_dir)),
            ..Config::default()
        },
        ControlConfig::default(),
        JsonSettingsFile::in_dir(&state_dir),
        events::Emitter {
            tx: tx.clone(),
            heartbeat_enabled: args.guarded,
            heartbeat_broken: AtomicBool::new(false),
            clean: clean.clone(),
        },
        (initial_notes, consume_guard_marker(&state_dir)),
    );
    let quitting = bridge.clone();
    let restore_dir = state_dir.clone();
    let notify = tx.clone();
    let (exiting, exited) = mpsc::channel();
    let ending = Ending::start(
        bridge.installing.clone(),
        move || quitting.dispatch(Intent::Quit),
        move |keep| last_resort_restore(&restore_dir, keep),
        move |code| {
            post(&notify, Event::Exit);
            // A frozen renderer cannot process even cx.quit(). Recovery is
            // already complete; never leave CI or the guard waiting for it.
            if exited.recv_timeout(Duration::from_secs(2)).is_err() {
                std::process::exit(code);
            }
        },
    );
    let watched = ending.clone();
    thread::spawn(move || {
        let died = control.join().is_err() || !clean.load(Ordering::Acquire);
        watched.stopped(died);
    });
    let session_end = ending.clone();
    let session = SessionWatch::start(move || {
        session_end.loop_ends();
    })
    .inspect_err(|error| log::line(&format!("shell: session watch: {error}")))
    .ok();
    tray.listen(tx.clone(), ending.clone());
    let smoke = args.smoke.map(|limit| watch_smoke(limit, ending.clone()));
    let updates = tx.clone();
    let updater = Updater::spawn(state_dir.clone(), move |state| {
        post(&updates, Event::Update(state.clone()))
    });
    let sizes = tx.clone();
    let text_size = TextSizeWatch::start(move |scale| post(&sizes, Event::TextSize(scale)));
    let text_scale = text_size.as_ref().map_err(Clone::clone);
    let text_scale = text_scale
        .and_then(TextSizeWatch::scale)
        .unwrap_or_else(|error| {
            log::line(&format!("shell: the text size of Windows: {error}"));
            1.
        });
    log_text_size(text_scale);
    let events = tx.clone();
    // A guard that lost the lock may have put the request here before setup.
    thread::spawn(move || {
        while !tx.is_closed() {
            thread::sleep(Duration::from_secs(1));
            if ssr_guard::show::take(&state_dir) {
                log::line("shell: a second launch asked for the window");
                post(&tx, Event::Open);
            }
        }
    });
    let mut shell = Shell {
        port: Rc::new(Port {
            bridge,
            tx: events,
            replies: Rc::default(),
            updater,
            ending: ending.clone(),
            window: Rc::default(),
        }),
        tray,
        screen: None,
        opening: Rc::default(),
        open_attempt: 0,
        placement: Rc::default(),
        show_on_start: !args.minimized || args.smoke.is_some(),
        resume: args.resume,
        smoke,
        text_scale,
        _text_size: text_size.ok(),
    };
    let pump = cx.spawn(async move |cx| {
        while let Ok(first) = rx.recv().await {
            cx.update(|cx| {
                let meter = desktop::drain(first, &rx, |event| shell.receive(event, cx));
                if let Some(meter) = meter
                    && let Some(screen) = &shell.screen
                    && shell.port.window.get().is_some()
                    && !shell.port.replies.borrow().holding()
                {
                    screen.update(cx, |screen, cx| screen.meter(*meter, cx));
                }
            });
        }
    });
    let mut pump = Some(pump);
    let app_end = ending.clone();
    cx.on_app_quit(move |_| {
        // Windows can exit the process as soon as this callback returns.
        app_end.loop_ends();
        drop(pump.take());
        std::future::ready(())
    })
    .detach();
    log::line("shell: setup is done");
    Ok(Shutdown {
        ending,
        session,
        exiting,
    })
}

struct Shell {
    port: Rc<Port>,
    tray: Tray,
    screen: Option<Entity<Screen>>,
    opening: Rc<Cell<bool>>,
    open_attempt: u64,
    placement: Rc<Cell<Placement>>,
    show_on_start: bool,
    resume: bool,
    smoke: Option<mpsc::Sender<Phase>>,
    text_scale: f32,
    _text_size: Option<TextSizeWatch>,
}

fn log_text_size(scale: f32) {
    log::line(&format!(
        "shell: the text size of Windows is {:.0} %",
        scale * 100.
    ));
}

impl Shell {
    /// True when this delivery supersedes earlier meter samples.
    fn receive(&mut self, event: Event, cx: &mut App) -> bool {
        match event {
            Event::Reply(send, result) => {
                if send.send(result).is_ok() {
                    self.port.replies.borrow_mut().begin();
                }
            }
            Event::Snapshot(snapshot) => {
                self.tray.show(&snapshot);
                if let Some(screen) = &self.screen {
                    if let Some(window) = self.port.window.get() {
                        let _ = window.update(cx, |_, window, _| {
                            window.set_window_title(language::title(snapshot.language))
                        });
                    }
                    self.port.replies.borrow_mut().show(*snapshot, |snapshot| {
                        screen.update(cx, |screen, cx| screen.show(snapshot, cx));
                    });
                } else {
                    let resume = self.resume && snapshot.phase == Phase::Ready;
                    let screen =
                        cx.new(|cx| Screen::new(*snapshot, Tab::Status, self.port.clone(), cx));
                    screen.update(cx, |screen, cx| {
                        screen.set_text_scale(self.text_scale, cx);
                        screen.updated(self.port.updater.state(), cx)
                    });
                    let replies = self.port.replies.clone();
                    cx.observe(&screen, move |screen, cx| {
                        let snapshots = replies.borrow_mut().notified();
                        if !snapshots.is_empty() {
                            screen.update(cx, |screen, cx| {
                                for snapshot in snapshots {
                                    screen.show(snapshot, cx);
                                }
                            });
                        }
                    })
                    .detach();
                    self.screen = Some(screen);
                    if self.show_on_start {
                        self.open(cx, None);
                    }
                    if resume {
                        self.send(Intent::Enable);
                    }
                }
                return true;
            }
            Event::Update(update) => {
                if let Some(screen) = &self.screen {
                    screen.update(cx, |screen, cx| screen.updated(update, cx));
                }
            }
            Event::TextSize(scale) => {
                log_text_size(scale);
                self.text_scale = scale;
                if let Some(screen) = &self.screen {
                    screen.update(cx, |screen, cx| screen.set_text_scale(scale, cx));
                }
            }
            Event::Open => self.open(cx, None),
            Event::RetryOpen(attempt) => self.open(cx, Some(attempt)),
            Event::Toggle(toggle) => {
                if self.tray.toggle() == toggle
                    && let Some(intent) = toggle.intent()
                {
                    self.send(intent);
                }
            }
            Event::Exit => cx.quit(),
        }
        false
    }

    fn send(&self, intent: Intent) {
        self.port.bridge.dispatch_async(intent, |result| {
            if let Err(error) = result {
                log::line(&format!("shell: intent failed: {}", error.message));
            }
        });
    }

    fn open(&mut self, cx: &mut App, retry: Option<u64>) {
        // A newer window may already have been opened and closed again.
        if let Some(attempt) = retry
            && (attempt != self.open_attempt || self.port.window.get().is_some())
        {
            return;
        }
        let Some(screen) = self.screen.clone() else {
            self.show_on_start = true;
            return;
        };
        if let Some(handle) = self.port.window.get()
            && handle
                .update(cx, |_, window, _| window.activate_window())
                .is_ok()
        {
            return;
        }
        if self.opening.replace(true) {
            return;
        }
        self.port.window.set(None);
        self.open_attempt = self.open_attempt.wrapping_add(1);
        let attempt = self.open_attempt;
        let language = screen.read(cx).controller().snapshot().language;
        let placement = self.placement.clone();
        let room = cx.primary_display().map(|it| it.visible_bounds().size);
        let (usual, least) = desktop::window_sizes(self.text_scale, room);
        let (display_id, bounds) = placement.get().reopen(
            |id| cx.find_display(id).is_some(),
            || WindowBounds::centered(None, usual, cx),
        );
        let options = WindowOptions {
            display_id,
            window_bounds: Some(bounds),
            window_min_size: Some(least),
            titlebar: Some(TitlebarOptions {
                title: Some(language::title(language).into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let current = self.port.window.clone();
        let smoke = self.smoke.clone();
        let task = gpui_kit::open_window(options, cx, move |window, cx| {
            current.set(Some(window.window_handle()));
            window.set_window_title(language::title(
                screen.read(cx).controller().snapshot().language,
            ));
            let view = screen::view(screen.clone(), window, cx);
            let resized = placement.clone();
            view.update(cx, |_, cx| {
                cx.observe_window_bounds(window, move |_, window, cx| {
                    remember(&resized, window, cx)
                })
                .detach();
            });
            window.on_window_should_close(cx, move |window, cx| {
                remember(&placement, window, cx);
                current.set(None);
                true
            });
            if let Some(smoke) = smoke {
                window.on_next_frame(move |window, _| {
                    window.on_next_frame(move |_, cx| {
                        let _ = smoke.send(screen.read(cx).controller().snapshot().phase.clone());
                    });
                });
            }
            view
        });
        let opening = self.opening.clone();
        let smoke_ending = self.smoke.as_ref().map(|_| self.port.ending.clone());
        let tx = self.port.tx.clone();
        cx.spawn(async move |cx| {
            let result = task.await;
            opening.set(false);
            match result {
                Ok((handle, _)) => {
                    let _ = handle.update(cx, |_, window, _| window.activate_window());
                }
                Err(error) => {
                    let message = format!("shell: the window could not be opened: {error}");
                    log::line(&message);
                    if let Some(ending) = smoke_ending {
                        eprintln!("{message}");
                        ending.request(2);
                    } else if retry.is_none() {
                        cx.background_executor().timer(Duration::from_secs(1)).await;
                        post(&tx, Event::RetryOpen(attempt));
                    }
                }
            }
        })
        .detach();
    }
}

fn remember(placement: &Cell<Placement>, window: &gpui_kit::Window, cx: &App) {
    let mut saved = placement.get();
    saved.remember(
        window.display(cx).map(|display| display.id()),
        window.window_bounds(),
        window.is_visible(),
    );
    placement.set(saved);
}

fn watch_smoke(limit: Duration, ending: Ending) -> mpsc::Sender<Phase> {
    let (tx, frame) = mpsc::channel();
    thread::spawn(move || {
        let started = Instant::now();
        let (message, code) = match frame.recv_timeout(limit) {
            Ok(phase) => (
                format!(
                    "smoke: the screen drew its first frame after {:.1} s; the phase is {phase:?}",
                    started.elapsed().as_secs_f64()
                ),
                0,
            ),
            Err(_) => (
                format!(
                    "smoke: the screen did not draw a frame within {} s",
                    limit.as_secs()
                ),
                2,
            ),
        };
        eprintln!("{message}");
        log::line(&message);
        if code == 0
            && let Some(hold) = std::env::var("SSR_SMOKE_HOLD")
                .ok()
                .and_then(|s| s.parse().ok())
        {
            thread::sleep(Duration::from_secs(hold));
        }
        ending.request(code);
    });
    tx
}
