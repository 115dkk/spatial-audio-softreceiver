#![forbid(unsafe_code)]

use screen_kit::stage::{Scene, Stage};
use ssr_types::app::{Language, NextAction, Skin, UserError};

#[test]
fn another_skin_takes_over_without_a_new_window() {
    let scene = Scene::fixture("ready", Language::Ko, Skin::Standard);
    let mut stage = Stage::open(scene, |screen, window, cx| {
        screen::view(screen, window, cx).into()
    });
    for skin in [Skin::Pedal, Skin::Console, Skin::Playground, Skin::Standard] {
        let next = Scene::fixture("ready", Language::En, skin).snapshot;
        stage.screen(|screen, cx| screen.show(next, cx));
        stage.listen_again();
        assert!(stage.says("Spatial SoftReceiver"), "{skin:?}");
    }
}

/// A control that goes while it has the keyboard, such as a band's, must not
/// take Tab with it.
#[test]
fn tab_works_after_the_focused_control_is_gone() {
    for skin in [Skin::Standard, Skin::Pedal, Skin::Console, Skin::Playground] {
        let mut scene = Scene::fixture("ready", Language::Ko, skin);
        scene.snapshot.error = Some(UserError {
            message: "Windows를 다시 시작하십시오.".to_owned(),
            next: NextAction::Reboot,
        });
        let mut stage = Stage::open(scene, |screen, window, cx| {
            screen::view(screen, window, cx).into()
        });
        // The console has the band's action in its health line.
        let action = match skin {
            Skin::Standard | Skin::Pedal => "banner-0",
            Skin::Console | Skin::Playground => "health-action",
        };
        stage.focus(action);
        let next = Scene::fixture("ready", Language::Ko, skin).snapshot;
        stage.screen(|screen, cx| screen.show(next, cx));
        assert!(stage.find(action).is_none(), "{skin:?}");
        stage.focus("power");
    }
}
