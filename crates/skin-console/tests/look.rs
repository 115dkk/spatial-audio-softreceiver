#![forbid(unsafe_code)]

//! Every state the gallery takes of this skin, laid out in both languages and
//! both palettes. With `SSR_LOOK=<dir>` the pictures are kept there, whole
//! pages at a time, and `SSR_LOOK_SCENE` names the ones wanted.

use std::path::PathBuf;

use screen_kit::stage::{Scene, Stage};
use screen_model::{Tab, UpdateState};
use ssr_types::app::{Language, Skin};

enum Do {
    Click(&'static str),
    Focus(&'static str),
}

struct Look {
    name: &'static str,
    fixture: &'static str,
    tab: Tab,
    size: (f32, f32),
    hold: bool,
    steps: &'static [Do],
}

const fn look(name: &'static str, tab: Tab) -> Look {
    Look {
        name,
        fixture: name,
        tab,
        size: (1280., 800.),
        hold: false,
        steps: &[],
    }
}

impl Look {
    const fn of(mut self, fixture: &'static str) -> Self {
        self.fixture = fixture;
        self
    }
    const fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }
    const fn steps(mut self, steps: &'static [Do]) -> Self {
        self.steps = steps;
        self
    }
    const fn hold(mut self) -> Self {
        self.hold = true;
        self
    }
}

use Do::{Click, Focus};
use Tab::{Profile, Settings, Status, Upmix};

const LOOKS: &[Look] = &[
    look("setup-welcome", Status),
    look("setup-apps-unsupported", Status),
    look("setup-apps-unsupported-old", Status),
    look("setup-choose-discard", Status),
    look("setup-choose-discard-empty", Status),
    look("setup-unsupported", Status),
    look("setup-not-test-signing", Status),
    look("setup-driver-not-installed", Status),
    look("setup-driver-installing", Status)
        .of("setup-driver-not-installed")
        .hold()
        .steps(&[Click("install")]),
    look("setup-driver-problem", Status),
    look("setup-driver-declined", Status),
    look("setup-reboot-required", Status),
    look("setup-choose-output", Status),
    look("setup-output-missing", Status),
    look("setup-choose-output-empty", Status),
    look("ready", Status),
    look("ready-outputs-open", Status)
        .of("ready")
        .steps(&[Click("outputs-toggle")]),
    look("ready-turning-on", Status)
        .of("ready")
        .hold()
        .steps(&[Click("power")]),
    look("ready-start-failed", Status),
    look("ready-output-renamed", Status),
    look("running", Status),
    look("running-reconnecting", Status),
    look("faulted", Status),
    look("ready-apps", Status),
    look("ready-apps-picker", Status)
        .of("ready-apps")
        .steps(&[Focus("capture-app-1")]),
    look("ready-apps-no-app", Status),
    look("ready-apps-not-running", Status),
    look("running-apps", Status),
    look("running-apps-waiting", Status),
    look("running-apps-exclusive", Status),
    look("running-apps-exclusive-settings", Settings).of("running-apps-exclusive"),
    look("ready-apps-settings", Settings).of("ready-apps"),
    look("running-apps-settings", Settings).of("running-apps"),
    look("ready-profile", Profile).of("ready"),
    look("ready-profile-headphones-tab", Profile)
        .of("ready")
        .steps(&[Click("profile-tab-headphones")]),
    look("ready-headphones-profile", Profile).of("ready-headphones"),
    look("ready-headphones-speakers-tab", Profile)
        .of("ready-headphones")
        .steps(&[Click("profile-tab-speakers")]),
    look("ready-speakers-profile", Profile).of("ready-speakers"),
    look("ready-layout-unsupported", Profile),
    look("running-speakers-profile", Profile).of("running-speakers"),
    look("ready-profile-file", Profile),
    look("ready-brir-unreadable", Profile),
    look("running-profile", Profile).of("running"),
    look("faulted-profile", Profile).of("faulted"),
    look("running-headphones-22-2", Profile),
    look("ready-headphones-24-1-10", Profile),
    look("ready-speakers-30-2", Profile),
    look("ready-upmix-default", Upmix).of("ready"),
    look("ready-upmix", Upmix),
    look("running-upmix", Upmix),
    look("running-upmix-fallback", Upmix),
    look("running-upmix-pass", Upmix),
    look("running-upmix-native-surround", Upmix),
    look("upmix-info-open", Upmix)
        .of("running-upmix-pass")
        .steps(&[Focus("upmix-info")]),
    look("ready-upmix-failed", Upmix),
    look("ready-upmix-profile-headphones", Profile)
        .of("ready-upmix")
        .steps(&[Click("profile-tab-headphones")]),
    look("ready-speakers-upmix-off", Profile),
    look("running-upmix-720x480", Upmix)
        .of("running-upmix")
        .size(720., 480.),
    look("running-upmix-fallback-status", Status).of("running-upmix-fallback"),
    look("running-upmix-native-surround-status", Status).of("running-upmix-native-surround"),
    look("running-asio-status", Status).of("running-asio"),
    look("running-asio-clock-fault-status", Status).of("running-asio-clock-fault"),
    look("running-asio-fault-status", Status).of("running-asio-fault"),
    look("running-asio-settings", Settings).of("running-asio"),
    look("ready-asio-off-settings", Settings).of("ready-asio-off"),
    look("ready-asio-24-1-10-settings", Settings).of("ready-asio-24-1-10"),
    look("running-asio-720x480", Status)
        .of("running-asio")
        .size(720., 480.),
    look("ready-settings", Settings).of("ready"),
    look("ready-settings-kernel-streaming", Settings).of("ready-kernel-streaming"),
    look("running-settings", Settings).of("running"),
    look("ready-settings-routing-unavailable", Settings).of("ready-routing-unavailable"),
    look("ready-settings-update-ready", Settings).of("ready"),
    look("quit", Status),
    look("running-960x640", Status)
        .of("running")
        .size(960., 640.),
    look("running-720x480", Status)
        .of("running")
        .size(720., 480.),
    look("running-1920x1080", Status)
        .of("running")
        .size(1920., 1080.),
    look("running-profile-1920x1080", Profile)
        .of("running")
        .size(1920., 1080.),
    look("running-profile-960x640", Profile)
        .of("running")
        .size(960., 640.),
    look("running-profile-720x480", Profile)
        .of("running")
        .size(720., 480.),
    look("running-headphones-22-2-status", Status).of("running-headphones-22-2"),
    look("running-headphones-22-2-720x480", Profile)
        .of("running-headphones-22-2")
        .size(720., 480.),
    look("ready-headphones-24-1-10-960x640", Profile)
        .of("ready-headphones-24-1-10")
        .size(960., 640.),
    look("ready-headphones-24-1-10-720x480", Profile)
        .of("ready-headphones-24-1-10")
        .size(720., 480.),
    look("ready-speakers-30-2-720x480", Profile)
        .of("ready-speakers-30-2")
        .size(720., 480.),
    look("ready-speakers-profile-720x480", Profile)
        .of("ready-speakers")
        .size(720., 480.),
    look("upmix-info-open-720x480", Upmix)
        .of("running-upmix-pass")
        .size(720., 480.)
        .steps(&[Focus("upmix-info")]),
    look("ready-settings-720x480", Settings)
        .of("ready")
        .size(720., 480.),
    look("setup-choose-output-720x480", Status)
        .of("setup-choose-output")
        .size(720., 480.),
    look("setup-welcome-720x480", Status)
        .of("setup-welcome")
        .size(720., 480.),
    look("running-apps-720x480", Status)
        .of("running-apps")
        .size(720., 480.),
    look("menu-open-720x480", Settings)
        .of("running")
        .size(720., 480.)
        .steps(&[Click("cn-menu")]),
    look("palette-open", Status)
        .of("ready")
        .steps(&[Click("cn-palette")]),
    look("running-asio-clock-fault-960x640", Status)
        .of("running-asio-clock-fault")
        .size(960., 640.),
    look("running-asio-clock-fault-720x480", Status)
        .of("running-asio-clock-fault")
        .size(720., 480.),
    look("faulted-720x480", Status)
        .of("faulted")
        .size(720., 480.),
    look("running-upmix-fallback-720x480", Upmix)
        .of("running-upmix-fallback")
        .size(720., 480.),
    look("palette-open-720x480", Settings)
        .of("running")
        .size(720., 480.)
        .steps(&[Click("cn-palette")]),
    look("errors-open", Status)
        .of("running")
        .steps(&[Click("errors-1"), Click("errors-2")]),
    look("history-read", Status)
        .of("running-reconnecting")
        .steps(&[Focus("history-output")]),
    look("apps-picker-open", Status)
        .of("ready-apps")
        .steps(&[Click("capture-app-1")]),
    look("skin-open", Settings)
        .of("ready")
        .steps(&[Click("skin")]),
];

fn open(look: &Look, language: Language, dark: bool, height: f32) -> Stage {
    let mut scene = Scene::fixture(look.fixture, language, Skin::Console)
        .tab(look.tab)
        .size(look.size.0, height);
    if dark {
        scene = scene.dark();
    }
    if look.hold {
        scene = scene.hold();
    }
    if look.name.contains("update-ready") {
        scene.autostart = Some(true);
        scene.update = UpdateState {
            current: "0.15.0".to_owned(),
            ready: Some("0.16.0".to_owned()),
        };
    }
    let mut stage = Stage::open(scene, |screen, window, cx| {
        skin_console::hold_clock(cx, 12, 3);
        skin_console::view(screen, window, cx)
    });
    for step in look.steps {
        match step {
            Click(handle) => {
                // Tab scrolls to a control that is out of sight.
                if !stage.shows(handle) {
                    stage.focus(handle);
                }
                stage.click(handle);
            }
            Focus(handle) => stage.focus(handle),
        }
    }
    stage
}

#[test]
fn every_look_fits_its_window() {
    let keep = std::env::var_os("SSR_LOOK").map(PathBuf::from);
    let wanted = std::env::var("SSR_LOOK_SCENE").unwrap_or_default();
    let only: Vec<&str> = wanted.split(',').filter(|name| !name.is_empty()).collect();
    let in_view = std::env::var_os("SSR_LOOK_WINDOW").is_some();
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
            let mut stage = open(look, language, dark, look.size.1);
            let (right, below) = stage.overflow();
            assert!(right <= 0., "{name} runs {right} px over the right edge");
            let Some(dir) = &keep else { continue };
            if below > 0. && !in_view {
                stage = open(look, language, dark, (look.size.1 + below).ceil());
            }
            stage
                .picture()
                .expect("a Vulkan driver draws the pictures")
                .save(dir.join(format!("{name}.png")))
                .unwrap();
        }
    }
}
