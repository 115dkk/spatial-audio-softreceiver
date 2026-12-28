#![forbid(unsafe_code)]

//! Windows' text size (ADR 0048). The skins follow it whole, letters, rows and
//! margins, as they follow the scale of the display.

use screen_kit::stage::{Scene, Stage};
use screen_model::Tab;
use ssr_types::app::{Language, Skin};

const SKINS: [Skin; 4] = [Skin::Standard, Skin::Pedal, Skin::Console, Skin::Playground];
const TABS: [Tab; 4] = [Tab::Status, Tab::Profile, Tab::Upmix, Tab::Settings];

fn open(scene: Scene) -> Stage {
    Stage::open(scene, |screen, window, cx| {
        skin_console::hold_clock(cx, 12, 0);
        skin_playground::hold_tips(cx, 0);
        screen::view(screen, window, cx).into()
    })
}

/// A length that some part does not take through `screen_kit::px` moves what
/// comes after it.
#[test]
fn twice_the_text_in_twice_the_window_is_the_same_page() {
    for (skin, tab) in SKINS.into_iter().flat_map(|s| TABS.map(|tab| (s, tab))) {
        let scene = Scene::fixture("running", Language::Ko, skin).tab(tab);
        let usual = open(scene.clone().size(1280., 800.)).places();
        let large = open(scene.size(2560., 1600.).text_scale(2.)).places();
        assert!(usual.len() > 3, "{skin:?} {tab:?}");
        assert_eq!(usual.len(), large.len(), "{skin:?} {tab:?}");
        for ((name, at), (same, twice)) in usual.iter().zip(&large) {
            assert_eq!(name, same, "{skin:?} {tab:?}");
            let sides = |it: &gpui_kit::Bounds<gpui_kit::Pixels>| {
                [it.left(), it.top(), it.right(), it.bottom()].map(f32::from)
            };
            for (one, two) in sides(at).into_iter().zip(sides(twice)) {
                // Each line of text is a whole number of pixels high.
                let off = (one * 2. - two).abs();
                let page = one.abs() / 100.;
                assert!(off <= 2. + page, "{skin:?} {tab:?} {name}: {one} {two}");
            }
        }
    }
}

#[test]
fn a_text_size_chosen_while_the_window_is_open_draws_all_of_it_again() {
    for skin in SKINS {
        let scene = Scene::fixture("running", Language::Ko, skin).size(1280., 800.);
        let mut changed = open(scene.clone());
        changed.act(|screen, cx| screen.set_text_scale(1.5, cx));
        let mut opened = open(scene.text_scale(1.5));
        assert_eq!(changed.places(), opened.places(), "{skin:?}");
        // Only with a Vulkan driver.
        if let (Ok(changed), Ok(opened)) = (changed.last_picture(), opened.picture()) {
            assert!(changed == opened, "{skin:?}: an old drawing is left");
        }
    }
}

/// The largest text of Windows in a window that has no room for it.
#[test]
fn no_control_leaves_the_window_at_the_largest_text() {
    for (skin, tab) in SKINS.into_iter().flat_map(|s| TABS.map(|tab| (s, tab))) {
        for size in [(1280., 800.), (960., 640.), (720., 480.)] {
            let scene = Scene::fixture("running", Language::En, skin).tab(tab);
            let mut stage = open(scene.size(size.0, size.1).text_scale(2.25));
            let outside = stage.outside();
            assert!(outside.is_empty(), "{skin:?} {tab:?} {size:?}: {outside:?}");
            assert!(stage.shows("power") || skin == Skin::Standard, "{skin:?}");
        }
    }
}
