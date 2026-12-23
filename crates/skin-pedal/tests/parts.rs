#![forbid(unsafe_code)]

//! How the box's parts behave under the hand and the keyboard (법칙 3, 5, 10
//! and 11).

use std::time::Duration;

use gpui_kit::{PlatformInput, ScrollDelta, ScrollEvent, point};
use screen_kit::Scheme;
use screen_kit::model::Tab;
use screen_kit::stage::{Asked, Scene, Stage};
use ssr_types::app::{Intent, Language, NextAction, Skin, UserError};
use ssr_types::status::{EngineFault, UnsupportedReason};

fn on(name: &str, tab: Tab) -> Stage {
    open(Scene::fixture(name, Language::Ko, Skin::Pedal).tab(tab))
}

fn open(scene: Scene) -> Stage {
    Stage::open(scene, skin_pedal::view)
}

fn text() -> &'static screen_kit::model::Text {
    ssr_i18n::screen_text(Language::Ko, Skin::Pedal)
}

/// What a screen reader hears of the lights and the segment readouts.
fn spoken(stage: &mut Stage) -> Vec<String> {
    (0..)
        .map_while(|at| stage.find(&format!("spoken-{at}")))
        .map(|it| it.value().unwrap().to_owned())
        .collect()
}

// ---------------------------------------------------------------- the face keys

#[test]
fn a_face_key_opens_its_face_and_is_the_only_one_selected() {
    let mut stage = on("ready", Tab::Status);
    for tab in Tab::ALL {
        stage.click(&format!("nav-{}", tab.name()));
        let selected: Vec<_> = Tab::ALL
            .into_iter()
            .filter(|it| {
                stage
                    .find(&format!("nav-{}", it.name()))
                    .unwrap()
                    .selected()
                    == Some(true)
            })
            .collect();
        assert_eq!(selected, [tab]);
        let name = stage
            .find(&format!("nav-{}", tab.name()))
            .unwrap()
            .label()
            .map(str::to_owned);
        assert_eq!(stage.find("page").unwrap().label().map(str::to_owned), name);
    }
}

#[test]
fn the_box_is_dead_in_the_setup_and_after_quitting() {
    for name in ["setup-welcome", "setup-driver-not-installed", "quit"] {
        let mut stage = on(name, Tab::Status);
        for key in [
            "nav-status",
            "nav-profile",
            "nav-upmix",
            "nav-settings",
            "manual",
            "power",
        ] {
            assert_eq!(stage.find(key).unwrap().disabled(), Some(true), "{key}");
        }
        for lamp in ["lamp-upmix", "lamp-brir", "lamp-power"] {
            assert_eq!(
                stage.find(lamp).unwrap().value(),
                Some(text().facts.off),
                "{name} {lamp}"
            );
        }
    }
}

// ---------------------------------------------------------------- the lights

#[test]
fn the_lamps_say_what_the_snapshot_says() {
    let t = text();
    let (on_, off) = (t.facts.on, t.facts.off);
    for (name, said) in [
        ("ready", [off, off, t.status.off]),
        ("running", [off, on_, t.status.on]),
        ("running-upmix", [on_, on_, t.status.on]),
        ("ready-speakers-upmix-off", [off, off, t.status.off]),
        ("running-reconnecting", [off, on_, t.status.reconnecting]),
        ("faulted", [off, off, t.status.stopped]),
    ] {
        let mut stage = on(name, Tab::Status);
        let lamps = ["lamp-upmix", "lamp-brir", "lamp-power"]
            .map(|lamp| stage.find(lamp).unwrap().value().map(str::to_owned));
        assert_eq!(lamps, said.map(|it| Some(it.to_owned())), "{name}");
    }
}

