#![forbid(unsafe_code)]

//! Every intent and every act of the shell the screen may ask for has a part
//! that asks for it, in the phase it belongs to (ADR 0041).

use std::path::PathBuf;

use screen_kit::FileKind;
use screen_kit::model::Tab;
use screen_kit::stage::{Asked, Scene, Stage};
use ssr_types::app::{
    AppRule, AsioLayout, CaptureAppChoice, Entrance, EntranceKind, Intent, Language, OutputPath,
    PluginChoice, ProfileKind, Skin, Snapshot, SpeakerLayout, UpmixApply, UpmixerChoice,
    UpmixerSetting,
};

fn fixture(name: &str) -> Snapshot {
    let mut snapshot = screen_fixtures::snapshot(name, Language::Ko).unwrap();
    snapshot.skin = Skin::Pedal;
    snapshot
}

/// A window as high as the longest face, so nothing has to be scrolled to.
fn stage(snapshot: Snapshot, tab: Tab) -> Stage {
    Stage::open(
        Scene::new(snapshot).tab(tab).size(1280., 2400.),
        skin_pedal::view,
    )
}

fn on(name: &str, tab: Tab) -> Stage {
    stage(fixture(name), tab)
}

/// Presses the parts one after the other and gives what was sent.
fn press(name: &str, tab: Tab, parts: &[&str]) -> Vec<Intent> {
    let mut stage = on(name, tab);
    for part in parts {
        stage.click(part);
    }
    stage.sent()
}

#[test]
fn the_footswitch_turns_it_on_and_off() {
    for (name, intent) in [
        ("ready", Intent::Enable),
        ("faulted", Intent::Enable),
        ("running", Intent::Disable),
    ] {
        // It stands on every face.
        for tab in Tab::ALL {
            assert_eq!(press(name, tab, &["power"]), vec![intent.clone()], "{name}");
        }
    }
    for name in ["setup-welcome", "quit"] {
        assert_eq!(press(name, Tab::Status, &["power"]), []);
        assert_eq!(
            on(name, Tab::Status).find("power").unwrap().disabled(),
            Some(true)
        );
    }
}

#[test]
fn an_output_is_chosen_on_the_status_face_and_in_the_setup() {
    let devices = fixture("ready").outputs;
    let other = devices
        .iter()
        .position(|it| Some(it) != fixture("ready").chosen_output.as_ref())
        .unwrap();
    let mut status = on("ready", Tab::Status);
    assert!(status.find("output-list").is_none());
    status.click("outputs-toggle");
    assert!(status.shows("output-list"));
    assert_eq!(
        status.find("outputs-toggle").unwrap().expanded(),
        Some(true)
    );
    status.click(&format!("status-output-{other}"));
    assert_eq!(
        status.sent(),
        [Intent::ChooseOutput(devices[other].id.clone())]
    );
    // The one in use is lit and sends nothing.
    let mut status = on("ready", Tab::Status);
    status.click("outputs-toggle");
    let used = devices
        .iter()
        .position(|it| Some(it) == fixture("ready").chosen_output.as_ref())
        .unwrap();
    let key = format!("status-output-{used}");
    assert_eq!(status.find(&key).unwrap().selected(), Some(true));
    status.click(&key);
    assert_eq!(status.sent(), []);

    let list = fixture("setup-choose-output").outputs;
    assert_eq!(
        press("setup-choose-output", Tab::Status, &["output-0"]),
        [Intent::ChooseOutput(list[0].id.clone())]
    );
    assert_eq!(
        press(
            "setup-choose-output-empty",
            Tab::Status,
            &["output-recheck"]
        ),
        [Intent::Recheck]
    );
}

