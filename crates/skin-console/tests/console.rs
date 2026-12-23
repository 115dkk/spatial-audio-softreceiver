#![forbid(unsafe_code)]

//! What the console does (ADR 0041): every state is drawn on every page in
//! both languages, every intent the app takes can be sent from it in each
//! phase, a control waits while its intent does, and all of it can be reached
//! from the keyboard.

use std::path::PathBuf;
use std::time::Duration;

use screen_kit::stage::{Asked, Scene, Stage};
use screen_model::{Tab, UpdateState};
use ssr_types::app::{
    AppRule, AsioLayout, CaptureAppChoice, Entrance, EntranceKind, Intent, Language, NextAction,
    OutputPath, Phase, PluginChoice, ProfileKind, Skin, SpeakerLayout, UpmixApply, UpmixerChoice,
    UpmixerSetting, UserError,
};

fn scene(fixture: &str, tab: Tab) -> Scene {
    // Tall enough for a whole page, so a test can press what it names.
    Scene::fixture(fixture, Language::Ko, Skin::Console)
        .tab(tab)
        .size(1280., 3600.)
}

fn open(scene: Scene) -> Stage {
    Stage::open(scene, |screen, window, cx| {
        skin_console::hold_clock(cx, 12, 3);
        skin_console::view(screen, window, cx)
    })
}

fn stage(fixture: &str, tab: Tab) -> Stage {
    open(scene(fixture, tab))
}

fn is_hangul(char: char) -> bool {
    matches!(u32::from(char), 0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF)
}

/// Clicks `handle` and gives what was sent for it.
fn sent_by(stage: &mut Stage, handle: &str) -> Vec<Intent> {
    stage.asked();
    stage.click(handle);
    let sent = stage.sent();
    // No snapshot follows on the stage, so the controls wait their second.
    stage.wait(Duration::from_secs(1));
    sent
}

/// Opens a select and picks one of its options.
fn chosen(stage: &mut Stage, select: &str, option: &str) -> Vec<Intent> {
    stage.click(select);
    sent_by(stage, &format!("{select}-{option}"))
}

#[test]
fn every_state_is_drawn_on_every_page_in_both_languages() {
    for language in [Language::Ko, Language::En] {
        for (width, height) in [(1280., 800.), (720., 480.)] {
            let mut stage =
                open(Scene::fixture("ready", language, Skin::Console).size(width, height));
            for name in screen_fixtures::NAMES {
                let mut snapshot = screen_fixtures::snapshot(name, language).unwrap();
                snapshot.skin = Skin::Console;
                let paged = !matches!(snapshot.phase, Phase::Setup(_) | Phase::Quit);
                stage.screen(|screen, cx| screen.show(snapshot, cx));
                for tab in Tab::ALL {
                    stage.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
                    assert!(stage.shows("health"), "{name} {tab:?} begins with health");
                    let (right, _) = stage.overflow();
                    assert!(
                        right <= 0.,
                        "{name} {tab:?} at {width} runs {right} px over"
                    );
                    if language == Language::En {
                        stage.listen_again();
                        for line in stage.heard() {
                            assert!(!line.contains(is_hangul), "{name} {tab:?}: {line}");
                        }
                    }
                    if !paged {
                        break;
                    }
                }
            }
        }
    }
}

#[test]
fn health_comes_first_and_the_band_repeats_no_control() {
    let mut stage = stage("ready-start-failed", Tab::Status);
    let health = stage.find("health").unwrap().bounds();
    let band = stage.find("error-band").unwrap();
    assert!(health.bottom() <= band.bounds().top());
    assert_eq!(band.role(), Some(gpui_kit::Role::Alert));
    // The band's retry is the power button already on the page.
    assert!(stage.find("banner-0").is_none());
    assert!(stage.find("health-action").is_none());
}