#[test]
fn a_jack_says_whether_its_input_sounds() {
    let t = text();
    let mut stage = on("running", Tab::Status);
    let jacks = |stage: &mut Stage| {
        [0, 1, 2, 3].map(|lane| {
            stage
                .find(&format!("jack-{lane}"))
                .unwrap()
                .value()
                .unwrap()
                .to_owned()
        })
    };
    let (sound, none) = (t.pedal.lamp_sound, t.status.no_input);
    assert_eq!(jacks(&mut stage), [sound, sound, sound, none]);
    // The meters come 30 times a second, without a snapshot.
    let engine = screen_fixtures::snapshot("running", Language::Ko)
        .unwrap()
        .engine
        .unwrap();
    stage.screen(|screen, cx| {
        let mut quiet = engine.clone();
        quiet.scene.clear();
        quiet.fault = Some(EngineFault::OutputLost("gone".into()));
        screen.meter(quiet, cx);
    });
    assert_eq!(
        jacks(&mut stage),
        [
            t.pedal.lamp_idle,
            t.pedal.lamp_idle,
            t.pedal.lamp_idle,
            none
        ]
    );
    assert_eq!(
        stage.find("lamp-power").unwrap().value(),
        Some(t.status.reconnecting)
    );
}

#[test]
fn the_readouts_follow_the_meters() {
    let mut stage = on("running", Tab::Status);
    let before = spoken(&mut stage);
    stage.screen(|screen, cx| {
        let mut engine = screen.controller().snapshot().engine.clone().unwrap();
        engine.endpoints[0].volume_db = -12.;
        engine.underruns = 77;
        screen.meter(engine, cx);
    });
    let after = spoken(&mut stage);
    assert_eq!(before.len(), after.len(), "no part comes or goes");
    let changed: Vec<_> = before
        .iter()
        .zip(&after)
        .filter(|(before, after)| before != after)
        .map(|(_, after)| after.as_str())
        .collect();
    assert_eq!(changed.len(), 2, "{changed:?}");
    assert!(changed[0].contains("12.0"), "{changed:?}");
    assert!(changed[1].contains("77"), "{changed:?}");
}

#[test]
fn an_app_key_says_what_its_light_does() {
    let t = &text().entrance;
    for (name, state) in [
        ("running-apps", t.state_capturing),
        ("running-apps-waiting", t.state_waiting),
    ] {
        let mut stage = on(name, Tab::Status);
        let key = stage.find("capture-app-0").unwrap();
        assert!(key.description().unwrap().contains(state), "{name}");
        // The light says it; it is not printed.
        stage.listen_again();
        assert!(!stage.heard().iter().any(|it| it == state), "{name}");
    }
}

#[test]
fn the_running_upmixer_says_its_outputs() {
    let mut stage = on("running-upmix", Tab::Upmix);
    let outputs = spoken(&mut stage);
    assert!(
        outputs.iter().any(|it| it.contains("LFE")),
        "the indicators' names: {outputs:?}"
    );
    // Its card stands in the slot of its kind, which has its name.
    let slot = stage.find("plugin-folder-1").unwrap();
    assert!(slot.label().unwrap().contains("Example Upmixer"));
    let empty = stage.find("plugin-file-1").unwrap();
    assert!(!empty.label().unwrap().contains("Example Upmixer"));
}

#[test]
fn a_profile_key_opens_its_side_and_changes_nothing() {
    let mut stage = on("ready", Tab::Profile);
    assert!(stage.find("brir-folder").is_none());
    stage.click("profile-tab-headphones");
    let selected = |stage: &mut Stage, tab: &str| stage.find(tab).unwrap().selected();
    assert_eq!(selected(&mut stage, "profile-tab-headphones"), Some(true));
    assert_eq!(selected(&mut stage, "profile-tab-speakers"), Some(false));
    assert!(stage.find("brir-folder").is_some());
    assert_eq!(stage.sent(), []);
}