#[test]
fn the_setup_moves_on() {
    let choose = |kind| [Intent::ChooseEntrance(kind)];
    assert_eq!(
        press("setup-welcome", Tab::Status, &["entrance-driver"]),
        choose(EntranceKind::Driver)
    );
    assert_eq!(
        press("setup-welcome", Tab::Status, &["entrance-app-sound"]),
        choose(EntranceKind::AppSound)
    );
    assert_eq!(
        press("setup-apps-unsupported", Tab::Status, &["entrance-driver"]),
        choose(EntranceKind::Driver)
    );
    let mut signing = on("setup-not-test-signing", Tab::Status);
    signing.click("recheck");
    assert_eq!(signing.sent(), [Intent::Recheck]);
    assert_eq!(
        press(
            "setup-not-test-signing",
            Tab::Status,
            &["entrance-app-sound"]
        ),
        choose(EntranceKind::AppSound)
    );
    for name in [
        "setup-driver-not-installed",
        "setup-driver-problem",
        "setup-driver-declined",
    ] {
        assert_eq!(
            press(name, Tab::Status, &["install"]),
            [Intent::InstallDriver],
            "{name}"
        );
    }
    assert_eq!(
        press("setup-reboot-required", Tab::Status, &["recheck"]),
        [Intent::Recheck]
    );
    let discards = fixture("setup-choose-discard").app_capture.discards;
    assert_eq!(
        press("setup-choose-discard", Tab::Status, &["discard-0"]),
        [Intent::ChooseDiscard(discards[0].id.clone())]
    );
    assert_eq!(
        press(
            "setup-choose-discard-empty",
            Tab::Status,
            &["discard-recheck"]
        ),
        [Intent::Recheck]
    );
}

#[test]
fn a_band_offers_what_no_part_does() {
    let mut stage = on("faulted", Tab::Status);
    assert!(stage.shows("error-band"));
    stage.click("banner-0");
    assert_eq!(stage.sent(), [Intent::Recheck]);
    // The footswitch already retries, so the band has no key of its own.
    let mut stage = on("ready-start-failed", Tab::Status);
    assert!(stage.shows("error-band"));
    assert!(stage.find("banner-0").is_none());
    // Outside the setup, choosing an output opens the status face's list.
    let mut snapshot = fixture("ready");
    snapshot.error = Some(ssr_types::app::UserError {
        message: "출력 장치가 없습니다.".into(),
        next: ssr_types::app::NextAction::OpenSettings,
    });
    let mut stage = self::stage(snapshot, Tab::Settings);
    stage.click("banner-0");
    assert!(stage.shows("output-list"));
    // In the setup its own step has the list.
    let mut stage = on("setup-output-missing", Tab::Status);
    assert!(stage.shows("error-band") && stage.shows("output-0"));
    assert!(stage.find("banner-0").is_none());
    // What only explains is closed.
    let mut stage = on("ready-brir-unreadable", Tab::Profile);
    stage.click("banner-0");
    assert!(stage.find("error-band").is_none());
    assert_eq!(stage.sent(), []);
}

#[test]
fn an_app_is_chosen_for_a_lane() {
    let mut stage = on("ready-apps", Tab::Status);
    stage.click("capture-app-1");
    assert!(stage.shows("capture-apps-1"));
    assert_eq!(stage.find("capture-app-1").unwrap().expanded(), Some(true));
    // The main input has that app already.
    assert_eq!(
        stage.find("capture-app-1-1").unwrap().disabled(),
        Some(true)
    );
    let mut snapshot = fixture("ready-apps");
    snapshot.app_capture.music = snapshot.app_capture.main.take();
    let mut stage = self::stage(snapshot, Tab::Status);
    stage.click("capture-app-1");
    stage.click("capture-app-1-0");
    assert_eq!(
        stage.sent(),
        [Intent::ChooseCaptureApp(CaptureAppChoice {
            lane: 1,
            exe: None
        })]
    );
    assert!(stage.find("capture-apps-1").is_none());
    // While the engine runs the keys are held and say why.
    let mut stage = on("running-apps", Tab::Status);
    let key = stage.find("capture-app-0").unwrap();
    assert_eq!(key.disabled(), Some(true));
    let t = ssr_i18n::screen_text(Language::Ko, Skin::Pedal);
    let said = key.description().unwrap().to_owned();
    assert!(said.contains(t.entrance.state_capturing));
    let why = ssr_i18n::supervisor::disable_before_changing_apps(Language::Ko);
    assert!(said.contains(why));
    assert!(stage.says(why), "the legend plate has the sentence");
}

