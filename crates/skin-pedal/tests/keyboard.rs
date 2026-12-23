#![forbid(unsafe_code)]

//! The keyboard alone reaches and works every part of every face.

use std::time::Duration;

use screen_kit::model::Tab;
use screen_kit::stage::{Scene, Stage};
use ssr_types::app::{Intent, Language, OutputPath, Skin};

fn on(name: &str, tab: Tab) -> Stage {
    let scene = Scene::fixture(name, Language::Ko, Skin::Pedal).tab(tab);
    Stage::open(scene, skin_pedal::view)
}

/// A row is one stop of Tab, at its lit key; the arrows walk the rest of it.
#[test]
fn tab_reaches_the_parts_of_every_other_face() {
    for (name, tab, parts) in [
        (
            "running",
            Tab::Status,
            &["face-down", "map-direction-0", "gain", "kind-headphones"][..],
        ),
        (
            "ready-apps",
            Tab::Status,
            &["capture-app-0", "capture-app-1", "outputs-toggle"],
        ),
        (
            "running-speakers",
            Tab::Profile,
            &[
                "profile-tab-headphones",
                "profile-tab-speakers",
                "correction-import",
                "correction-clear",
                "gain",
                "map-direction-0",
                "direction-0",
            ],
        ),
        // A correction holds the layouts; without one they are a stop.
        (
            "ready-speakers-30-2",
            Tab::Profile,
            &["speaker-layout-30.2"],
        ),
        (
            "ready-headphones",
            Tab::Profile,
            &["brir-folder", "brir-file"],
        ),
        (
            "running-upmix",
            Tab::Upmix,
            &[
                "upmix-apply-headphones-on",
                "upmixer-1-plugin",
                "plugin-folder-1",
                "plugin-file-1",
                "plugin-editor-1",
            ],
        ),
        ("faulted", Tab::Status, &["banner-0"]),
        (
            "setup-welcome",
            Tab::Status,
            &["entrance-driver", "entrance-app-sound"],
        ),
        ("setup-driver-not-installed", Tab::Status, &["install"]),
        ("setup-choose-output", Tab::Status, &["output-0"]),
    ] {
        let mut stage = on(name, tab);
        for part in parts {
            stage.focus(part);
            assert!(stage.shows(part), "{name}: {part} is out of sight");
        }
    }
}

#[test]
fn the_keyboard_reaches_every_kind_of_part() {
    let mut stage = on("ready", Tab::Settings);
    for part in [
        "autostart",
        "routing-enabled",
        "entrance-driver",
        "language-auto",
        "skin-pedal",
        "record",
        "routing-rule-kodi.exe-main",
        "routing-remove-kodi.exe",
        "asio-layout-7.1.4",
        "asio-attenuation",
        "nav-settings",
        "manual",
        "power",
    ] {
        stage.focus(part);
        // A part that lies outside the face's window comes into it.
        assert!(stage.shows(part), "{part} is out of sight");
    }
    stage.press("enter");
    assert_eq!(stage.sent(), [Intent::Enable]);

    let mut stage = on("ready", Tab::Status);
    for part in ["gain", "kind-speakers", "outputs-toggle", "nav-status"] {
        stage.focus(part);
    }
    let mut stage = on("ready", Tab::Profile);
    for part in [
        "profile-tab-headphones",
        "speaker-layout-2.0",
        "correction-import",
    ] {
        stage.focus(part);
        assert!(stage.shows(part), "{part} is out of sight");
    }
}

#[test]
fn the_arrows_walk_a_row_and_choose_nothing() {
    let mut stage = on("ready", Tab::Settings);
    stage.focus("skin-pedal");
    stage.press("down");
    assert_eq!(stage.find("skin-console").unwrap().focused(), Some(true));
    assert_eq!(stage.sent(), []);
    stage.press("end");
    stage.press("down");
    assert_eq!(stage.find("skin-standard").unwrap().focused(), Some(true));
    stage.press("enter");
    assert_eq!(stage.sent(), [Intent::SetSkin(Skin::Standard)]);

    let mut stage = on("ready", Tab::Upmix);
    stage.focus("nav-upmix");
    stage.press("right");
    assert_eq!(stage.find("nav-settings").unwrap().focused(), Some(true));
    stage.press("space");
    assert_eq!(stage.find("nav-settings").unwrap().selected(), Some(true));
}

#[test]
fn the_keyboard_stays_where_it_chose() {
    let mut stage = on("ready", Tab::Settings);
    stage.focus("output-path-wasapi");
    stage.press("right");
    stage.press("enter");
    assert_eq!(
        stage.sent(),
        [Intent::SetOutputPath(OutputPath::KernelStreaming)]
    );
    stage.wait(Duration::from_millis(1100));
    let chosen = stage.find("output-path-kernel_streaming").unwrap();
    assert_eq!(chosen.focused(), Some(true));
}
