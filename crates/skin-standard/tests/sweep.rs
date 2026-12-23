#![forbid(unsafe_code)]

//! Every state in both languages on all four pages.

use std::collections::HashSet;

use screen_kit::stage::{Scene, Stage, is_emoji};
use screen_model::Tab;
use ssr_types::app::{Language, Skin};

fn hangul(char: char) -> bool {
    matches!(u32::from(char), 0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7A3)
}

/// Controls and lists that stand at the right end of what they are in, or that
/// a long name could push there. The page's own width is fixed, so its scroller
/// does not notice one that is pushed out.
const HANDLES: &[&str] = &[
    "nav-settings",
    "error-band",
    "banner-0",
    "install",
    "output-1",
    "discard-1",
    "output-list",
    "power",
    "outputs-toggle",
    "capture-app-0",
    "errors-1",
    "meter-details",
    "profile-tab-speakers",
    "speaker-layout",
    "correction-import",
    "correction-clear",
    "brir-file",
    "gain",
    "direction-0",
    "direction-7",
    "upmix-info",
    "upmixer-0-off",
    "upmixer-1-plugin",
    "plugin-file-1",
    "autostart",
    "language",
    "skin",
    "entrance",
    "output-path",
    "routing-enabled",
    "asio-enabled",
    "asio-layout",
    "asio-attenuation",
    "record",
];

/// The page's widest column.
const COLUMN: f32 = 1040.;

/// Draws all of them in one window of this size.
fn sweep(width: f32, height: f32) {
    // As the skin has it: 16 in a narrow window, 32 where there is room.
    let gutter = (32. - (880. - width) / 2.).clamp(16., 32.);
    let edge = f32::midpoint(width, (width - 2. * gutter).min(COLUMN));
    for language in [Language::Ko, Language::En] {
        let first = Scene::fixture("ready", language, Skin::Standard).size(width, height);
        let mut stage = Stage::open(first, skin_standard::view);
        let mut seen = HashSet::new();
        for (name, snapshot) in screen_fixtures::snapshots(language) {
            stage.screen(|screen, cx| screen.show(snapshot, cx));
            for tab in Tab::ALL {
                stage.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
                let (right, _) = stage.overflow();
                assert!(
                    right < 0.5,
                    "{name}, {tab:?}, {language:?}: {right} px are cut off at the right of {width}"
                );
                for handle in HANDLES {
                    let Some(control) = stage.find(handle) else {
                        continue;
                    };
                    seen.insert(handle);
                    let right = f32::from(control.bounds().right());
                    assert!(
                        right <= edge + 0.5,
                        "{name}, {tab:?}, {language:?}: {handle} ends at {right}, the page at {edge}"
                    );
                }
            }
        }
        let missed: Vec<_> = HANDLES.iter().filter(|it| !seen.contains(it)).collect();
        assert!(missed.is_empty(), "never drawn: {missed:?}");
        for line in stage.heard() {
            assert!(!line.chars().any(is_emoji), "an emoji in {line:?}");
            if language == Language::En {
                assert!(!line.chars().any(hangul), "Hangul in English: {line:?}");
            }
        }
    }
}

#[test]
fn every_state_draws_in_an_ordinary_window() {
    sweep(1280., 800.);
}

/// The narrowest that has things side by side.
#[test]
fn every_state_draws_in_a_window_just_wide_enough_for_columns() {
    sweep(880., 640.);
}

#[test]
fn every_state_draws_in_the_smallest_window() {
    sweep(720., 480.);
}