#[test]
fn the_output_kind_is_a_slide_switch() {
    for tab in [Tab::Status, Tab::Profile] {
        assert_eq!(
            press("ready-headphones", tab, &["kind-speakers"]),
            [Intent::SetProfileKind(ProfileKind::Speakers)]
        );
        // Headphones without a set can be reached and read, not taken.
        let mut stage = on("ready", tab);
        stage.click("kind-headphones");
        assert_eq!(stage.sent(), []);
        let why = ssr_i18n::supervisor::import_brir_first(Language::Ko);
        assert_eq!(
            stage.find("kind-headphones").unwrap().description(),
            Some(why)
        );
        assert!(stage.says(why));
    }
}

#[test]
fn files_go_in_card_slots() {
    let t = ssr_i18n::screen_text(Language::Ko, Skin::Pedal);
    let kind = |name: &'static str, extensions: &'static [&'static str]| FileKind {
        name: name.into(),
        extensions,
    };
    let pick = |fixture: &str, tab: Tab, before: &[&str], slot: &str, path: &str| {
        let mut stage = on(fixture, tab);
        for part in before {
            stage.click(part);
        }
        stage.will_pick(path);
        stage.click(slot);
        stage.asked()
    };
    let headphones = ["profile-tab-headphones"];
    assert_eq!(
        pick("ready", Tab::Profile, &headphones, "brir-folder", "/sets/a"),
        [
            Asked::Folder(t.profile.brir_folder_dialog.into()),
            Asked::Intent(Intent::ImportBrir(PathBuf::from("/sets/a"))),
        ]
    );
    assert_eq!(
        pick("ready", Tab::Profile, &headphones, "brir-file", "/a.wav"),
        [
            Asked::File(
                t.profile.brir_file_dialog.into(),
                kind(t.profile.brir_filter, &["wav"])
            ),
            Asked::Intent(Intent::ImportBrir(PathBuf::from("/a.wav"))),
        ]
    );
    assert_eq!(
        pick("ready", Tab::Profile, &[], "correction-import", "/r.yml"),
        [
            Asked::File(
                t.profile.correction_dialog.into(),
                kind(t.profile.correction_filter, &["yml", "yaml"])
            ),
            Asked::Intent(Intent::ImportCorrection(PathBuf::from("/r.yml"))),
        ]
    );
    let plugin = |path: &str| {
        Asked::Intent(Intent::ChoosePlugin(PluginChoice {
            endpoint: 1,
            path: PathBuf::from(path),
        }))
    };
    assert_eq!(
        pick("ready-upmix", Tab::Upmix, &[], "plugin-folder-1", "/u.vst3"),
        [
            Asked::Folder(t.upmix.folder_dialog.into()),
            plugin("/u.vst3"),
        ]
    );
    assert_eq!(
        pick("ready-upmix", Tab::Upmix, &[], "plugin-file-1", "/u.dll"),
        [
            Asked::File(
                t.upmix.file_dialog.into(),
                kind(t.upmix.file_filter, &["vst3", "dll"])
            ),
            plugin("/u.dll"),
        ]
    );
    // Closing the dialog sends nothing.
    let mut stage = on("ready", Tab::Profile);
    stage.click("correction-import");
    assert_eq!(stage.sent(), []);
}

#[test]
fn a_card_says_its_whole_path_and_its_key_takes_it_out() {
    let snapshot = fixture("ready-speakers");
    let correction = snapshot.profile.speakers.correction.clone().unwrap();
    let mut stage = on("ready-speakers", Tab::Profile);
    let slot = stage.find("correction-import").unwrap();
    assert!(slot.label().unwrap().ends_with("secs_mixed.yml"));
    assert!(slot.description().unwrap().starts_with(&correction.path));
    assert!(stage.says("secs_mixed.yml") && stage.says(&correction.title));
    assert!(!stage.says(&correction.path), "a path is never printed");
    stage.click("correction-clear");
    assert_eq!(stage.sent(), [Intent::ClearCorrection]);
    // The set stands in the slot of its kind.
    let mut stage = on("ready-headphones", Tab::Profile);
    assert!(
        stage
            .find("brir-folder")
            .unwrap()
            .label()
            .unwrap()
            .ends_with("living-room")
    );
    assert!(
        !stage
            .find("brir-file")
            .unwrap()
            .label()
            .unwrap()
            .contains(',')
    );
    // profile.toml decides: the slots are shut.
    let mut stage = on("ready-profile-file", Tab::Profile);
    for slot in ["brir-folder", "brir-file"] {
        assert_eq!(stage.find(slot).unwrap().disabled(), Some(true));
    }
}

