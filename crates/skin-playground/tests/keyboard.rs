#![forbid(unsafe_code)]

//! The playground from the keyboard: its parts are reached, a dialog keeps
//! the focus while it is open, Enter does one thing once, and the focus goes
//! back where it was.

use std::time::Duration;

use gpui_kit::{AnyView, App, Entity, Window};
use screen_kit::stage::{Asked, Scene, Stage};
use screen_kit::{Link, Screen};
use screen_model::Tab;
use ssr_types::app::{Intent, Language, Skin};

fn show(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    skin_playground::hold_tips(cx, 7);
    screen::view(screen, window, cx).into()
}

fn stage(fixture: &str, skin: Skin, tab: Tab) -> Stage {
    Stage::open(Scene::fixture(fixture, Language::Ko, skin).tab(tab), show)
}

/// The words on the window now. The skin holds some of them together with a
/// space that does not break.
fn says(stage: &mut Stage, words: &str) -> bool {
    stage.listen_again();
    let mut heard = stage.heard().into_iter();
    heard.any(|line| line.replace('\u{a0}', " ").contains(words))
}

fn has_focus(stage: &mut Stage, handle: &str) -> bool {
    stage
        .find(handle)
        .is_some_and(|it| it.try_focused() == Ok(Some(true)))
}

#[test]
fn its_own_parts_are_reached_with_tab() {
    let mut stage = stage("ready", Skin::Playground, Tab::Status);
    for handle in [
        "pg-workspace",
        "nav-upmix",
        "pg-beg",
        "cn-palette",
        "pg-account",
        "power",
        "pg-tip-next",
        "outputs-toggle",
    ] {
        stage.focus(handle);
    }
    stage.focus("pg-beg");
    stage.press("enter");
    assert_eq!(stage.asked(), [Asked::Link(Link::Sponsors)]);
}

#[test]
fn a_favour_holds_the_keyboard_and_gives_it_back() {
    let mut stage = stage("ready", Skin::Playground, Tab::Status);
    stage.focus("nav-profile");
    stage.press("enter");
    assert!(stage.shows("playground-yesno"));
    assert!(
        has_focus(&mut stage, "playground-yes"),
        "the loud one first"
    );
    // Round and round, and never out of it.
    for _ in 0..2 {
        for handle in ["playground-no", "playground-close", "playground-yes"] {
            stage.press("tab");
            assert!(has_focus(&mut stage, handle), "{handle}");
        }
    }
    stage.press("shift-tab");
    assert!(has_focus(&mut stage, "playground-close"));
    // The palette stays shut under it.
    stage.press("ctrl-k");
    assert!(stage.find("cn-finder").is_none());
    stage.press("escape");
    assert!(stage.find("playground-yesno").is_none());
    assert!(has_focus(&mut stage, "nav-profile"));

    // Enter presses the button that has the focus, not the dialog's first.
    stage.focus("nav-settings");
    stage.press("enter");
    assert!(has_focus(&mut stage, "playground-later"));
    stage.focus("playground-star-2");
    // The keyboard lights the stars as the pointer does.
    assert!(says(&mut stage, "그저 그래요"));
    assert!(!says(&mut stage, "최고예요!"));
    assert_eq!(
        stage.find("playground-star-2").unwrap().label(),
        Some("별 2개, 그저 그래요")
    );
    stage.press("enter");
    assert_eq!(stage.asked(), [Asked::Link(Link::Repo)]);
    assert!(says(&mut stage, "별 2개 감사합니다!"));
    assert!(has_focus(&mut stage, "nav-settings"));
}

#[test]
fn with_nothing_focused_before_the_keyboard_still_leads_somewhere() {
    let mut stage = stage("ready", Skin::Playground, Tab::Status);
    stage.click("nav-upmix");
    stage.press("escape");
    stage.press("tab");
    stage.focus("power");
    stage.press("ctrl-k");
    assert!(stage.shows("cn-finder"));
    // A page opened from the palette asks as any other.
    stage.input("설정(으)로");
    stage.press("enter");
    assert!(stage.find("cn-finder").is_none());
    assert!(stage.shows("playground-yesno"));
    stage.press("escape");
    assert!(has_focus(&mut stage, "power"));
}

#[test]
fn a_favour_may_come_while_the_palette_is_open() {
    let mut stage = stage("ready", Skin::Playground, Tab::Status);
    stage.focus("power");
    stage.press("enter");
    stage.press("ctrl-k");
    assert!(stage.shows("cn-finder"));
    stage.wait(Duration::from_secs(1));
    assert!(stage.shows("playground-yesno"));
    stage.press("escape");
    assert!(stage.find("playground-yesno").is_none());
    assert!(stage.shows("cn-finder"), "one at a time");
    stage.press("escape");
    assert!(stage.find("cn-finder").is_none());
    assert_eq!(stage.sent(), [Intent::Enable]);
}

