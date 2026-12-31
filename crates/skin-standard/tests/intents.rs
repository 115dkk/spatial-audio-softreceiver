#![forbid(unsafe_code)]

//! Every intent and every question to the shell has a control, and the control
//! sends it (ADR 0041: every skin reaches every function).

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::mem::discriminant;
use std::path::PathBuf;

use common::page;
use screen_kit::stage::{Asked, Stage};
use screen_model::Tab;
use ssr_types::DirectionId;
use ssr_types::app::{
    AppRule, AsioLayout, CaptureAppChoice, Entrance, EntranceKind, Intent, Language, OutputPath,
    PluginChoice, ProfileKind, Skin, SpeakerLayout, UpmixApply, UpmixerChoice, UpmixerSetting,
};

const SETTINGS: Tab = Tab::Settings;
const STATUS: Tab = Tab::Status;
const PROFILE: Tab = Tab::Profile;
const UPMIX: Tab = Tab::Upmix;

fn output(stage: &mut Stage, at: usize) -> ssr_types::DeviceId {
    stage.screen(|screen, _| screen.controller().snapshot().outputs[at].id.clone())
}

fn discard(stage: &mut Stage, at: usize) -> ssr_types::DeviceId {
    stage.screen(|screen, _| {
        let capture = &screen.controller().snapshot().app_capture;
        capture.discards[at].id.clone()
    })
}

