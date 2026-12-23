#![forbid(unsafe_code)]

//! 법칙 1: whatever is reached on the console is reached here by the same
//! handles, and asks the shell for the same thing.

use std::collections::BTreeSet;
use std::time::Duration;

use gpui_kit::{AnyView, App, Entity, Window};
use screen_kit::Screen;
use screen_kit::stage::{Asked, Scene, Stage};
use screen_model::Tab::{self, Profile, Settings, Status, Upmix};
use ssr_types::app::{Language, Skin};

enum Do {
    Click(&'static str),
    /// From a list that opens.
    Choose(&'static str, &'static str),
    /// One step on a slider.
    Step(&'static str),
}

use Do::{Choose, Click, Step};

/// A state, a page and what to do on it, one after another.
const RUNS: &[(&str, Tab, &[Do])] = &[
    ("setup-welcome", Status, &[Click("entrance-driver")]),
    ("setup-welcome", Status, &[Click("entrance-app-sound")]),
    ("setup-not-test-signing", Status, &[Click("recheck")]),
    ("setup-driver-not-installed", Status, &[Click("install")]),
    ("setup-choose-output", Status, &[Click("output-0")]),
    ("setup-choose-discard", Status, &[Click("discard-0")]),
    ("faulted", Status, &[Click("health-action"), Click("power")]),
    ("running", Status, &[Click("power")]),
    (
        "ready",
        Status,
        &[Click("outputs-toggle"), Click("status-output-0")],
    ),
    (
        "ready-apps-no-app",
        Status,
        &[Choose("capture-app-1", "game.exe")],
    ),
    (
        "ready-headphones",
        Profile,
        &[
            Step("gain"),
            Click("brir-folder"),
            Click("brir-file"),
            Click("profile-tab-speakers"),
            Click("correction-import"),
            Choose("speaker-layout", "5.1"),
            Click("use-speakers"),
        ],
    ),
    ("ready-speakers", Profile, &[Click("correction-clear")]),
    ("running", Profile, &[Click("direction-1")]),
    (
        "running-upmix",
        Upmix,
        &[
            Click("upmixer-0-plugin"),
            Click("plugin-folder-1"),
            Click("plugin-file-1"),
            Click("plugin-editor-1"),
            Click("upmix-apply-headphones"),
        ],
    ),
    (
        "running",
        Settings,
        &[
            Choose("routing-rule-browser.exe", "music"),
            Click("routing-remove-player.exe"),
        ],
    ),
    (
        "ready-apps",
        Settings,
        &[Click("app-capture-exclusive"), Click("settings-discard-1")],
    ),
    (
        "ready",
        Settings,
        &[
            Click("autostart"),
            Choose("language", "en"),
            Choose("entrance", "app_sound"),
            Choose("output-path", "kernel_streaming"),
            Choose("asio-layout", "7.1"),
            Step("asio-attenuation"),
            Click("asio-enabled"),
            Click("routing-enabled"),
            Click("record"),
        ],
    ),
];

fn show(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    skin_playground::hold_tips(cx, 7);
    screen::view(screen, window, cx).into()
}

/// What each thing done asked of the shell.
fn asks(fixture: &str, tab: Tab, skin: Skin, run: &[Do]) -> Vec<Vec<Asked>> {
    let scene = Scene::fixture(fixture, Language::Ko, skin).tab(tab);
    let mut stage = Stage::open(scene.size(1280., 3600.), show);
    run.iter()
        .map(|step| {
            stage.will_pick("C:/picked");
            match step {
                Click(handle) => stage.click(handle),
                Choose(list, option) => {
                    stage.click(list);
                    stage.click(&format!("{list}-{option}"));
                }
                Step(slider) => {
                    stage.focus(slider);
                    stage.press("right");
                }
            }
            stage.wait(Duration::from_secs(1));
            // Asked for a favour or not, what was done is done.
            if stage.find("playground-close").is_some() {
                stage.press("escape");
            }
            stage.asked()
        })
        .collect()
}

#[test]
fn the_same_handles_ask_for_the_same_things_as_on_the_console() {
    let mut kinds = BTreeSet::new();
    for (fixture, tab, run) in RUNS {
        let console = asks(fixture, *tab, Skin::Console, run);
        assert_eq!(
            asks(fixture, *tab, Skin::Playground, run),
            console,
            "{fixture} {tab:?}"
        );
        for asked in console.into_iter().flatten() {
            if let Asked::Intent(intent) = asked {
                let said = format!("{intent:?}");
                let name = said.split(['(', ' ']).next().unwrap_or_default();
                kinds.insert(name.to_owned());
            }
        }
    }
    // Every kind but three: choosing a skin is asked about first, the tray
    // quits, and no skin sends BeginSetup.
    assert_eq!(kinds.len(), 29, "{kinds:?}");
}
