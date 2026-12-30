#![forbid(unsafe_code)]

//! Every state on every face it has, in both languages: nothing panics, the
//! English box has no Korean on it, and nothing runs off to the right.

use screen_kit::model::Tab;
use screen_kit::stage::{Scene, Stage};
use ssr_types::app::{Language, Phase, Skin, Snapshot};

fn is_korean(char: char) -> bool {
    matches!(char, '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' | '\u{AC00}'..='\u{D7AF}')
}

fn fixture(name: &str, language: Language) -> Snapshot {
    let mut snapshot = screen_fixtures::snapshot(name, language).unwrap();
    snapshot.skin = Skin::Pedal;
    snapshot
}

/// One stage for all of them; a window for each would take minutes.
fn walk(size: (f32, f32), dark: bool, manual: bool) {
    for language in [Language::Ko, Language::En] {
        let first = Scene::new(fixture("ready", language)).size(size.0, size.1);
        let first = if dark { first.dark() } else { first };
        let mut stage = Stage::open(first, skin_pedal::view);
        if manual {
            stage.click("manual");
        }
        for name in screen_fixtures::NAMES {
            let snapshot = fixture(name, language);
            let tabbed = matches!(
                snapshot.phase,
                Phase::Ready | Phase::Running | Phase::Faulted
            );
            stage.screen(|screen, cx| screen.show(snapshot, cx));
            for tab in Tab::ALL.into_iter().take(if tabbed { 4 } else { 1 }) {
                stage.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
                stage.listen_again();
                let at = format!("{name}, {tab:?}, {language:?}, {size:?}");
                assert_eq!(stage.overflow().0, 0., "{at} runs off to the right");
                let heard = stage.heard();
                assert!(heard.len() > 8, "{at} has next to nothing on it");
                let korean = heard.iter().find(|line| line.chars().any(is_korean));
                match language {
                    Language::En => assert_eq!(korean, None, "{at}"),
                    Language::Ko => assert!(korean.is_some(), "{at}"),
                }
                assert_eq!(
                    stage.find("page").unwrap().role(),
                    Some(if tabbed {
                        gpui_kit::Role::TabPanel
                    } else {
                        gpui_kit::Role::Main
                    }),
                    "{at}"
                );
            }
        }
    }
}

/// At the usual size a setup step stands whole, and so does the status face
/// of a box that is off: nothing on them is worth a scroll.
#[test]
fn a_box_that_is_off_needs_no_scroll() {
    let mut long = Vec::new();
    for language in [Language::Ko, Language::En] {
        for name in screen_fixtures::NAMES {
            let snapshot = fixture(name, language);
            let steps = matches!(snapshot.phase, Phase::Setup(_) | Phase::Quit);
            // An error's band takes room of its own from the status face, and
            // so does an output without sound.
            let off = snapshot.phase == Phase::Ready
                && snapshot.error.is_none()
                && snapshot.notes.is_empty()
                && snapshot.silent_endpoints.is_empty();
            if !steps && !off {
                continue;
            }
            let mut stage = Stage::open(Scene::new(snapshot), skin_pedal::view);
            let (_, more) = stage.overflow();
            if more > 0. {
                long.push(format!("{name}, {language:?}: {more}"));
            }
        }
    }
    assert!(long.is_empty(), "{long:#?}");
}

#[test]
fn every_state_fits_the_usual_window() {
    walk((1280., 800.), false, false);
}

#[test]
fn every_state_fits_with_the_manual_out() {
    walk((1280., 800.), true, true);
}

#[test]
fn every_state_fits_a_small_window() {
    walk((960., 640.), true, false);
}

#[test]
fn every_state_fits_the_smallest_window_with_the_manual_out() {
    walk((720., 480.), false, true);
}

#[test]
fn every_state_fits_a_large_window() {
    walk((1920., 1080.), false, false);
}

#[test]
fn every_state_fits_where_the_layout_changes() {
    walk((1180., 740.), false, false);
}

/// It stands in the middle of the box, or between its neighbours where the
/// middle is not clear of them.
#[test]
fn the_nameplate_covers_neither_the_keys_nor_the_lamps() {
    for language in [Language::Ko, Language::En] {
        // Round the widths where the layout changes, and between them.
        for width in [720., 759., 760., 853., 919., 920., 1179., 1180.] {
            let scene = Scene::new(fixture("running", language)).size(width, 600.);
            let mut stage = Stage::open(scene, skin_pedal::view);
            let mut at = |handle: &str| stage.find(handle).expect("it is on every face").bounds();
            let (key, plate, lamp) = (at("manual"), at("nameplate"), at("lamp-upmix"));
            assert!(
                key.right() < plate.left() && plate.right() < lamp.left(),
                "{language:?} {width}: {key:?} {plate:?} {lamp:?}"
            );
        }
    }
}
