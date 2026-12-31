#![forbid(unsafe_code)]

//! An output that Windows left without sound (ADR 0051) is told on every
//! skin, and its format goes back only when the button is pressed.

use screen_kit::stage::{Asked, Scene, Stage};
use screen_model::Tab;
use ssr_types::app::{EntranceKind, Intent, Language, Skin};

const SKINS: [Skin; 4] = [Skin::Standard, Skin::Pedal, Skin::Console, Skin::Playground];

fn open(scene: Scene) -> Stage {
    Stage::open(scene.size(1280., 1600.), |screen, window, cx| {
        skin_console::hold_clock(cx, 12, 0);
        skin_playground::hold_tips(cx, 0);
        screen::view(screen, window, cx).into()
    })
}

/// The console keeps its one line for what is wrong and what to do.
fn button(skin: Skin) -> &'static str {
    match skin {
        Skin::Standard | Skin::Pedal => "silent-restore-0",
        Skin::Console | Skin::Playground => "health-action",
    }
}

#[test]
fn every_skin_tells_why_and_puts_the_format_back_when_asked() {
    for skin in SKINS {
        for language in [Language::Ko, Language::En] {
            for fixture in ["ready-silent", "running-silent"] {
                let text = &ssr_i18n::screen_text(language, skin).silent;
                let mut stage = open(Scene::fixture(fixture, language, skin).tab(Tab::Status));
                // A line that wraps is heard whole as well.
                let why = text.detail.split('.').next().unwrap();
                assert!(
                    stage.says(why),
                    "{skin:?} {language:?} {fixture}: no reason"
                );
                assert!(
                    stage.asked().is_empty(),
                    "{skin:?} {fixture}: asked for nothing yet"
                );
                stage.click(button(skin));
                let asked = stage.asked();
                assert!(
                    matches!(asked[..], [Asked::Intent(Intent::RestoreFormat(0))]),
                    "{skin:?} {fixture}: {asked:?}"
                );
            }
        }
    }
}

/// The sound of apps does not pass through the outputs.
#[test]
fn it_is_not_told_while_the_sound_is_taken_from_apps() {
    for skin in SKINS {
        let mut scene = Scene::fixture("ready-silent", Language::Ko, skin).tab(Tab::Status);
        scene.snapshot.entrance = EntranceKind::AppSound;
        let stage = open(scene);
        let title = (ssr_i18n::screen_text(Language::Ko, skin).silent.title)(&"");
        assert!(!stage.says(&title), "{skin:?}");
    }
}