#[test]
fn the_profile_face_sends_layouts_and_test_signals() {
    assert_eq!(
        press("ready", Tab::Profile, &["speaker-layout-7.1.4"]),
        [Intent::SetSpeakerLayout(SpeakerLayout::Surround714)]
    );
    // A correction lays the speakers out.
    let mut stage = on("ready-speakers", Tab::Profile);
    assert_eq!(
        stage.find("speaker-layout-5.1").unwrap().disabled(),
        Some(true)
    );
    let first = fixture("running").engine.unwrap().directions[0].id;
    for (tab, part) in [
        (Tab::Status, format!("map-direction-{}", first.0)),
        (Tab::Profile, format!("map-direction-{}", first.0)),
        (Tab::Profile, format!("direction-{}", first.0)),
    ] {
        assert_eq!(
            press("running", tab, &[&part]),
            [Intent::TestDirection(first)],
            "{part}"
        );
    }
    let mut stage = on("ready-headphones", Tab::Profile);
    assert_eq!(stage.find("direction-0").unwrap().disabled(), Some(true));
}

#[test]
fn the_upmix_face_sends() {
    let set = |endpoint, choice| [Intent::SetUpmixer(UpmixerSetting { endpoint, choice })];
    assert_eq!(
        press("ready", Tab::Upmix, &["upmixer-0-plugin"]),
        set(0, UpmixerChoice::Plugin)
    );
    assert_eq!(
        press("ready-upmix", Tab::Upmix, &["upmixer-1-off"]),
        set(1, UpmixerChoice::Off)
    );
    let mut built = fixture("ready");
    built.upmix.first_party_available = true;
    let mut stage = stage(built, Tab::Upmix);
    stage.click("upmixer-2-first_party");
    assert_eq!(stage.sent(), set(2, UpmixerChoice::FirstParty));
    let mut stage = on("ready", Tab::Upmix);
    assert_eq!(
        stage.find("upmixer-2-first_party").unwrap().disabled(),
        Some(true)
    );
    assert_eq!(
        press("running-upmix", Tab::Upmix, &["plugin-editor-1"]),
        [Intent::OpenPluginEditor(1)]
    );
    // The editor is the running plugin's.
    let mut stage = on("ready-upmix", Tab::Upmix);
    assert_eq!(
        stage.find("plugin-editor-1").unwrap().disabled(),
        Some(true)
    );
    for tab in [Tab::Upmix, Tab::Profile] {
        assert_eq!(
            press("ready-upmix", tab, &["upmix-apply-speakers-off"]),
            [Intent::SetUpmixApply(UpmixApply {
                kind: ProfileKind::Speakers,
                on: false
            })]
        );
    }
}

#[test]
fn the_settings_face_sends() {
    for (part, intent) in [
        ("routing-enabled", Intent::SetRoutingEnabled(false)),
        ("asio-enabled", Intent::SetAsioEnabled(false)),
        (
            "entrance-app-sound",
            Intent::ChooseEntrance(EntranceKind::AppSound),
        ),
        (
            "output-path-kernel_streaming",
            Intent::SetOutputPath(OutputPath::KernelStreaming),
        ),
        ("language-ko", Intent::SetLanguage(Some(Language::Ko))),
        ("language-en", Intent::SetLanguage(Some(Language::En))),
        ("skin-standard", Intent::SetSkin(Skin::Standard)),
        ("skin-console", Intent::SetSkin(Skin::Console)),
        (
            "asio-layout-5.1",
            Intent::SetAsioLayout(AsioLayout::Surround51),
        ),
        ("record", Intent::StartDiagnosticRecording),
    ] {
        assert_eq!(press("ready", Tab::Settings, &[part]), [intent], "{part}");
    }
    let mut korean = fixture("ready");
    korean.language_choice = Some(Language::Ko);
    let mut stage = stage(korean, Tab::Settings);
    stage.click("language-auto");
    assert_eq!(stage.sent(), [Intent::SetLanguage(None)]);

    let discards = fixture("ready-apps").app_capture.discards;
    let used = fixture("ready-apps").app_capture.discard;
    let other = discards
        .iter()
        .position(|it| Some(it) != used.as_ref())
        .unwrap();
    assert_eq!(
        press(
            "ready-apps",
            Tab::Settings,
            &[&format!("settings-discard-{other}")]
        ),
        [Intent::ChooseDiscard(discards[other].id.clone())]
    );
    assert_eq!(
        press("ready-apps", Tab::Settings, &["app-capture-exclusive"]),
        [Intent::SetAppCaptureExclusive(true)]
    );
}

