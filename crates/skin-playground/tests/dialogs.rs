#![forbid(unsafe_code)]

//! The way out of every dialog is in sight in the smallest window the app has,
//! in both languages, and the noise neither hides a page nor outlives the app.

use std::time::Duration;

use gpui_kit::{AnyView, App, Entity, Window, px};
use screen_kit::Screen;
use screen_kit::stage::{Scene, Stage};
use screen_model::Tab;
use ssr_i18n::{playground_text, screen_text};
use ssr_types::app::{Intent, Language, Skin};

/// The smallest window of the app, one in between, and the usual one.
const WINDOWS: [(f32, f32); 3] = [(720., 480.), (960., 640.), (1280., 800.)];

fn show(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    skin_playground::hold_tips(cx, 7);
    screen::view(screen, window, cx).into()
}

fn scene(fixture: &str, language: Language, skin: Skin) -> Scene {
    Scene::fixture(fixture, language, skin).tab(Tab::Settings)
}

fn is_hangul(char: char) -> bool {
    matches!(u32::from(char), 0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF)
}

/// The window's words now, the spaces that do not break as plain ones.
fn heard(stage: &mut Stage) -> Vec<String> {
    stage.listen_again();
    let lines = stage.heard().into_iter();
    lines.map(|line| line.replace('\u{a0}', " ")).collect()
}

/// `dialog` is open with all of `buttons` in the window, and an English one
/// has no Hangul.
fn has_its_ways_out(
    stage: &mut Stage,
    dialog: &str,
    buttons: &[&str],
    (width, height): (f32, f32),
    language: Language,
) {
    for handle in [dialog].iter().chain(buttons) {
        let at = format!("{handle} of {dialog} in {language:?} at {width}x{height}");
        let found = stage.find(handle).unwrap_or_else(|| panic!("no {at}"));
        let bounds = found.bounds();
        assert!(found.visible(), "{at}");
        assert!(bounds.left() >= px(0.) && bounds.top() >= px(0.), "{at}");
        assert!(
            bounds.right() <= px(width) && bounds.bottom() <= px(height),
            "{at}: {bounds:?}"
        );
    }
    if language == Language::En {
        for line in heard(stage) {
            assert!(!line.contains(is_hangul), "{dialog}: {line}");
        }
    }
}

#[test]
fn every_dialog_fits_the_smallest_window_with_its_ways_out() {
    for language in [Language::Ko, Language::En] {
        for window in WINDOWS {
            let fits = |stage: &mut Stage, dialog: &str, buttons: &[&str]| {
                has_its_ways_out(stage, dialog, buttons, window, language);
            };
            let ready = scene("ready", language, Skin::Playground).size(window.0, window.1);
            let mut stage = Stage::open(ready, show);
            // The longest name there is of each kind.
            for (intent, dialog, buttons) in [
                (
                    Intent::StartDiagnosticRecording,
                    "playground-beg",
                    ["playground-give", "playground-starve"],
                ),
                (
                    Intent::SetAsioSystemAttenuation(12.),
                    "playground-yesno",
                    ["playground-yes", "playground-no"],
                ),
                (
                    Intent::ClearCorrection,
                    "playground-stars",
                    ["playground-star-5", "playground-later"],
                ),
            ] {
                stage.screen(|screen, cx| screen.send(intent, cx));
                stage.wait(Duration::from_secs(1));
                fits(&mut stage, dialog, &buttons);
                fits(&mut stage, dialog, &["playground-close"]);
                stage.click("playground-close");
            }
            stage.screen(|screen, cx| screen.send(Intent::SetSkin(Skin::Console), cx));
            for dialog in ["playground-stay", "playground-offer"] {
                let buttons = ["playground-remain", "playground-leave", "playground-close"];
                fits(&mut stage, dialog, &buttons);
                stage.click("playground-leave");
            }

            let console = scene("ready", language, Skin::Console).size(window.0, window.1);
            let mut stage = Stage::open(console, show);
            stage.screen(|screen, cx| screen.send(Intent::SetSkin(Skin::Playground), cx));
            let buttons = ["skin-warning-no", "skin-warning-yes"];
            fits(&mut stage, "playground-warning", &buttons);
        }
    }
}

