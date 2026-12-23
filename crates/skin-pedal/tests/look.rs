#![forbid(unsafe_code)]

//! Pictures of the scenes, for looking at them. Nothing is taken unless
//! `PEDAL_LOOK` names a folder.
//!
//! ```sh
//! PEDAL_LOOK=/tmp/shots PEDAL_SCENES="running@status,ready@settings" \
//!     cargo test -p skin-pedal --test look
//! ```
//!
//! A scene is `fixture@tab`, then any of `:ko` `:en` (both when neither),
//! `:light` `:dark` (both), `:WIDTHxHEIGHT`, `:tall` for a window as high as
//! the whole face, `:x2` for a display of twice the pixels, `:hold` for an
//! intent that gets no answer, `:refuse` for one that is refused, `:update`
//! for a downloaded update, and `+handle` for each control to press first,
//! `+^handle` to hover it, `+~handle` to bring the keyboard to it and
//! `+_handle` to hold the button down on it.

use gpui_kit::{MouseButton, MouseDownEvent, PlatformInput};
use screen_kit::Scheme;
use screen_kit::model::Tab;
use screen_kit::stage::{Scene, Stage};
use ssr_types::app::{Language, NextAction, Skin, UserError};

#[test]
fn look() {
    let Ok(folder) = std::env::var("PEDAL_LOOK") else {
        return;
    };
    std::fs::create_dir_all(&folder).unwrap();
    let scenes = std::env::var("PEDAL_SCENES").unwrap_or_else(|_| "running@status".to_owned());
    for scene in scenes.split(',').map(str::trim).filter(|it| !it.is_empty()) {
        shoot(&folder, scene);
    }
}

fn shoot(folder: &str, scene: &str) {
    let mut parts = scene.split('+');
    let mut words = parts.next().unwrap().split(':');
    let presses: Vec<&str> = parts.collect();
    let (fixture, tab) = words.next().unwrap().split_once('@').unwrap();
    let tab = Tab::ALL
        .into_iter()
        .find(|it| it.name() == tab)
        .unwrap_or_default();
    let (mut languages, mut schemes) = (vec![], vec![]);
    let (mut size, mut tall, mut scale, mut hold) = ((1280., 800.), false, 1., false);
    let (mut refuse, mut update) = (false, false);
    for word in words {
        match word {
            "ko" => languages.push(Language::Ko),
            "en" => languages.push(Language::En),
            "light" => schemes.push(Scheme::Light),
            "dark" => schemes.push(Scheme::Dark),
            "tall" => tall = true,
            "x2" => scale = 2.,
            "hold" => hold = true,
            "refuse" => refuse = true,
            "update" => update = true,
            _ => {
                let (width, height) = word.split_once('x').expect("a size");
                size = (width.parse().unwrap(), height.parse().unwrap());
            }
        }
    }
    if languages.is_empty() {
        languages = vec![Language::Ko, Language::En];
    }
    if schemes.is_empty() {
        schemes = vec![Scheme::Light, Scheme::Dark];
    }
    for language in languages {
        for &scheme in &schemes {
            let open = |size: (f32, f32)| {
                let mut scene = Scene::fixture(fixture, language, Skin::Pedal)
                    .tab(tab)
                    .size(size.0, size.1);
                scene.scheme = scheme;
                scene.scale = scale;
                scene.hold = hold;
                if update {
                    scene.autostart = Some(true);
                    scene.update.ready = Some("0.16.0".to_owned());
                }
                let mut stage = Stage::open(scene, skin_pedal::view);
                if refuse {
                    stage.refuse(UserError {
                        message: ssr_i18n::supervisor::diagnostic_recording_unavailable(language)
                            .to_owned(),
                        next: NextAction::None,
                    });
                }
                for press in &presses {
                    match press.split_at(1) {
                        ("^", handle) => stage.hover(handle),
                        ("~", handle) => stage.focus(handle),
                        ("_", handle) => hold_down(&mut stage, handle),
                        _ => stage.click(press),
                    }
                }
                stage
            };
            let mut stage = open(size);
            let (_, below) = stage.overflow();
            if tall && below > 0. {
                stage = open((size.0, size.1 + below));
            }
            let picture = stage.picture().unwrap();
            let name = format!(
                "{}{}.{}.{}{}.png",
                fixture,
                if tab == Tab::Status {
                    String::new()
                } else {
                    format!("-{}", tab.name())
                } + &presses
                    .iter()
                    .map(|it| format!("+{it}"))
                    .collect::<String>(),
                if language == Language::Ko { "ko" } else { "en" },
                if scheme == Scheme::Dark {
                    "dark"
                } else {
                    "light"
                },
                if size == (1280., 800.) {
                    String::new()
                } else {
                    format!(".{}x{}", size.0, size.1)
                },
            );
            picture
                .save(std::path::Path::new(folder).join(name))
                .unwrap();
        }
    }
}

/// The left button, held down on a control.
fn hold_down(stage: &mut Stage, handle: &str) {
    let position = stage.find(handle).unwrap().bounds().center();
    stage.hover(handle);
    stage.screen(|_, cx| {
        cx.defer(move |cx| {
            let window = cx.windows()[0];
            window
                .update(cx, |_, window, cx| {
                    window.dispatch_event(
                        PlatformInput::MouseDown(MouseDownEvent {
                            position,
                            button: MouseButton::Left,
                            click_count: 1,
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.refresh();
                })
                .unwrap();
        });
    });
    stage.settle();
}
