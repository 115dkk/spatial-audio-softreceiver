//! Local preview only. No system changes, file dialogs or external links.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use anyhow::Result;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    App, AppContext, Bounds, Entity, QuitMode, SharedString, Task, Window, WindowBounds,
    WindowOptions, px, size,
};
use screen_kit::{Backend, FileKind, Link, Screen, fonts};
use ssr_types::app::{Intent, UserError};
use ssr_types::status::EngineStatus;

use crate::pace::{PACE, plays};
use crate::scenes::{Shell, Shot, Step};
use crate::steps::{Controls, recording_error};

struct Preview {
    autostart: Option<bool>,
    hold: bool,
}

impl Backend for Preview {
    fn dispatch(&self, intent: Intent, cx: &mut App) -> Task<Result<(), UserError>> {
        eprintln!("{intent:?}");
        if self.hold {
            return cx.spawn(async |_| std::future::pending().await);
        }
        Task::ready(Ok(()))
    }
    fn pick_folder(&self, _: SharedString, _: &mut App) -> Task<Option<PathBuf>> {
        Task::ready(None)
    }
    fn pick_file(&self, _: SharedString, _: FileKind, _: &mut App) -> Task<Option<PathBuf>> {
        Task::ready(None)
    }
    fn autostart(&self, _: &mut App) -> Task<Option<bool>> {
        Task::ready(self.autostart)
    }
    fn set_autostart(&self, enabled: bool, _: &mut App) -> Task<(Option<bool>, Option<UserError>)> {
        Task::ready((Some(enabled), None))
    }
    fn open_link(&self, link: Link, _: &mut App) {
        eprintln!("{link:?}");
    }
    fn apply_update(&self, _: &mut App) -> Task<Result<(), UserError>> {
        Task::ready(Ok(()))
    }
}

// Allow observers and dispatch replies to run between actions.
fn play(steps: &'static [Step], window: &mut Window) {
    if let Some((&step, rest)) = steps.split_first() {
        window.on_next_frame(move |window, cx| {
            window.render_frame(cx);
            if let Err(e) = (&mut *window, cx).step(step) {
                eprintln!("{step:?}: {e}");
            } else {
                play(rest, window);
            }
        });
    }
}

/// The meters of a running engine, as the shell sends them.
fn play_on(engine: EngineStatus, screen: &Entity<Screen>, cx: &mut App) {
    let screen = screen.downgrade();
    cx.spawn(async move |cx| {
        for n in 0.. {
            cx.background_executor()
                .timer(Duration::from_secs(1) / PACE)
                .await;
            let mut engine = engine.clone();
            plays(&mut engine, n);
            let shown = screen.update(cx, |screen, cx| screen.meter(engine, cx));
            if shown.is_err() {
                break;
            }
        }
    })
    .detach();
}

pub fn run(shot: Shot) -> Result<()> {
    let scene = shot.scene.stage(shot.skin, shot.language, shot.scheme);
    let steps = shot.scene.steps(shot.skin).unwrap();
    let result = Rc::new(RefCell::new(Ok(())));
    let status = result.clone();
    gpui_kit::application().run(move |cx| {
        if let Err(error) = fonts::install(cx) {
            *status.borrow_mut() = Err(error);
            cx.quit();
            return;
        }
        gpui_kit::init(cx);
        cx.set_quit_mode(QuitMode::LastWindowClosed);
        let bounds = Bounds::centered(None, size(px(scene.size.0), px(scene.size.1)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        let engine = scene.snapshot.engine.clone();
        let opening = gpui_kit::open_window(options, cx, move |window, cx| {
            let screen = cx.new(|cx| {
                let backend = Rc::new(Preview {
                    autostart: scene.autostart,
                    hold: scene.hold,
                });
                let mut screen = Screen::new(scene.snapshot, scene.tab, backend, cx);
                screen.set_scheme(Some(scene.scheme), cx);
                screen.set_text_scale(scene.text_scale, cx);
                screen.updated(scene.update, cx);
                screen
            });
            if let Some(engine) = engine {
                play_on(engine, &screen, cx);
            }
            if shot.scene.shell == Shell::RefuseRecording {
                // Show the fixture's band without refusing interactive intents.
                screen.update(cx, |s, cx| s.report(recording_error(shot.language), cx));
            } else {
                play(steps, window);
            }
            screen::view(screen, window, cx)
        });
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                *status.borrow_mut() = Err(error);
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    result.replace(Ok(()))
}