#[test]
fn the_power_waits_for_its_answer_and_nothing_else_is_sent() {
    let mut held = open(scene("ready", Tab::Status).hold());
    held.click("power");
    assert_eq!(held.sent(), [Intent::Enable]);
    let power = held.find("power").unwrap();
    assert_eq!(power.disabled(), Some(true));
    assert_eq!(power.label(), Some("켜는 중"));
    assert!(held.says("엔진 켜는 중"));
    held.screen(|screen, cx| screen.view(|view| view.tab = Tab::Settings, cx));
    held.click("record");
    held.click("asio-enabled");
    assert_eq!(held.sent(), []);

    let mut running = stage("running", Tab::Status);
    assert_eq!(sent_by(&mut running, "power"), [Intent::Disable]);
}

#[test]
fn a_refusal_is_told_in_a_band_that_can_be_closed() {
    let mut stage = stage("ready", Tab::Settings);
    stage.refuse(UserError {
        message: "거절했습니다.".to_owned(),
        next: NextAction::None,
    });
    stage.click("record");
    assert_eq!(stage.sent(), [Intent::StartDiagnosticRecording]);
    assert!(stage.shows("error-band"));
    assert!(stage.says("거절했습니다."));
    // What waits on a page is on its item in the sidebar.
    assert_eq!(
        stage.find("nav-status").unwrap().label(),
        Some("개요, 오류 1건")
    );
    // The controls wait a moment for a snapshot, and then can be used again.
    assert_eq!(stage.find("record").unwrap().disabled(), Some(true));
    stage.wait(Duration::from_millis(1100));
    assert_ne!(stage.find("record").unwrap().disabled(), Some(true));
    stage.click("banner-0");
    assert!(stage.find("error-band").is_none());
}

#[test]
fn a_stopped_engine_can_be_looked_at_again() {
    let mut stage = stage("faulted", Tab::Status);
    assert_eq!(sent_by(&mut stage, "health-action"), [Intent::Recheck]);
    // One of the two, not both.
    assert!(stage.find("banner-0").is_none());
    assert_eq!(sent_by(&mut stage, "power"), [Intent::Enable]);
}

#[test]
fn the_first_run_sends_what_moves_it() {
    let mut welcome = stage("setup-welcome", Tab::Status);
    assert!(welcome.find("power").is_none());
    assert_eq!(
        sent_by(&mut welcome, "entrance-driver"),
        [Intent::ChooseEntrance(EntranceKind::Driver)]
    );
    assert_eq!(
        sent_by(&mut welcome, "entrance-app-sound"),
        [Intent::ChooseEntrance(EntranceKind::AppSound)]
    );

    let mut signing = stage("setup-not-test-signing", Tab::Status);
    assert_eq!(sent_by(&mut signing, "recheck"), [Intent::Recheck]);
    assert_eq!(
        sent_by(&mut signing, "entrance-app-sound"),
        [Intent::ChooseEntrance(EntranceKind::AppSound)]
    );

    let mut driver = stage("setup-driver-not-installed", Tab::Status);
    assert_eq!(sent_by(&mut driver, "install"), [Intent::InstallDriver]);
    let mut reboot = stage("setup-reboot-required", Tab::Status);
    assert_eq!(sent_by(&mut reboot, "recheck"), [Intent::Recheck]);

    for (fixture, list, key) in [
        ("setup-choose-output", "output-list", "output-0"),
        ("setup-choose-discard", "discard-list", "discard-0"),
    ] {
        let snapshot = screen_fixtures::snapshot(fixture, Language::Ko).unwrap();
        let mut stage = stage(fixture, Tab::Status);
        assert!(stage.shows(list));
        let sent = sent_by(&mut stage, key);
        let expected = if list == "output-list" {
            Intent::ChooseOutput(snapshot.outputs[0].id.clone())
        } else {
            Intent::ChooseDiscard(snapshot.app_capture.discards[0].id.clone())
        };
        assert_eq!(sent, [expected]);
    }
    let mut none = stage("setup-choose-output-empty", Tab::Status);
    assert_eq!(sent_by(&mut none, "output-recheck"), [Intent::Recheck]);
    let mut none = stage("setup-choose-discard-empty", Tab::Status);
    assert_eq!(sent_by(&mut none, "discard-recheck"), [Intent::Recheck]);
    let mut old = stage("setup-apps-unsupported", Tab::Status);
    assert_eq!(
        sent_by(&mut old, "entrance-driver"),
        [Intent::ChooseEntrance(EntranceKind::Driver)]
    );
}