#[test]
fn leaving_by_the_keyboard_takes_two_presses_and_not_one() {
    for key in ["enter", "space"] {
        let mut stage = stage("ready", Skin::Playground, Tab::Settings);
        stage.focus("skin");
        stage.press("space");
        stage.click("skin-console");
        assert!(has_focus(&mut stage, "playground-remain"));
        stage.focus("playground-leave");
        stage.press(key);
        assert!(stage.shows("playground-offer"), "{key}");
        assert_eq!(stage.sent(), [], "{key}");
        // Held down or pressed again at once, the key means staying.
        assert!(has_focus(&mut stage, "playground-remain"));
        stage.focus("playground-leave");
        stage.press(key);
        assert_eq!(stage.sent(), [Intent::SetSkin(Skin::Console)], "{key}");
    }

    let mut stage = stage("ready", Skin::Playground, Tab::Settings);
    stage.focus("skin");
    stage.press("space");
    stage.click("skin-console");
    stage.press("enter");
    assert!(stage.find("playground-stay").is_none());
    assert_eq!(stage.sent(), []);
    assert!(has_focus(&mut stage, "skin"));
}

#[test]
fn the_warning_comes_before_the_playground_over_every_other_skin_every_time() {
    for skin in [Skin::Standard, Skin::Pedal, Skin::Console] {
        let mut stage = stage("ready", skin, Tab::Settings);
        let choose = |stage: &mut Stage| {
            // A pedal has every skin on one switch.
            if !stage.shows("skin-playground") {
                stage.click("skin");
            }
            stage.click("skin-playground");
            assert!(stage.shows("playground-warning"), "{skin:?}");
            assert_eq!(stage.sent(), [], "{skin:?}");
        };
        for close in ["button", "escape", "page", "enter"] {
            choose(&mut stage);
            assert!(has_focus(&mut stage, "skin-warning-no"), "{skin:?}");
            match close {
                "button" => stage.click("skin-warning-no"),
                "page" => stage.click_at(20., 780.),
                key => stage.press(key),
            }
            assert!(
                stage.find("playground-warning").is_none(),
                "{skin:?} {close}"
            );
            assert_eq!(stage.sent(), [], "{skin:?} {close}");
        }
        choose(&mut stage);
        stage.press("tab");
        assert!(has_focus(&mut stage, "skin-warning-yes"));
        stage.press("tab");
        assert!(has_focus(&mut stage, "skin-warning-no"));
        stage.focus("skin-warning-yes");
        stage.press("enter");
        assert_eq!(
            stage.sent(),
            [Intent::SetSkin(Skin::Playground)],
            "{skin:?}"
        );
        assert!(stage.find("playground-warning").is_none());
    }
}

fn scrolled(stage: &mut Stage) -> f32 {
    -stage.screen(|screen, _| f32::from(screen.page().offset().y))
}

/// In the app the keyboard begins on the root view, around the page.
#[test]
fn the_keys_scroll_the_page_and_not_under_a_question() {
    let keys = ["pagedown", "down", "end", "pageup", "home", "shift-space"];
    for skin in [Skin::Console, Skin::Playground] {
        let mut stage = stage("ready", skin, Tab::Settings);
        stage.press("space");
        let at = scrolled(&mut stage);
        assert!(at > 0., "{skin:?}");
        stage.press("shift-space");
        assert_eq!(scrolled(&mut stage), 0., "{skin:?}");
        stage.press("space");

        // Between the two skins there is a question either way.
        let to = match skin {
            Skin::Playground => Skin::Console,
            _ => Skin::Playground,
        };
        stage.screen(|screen, cx| screen.send(Intent::SetSkin(to), cx));
        for key in keys {
            stage.press(key);
            assert_eq!(scrolled(&mut stage), at, "{skin:?}, {key}");
        }
        assert_eq!(stage.sent(), [], "{skin:?}");
        stage.press("escape");
        stage.press("home");
        assert_eq!(scrolled(&mut stage), 0., "{skin:?}");
    }

    let mut stage = stage("ready", Skin::Playground, Tab::Status);
    stage.screen(|screen, cx| screen.view(|view| view.tab = Tab::Settings, cx));
    assert!(stage.shows("playground-later") || stage.shows("playground-close"));
    for key in keys {
        stage.press(key);
        assert_eq!(scrolled(&mut stage), 0., "a favour, {key}");
    }
    stage.press("escape");
    stage.press("pagedown");
    assert!(scrolled(&mut stage) > 0.);
}
