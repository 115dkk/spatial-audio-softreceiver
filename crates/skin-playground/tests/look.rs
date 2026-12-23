#![forbid(unsafe_code)]

//! What the playground lays over the console, in both languages, both palettes
//! and the windows it changes in. With `SSR_LOOK=<dir>` the pictures are kept
//! there; `SSR_LOOK_SCENE` and `SSR_LOOK_AS` (`ko.light`) name the ones wanted.

use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::{AnyView, App, Entity, Window};
use screen_kit::Screen;
use screen_kit::stage::{Scene, Stage};
use screen_model::Tab;
use ssr_types::app::{Language, Skin};

enum Do {
    Click(&'static str),
    Hover(&'static str),
    Focus(&'static str),
    Press(&'static str),
    /// Lets an intent's answer land.
    Wait,
}

struct Look {
    name: &'static str,
    fixture: &'static str,
    tab: Tab,
    size: (f32, f32),
    skin: Skin,
    steps: &'static [Do],
}

const fn look(name: &'static str, fixture: &'static str, tab: Tab) -> Look {
    Look {
        name,
        fixture,
        tab,
        size: (1280., 800.),
        skin: Skin::Playground,
        steps: &[],
    }
}

impl Look {
    const fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }
    const fn over(mut self, skin: Skin) -> Self {
        self.skin = skin;
        self
    }
    const fn steps(mut self, steps: &'static [Do]) -> Self {
        self.steps = steps;
        self
    }
}

use Do::{Click, Focus, Hover, Press, Wait};
use Tab::{Profile, Settings, Status, Upmix};

const RATING: &[Do] = &[
    Click("nav-profile"),
    Click("playground-close"),
    Click("nav-settings"),
];

const LOOKS: &[Look] = &[
    look("running", "running", Status),
    look("ready", "ready", Status),
    look("ready-whole", "ready", Status).size(1280., 960.),
    look("ready-1920", "ready", Status).size(1920., 1080.),
    look("ready-960", "ready", Status).size(960., 640.),
    look("settings-960", "running", Settings).size(960., 640.),
    look("settings-1920", "running", Settings).size(1920., 1080.),
    look("ready-720", "ready", Status).size(720., 480.),
    look("menu-720", "running", Settings)
        .size(720., 480.)
        .steps(&[Click("cn-menu")]),
    look("menu-720x800", "running", Settings)
        .size(720., 960.)
        .steps(&[Click("cn-menu")]),
    look("profile", "ready-speakers", Profile),
    look("upmix", "ready-upmix", Upmix),
    look("settings", "running", Settings),
    look("setup", "setup-welcome", Status),
    look("faulted", "faulted", Status),
    look("quit", "quit", Status),
    look("beg", "running", Status).steps(&[Click("nav-upmix")]),
    look("beg-720", "running", Status)
        .size(720., 480.)
        .steps(&[Click("cn-menu"), Click("nav-upmix")]),
    look("star", "ready", Status).steps(&[Click("nav-profile")]),
    look("rating", "ready", Status).steps(RATING),
    look("rating-lit", "ready", Status).steps(&[
        Click("nav-profile"),
        Click("playground-close"),
        Click("nav-settings"),
        Hover("playground-star-4"),
    ]),
    look("rating-720", "ready", Status)
        .size(720., 480.)
        .steps(&[
            Click("cn-menu"),
            Click("nav-profile"),
            Click("playground-close"),
            Click("cn-menu"),
            Click("nav-settings"),
        ]),
    look("stay", "running", Settings).steps(&[Click("skin"), Click("skin-console")]),
    look("stay-720", "ready", Settings)
        .size(720., 480.)
        .steps(&[Focus("skin"), Press("space"), Click("skin-console")]),
    look("stay-1920", "running", Settings)
        .size(1920., 1080.)
        .steps(&[Click("skin"), Click("skin-console")]),
    look("stay-cross", "running", Settings).steps(&[
        Focus("skin"),
        Press("space"),
        Click("skin-console"),
        Focus("playground-close"),
    ]),
    look("offer", "running", Settings).steps(&[
        Click("skin"),
        Click("skin-console"),
        Click("playground-leave"),
    ]),
    look("offer-keys", "running", Settings).steps(&[
        Focus("skin"),
        Press("space"),
        Click("skin-console"),
        Focus("playground-leave"),
        Press("enter"),
    ]),
    look("used", "ready", Status).steps(&[Click("power"), Wait]),
    look("toasts", "ready", Status).steps(&[
        Click("pg-workspace"),
        Click("pg-account"),
        Click("power"),
        Wait,
        Click("playground-no"),
    ]),
    look("used-720", "ready", Status)
        .size(720., 480.)
        .steps(&[Click("power"), Wait]),
    look("finder", "ready", Status).steps(&[Click("cn-palette")]),
    look("warning-standard", "running", Settings)
        .over(Skin::Standard)
        .steps(&[Click("skin"), Click("skin-playground")]),
    look("warning-pedal", "running", Settings)
        .over(Skin::Pedal)
        .steps(&[Click("skin-playground")]),
    look("warning-console", "running", Settings)
        .over(Skin::Console)
        .steps(&[Click("skin"), Click("skin-playground")]),
];

fn show(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    skin_playground::hold_tips(cx, 11);
    screen::view(screen, window, cx).into()
}

fn open(look: &Look, language: Language, dark: bool) -> Stage {
    let mut scene = Scene::fixture(look.fixture, language, look.skin)
        .tab(look.tab)
        .size(look.size.0, look.size.1);
    if dark {
        scene = scene.dark();
    }
    let mut stage = Stage::open(scene, show);
    for step in look.steps {
        match step {
            Click(handle) => {
                // Tab scrolls to a control that is out of sight.
                if !stage.shows(handle) {
                    stage.focus(handle);
                }
                stage.click(handle);
            }
            Hover(handle) => stage.hover(handle),
            Focus(handle) => stage.focus(handle),
            Press(key) => stage.press(key),
            Wait => stage.wait(Duration::from_secs(1)),
        }
    }
    stage
}

#[test]
fn every_look_fits_its_window() {
    let keep = std::env::var_os("SSR_LOOK").map(PathBuf::from);
    let wanted = std::env::var("SSR_LOOK_SCENE").unwrap_or_default();
    let only: Vec<&str> = wanted.split(',').filter(|name| !name.is_empty()).collect();
    let variants = std::env::var("SSR_LOOK_AS").unwrap_or_default();
    for look in LOOKS {
        if !only.is_empty() && !only.contains(&look.name) {
            continue;
        }
        for (language, dark) in [
            (Language::Ko, false),
            (Language::En, true),
            (Language::En, false),
            (Language::Ko, true),
        ] {
            let name = format!(
                "{}.{}.{}",
                look.name,
                if language == Language::Ko { "ko" } else { "en" },
                if dark { "dark" } else { "light" }
            );
            if !variants.is_empty() && !variants.split(',').any(|it| name.ends_with(it)) {
                continue;
            }
            // Without pictures one palette is enough: nothing else differs.
            if keep.is_none() && dark {
                continue;
            }
            let mut stage = open(look, language, dark);
            let (right, _) = stage.overflow();
            assert!(right <= 0., "{name} runs {right} px over the right edge");
            let Some(dir) = &keep else { continue };
            stage
                .picture()
                .expect("a Vulkan driver draws the pictures")
                .save(dir.join(format!("{name}.png")))
                .unwrap();
        }
    }
}