#[test]
fn an_output_is_chosen_from_the_overview() {
    let snapshot = screen_fixtures::snapshot("ready", Language::Ko).unwrap();
    let chosen = snapshot.chosen_output.as_ref().unwrap();
    let other = snapshot
        .outputs
        .iter()
        .position(|output| output.id != chosen.id)
        .unwrap();
    let mut stage = stage("ready", Tab::Status);
    assert!(stage.find("output-list").is_none());
    stage.click("outputs-toggle");
    assert_eq!(stage.find("outputs-toggle").unwrap().expanded(), Some(true));
    assert!(stage.shows("output-list"));
    assert_eq!(
        sent_by(&mut stage, &format!("status-output-{other}")),
        [Intent::ChooseOutput(snapshot.outputs[other].id.clone())]
    );
}

#[test]
fn the_overview_looks_for_outputs_again_when_there_are_none() {
    let mut scene = Scene::fixture("ready", Language::Ko, Skin::Console).size(1280., 3600.);
    scene.snapshot.outputs.clear();
    scene.tab = Tab::Status;
    let mut stage = Stage::open(scene, skin_console::view);
    stage.click("outputs-toggle");
    assert_eq!(
        sent_by(&mut stage, "status-output-recheck"),
        [Intent::Recheck]
    );
}

#[test]
fn an_app_is_chosen_for_a_lane_while_the_engine_is_off() {
    let mut stage = stage("ready-apps", Tab::Status);
    stage.click("capture-app-1");
    let choice = |exe: Option<&str>| {
        Intent::ChooseCaptureApp(CaptureAppChoice {
            lane: 1,
            exe: exe.map(str::to_owned),
        })
    };
    let snapshot = screen_fixtures::snapshot("ready-apps", Language::Ko).unwrap();
    let taken = &snapshot.app_capture.main.as_ref().unwrap().exe;
    // The app of the other lane is listed, and cannot be chosen twice.
    let twice = format!("capture-app-1-{taken}");
    assert!(stage.shows(&twice));
    assert_eq!(sent_by(&mut stage, &twice), []);
    let mut none = self::stage("ready-apps-no-app", Tab::Status);
    assert_eq!(
        chosen(&mut none, "capture-app-1", taken),
        [choice(Some(taken))]
    );

    let mut running = self::stage("running-apps", Tab::Status);
    assert_eq!(
        running.find("capture-app-1").unwrap().disabled(),
        Some(true)
    );
}