#[test]
fn a_supervisors_note_is_printed_above_the_face() {
    let mut stage = on("ready-output-renamed", Tab::Status);
    let notes = stage.find("notes").unwrap().bounds();
    let page = stage.find("page").unwrap().bounds();
    assert!(notes.bottom() <= page.top());
    assert!(on("ready", Tab::Status).find("notes").is_none());
}

// ---------------------------------------------------------------- the legend plate

#[test]
fn a_caution_is_a_number_by_the_part_and_a_sentence_on_the_plate() {
    let t = text();
    let mut stage = on("running", Tab::Status);
    stage.screen(|screen, cx| {
        let mut engine = screen.controller().snapshot().engine.clone().unwrap();
        for endpoint in &mut engine.endpoints {
            endpoint.unsupported = None;
            endpoint.chain_errors = Default::default();
        }
        engine.endpoints[0].unsupported = Some(UnsupportedReason::Format);
        screen.meter(engine, cx);
    });
    stage.listen_again();
    let heard = stage.heard();
    assert!(heard.iter().any(|it| it == t.unsupported.format));
    // With nothing to say, there is no plate.
    stage.screen(|screen, cx| {
        let mut engine = screen.controller().snapshot().engine.clone().unwrap();
        for endpoint in &mut engine.endpoints {
            endpoint.unsupported = None;
            endpoint.chain_errors = Default::default();
        }
        screen.meter(engine, cx);
    });
    stage.listen_again();
    assert!(!stage.says(t.banner.notes_label));
}

#[test]
fn what_the_running_engine_holds_is_dead_and_says_why() {
    let mut stage = open(
        Scene::fixture("running-apps", Language::Ko, Skin::Pedal)
            .tab(Tab::Settings)
            .size(1280., 1600.),
    );
    for held in [
        "entrance-driver",
        "output-path-wasapi",
        "settings-discard-0",
    ] {
        assert_eq!(stage.find(held).unwrap().disabled(), Some(true), "{held}");
    }
    let said = stage.find("output-path").unwrap();
    let why = ssr_i18n::supervisor::disable_before_changing_output(Language::Ko);
    assert!(said.description().unwrap().contains(why));
    assert!(stage.says(why));
    // The one in use stays lit.
    let lit: Vec<_> = (0..2)
        .map(|index| {
            let key = stage.find(&format!("settings-discard-{index}")).unwrap();
            key.selected() == Some(true)
        })
        .collect();
    assert_eq!(lit.iter().filter(|it| **it).count(), 1);
    // Off, nothing holds them.
    let stage = open(
        Scene::fixture("ready-apps", Language::Ko, Skin::Pedal)
            .tab(Tab::Settings)
            .size(1280., 1600.),
    );
    assert!(!stage.says(why));
}

#[test]
fn a_pc_that_cannot_route_says_so_at_the_lever_and_on_the_plate() {
    let mut stage = open(
        Scene::fixture("ready-routing-unavailable", Language::Ko, Skin::Pedal)
            .tab(Tab::Settings)
            .size(1280., 1600.),
    );
    let snapshot = screen_fixtures::snapshot("ready-routing-unavailable", Language::Ko).unwrap();
    let why = screen_model::settings::routing_unavailable(text(), &snapshot).unwrap();
    assert!(stage.says(why));
    let lever = stage.find("routing-enabled").unwrap();
    assert_eq!(lever.disabled(), Some(true));
    assert!(lever.description().unwrap().contains(why));
    let key = stage.find("routing-rule-kodi.exe-pass").unwrap();
    assert_eq!(key.disabled(), Some(true));
}

// ---------------------------------------------------------------- the manual

#[test]
fn the_manual_key_prints_what_the_parts_are_for() {
    let t = text();
    let mut stage = on("ready", Tab::Settings);
    let sentence = t.settings.language_hint;
    assert!(!stage.says(sentence));
    // It describes its part to a screen reader either way.
    assert_eq!(
        stage.find("language").unwrap().description(),
        Some(sentence)
    );
    assert_eq!(stage.find("manual").unwrap().checked(), Some(false));
    stage.click("manual");
    assert!(stage.says(sentence));
    assert_eq!(stage.find("manual").unwrap().checked(), Some(true));
    stage.click("manual");
    stage.listen_again();
    assert!(!stage.says(sentence));
    assert_eq!(stage.sent(), []);
}