/// (state, page, the controls pressed in turn, what the last one sends)
fn presses() -> Vec<(&'static str, Tab, &'static [&'static str], Intent)> {
    use Intent::*;
    let upmixer = |endpoint, choice| SetUpmixer(UpmixerSetting { endpoint, choice });
    let rule = |exe: &str, entrance| {
        SetAppRule(AppRule {
            exe: exe.to_owned(),
            entrance,
        })
    };
    vec![
        // The first run.
        (
            "setup-welcome",
            STATUS,
            &["entrance-driver"],
            ChooseEntrance(EntranceKind::Driver),
        ),
        (
            "setup-welcome",
            STATUS,
            &["entrance-app-sound"],
            ChooseEntrance(EntranceKind::AppSound),
        ),
        (
            "setup-apps-unsupported",
            STATUS,
            &["entrance-driver"],
            ChooseEntrance(EntranceKind::Driver),
        ),
        (
            "setup-not-test-signing",
            STATUS,
            &["entrance-app-sound"],
            ChooseEntrance(EntranceKind::AppSound),
        ),
        ("setup-not-test-signing", STATUS, &["recheck"], Recheck),
        ("setup-reboot-required", STATUS, &["recheck"], Recheck),
        (
            "setup-driver-not-installed",
            STATUS,
            &["install"],
            InstallDriver,
        ),
        ("setup-driver-problem", STATUS, &["install"], InstallDriver),
        (
            "setup-choose-output-empty",
            STATUS,
            &["output-recheck"],
            Recheck,
        ),
        (
            "setup-choose-discard-empty",
            STATUS,
            &["discard-recheck"],
            Recheck,
        ),
        // On, off, stopped.
        ("ready", STATUS, &["power"], Enable),
        ("running", STATUS, &["power"], Disable),
        ("faulted", STATUS, &["power"], Enable),
        ("faulted", STATUS, &["banner-0"], Recheck),
        (
            "ready-silent",
            STATUS,
            &["silent-restore-0"],
            RestoreFormat(0),
        ),
        (
            "running-silent",
            STATUS,
            &["silent-restore-1"],
            RestoreFormat(1),
        ),
        (
            "ready-apps-no-app",
            STATUS,
            &["capture-app-1", "capture-app-1-game.exe"],
            ChooseCaptureApp(CaptureAppChoice {
                lane: 1,
                exe: Some("game.exe".into()),
            }),
        ),
        (
            "ready-apps-no-app",
            STATUS,
            &["capture-app-0", "capture-app-0-game.exe"],
            ChooseCaptureApp(CaptureAppChoice {
                lane: 0,
                exe: Some("game.exe".into()),
            }),
        ),
        // The profile.
        (
            "ready-headphones",
            PROFILE,
            &["profile-tab-speakers", "use-speakers"],
            SetProfileKind(ProfileKind::Speakers),
        ),
        (
            "ready",
            PROFILE,
            &["speaker-layout", "speaker-layout-7.1.4"],
            SetSpeakerLayout(SpeakerLayout::Surround714),
        ),
        (
            "ready-speakers",
            PROFILE,
            &["correction-clear"],
            ClearCorrection,
        ),
        (
            "ready-upmix",
            PROFILE,
            &["upmix-apply-speakers"],
            SetUpmixApply(UpmixApply {
                kind: ProfileKind::Speakers,
                on: false,
            }),
        ),
        (
            "running",
            PROFILE,
            &["direction-7"],
            TestDirection(DirectionId(7)),
        ),
        // The upmixers.
        (
            "ready",
            UPMIX,
            &["upmixer-0-plugin"],
            upmixer(0, UpmixerChoice::Plugin),
        ),
        (
            "ready-upmix",
            UPMIX,
            &["upmixer-1-off"],
            upmixer(1, UpmixerChoice::Off),
        ),
        (
            "running-upmix",
            UPMIX,
            &["plugin-editor-1"],
            OpenPluginEditor(1),
        ),
        // The settings.
        (
            "ready",
            SETTINGS,
            &["language", "language-en"],
            SetLanguage(Some(Language::En)),
        ),
        (
            "ready",
            SETTINGS,
            &["skin", "skin-pedal"],
            SetSkin(Skin::Pedal),
        ),
        (
            "ready",
            SETTINGS,
            &["skin", "skin-console"],
            SetSkin(Skin::Console),
        ),
        (
            "ready",
            SETTINGS,
            &["entrance", "entrance-app-sound"],
            ChooseEntrance(EntranceKind::AppSound),
        ),
        (
            "ready-apps",
            SETTINGS,
            &["entrance", "entrance-driver"],
            ChooseEntrance(EntranceKind::Driver),
        ),
        (
            "ready",
            SETTINGS,
            &["output-path", "output-path-kernel_streaming"],
            SetOutputPath(OutputPath::KernelStreaming),
        ),
        (
            "ready-apps",
            SETTINGS,
            &["app-capture-exclusive"],
            SetAppCaptureExclusive(true),
        ),
        (
            "running-apps-exclusive",
            SETTINGS,
            &["app-capture-exclusive"],
            SetAppCaptureExclusive(false),
        ),
        (
            "ready",
            SETTINGS,
            &["routing-enabled"],
            SetRoutingEnabled(false),
        ),
        (
            "ready",
            SETTINGS,
            &["routing-rule-browser.exe", "routing-rule-browser.exe-pass"],
            rule("browser.exe", Some(Entrance::Pass)),
        ),
        (
            "ready",
            SETTINGS,
            &[
                "routing-rule-applemusic.exe",
                "routing-rule-applemusic.exe-none",
            ],
            rule("applemusic.exe", None),
        ),
        (
            "ready",
            SETTINGS,
            &["routing-remove-kodi.exe"],
            RemoveAppRule("kodi.exe".into()),
        ),
        (
            "ready",
            SETTINGS,
            &["routing-remove-player.exe"],
            RemoveAppRule("player.exe".into()),
        ),
        ("ready", SETTINGS, &["asio-enabled"], SetAsioEnabled(false)),
        (
            "ready-asio-off",
            SETTINGS,
            &["asio-enabled"],
            SetAsioEnabled(true),
        ),
        (
            "ready",
            SETTINGS,
            &["asio-layout", "asio-layout-5.1"],
            SetAsioLayout(AsioLayout::Surround51),
        ),
        ("ready", SETTINGS, &["record"], StartDiagnosticRecording),
    ]
}

/// (state, page, the controls pressed in turn, what the shell is asked, the
/// path it gives and what is sent then)
fn picks() -> Vec<(&'static str, Tab, &'static [&'static str], Intent)> {
    let path = PathBuf::from("C:\\picked");
    let plugin = |endpoint| {
        Intent::ChoosePlugin(PluginChoice {
            endpoint,
            path: path.clone(),
        })
    };
    let brir = Intent::ImportBrir(path.clone());
    vec![
        (
            "ready",
            PROFILE,
            &["profile-tab-headphones", "brir-folder"],
            brir.clone(),
        ),
        (
            "ready",
            PROFILE,
            &["profile-tab-headphones", "brir-file"],
            brir,
        ),
        (
            "ready",
            PROFILE,
            &["correction-import"],
            Intent::ImportCorrection(path.clone()),
        ),
        ("ready-upmix", UPMIX, &["plugin-folder-1"], plugin(1)),
        ("ready-upmix", UPMIX, &["plugin-file-1"], plugin(1)),
    ]
}

fn press(stage: &mut Stage, handles: &[&str]) {
    for handle in handles {
        stage.click(handle);
    }
}

#[test]
fn every_control_sends_its_intent() {
    for (fixture, tab, handles, intent) in presses() {
        let mut stage = page(fixture, tab);
        press(&mut stage, handles);
        assert_eq!(stage.sent(), [intent], "{fixture}: {handles:?}");
    }
}

/// The first press is always a control in sight; Tab gets there. A group of
/// tabs or radios is one stop, and `controls.rs` goes on in it by arrow.
#[test]
fn the_keyboard_reaches_every_control_that_sends() {
    let mut pages: BTreeMap<_, BTreeSet<&str>> = BTreeMap::new();
    for (fixture, tab, handles, _) in presses().into_iter().chain(picks()) {
        let first = handles[0];
        if !first.starts_with("profile-tab-") && !first.starts_with("upmixer-") {
            pages
                .entry((fixture, tab.name()))
                .or_default()
                .insert(first);
        }
    }
    for ((fixture, tab), handles) in pages {
        let tab = Tab::ALL.into_iter().find(|it| it.name() == tab).unwrap();
        let mut stage = page(fixture, tab);
        for handle in handles {
            stage.focus(handle);
        }
        assert_eq!(stage.sent(), [], "{fixture}");
    }
}

#[test]
fn every_picker_asks_the_shell_and_sends_the_path() {
    for (fixture, tab, handles, intent) in picks() {
        let mut stage = page(fixture, tab);
        stage.will_pick("C:\\picked");
        press(&mut stage, handles);
        let asked = stage.asked();
        let folder = handles.iter().any(|it| it.contains("folder"));
        match &asked[..] {
            [Asked::Folder(_), Asked::Intent(sent)] if folder => assert_eq!(*sent, intent),
            [Asked::File(_, kind), Asked::Intent(sent)] if !folder => {
                assert!(!kind.extensions.is_empty());
                assert_eq!(*sent, intent);
            }
            other => panic!("{fixture}: {handles:?} asked {other:?}"),
        }

        // A dialog that is closed sends nothing.
        let mut stage = page(fixture, tab);
        press(&mut stage, handles);
        assert_eq!(stage.sent(), []);
    }
}

#[test]
fn the_lists_of_devices_send_the_one_chosen() {
    for (fixture, handle) in [
        ("setup-choose-output", "output-1"),
        ("setup-output-missing", "output-1"),
    ] {
        let mut stage = page(fixture, STATUS);
        let id = output(&mut stage, 1);
        stage.click(handle);
        assert_eq!(stage.sent(), [Intent::ChooseOutput(id)], "{fixture}");
    }

    // On the status page the list opens and closes, and sends nothing itself.
    let mut stage = page("ready", STATUS);
    assert!(!stage.shows("output-list"));
    stage.click("outputs-toggle");
    assert!(stage.shows("output-list"));
    let id = output(&mut stage, 2);
    stage.click("status-output-2");
    assert_eq!(stage.sent(), [Intent::ChooseOutput(id)]);
    stage.wait(std::time::Duration::from_secs(1));
    stage.click("outputs-toggle");
    assert!(!stage.shows("output-list"));

    for (fixture, tab, handle) in [
        ("setup-choose-discard", STATUS, "discard-1"),
        ("ready-apps", SETTINGS, "settings-discard-1"),
    ] {
        let mut stage = page(fixture, tab);
        let id = discard(&mut stage, 1);
        stage.click(handle);
        assert_eq!(stage.sent(), [Intent::ChooseDiscard(id)], "{fixture}");
    }
}

#[test]
fn headphones_are_used_once_there_is_a_brir_set() {
    let mut stage = page("ready", PROFILE);
    stage.click("profile-tab-headphones");
    assert_eq!(stage.find("use-headphones").unwrap().disabled(), Some(true));

    let mut snapshot = screen_fixtures::snapshot("ready", Language::Ko).unwrap();
    snapshot.profile.headphones.brir = Some("C:\\BRIR".to_owned());
    stage.screen(|screen, cx| screen.show(snapshot, cx));
    stage.click("use-headphones");
    assert_eq!(
        stage.sent(),
        [Intent::SetProfileKind(ProfileKind::Headphones)]
    );
}

#[test]
fn the_shell_is_asked_for_the_rest() {
    let mut stage = page("ready", SETTINGS);
    stage.click("autostart");
    assert_eq!(stage.asked(), [Asked::Autostart(true)]);

    let mut scene = common::scene("ready", SETTINGS);
    scene.update.ready = Some("0.16.0".to_owned());
    let mut stage = common::open(scene);
    assert!(stage.says("0.16.0"));
    stage.click("update-apply");
    assert_eq!(stage.asked(), [Asked::ApplyUpdate]);
}

/// The tests above and the sliders in `controls.rs` leave no intent of the contract out.
#[test]
fn no_intent_is_without_a_control() {
    let elsewhere = [
        // The lists of devices.
        Intent::ChooseOutput(ssr_types::DeviceId(String::new())),
        Intent::ChooseDiscard(ssr_types::DeviceId(String::new())),
        // The sliders.
        Intent::SetGain(0.),
        Intent::SetAsioSystemAttenuation(0.),
        // The first step chooses the entrance, which begins the setup, and
        // the tray quits.
        Intent::BeginSetup,
        Intent::Quit,
    ];
    let reached: Vec<_> = presses()
        .into_iter()
        .chain(picks())
        .map(|(.., intent)| intent)
        .chain(elsewhere)
        .map(|intent| discriminant(&intent))
        .collect();
    for intent in screen_fixtures::intents() {
        assert!(reached.contains(&discriminant(&intent)), "{intent:?}");
    }
}
