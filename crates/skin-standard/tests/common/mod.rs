//! What the tests share.

use screen_kit::stage::{Scene, Stage};
use screen_model::Tab;
use ssr_types::app::{Language, Skin};

/// Tall enough that every control of the longest page is in sight.
pub const TALL: (f32, f32) = (1280., 2800.);

pub fn scene(fixture: &str, tab: Tab) -> Scene {
    Scene::fixture(fixture, Language::Ko, Skin::Standard)
        .tab(tab)
        .size(TALL.0, TALL.1)
}

pub fn open(scene: Scene) -> Stage {
    Stage::open(scene, skin_standard::view)
}

pub fn page(fixture: &str, tab: Tab) -> Stage {
    open(scene(fixture, tab))
}