#[test]
fn a_lever_is_described_by_what_its_position_does_now() {
    let t = text();
    let mut stage = on("ready", Tab::Settings);
    stage.click("manual");
    assert!(stage.says(t.settings.autostart_off));
    assert!(!stage.says(t.settings.asio_off));
    stage.screen(|screen, cx| {
        let mut snapshot = (**screen.controller().snapshot()).clone();
        snapshot.asio.enabled = false;
        screen.show(snapshot, cx);
    });
    assert!(stage.says(t.settings.asio_off));
    assert!(
        stage
            .find("asio-enabled")
            .unwrap()
            .description()
            .unwrap()
            .starts_with(t.settings.asio_off)
    );
}

// ---------------------------------------------------------------- the knobs

#[test]
fn the_keys_turn_the_encoder_and_letting_go_sends() {
    let mut stage = on("ready-headphones", Tab::Status);
    let gain = f64::from(
        screen_fixtures::snapshot("ready-headphones", Language::Ko)
            .unwrap()
            .profile
            .gain_db,
    );
    stage.focus("gain");
    let knob = stage.find("gain").unwrap();
    assert_eq!(knob.role(), Some(gpui_kit::Role::Slider));
    assert_eq!(knob.numeric_value(), Some(gain));
    stage.press("up");
    assert_eq!(stage.sent(), [Intent::SetGain(gain as f32 + 0.5)]);
    let mut stage = on("ready-headphones", Tab::Status);
    stage.focus("gain");
    stage.press("end");
    assert_eq!(stage.sent(), [Intent::SetGain(10.)]);
}

#[test]
fn a_drag_turns_the_encoder_and_sends_once() {
    let mut stage = on("ready-headphones", Tab::Status);
    let from = stage.find("gain").unwrap().numeric_value().unwrap() as f32;
    // A step every four pixels, up.
    stage.drag("gain", 0., -40.);
    assert_eq!(stage.sent(), [Intent::SetGain(from + 5.)]);
    // Back where it was, nothing is sent.
    let mut stage = on("ready-headphones", Tab::Status);
    stage.drag("gain", 0., 1.);
    assert_eq!(stage.sent(), []);
}

/// Runs the wheel over a control as `pieces` events of `lines` each.
fn roll(stage: &mut Stage, handle: &str, pieces: usize, lines: f32) {
    stage.hover(handle);
    let position = stage.find(handle).unwrap().bounds().center();
    for _ in 0..pieces {
        stage.screen(|_, cx| {
            cx.defer(move |cx| {
                let event = ScrollEvent {
                    position,
                    delta: ScrollDelta::Lines(point(0., lines)),
                    ..Default::default()
                };
                cx.windows()[0]
                    .update(cx, |_, window, cx| {
                        window.dispatch_event(PlatformInput::Scroll(event), cx);
                    })
                    .unwrap();
            });
        });
    }
    stage.settle();
}

