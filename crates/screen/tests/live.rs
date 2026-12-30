#![forbid(unsafe_code)]

//! The page is drawn less often than the sounds on its map move, and keeps
//! its last drawing in between. These draw only what changed, as the app does.

use screen_kit::stage::{Scene, Stage};
use screen_model::Tab;
use ssr_types::app::{Language, Skin};

const SKINS: [Skin; 4] = [Skin::Standard, Skin::Pedal, Skin::Console, Skin::Playground];

/// High enough for every skin's map. None without a Vulkan driver: then there is nothing to compare.
fn open(scene: Scene) -> Option<Stage> {
    let mut stage = Stage::open(scene.size(1280., 2600.), |screen, window, cx| {
        // The console's status history shows the time of day, and two pictures
        // of one page can lie on both sides of a minute.
        skin_console::hold_clock(cx, 12, 0);
        skin_playground::hold_tips(cx, 0);
        screen::view(screen, window, cx).into()
    });
    stage.last_picture().is_ok().then_some(stage)
}

fn map_tab(skin: Skin) -> Tab {
    match skin {
        Skin::Standard => Tab::Profile,
        _ => Tab::Status,
    }
}

#[test]
fn sounds_move_between_two_drawings_of_the_page() {
    for skin in SKINS {
        let scene = Scene::fixture("running", Language::Ko, skin).tab(map_tab(skin));
        let mut engine = scene.snapshot.engine.clone().expect("it runs");
        engine.scene.truncate(1);
        let Some(mut stage) = open(scene) else { return };
        // The first status draws the page, the second only the sounds.
        stage.act(|screen, cx| screen.meter(engine.clone(), cx));
        let before = stage.last_picture().unwrap();
        engine.scene[0].x = -engine.scene[0].x - 0.3;
        engine.scene[0].y = -engine.scene[0].y - 0.3;
        stage.act(|screen, cx| screen.meter(engine, cx));
        let moved = stage.last_picture().unwrap();
        assert!(moved != before, "{skin:?}: the sound stays where it was");
        assert!(
            moved == stage.picture().unwrap(),
            "{skin:?}: a whole drawing differs"
        );
    }
}

#[test]
fn the_last_sound_goes_with_the_engine() {
    // The playground's tips turn over; its map is the console's.
    for skin in [Skin::Standard, Skin::Pedal, Skin::Console] {
        let scene = Scene::fixture("running", Language::Ko, skin).tab(map_tab(skin));
        let engine = scene.snapshot.engine.clone().expect("it runs");
        let Some(mut stage) = open(scene) else { return };
        stage.act(|screen, cx| screen.meter(engine, cx));
        let off = Scene::fixture("ready", Language::Ko, skin).snapshot;
        stage.act(|screen, cx| screen.show(off, cx));
        let now = stage.last_picture().unwrap();
        let never_ran = Scene::fixture("ready", Language::Ko, skin).tab(map_tab(skin));
        let mut fresh = open(never_ran).unwrap();
        assert!(now == fresh.last_picture().unwrap(), "{skin:?}");
    }
}

/// Its status page has no map, but a level beside each format.
#[test]
fn the_standard_levels_keep_the_pace() {
    let scene = Scene::fixture("running", Language::Ko, Skin::Standard);
    let mut engine = scene.snapshot.engine.clone().expect("it runs");
    let Some(mut stage) = open(scene) else { return };
    stage.act(|screen, cx| screen.meter(engine.clone(), cx));
    let before = stage.last_picture().unwrap();
    engine.scene[0].level_dbfs = -40.;
    stage.act(|screen, cx| screen.meter(engine, cx));
    assert!(before != stage.last_picture().unwrap());
}

#[test]
fn numbers_wait_for_the_page() {
    let scene = Scene::fixture("running", Language::Ko, Skin::Standard);
    let mut engine = scene.snapshot.engine.clone().expect("it runs");
    let Some(mut stage) = open(scene) else { return };
    let mut drawn = vec![stage.last_picture().unwrap()];
    for beat in 0..7 {
        engine.ring_level_ms += 1.;
        stage.act(|screen, cx| screen.meter(engine.clone(), cx));
        let now = stage.last_picture().unwrap();
        if drawn.last() != Some(&now) {
            assert!(beat == 0 || beat == 6, "drawn for status {beat}");
            drawn.push(now);
        }
    }
    assert_eq!(drawn.len(), 3);
}

#[test]
fn a_kept_page_never_shows_what_is_past() {
    for skin in SKINS {
        let Some(mut stage) = open(Scene::fixture("running", Language::Ko, skin)) else {
            return;
        };
        let same = |stage: &mut Stage, what: &str| {
            let kept = stage.last_picture().unwrap();
            assert!(kept == stage.picture().unwrap(), "{skin:?}: {what}");
        };
        stage.act(|screen, cx| screen.view(|view| view.tab = Tab::Settings, cx));
        same(&mut stage, "another tab");
        let next = Scene::fixture("ready", Language::En, skin).snapshot;
        stage.act(|screen, cx| screen.show(next, cx));
        same(&mut stage, "another language");
        stage.act(|screen, cx| screen.view(|view| view.tab = Tab::Status, cx));
        same(&mut stage, "the engine is off");
        let next = Scene::fixture("ready", Language::En, SKINS[0]).snapshot;
        stage.act(|screen, cx| screen.show(next, cx));
        same(&mut stage, "another skin");
    }
}