#[test]
fn the_profile_page_sends_every_choice() {
    let mut speakers = stage("ready-headphones", Tab::Profile);
    assert!(speakers.shows("profile-headphones"));
    speakers.click("profile-tab-speakers");
    assert!(speakers.shows("profile-speakers") && speakers.find("profile-headphones").is_none());
    assert_eq!(speakers.sent(), [], "looking at a kind switches nothing");
    assert_eq!(
        sent_by(&mut speakers, "use-speakers"),
        [Intent::SetProfileKind(ProfileKind::Speakers)]
    );
    assert_eq!(
        chosen(&mut speakers, "speaker-layout", "5.1"),
        [Intent::SetSpeakerLayout(SpeakerLayout::Surround51)]
    );
    speakers.will_pick("C:/correction.yml");
    assert_eq!(
        sent_by(&mut speakers, "correction-import"),
        [Intent::ImportCorrection(PathBuf::from("C:/correction.yml"))]
    );
    speakers.click("profile-tab-headphones");
    speakers.will_pick("C:/brir");
    assert_eq!(
        sent_by(&mut speakers, "brir-folder"),
        [Intent::ImportBrir(PathBuf::from("C:/brir"))]
    );
    speakers.asked();
    speakers.click("brir-file");
    match speakers.asked().as_slice() {
        [Asked::File(_, kind)] => assert_eq!(kind.extensions, ["wav"]),
        other => panic!("{other:?}"),
    }

    let mut corrected = stage("ready-speakers", Tab::Profile);
    assert_eq!(
        sent_by(&mut corrected, "correction-clear"),
        [Intent::ClearCorrection]
    );

    let mut running = stage("running", Tab::Profile);
    let direction = screen_fixtures::snapshot("running", Language::Ko)
        .unwrap()
        .profile
        .directions[2]
        .id;
    assert_eq!(
        sent_by(&mut running, &format!("direction-{}", direction.0)),
        [Intent::TestDirection(direction)]
    );
    let mut off = stage("ready", Tab::Profile);
    assert_eq!(off.find("direction-0").unwrap().disabled(), Some(true));

    let mut upmix = stage("ready-upmix", Tab::Profile);
    let was = screen_fixtures::snapshot("ready-upmix", Language::Ko)
        .unwrap()
        .upmix
        .speakers;
    upmix.click("profile-tab-speakers");
    assert_eq!(
        sent_by(&mut upmix, "upmix-apply-speakers"),
        [Intent::SetUpmixApply(UpmixApply {
            kind: ProfileKind::Speakers,
            on: !was
        })]
    );
}

#[test]
fn profile_toml_locks_the_choices_it_makes() {
    let mut stage = stage("ready-profile-file", Tab::Profile);
    for handle in ["brir-folder", "brir-file"] {
        assert_eq!(stage.find(handle).unwrap().disabled(), Some(true));
    }
    stage.click("profile-tab-speakers");
    for handle in ["correction-import", "use-speakers", "speaker-layout"] {
        assert_eq!(
            stage.find(handle).unwrap().disabled(),
            Some(true),
            "{handle}"
        );
    }
}

#[test]
fn the_gain_is_sent_once_the_thumb_is_let_go() {
    let mut stage = stage("ready", Tab::Profile);
    stage.drag("gain", 80., 0.);
    let sent = stage.sent();
    let [Intent::SetGain(db)] = sent.as_slice() else {
        panic!("one value, once: {sent:?}");
    };
    assert!(*db > -5. && *db <= 10. && (db * 2.).fract() == 0., "{db}");

    stage.wait(Duration::from_secs(1));
    stage.focus("gain");
    stage.press("left");
    let snapshot = screen_fixtures::snapshot("ready", Language::Ko).unwrap();
    assert_eq!(
        stage.sent(),
        [Intent::SetGain(snapshot.profile.gain_db - 0.5)]
    );
}

#[test]
fn the_upmix_page_sends_every_choice() {
    let mut stage = stage("running-upmix", Tab::Upmix);
    assert_eq!(
        sent_by(&mut stage, "upmixer-0-plugin"),
        [Intent::SetUpmixer(UpmixerSetting {
            endpoint: 0,
            choice: UpmixerChoice::Plugin
        })]
    );
    assert_eq!(
        sent_by(&mut stage, "upmixer-1-off"),
        [Intent::SetUpmixer(UpmixerSetting {
            endpoint: 1,
            choice: UpmixerChoice::Off
        })]
    );
    assert_eq!(sent_by(&mut stage, "upmixer-0-first_party"), []);
    for (handle, folder) in [("plugin-folder-1", true), ("plugin-file-1", false)] {
        stage.will_pick("C:/up.vst3");
        stage.asked();
        stage.click(handle);
        let asked = stage.asked();
        assert_eq!(matches!(asked[0], Asked::Folder(_)), folder);
        assert_eq!(
            asked[1],
            Asked::Intent(Intent::ChoosePlugin(PluginChoice {
                endpoint: 1,
                path: "C:/up.vst3".into()
            }))
        );
        stage.wait(Duration::from_secs(1));
    }
    assert_eq!(
        sent_by(&mut stage, "plugin-editor-1"),
        [Intent::OpenPluginEditor(1)]
    );
    assert_eq!(
        sent_by(&mut stage, "upmix-apply-headphones"),
        [Intent::SetUpmixApply(UpmixApply {
            kind: ProfileKind::Headphones,
            on: false
        })]
    );
}