#[test]
fn the_wheel_turns_a_step_a_notch_and_sends_once_it_rests() {
    let mut stage = on("ready-headphones", Tab::Status);
    let value = |stage: &mut Stage| stage.find("gain").unwrap().numeric_value().unwrap();
    let from = value(&mut stage);
    roll(&mut stage, "gain", 3, 3.);
    assert_eq!(value(&mut stage), from + 1.5);
    assert_eq!(stage.sent(), [], "the wheel still runs");
    stage.wait(Duration::from_millis(500));
    assert_eq!(stage.sent(), [Intent::SetGain(from as f32 + 1.5)]);
    // Two fingers on a touchpad send many small pieces, not a step each.
    let mut stage = on("ready-headphones", Tab::Status);
    roll(&mut stage, "gain", 28, -0.075);
    stage.wait(Duration::from_millis(500));
    assert_eq!(stage.sent(), [Intent::SetGain(from as f32 - 1.)]);
    // Over a knob the plate stands still.
    let mut stage = on("ready", Tab::Settings);
    roll(&mut stage, "page", 1, -3.);
    let top = |stage: &mut Stage| stage.screen(|screen, _| -screen.page().offset().y);
    let run = top(&mut stage);
    assert!(run > gpui_kit::px(0.));
    roll(&mut stage, "asio-attenuation", 1, 3.);
    assert_eq!(top(&mut stage), run);
}

#[test]
fn the_attenuation_is_a_knob_dead_without_the_asio_input() {
    let mut stage = on("ready", Tab::Settings);
    stage.focus("asio-attenuation");
    stage.press("up");
    let from = screen_fixtures::snapshot("ready", Language::Ko)
        .unwrap()
        .asio
        .system_attenuation_db;
    assert_eq!(stage.sent(), [Intent::SetAsioSystemAttenuation(from + 1.)]);
    let mut stage = on("ready-asio-off", Tab::Settings);
    assert_eq!(
        stage.find("asio-attenuation").unwrap().disabled(),
        Some(true)
    );
    stage.drag("asio-attenuation", 0., -40.);
    assert_eq!(stage.sent(), []);
}

// ---------------------------------------------------------------- the plate

#[test]
fn the_plate_moves_under_the_hand_but_not_under_a_part() {
    let mut stage = on("ready", Tab::Settings);
    let top = |stage: &mut Stage| stage.screen(|screen, _| f32::from(-screen.page().offset().y));
    // The page keys work before anything was touched.
    stage.press("pagedown");
    assert!(top(&mut stage) > 50.);
    stage.press("home");
    assert_eq!(top(&mut stage), 0.);
    // The arrows stand there because the face runs on; there is none above.
    assert_eq!(stage.find("face-up").unwrap().disabled(), Some(true));
    assert_ne!(stage.find("face-down").unwrap().disabled(), Some(true));
    // From a part, the drag is the part's.
    stage.drag("asio-layout-9.1", 0., -60.);
    stage.drag("asio-attenuation", 0., -1.);
    stage.drag("entrance-driver", 0., -60.);
    assert_eq!(top(&mut stage), 0.);
    stage.asked();
    // By bare metal it follows the hand one to one.
    stage.drag("page", 0., -50.);
    assert_eq!(top(&mut stage), 50.);
    assert_eq!(stage.sent(), []);
    // An arrow turns most of a window.
    stage.click("face-down");
    assert!(top(&mut stage) > 50.);
    assert_ne!(stage.find("face-up").unwrap().disabled(), Some(true));
    stage.click("face-up");
    // It went dark, and the keyboard is back on the plate.
    assert_eq!(top(&mut stage), 0.);
    stage.press("pagedown");
    assert!(top(&mut stage) > 0.);
    // Another face starts at its top.
    stage.click("nav-status");
    assert_eq!(top(&mut stage), 0.);
}

#[test]
fn a_face_that_fits_has_no_arrows() {
    let mut stage = open(
        Scene::fixture("ready", Language::Ko, Skin::Pedal)
            .tab(Tab::Status)
            .size(1280., 1000.),
    );
    assert!(stage.find("face-up").is_none());
    assert!(stage.find("face-down").is_none());
}

// ---------------------------------------------------------------- the pointer