#[test]
fn only_four_controls_are_pro() {
    let mut stage = Stage::open(
        scene("ready", Language::Ko, Skin::Playground)
            .tab(Tab::Status)
            .size(1280., 3600.),
        show,
    );
    let mut wears = |tab, handle: &str| {
        stage.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
        if stage.find("playground-close").is_some() {
            stage.click("playground-close");
        }
        assert!(stage.shows(handle), "{handle}");
        let Some(chip) = stage.find(&format!("pro-{handle}")) else {
            return false;
        };
        // Inside its control, so a press on it is a press on the control.
        let control = stage.find(handle).unwrap().bounds();
        assert!(control.contains(&chip.bounds().center()), "{handle}");
        true
    };
    for (tab, handle) in [
        (Tab::Status, "nav-upmix"),
        (Tab::Status, "outputs-toggle"),
        (Tab::Profile, "profile-tab-speakers"),
        (Tab::Settings, "record"),
    ] {
        assert!(wears(tab, handle), "{handle}");
    }
    for (tab, handle) in [
        (Tab::Status, "nav-status"),
        (Tab::Status, "nav-profile"),
        (Tab::Status, "nav-settings"),
        (Tab::Status, "power"),
        (Tab::Profile, "profile-tab-headphones"),
        (Tab::Settings, "skin"),
    ] {
        assert!(!wears(tab, handle), "{handle}");
    }
}

#[test]
fn quitting_puts_everything_away() {
    let mut stage = Stage::open(scene("ready", Language::Ko, Skin::Playground), show);
    stage.click("power");
    stage.wait(Duration::from_secs(1));
    assert!(stage.shows("playground-yesno") && stage.shows("playground-toasts"));
    let mut closed = screen_fixtures::snapshot("quit", Language::Ko).unwrap();
    closed.skin = Skin::Playground;
    stage.screen(|screen, cx| screen.show(closed, cx));
    for handle in ["playground-yesno", "playground-toasts", "tip", "pg-beg"] {
        assert!(stage.find(handle).is_none(), "{handle}");
    }
}

#[test]
fn the_cards_leave_the_sidebar_its_pages_and_whole_names() {
    for language in [Language::Ko, Language::En] {
        let mut stage = Stage::open(
            scene("running", language, Skin::Playground).size(960., 640.),
            show,
        );
        for tab in Tab::ALL {
            stage.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
            if stage.find("playground-close").is_some() {
                stage.click("playground-close");
            }
            for page in Tab::ALL {
                let handle = format!("nav-{}", page.name());
                assert!(
                    stage.shows(&handle),
                    "{handle} on {tab:?} in {language:?}: a page nobody would look for"
                );
            }
            // The names of the page's sections are longer than the console's.
            let t = screen_text(language, Skin::Playground);
            for line in heard(&mut stage) {
                let begun = line.trim_end_matches('…');
                // A letter or two is only a layout trying its least width.
                let cut = begun != line && begun.chars().count() > 3;
                for name in [
                    t.profile.map_title,
                    t.settings.platform,
                    t.console.kpi_title,
                ] {
                    assert!(!(cut && name.starts_with(begun)), "{line}");
                }
            }
        }
    }
}

/// 법칙 5: a tip is true. These are the ones about this very screen.
#[test]
fn what_the_tips_say_of_the_palette_is_so() {
    for (language, words) in [(Language::Ko, "멈추기"), (Language::En, "breather")] {
        let tips = playground_text(language).tips;
        assert!(tips.iter().any(|tip| tip.contains(words)));
        let mut stage = Stage::open(
            scene("running", language, Skin::Playground).tab(Tab::Status),
            show,
        );
        stage.press("ctrl-k");
        assert!(stage.shows("cn-finder"));
        stage.press("ctrl-k");
        assert!(stage.find("cn-finder").is_none(), "pressed again it closes");
        stage.press("ctrl-k");
        stage.input(words);
        stage.press("enter");
        assert_eq!(stage.sent(), [Intent::Disable], "{language:?}");
    }
}