#[test]
fn the_playground_asks_first() {
    let mut stage = on("ready", Tab::Settings);
    stage.click("skin-playground");
    assert_eq!(stage.sent(), []);
    let asked = stage.screen(|screen, _| screen.controller().view().skin_question);
    assert_eq!(asked, Some(screen_kit::model::SkinQuestion::Enter));
}

#[test]
fn the_shell_starts_at_login_and_applies_an_update() {
    let mut scene = Scene::new(fixture("ready"))
        .tab(Tab::Settings)
        .size(1280., 1400.);
    scene.update.ready = Some("0.16.0".into());
    let mut stage = Stage::open(scene, skin_pedal::view);
    assert_eq!(stage.find("autostart").unwrap().checked(), Some(false));
    stage.click("autostart");
    assert_eq!(stage.asked(), [Asked::Autostart(true)]);
    assert_eq!(stage.find("autostart").unwrap().checked(), Some(true));
    stage.click("update-apply");
    assert_eq!(stage.asked(), [Asked::ApplyUpdate]);
}

#[test]
fn the_matrix_lights_each_rule_and_changes_it() {
    let snapshot = fixture("ready");
    let mut stage = on("ready", Tab::Settings);
    let mut rules: Vec<(String, Option<Entrance>)> = snapshot
        .routing
        .apps
        .iter()
        .map(|it| (it.exe.clone(), it.rule))
        .collect();
    for rule in &snapshot.routing.rules {
        if rules.iter().all(|(exe, _)| *exe != rule.exe) {
            rules.push((rule.exe.clone(), rule.entrance));
        }
    }
    for (exe, rule) in &rules {
        for (entrance, name) in [
            (Entrance::Main, "main"),
            (Entrance::Music, "music"),
            (Entrance::Pass, "pass"),
        ] {
            let key = stage.find(&format!("routing-rule-{exe}-{name}")).unwrap();
            assert_eq!(key.checked(), Some(*rule == Some(entrance)), "{exe} {name}");
        }
    }
    let rule = |exe: &str, entrance| {
        [Intent::SetAppRule(AppRule {
            exe: exe.into(),
            entrance,
        })]
    };
    // The lit key takes the rule away; another moves it.
    assert_eq!(
        press(
            "ready",
            Tab::Settings,
            &["routing-rule-applemusic.exe-music"]
        ),
        rule("applemusic.exe", None)
    );
    assert_eq!(
        press(
            "ready",
            Tab::Settings,
            &["routing-rule-foobar2000.exe-main"]
        ),
        rule("foobar2000.exe", Some(Entrance::Main))
    );
    // Changed from the factory's: restore. The user's own: remove. As
    // shipped: no key.
    let s = &ssr_i18n::screen_text(Language::Ko, Skin::Pedal).settings;
    assert_eq!(
        stage.find("routing-remove-kodi.exe").unwrap().label(),
        Some(s.routing_restore)
    );
    assert_eq!(
        stage.find("routing-remove-player.exe").unwrap().label(),
        Some(s.routing_remove)
    );
    assert!(stage.find("routing-remove-foobar2000.exe").is_none());
    stage.click("routing-remove-player.exe");
    assert_eq!(stage.sent(), [Intent::RemoveAppRule("player.exe".into())]);
}