/// The part under a finger takes some light, whatever kind it is.
#[test]
fn every_kind_of_part_answers_the_pointer() {
    for (name, tab, parts) in [
        (
            "ready",
            Tab::Settings,
            &[
                "autostart",
                "asio-attenuation",
                "routing-rule-kodi.exe-main",
            ][..],
        ),
        (
            "ready",
            Tab::Status,
            &["gain", "nav-upmix", "outputs-toggle"],
        ),
        ("ready-upmix", Tab::Upmix, &["upmix-apply-speakers"]),
        ("ready-speakers", Tab::Profile, &["correction-import"]),
        ("running", Tab::Status, &["map-direction-0", "power"]),
        ("setup-welcome", Tab::Status, &["entrance-driver"]),
    ] {
        for scheme in [Scheme::Light, Scheme::Dark] {
            let mut scene = Scene::fixture(name, Language::Ko, Skin::Pedal).tab(tab);
            scene.scheme = scheme;
            let mut stage = open(scene);
            for part in parts {
                stage.hover("page");
                // No Vulkan driver, nothing to look at.
                let Ok(away) = stage.picture() else { return };
                stage.hover(part);
                let over = stage.picture().unwrap();
                let bounds = stage.find(part).unwrap().bounds();
                let across = f32::from(bounds.left()) as u32..f32::from(bounds.right()) as u32;
                let mut down = f32::from(bounds.top()) as u32..f32::from(bounds.bottom()) as u32;
                let answers = down.any(|y| {
                    across
                        .clone()
                        .any(|x| away.get_pixel(x, y) != over.get_pixel(x, y))
                });
                assert!(answers, "{part} looks the same, {scheme:?}");
            }
        }
    }
}

// ---------------------------------------------------------------- in flight and refused

#[test]
fn while_an_intent_is_in_flight_nothing_else_is_sent() {
    let mut stage = open(Scene::fixture("ready", Language::Ko, Skin::Pedal).hold());
    stage.click("power");
    let t = text();
    let power = stage.find("power").unwrap();
    assert_eq!(power.label(), Some(t.status.power_turning_on));
    assert_eq!(power.disabled(), Some(true));
    assert_eq!(
        stage.find("lamp-power").unwrap().value(),
        Some(t.status.power_turning_on)
    );
    stage.click("kind-headphones");
    stage.drag("gain", 0., -40.);
    assert_eq!(stage.sent(), [Intent::Enable]);
    // What is only seen can still be changed.
    stage.click("nav-settings");
    stage.click("asio-enabled");
    assert_eq!(stage.sent(), []);

    // A knob let go shows the value in flight.
    let mut stage = open(Scene::fixture("ready", Language::Ko, Skin::Pedal).hold());
    stage.drag("gain", 0., -40.);
    assert_eq!(stage.find("gain").unwrap().numeric_value(), Some(5.));

    let mut stage =
        open(Scene::fixture("setup-driver-not-installed", Language::Ko, Skin::Pedal).hold());
    stage.click("install");
    assert!(stage.says(t.wizard.driver_installing));
    assert_eq!(stage.find("install").unwrap().disabled(), Some(true));
}

#[test]
fn a_refusal_stands_at_the_faces_foot_until_it_is_closed() {
    let mut stage = on("ready", Tab::Settings);
    stage.refuse(UserError {
        message: "거절했습니다.".into(),
        next: NextAction::None,
    });
    stage.click("record");
    assert_eq!(
        stage.asked(),
        [Asked::Intent(Intent::StartDiagnosticRecording)]
    );
    let band = stage.find("error-band").unwrap();
    assert_eq!(band.label(), Some("거절했습니다."));
    assert_eq!(band.role(), Some(gpui_kit::Role::Alert));
    let page = stage.find("page").unwrap().bounds();
    assert!(band.bounds().top() >= page.bottom(), "under the face");
    stage.wait(Duration::from_secs(1));
    stage.click("banner-0");
    assert!(stage.find("error-band").is_none());
    // The snapshot's own stands above it.
    let mut stage = on("faulted", Tab::Status);
    let band = stage.find("error-band").unwrap().bounds();
    let page = stage.find("page").unwrap().bounds();
    assert!(band.bottom() <= page.top());
}