#[test]
fn the_settings_page_sends_every_choice() {
    let mut stage = stage("ready", Tab::Settings);
    assert_eq!(
        chosen(&mut stage, "language", "en"),
        [Intent::SetLanguage(Some(Language::En))]
    );
    assert_eq!(
        chosen(&mut stage, "skin", "pedal"),
        [Intent::SetSkin(Skin::Pedal)]
    );
    assert_eq!(chosen(&mut stage, "skin", "console"), [], "already in use");
    assert_eq!(
        chosen(&mut stage, "entrance", "app_sound"),
        [Intent::ChooseEntrance(EntranceKind::AppSound)]
    );
    assert_eq!(
        chosen(&mut stage, "output-path", "kernel_streaming"),
        [Intent::SetOutputPath(OutputPath::KernelStreaming)]
    );
    assert_eq!(
        chosen(&mut stage, "asio-layout", "7.1"),
        [Intent::SetAsioLayout(AsioLayout::Surround71)]
    );
    assert_eq!(
        sent_by(&mut stage, "asio-enabled"),
        [Intent::SetAsioEnabled(false)]
    );
    stage.focus("asio-attenuation");
    stage.press("right");
    assert_eq!(stage.sent(), [Intent::SetAsioSystemAttenuation(1.)]);
    stage.wait(Duration::from_secs(1));
    assert_eq!(
        sent_by(&mut stage, "routing-enabled"),
        [Intent::SetRoutingEnabled(false)]
    );

    let mut apps = self::stage("running", Tab::Settings);
    assert_eq!(
        chosen(&mut apps, "routing-rule-browser.exe", "music"),
        [Intent::SetAppRule(AppRule {
            exe: "browser.exe".to_owned(),
            entrance: Some(Entrance::Music)
        })]
    );
    assert_eq!(
        sent_by(&mut apps, "routing-remove-player.exe"),
        [Intent::RemoveAppRule("player.exe".to_owned())]
    );
    for handle in ["entrance", "output-path"] {
        assert_eq!(
            apps.find(handle).unwrap().disabled(),
            Some(true),
            "{handle}"
        );
    }

    let mut capture = self::stage("ready-apps", Tab::Settings);
    assert_eq!(
        sent_by(&mut capture, "app-capture-exclusive"),
        [Intent::SetAppCaptureExclusive(true)]
    );
    let snapshot = screen_fixtures::snapshot("ready-apps", Language::Ko).unwrap();
    let used = snapshot.app_capture.discard.as_ref().unwrap();
    let (at, other) = snapshot
        .app_capture
        .discards
        .iter()
        .enumerate()
        .find(|(_, output)| output.id != used.id)
        .unwrap();
    assert_eq!(
        sent_by(&mut capture, &format!("settings-discard-{at}")),
        [Intent::ChooseDiscard(other.id.clone())]
    );
}

#[test]
fn the_shell_is_asked_for_what_is_the_shells() {
    let mut scene = scene("ready", Tab::Settings);
    scene.update = UpdateState {
        current: "0.15.0".to_owned(),
        ready: Some("0.16.0".to_owned()),
    };
    let mut stage = open(scene);
    stage.click("autostart");
    stage.click("update-apply");
    assert_eq!(stage.asked(), [Asked::Autostart(true), Asked::ApplyUpdate]);
    assert_eq!(stage.find("autostart").unwrap().checked(), Some(true));
    assert_eq!(
        stage.find("nav-settings").unwrap().label(),
        Some("설정, 업데이트 받음")
    );
}

#[test]
fn the_playground_is_asked_about_before_it_is_entered() {
    let mut stage = stage("ready", Tab::Settings);
    assert_eq!(chosen(&mut stage, "skin", "playground"), []);
    // The question is over the page: the palette does not open over it.
    stage.press("ctrl-k");
    assert!(stage.find("cn-finder").is_none());
}
